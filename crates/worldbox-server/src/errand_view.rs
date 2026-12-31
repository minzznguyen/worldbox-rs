//! What people's own characters go somewhere to do, and where in a place they're going: the part of
//! getting about that the server (`journeys.rs`) and the game's server-free mode (`local.rs`) share.
#![allow(dead_code)] // (each of the two uses its own share of it)

use worldbox_core::village::travel::{self, Go, Mark};
use worldbox_core::village::{at_home, bank, casino, land, looks, quest, Spot};
use worldbox_core::World;

use super::{auction_view, bank_view, bar_view, car_view, casino_view, grocer_view, home_view, hospital_view, journal_view, land_view, look_view, pet_view, quest_view, shop_view, storage_view, travel_view};

/// What somebody has to spend, and how they stand with those who keep a note of it.
pub struct Till {
    pub gold: i64,
    pub gems: i64,
    pub account: bank::Account,
    pub table: casino::Table,
    /// What they've put away in their houses.
    pub home: Vec<at_home::Kept>,
    /// How far they've got with the main quest.
    pub story: quest::Story,
    /// What they look like.
    pub look: looks::Look,
}

/// Where Lucky Bend is.
pub fn lucky_bend() -> Spot {
    Spot::from_slug(worldbox_core::village::casino_town::CASINO_AREA_SLUG).unwrap_or(Spot::TOWN)
}

/// What somebody's going somewhere to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Errand {
    Bar(bar_view::Ask),
    Shop(shop_view::Ask),
    Grocer(grocer_view::Ask),
    Bank(bank_view::Ask),
    Auction(auction_view::Ask),
    /// A locker, off Lou.
    Storage(storage_view::Ask),
    Car(car_view::Ask),
    Casino(casino_view::Ask),
    /// Land and houses, off Walt.
    Land(land_view::Ask),
    /// A pet, off Kit, or something with one of theirs.
    Pet(pet_view::Ask),
    /// Their safe, their chest, or the furniture of the house they're in (or their own, gone to first).
    Home(home_view::Ask),
    /// The next of the main quest, or a word with somebody about it, in the part of the map it's in.
    Quest(quest_view::Ask, Spot),
    /// How they look, changed.
    Look(look_view::Ask),
    /// Something at the hospital, with Jojo.
    Hospital(hospital_view::Ask),
    /// A word with one of the townspeople, or a look at who's in their journal.
    People(journal_view::Ask),
    /// Whatever a line typed to them asks of the shops, the bank or the bar.
    Said(String),
    /// Sit down there, on this kind of seat.
    Sit(String),
    /// Get out this car of theirs, and drive on.
    Drive(usize, Go),
}

impl Errand {
    /// The part of the map it has to be done in, if that matters.
    pub fn spot(&self) -> Option<Spot> {
        use super::casino_view as c;
        let town = |yes: bool| yes.then_some(Spot::TOWN);
        match self {
            Errand::Bar(a) => town(c::needs_bar(&a.what)),
            Errand::Shop(a) => town(c::needs_shop(&a.what)),
            Errand::Grocer(a) => town(a.needs_shop()),
            Errand::Bank(_) | Errand::Auction(_) | Errand::Storage(_) | Errand::Hospital(_) | Errand::Drive(..) => Some(Spot::TOWN),
            Errand::Car(a) => town(a.needs_shop()),
            Errand::People(a) => town(a.somebody() || a.round()),
            Errand::Land(a) => town(a.needs_shop()),
            Errand::Pet(a) => town(a.needs_shop()),
            // (The key works from anywhere.)
            Errand::Home(a) if a.is_key() => None,
            Errand::Home(a) => a.lot.and_then(land::plot).map(|p| p.spot),
            // (They're sent to where it is before it's asked of them.)
            Errand::Quest(..) | Errand::Look(_) => None,
            Errand::Casino(c::Ask::BuyGems) | Errand::Sit(_) => None,
            Errand::Casino(_) => Some(lucky_bend()),
            Errand::Said(said) => town(c::in_town_only(said)),
        }
    }

