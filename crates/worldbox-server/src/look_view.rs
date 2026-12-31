//! How a character looks, as it's kept with them, and as the page and an AI ask for it to be changed:
//! in words ("be a pirate with pink hair"), or an AI's own drawing of them. Shared with the game's
//! server-free mode (local.rs), like `pet_view`. What the words mean is `village::looks`.
//!
//! Everybody gets to change once, and that's how they look from then on: whoever's look isn't plain has
//! had their change.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::looks::{self, Drawn, Heard, Look};
use worldbox_core::village::bar;
use worldbox_core::World;

/// What's said when somebody asks what they can look like, or for something that isn't known.
pub const LIST_LINE: &str = "I can change how I look just once, and it's for good, so tell me everything in one go. I can change my hair, skin, eyes, clothes, shoes and hat to any color: try \"dye your hair pink\", \"wear a red shirt and a cowboy hat\" or \"grow a beard\". Or I can dress up: \"change your skin to a pirate\", or a cowboy, lumberjack, knight, wizard, ninja, viking, king, queen, astronaut, detective, superhero, vampire, zombie, robot, alien and plenty more. \"Give yourself a random skin\" works too.";

/// How it's written down with the character (nothing, if nobody's changed it), and read back.
pub fn save(look: &Look, name: &str) -> Value {
    if look.is_plain() && look.base == looks::preset_of(name) {
        return Value::Null;
    }
    let mut v = json!({ "base": look.base, "parts": look.parts });
    if let Some(o) = &look.outfit {
        v["outfit"] = json!(o);
    }
    if let Some(d) = &look.drawn {
        v["drawn"] = json!({ "art": d.art, "frames": d.frames, "fps": d.fps });
    }
    v
}

pub fn load(v: &Value, name: &str) -> Look {
    let plain = Look::of(name);
    if !v.is_object() {
        return plain;
    }
    Look {
        base: v["base"].as_u64().map_or(plain.base, |b| b as usize),
        outfit: v["outfit"].as_str().map(str::to_string),
        parts: v["parts"].as_object().into_iter().flatten().filter_map(|(k, x)| Some((k.clone(), x.as_str()?.to_string()))).collect(),
        drawn: drawn(&v["drawn"]),
    }
    .tidy()
}

fn drawn(v: &Value) -> Option<Drawn> {
    let art = v["art"].as_str().map(str::trim).filter(|a| !a.is_empty())?.to_string();
    let frames = v["frames"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
    Some(Drawn { art, frames, fps: v["fps"].as_u64().unwrap_or(0).min(8) as u8 })
}

/// A change to how somebody looks.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Said(Heard),
    Drawn(Drawn),
}

impl Ask {
    /// As an AI asks for it: `look` in words, or `art` it's drawn itself.
    pub fn from(params: &Value) -> Result<Self, String> {
        if let Some(d) = drawn(params) {
            return Ok(Ask::Drawn(d));
        }
        let said = ["look", "skin", "outfit", "description", "item", "name", "message"].iter().find_map(|k| params[*k].as_str()).map(str::trim).filter(|s| !s.is_empty());
        let said = said.ok_or("Say what to look like in params.look, like 'a pirate with pink hair', or draw it in params.art.")?;
        Ok(Ask::Said(match said.to_lowercase().as_str() {
            "normal" | "default" | "reset" | "original" | "back to normal" => Heard::Reset,
            "random" | "anything" | "surprise me" => Heard::Random,
            _ => match looks::hear(said) {
                Some(h @ (Heard::Reset | Heard::Random)) => h,
                _ => Heard::Change(said.chars().take(240).collect()),
            },
        }))
    }
}

/// Makes out whether a line typed to a character is about how they look.
pub fn hear(said: &str) -> Option<Ask> {
    looks::hear(said).map(Ask::Said)
}

/// Changes it, wherever they are: what came of it.
pub fn act(world: &mut World, unit_id: u32, look: &mut Look, ask: &Ask, seed: u64, now: i64) -> Result<String, String> {
    let ui = world.units.iter().position(|u| u.id == unit_id).ok_or("They aren't in the world right now.")?;
    if let Some(why) = bar::cant_move(&world.units[ui], now) {
        return Err(why);
    }
    let name = world.units[ui].name.clone();
    if !look.is_plain() {
        return Err(format!("{name} has changed skin once already, and once is all anybody gets: this is how {name} looks now."));
    }
    let (new, text) = match ask {
        Ask::Said(Heard::List) => return Ok(LIST_LINE.to_string()),
        Ask::Said(Heard::Reset) => return Ok(format!("{name} looks like {name} already: nothing's been changed.")),
        Ask::Said(Heard::Random) => {
            let (new, what) = looks::any_look(look, seed);
            (new, format!("{name} changed skin: {what}!"))
        }
        Ask::Said(Heard::Change(said)) => {
            let (new, told) = looks::changed(said, look).ok_or_else(|| format!("{name} doesn't know how to look like that. {LIST_LINE}"))?;
            (new, format!("{name} changed skin: {}.", listed(&told)))
        }
        Ask::Drawn(d) => {
            worldbox_core::validate_avatar_art(&d.art, &d.frames, d.fps)?;
            (Look { drawn: Some(d.clone()), ..look.clone() }, format!("{name} has a new skin."))
        }
    };
    *look = new;
    looks::dress(world, ui, look);
    Ok(format!("{text} That was the one change {name} gets."))
}

fn listed(told: &[String]) -> String {
    match told {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// What a character's AI is told about how it looks.
pub fn brief(look: &Look) -> Value {
    let used = !look.is_plain();
    json!({
        "changes_left": if used { 0 } else { 1 },
        "now": if look.drawn.is_some() { json!("a picture you drew") } else if look.is_plain() { json!("your everyday look") } else { json!({ "outfit": look.outfit, "changes": look.parts }) },
        "how": if used { "You've had your one change of skin. You can't change again, or change back: tell your player so if they ask." } else { "You can change your skin once, ever, with no changing back. Only when your player asks for a different skin, look, outfit, hair or clothes: tell them it's the only change they get, if they don't seem to know, and once they're sure respond with CHANGE_SKIN and everything they want at once in params.look in plain words, like 'a pirate with pink hair and sunglasses' or 'red shirt'. For something it doesn't know (a dragon, a talking pumpkin), draw it yourself with params.art." },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_written_down_and_read_back() {
        let plain = Look::of("Rowan");
        assert!(save(&plain, "Rowan").is_null());
        assert_eq!(load(&save(&plain, "Ada"), "Ada"), plain, "the same with another name");
        assert_eq!(load(&Value::Null, "Rowan"), plain);
        let (l, _) = looks::changed("a pirate with pink hair and a green scarf", &plain).unwrap();
        assert_eq!(load(&save(&l, "Rowan"), "Rowan"), l);
        assert_eq!(load(&save(&l, "Rowan"), "Somebody Else"), l, "whatever they're called by now");
        let odd = load(&json!({ "base": 77, "outfit": "nobody", "parts": { "skin": "#123456", "gold": "999" }, "drawn": { "art": "nonsense" } }), "Rowan");
        assert_eq!((odd.outfit, odd.parts.len(), odd.drawn), (None, 1, None));
    }

    #[test]
    fn an_ai_can_say_it_or_draw_it() {
        assert_eq!(Ask::from(&json!({ "look": "normal" })), Ok(Ask::Said(Heard::Reset)));
        assert_eq!(Ask::from(&json!({ "look": "a wizard" })), Ok(Ask::Said(Heard::Change("a wizard".into()))));
        assert!(matches!(Ask::from(&json!({ "art": "12x12|#ffffff|1" })), Ok(Ask::Drawn(_))));
        assert!(Ask::from(&json!({})).is_err());
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let id = world.spawn_unit(worldbox_core::Race::Human, 120.0, 90.0, Default::default()).unwrap();
        let mut look = Look::of("Wanda");
        assert!(act(&mut world, id, &mut look, &Ask::Drawn(Drawn { art: "nonsense".into(), frames: vec![], fps: 0 }), 1, 0).is_err());
        assert!(act(&mut world, id, &mut look, &Ask::from(&json!({ "look": "a dragon" })).unwrap(), 1, 0).unwrap_err().contains("doesn't know"));
        assert!(look.is_plain());
        let text = act(&mut world, id, &mut look, &Ask::from(&json!({ "look": "a wizard, with green boots" })).unwrap(), 1, 0).unwrap();
        assert!(text.contains("changed skin: a wizard and green boots. That was the one change"), "{text}");
        let u = world.units.iter().find(|u| u.id == id).unwrap();
        let theirs = u.avatar_art.clone().unwrap();
        assert_eq!(u.avatar_frames.len(), 2);
        // That was it: not in words, nor drawn, nor back again, whatever they're called and wherever they've been.
        let had = look.clone();
        let mut look = load(&save(&look, "Wanda"), "Wilma");
        let again = [Ask::Drawn(Drawn { art: theirs.clone(), frames: vec![], fps: 0 }), Ask::Said(Heard::Reset), Ask::Said(Heard::Random), Ask::Said(Heard::List), Ask::Said(Heard::Change("a pirate".into()))];
        for ask in again {
            assert!(act(&mut world, id, &mut look, &ask, 1, 0).unwrap_err().contains("once already"));
        }
        assert!(look == had && brief(&look)["changes_left"] == json!(0));
        assert_eq!(world.units.iter().find(|u| u.id == id).unwrap().avatar_art.as_ref(), Some(&theirs));
        // Their own drawing of themselves is a change like any other; asking for nothing new isn't one.
        let mut other = Look::of("Wanda");
        assert!(act(&mut world, id, &mut other, &Ask::Said(Heard::Reset), 1, 0).unwrap().contains("already"));
        assert_eq!(brief(&other)["changes_left"], json!(1));
        act(&mut world, id, &mut other, &Ask::Drawn(Drawn { art: theirs, frames: vec![], fps: 0 }), 1, 0).unwrap();
        assert_eq!(load(&save(&other, "Wanda"), "Wanda"), other);
        assert!(act(&mut world, id, &mut other, &Ask::Said(Heard::Random), 1, 0).is_err());
    }
}