    /// Does it: what it cost and what came of it. For somebody who isn't where it's done, all that
    /// comes of it is where that is ([`travel::wanted_at`]).
    pub fn act(&self, world: &mut World, unit_id: u32, who: &str, till: &mut Till, seed: u64, now: i64) -> Result<(i64, String), String> {
        let gold = till.gold;
        match self {
            Errand::Bar(ask) => bar_view::act(world, unit_id, ask, gold, now),
            Errand::Shop(ask) => shop_view::act(world, unit_id, ask, gold, now),
            Errand::Grocer(ask) => grocer_view::act(world, unit_id, ask, gold, now),
            Errand::Bank(ask) => bank_view::act(world, unit_id, &mut till.account, ask, gold, now),
            Errand::Auction(ask) => {
                empty_first(world, unit_id, who, ask, &till.home)?;
                let deal = auction_view::act(world, unit_id, who, ask, (gold, till.gems), now)?;
                till.gems -= deal.gems;
                Ok((deal.coins, deal.text))
            }
            Errand::Storage(ask) => storage_view::act(world, unit_id, who, ask, gold, now),
            Errand::Car(ask) => car_view::act(world, unit_id, ask, gold, now),
            Errand::Casino(ask) => {
                let mut purse = casino::Purse { coins: gold, gems: till.gems };
                let text = casino_view::act(world, unit_id, &mut till.table, &mut purse, ask, seed, now)?;
                till.gems = purse.gems;
                Ok((gold - purse.coins, text))
            }
            Errand::Land(ask) => {
                let deal = land_view::act(world, unit_id, who, ask, till.gems, now)?;
                till.gems -= deal.gems;
                Ok((deal.coins, deal.text))
            }
            Errand::Pet(ask) => {
                let deal = pet_view::act(world, unit_id, ask, till.gems, now)?;
                till.gems -= deal.gems;
                Ok((deal.coins, deal.text))
            }
            Errand::Home(ask) => {
                let deal = home_view::act(world, unit_id, who, &mut till.home, ask, gold, till.gems, now)?;
                till.gems -= deal.gems;
                Ok((deal.coins, deal.text))
            }
            Errand::Quest(ask, here) => quest_view::act(world, unit_id, *here, &mut till.story, ask, now).map(|t| (0, t)),
            Errand::Hospital(ask) => hospital_view::act(world, unit_id, ask, gold, now),
            Errand::People(ask) => journal_view::act(world, unit_id, ask, now).map(|t| (0, t)),
            Errand::Look(ask) => look_view::act(world, unit_id, &mut till.look, ask, seed, now).map(|t| (0, t)),
            Errand::Said(said) => {
                // (Whose "storage" is the chest at home has been seen to by now.)
                if let Some(done) = storage_view::answer(world, unit_id, who, said, true, gold, now) {
                    return Ok(done);
                }
                if let Some(deal) = pet_view::answer(world, unit_id, said, till.gems, now) {
                    till.gems -= deal.gems;
                    return Ok((deal.coins, deal.text));
                }
                if let Some(deal) = land_view::answer(world, unit_id, who, said, till.gems, now) {
                    till.gems -= deal.gems;
                    return Ok((deal.coins, deal.text));
                }
                if let Some(auction_view::Heard::Do(ask)) = auction_view::hear(said) {
                    empty_first(world, unit_id, who, &ask, &till.home)?;
                }
                if let Some(deal) = auction_view::answer(world, unit_id, who, said, (gold, till.gems), now) {
                    till.gems -= deal.gems;
                    return Ok((deal.coins, deal.text));
                }
                if let Some(done) = grocer_view::answer(world, unit_id, said, gold, now) {
                    return Ok(done);
                }
                if let Some(done) = bank_view::answer(world, unit_id, &mut till.account, said, gold, now) {
                    return Ok(done);
                }
                if let Some(done) = car_view::answer(world, unit_id, said, gold, now) {
                    return Ok(done);
                }
                if let Some(done) = shop_view::answer(world, unit_id, said, gold, now) {
                    return Ok(done);
                }
                // (Nothing at all, for something that isn't about any of them.)
                bar_view::answer(world, unit_id, said, gold, now).map(|a| (a.cost, a.text)).ok_or_else(String::new)
            }
            Errand::Sit(_) | Errand::Drive(..) => Err("That isn't done at a counter.".to_string()),
        }
    }

    /// What's added when they set out to do it.
    pub fn note(&self) -> &'static str {
        match self {
            Errand::Sit(_) => " They'll sit down there.",
            Errand::Drive(..) => " That's where the car is, and they'll drive on from there.",
            Errand::Bar(bar_view::Ask { what, .. }) if what == "go" => "",
            Errand::Shop(shop_view::Ask { what, .. }) | Errand::Grocer(grocer_view::Ask { what, .. }) if what == "go" => "",
            Errand::Bank(bank_view::Ask { what, .. }) | Errand::Auction(auction_view::Ask { what, .. }) | Errand::Car(car_view::Ask { what, .. }) if what == "go" => "",
            Errand::Casino(casino_view::Ask::Go(_)) => "",
            Errand::Land(land_view::Ask { what, .. }) | Errand::Storage(storage_view::Ask { what, .. }) if what == "go" => "",
            Errand::Pet(pet_view::Ask { what, .. }) if what == "go" => "",
            Errand::Hospital(hospital_view::Ask { what, .. }) if what == "go" => "",
            Errand::Quest(ask, _) if matches!(ask.what.as_str(), "look" | "next" | "talk") => "",
            Errand::Said(said) if only_going(said) => "",
            Errand::People(_) => " They'll have a word once they're there.",
            _ => " They'll do that once they're there.",
        }
    }
}

/// A house isn't put up for auction with its owner's things still in it.
fn empty_first(world: &World, unit_id: u32, who: &str, ask: &auction_view::Ask, home: &[at_home::Kept]) -> Result<(), String> {
    auction_view::puts_up_land(world, unit_id, who, ask).map_or(Ok(()), |lot| at_home::must_be_empty(world, home, lot))
}

/// Whether a line's only about going to one of the shops, with nothing to do there.
fn only_going(said: &str) -> bool {
    if let Some(storage_view::Heard::Do(a)) = storage_view::hear(said, true) {
        return a.what == "go";
    }
    if let Some(pet_view::Heard::Do(a)) = pet_view::hear(said, &[]) {
        return a.what == "go";
    }
    if let Some(land_view::Heard::Do(a)) = land_view::hear(said, &[]) {
        return a.what == "go";
    }
    let what = match (auction_view::hear(said), grocer_view::hear(said), bank_view::hear(said), car_view::hear(said), shop_view::hear(said), bar_view::hear(said)) {
        (Some(auction_view::Heard::Do(a)), ..) => a.what,
        (_, Some(grocer_view::Heard::Do(a)), ..) => a.what,
        (_, _, Some(bank_view::Heard::Do(a)), ..) => a.what,
        (_, _, _, Some(car_view::Heard::Do(a)), ..) => a.what,
        (_, _, _, _, Some(shop_view::Heard::Do(a)), _) => a.what,
        (.., Some(bar_view::Heard::Do(a))) => a.what,
        _ => return false,
    };
    what == "go"
}

/// Where in a place somebody's going.
#[derive(Clone, Debug, PartialEq)]
pub enum Goal {
    /// Where its roads meet.
    All,
    /// A building, to go into.
    In(String),
    At(usize, usize),
    /// Where they live in town.
    Home,
}

impl Goal {
    /// Where on the map, and where there, a character's being sent.
    pub fn meant(here: Spot, go: &Go) -> Result<(Spot, Goal), String> {
        Ok(match go {
            Go::Way(edge) => match travel_view::way(here, *edge)? {
                Spot::TOWN => (Spot::TOWN, Goal::Home),
                spot => (spot, Goal::All),
            },
            Go::Home => (Spot::TOWN, Goal::Home),
            Go::InTown(b) => (Spot::TOWN, Goal::In(b.clone())),
            Go::To(spot, Mark::All) => (*spot, Goal::All),
            Go::To(spot, Mark::At(x, y)) => (*spot, Goal::At(*x, *y)),
            Go::To(spot, Mark::Inside(b)) => (*spot, Goal::In(b.to_string())),
            Go::House(spot, b) => (*spot, Goal::In(b.clone())),
            Go::Outside | Go::Explore | Go::Stop => return Err("Say where: a place on the map, or a building.".to_string()),
        })
    }

    /// What it's called: "the Mess Hall", or nothing if it's just the place.
    pub fn called(&self, to: Spot) -> String {
        match self {
            // (A house somebody's built goes by its name alone: "Raven Hall".)
            Goal::In(b) if worldbox_core::village_interior_plane(b).is_none() => b.clone(),
            Goal::In(b) => travel::the(b),
            Goal::At(x, y) => travel::called(to, Mark::At(*x, *y)),
            Goal::Home | Goal::All => String::new(),
        }
    }

    /// Where somebody going there is on the way to.
    pub fn bound_for(&self, to: Spot) -> String {
        match (self, self.called(to)) {
            (Goal::Home, _) => "home".to_string(),
            (_, what) if what.is_empty() => travel_view::name(to).to_string(),
            (_, what) => what,
        }
    }

    /// Said when they've been put there.
    pub fn teleported(&self, name: &str, to: Spot) -> String {
        match self {
            Goal::Home => format!("{name} fast travelled home."),
            _ => format!("{name} fast travelled to {}.", self.bound_for(to)),
        }
    }

    /// As it's written down, and read back.
    pub fn word(&self) -> String {
        match self {
            Goal::All => String::new(),
            Goal::Home => "home".to_string(),
            Goal::In(b) => format!("in:{b}"),
            Goal::At(x, y) => format!("at:{x},{y}"),
        }
    }

    pub fn from_word(word: &str) -> Goal {
        if let Some(b) = word.strip_prefix("in:") {
            return Goal::In(b.to_string());
        }
        let at = word.strip_prefix("at:").and_then(|t| t.split_once(',')).and_then(|(x, y)| x.parse().ok().zip(y.parse().ok()));
        match at {
            Some((x, y)) => Goal::At(x, y),
            None if word == "home" => Goal::Home,
            None => Goal::All,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goals_are_read_back_as_they_were_written() {
        for g in [Goal::All, Goal::Home, Goal::In("Bill's Bank, Main St".into()), Goal::At(12, 140)] {
            assert_eq!(Goal::from_word(&g.word()), g);
        }
        assert_eq!(Goal::from_word("at:nowhere"), Goal::All);
    }

    #[test]
    fn nothing_more_is_said_when_going_there_is_all_they_were_asked() {
        for said in ["go to the general store", "go to the bank", "go to the gun shop", "go to the bar", "go to the storage place", "go to the pet store"] {
            assert_eq!(Errand::Said(said.to_string()).note(), "", "{said}");
        }
        assert!(!Errand::Said("buy a loggers lager".to_string()).note().is_empty());
    }
}
