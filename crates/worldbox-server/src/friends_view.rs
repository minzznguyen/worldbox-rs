//! Friends: which of the other players' characters a character's friends with. Everybody keeps only
//! their own side of it on their sheet (`sheet["friends"]`: who they've `added`, and since when, and
//! whose asking they've `declined`), so two are friends once each has added the other, and nobody's
//! ever put on anybody's list but by themselves. The people who live in town aren't on it: they're
//! what the journal's for (`journal_view`). What's typed is made out here too, for the server and the
//! game's server-free mode (local.rs) alike.
#![allow(dead_code)] // (each of the two uses its own share of it)

use serde_json::{json, Value};
use worldbox_core::village::{bar::plain, journal};

/// Most that anybody can have on their list.
const MOST: usize = 200;

/// Something to do with friends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    /// "add", "accept", "decline", "remove" or "list".
    pub what: String,
    /// Who with: their name (or their character's id), or nothing for whoever it is that's asked.
    pub who: String,
}

impl Ask {
    pub fn one(what: &str, who: &str) -> Result<Self, String> {
        let what = what.trim().to_ascii_lowercase();
        if !["add", "accept", "decline", "remove", "list"].contains(&what.as_str()) {
            return Err("That isn't something to do about friends.".to_string());
        }
        Ok(Ask { what, who: who.trim().chars().take(60).collect() })
    }
}

/// How somebody stands with somebody else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    Friends,
    /// The other one's asked, and hasn't had an answer.
    Asks,
    /// They've asked the other one.
    Sent,
    Nothing,
}

fn added(list: &Value, id: &str) -> bool {
    list["added"].get(id).is_some()
}

fn declined(list: &Value, id: &str) -> bool {
    list["declined"].as_array().is_some_and(|d| d.iter().any(|x| x == id))
}

/// How `me` (whose list is `mine`) stands with `them`.
pub fn standing(me: &str, mine: &Value, them: &str, theirs: &Value) -> Standing {
    match (added(mine, them), added(theirs, me)) {
        (true, true) => Standing::Friends,
        (true, false) => Standing::Sent,
        (false, true) if !declined(mine, them) => Standing::Asks,
        _ => Standing::Nothing,
    }
}

/// Since when two have been friends: whenever the later of them added the other.
pub fn since(me: &str, mine: &Value, them: &str, theirs: &Value) -> Option<String> {
    let at = |list: &Value, id: &str| list["added"][id].as_str().map(str::to_string);
    at(mine, them).max(at(theirs, me))
}

/// Does it, to `mine` alone: what came of it. `me` and `them` are an id and a name each.
pub fn change(mine: &mut Value, theirs: &Value, me: (&str, &str), them: (&str, &str), what: &str, now: &str) -> Result<String, String> {
    let was = standing(me.0, mine, them.0, theirs);
    let (my, other) = (me.1, them.1);
    if !mine.is_object() {
        *mine = json!({});
    }
    for (k, empty) in [("added", json!({})), ("declined", json!([]))] {
        if mine.get(k).is_none() {
            mine[k] = empty;
        }
    }
    let forgive = |mine: &mut Value| {
        if let Some(d) = mine["declined"].as_array_mut() {
            d.retain(|x| x != them.0);
        }
    };
    let refuse = |mine: &mut Value| {
        if let Some(a) = mine["added"].as_object_mut() {
            a.remove(them.0);
        }
        if let Some(d) = mine["declined"].as_array_mut() {
            if !d.iter().any(|x| x == them.0) {
                d.push(json!(them.0));
                // (Whoever was turned down longest ago can ask again.)
                if d.len() > MOST {
                    d.remove(0);
                }
            }
        }
    };
    match (what, was) {
        ("add" | "accept", Standing::Friends) => Err(format!("{my} and {other} are friends already.")),
        ("add", Standing::Sent) => Err(format!("{my} has already asked {other}. It's up to {other} now.")),
        ("accept", Standing::Sent | Standing::Nothing) if !added(theirs, me.0) => Err(format!("{other} hasn't asked to be friends.")),
        ("add" | "accept", _) => {
            if mine["added"].as_object().map_or(0, |a| a.len()) >= MOST {
                return Err(format!("{my} has {MOST} friends, which is as many as anybody can have."));
            }
            forgive(mine);
            mine["added"][them.0] = json!(now);
            Ok(if added(theirs, me.0) { format!("{my} and {other} are friends now.") } else { format!("{my} has asked {other} to be friends. They will be once {other} says yes.") })
        }
        ("decline", Standing::Asks) => {
            refuse(mine);
            Ok(format!("{my} said no thanks to {other}."))
        }
        ("decline", _) => Err(format!("{other} hasn't asked to be friends.")),
        ("remove", Standing::Friends) => {
            refuse(mine);
            Ok(format!("{my} and {other} aren't friends any more."))
        }
        ("remove", Standing::Sent) => {
            if let Some(a) = mine["added"].as_object_mut() {
                a.remove(them.0);
            }
            Ok(format!("{my} has taken back asking {other}."))
        }
        _ => Err(format!("{my} and {other} aren't friends.")),
    }
}

/// Which of `names` somebody means, if it's one of them.
pub fn who_is<'a>(text: &str, names: &'a [String]) -> Option<&'a String> {
    let said = plain(text);
    let said = said.strip_prefix("the ").unwrap_or(&said);
    names.iter().find(|n| {
        let n = plain(n);
        // (The apostrophe's gone from "Sam's request".)
        !n.is_empty() && (said == n || said.strip_suffix('s') == Some(n.as_str()))
    })
}

/// Why somebody who isn't one of the other players' characters can't be friended.
pub fn nobody(who: &str) -> String {
    if journal::named(who).is_some_and(|n| n.len() == 1) {
        return "The people who live in town aren't on the friends list, which is for other players' characters. Say \"talk to\" and their name to get to know them, and they go in the journal.".to_string();
    }
    match who.trim() {
        "" => "Who? Say their name, or look under Friends in the notebook to see who's about.".to_string(),
        who => format!("There's no other player's character called {who} in this world."),
    }
}

/// Whether a line could be about friends at all, before going to the trouble of finding out who
/// there is.
pub fn might_be(said: &str) -> bool {
    let line = plain(said);
    line.split(' ').any(|w| matches!(w, "friend" | "friends" | "unfriend" | "befriend" | "friending" | "accept" | "decline" | "reject" | "add" | "yes" | "no"))
}

/// Makes out whether a line typed to a character is about friends. `names` are the other players'
/// characters. ("Make friends with the barista" is a word with somebody who lives here, and isn't.)
pub fn hear(said: &str, names: &[String]) -> Option<Ask> {
    let mut line = plain(said);
    while let Some(rest) = ["please ", "can you ", "could you ", "would you ", "will you ", "hey ", "ok ", "okay ", "go and ", "go ", "and ", "i want you to ", "i want to ", "lets ", "try to "].iter().find_map(|p| line.strip_prefix(p)) {
        line = rest.to_string();
    }
    let line = line.trim_end_matches(" please").trim_end_matches(" now").trim();
    let one = |what: &str, who: &str| Some(Ask { what: what.into(), who: who_is(who, names).cloned().unwrap_or_else(|| who.trim().to_string()) });
    let known = |what: &str, who: &str| who_is(who, names).map(|n| Ask { what: what.into(), who: n.clone() });
    let yours = ["your ", "my ", "our ", "the ", "a ", "their ", "that ", "his ", "her "];
    let bare = |s: &str| yours.iter().find_map(|y| s.strip_prefix(y)).unwrap_or(s).to_string();
    if [
        "friends", "friends list", "friend list", "friend requests", "who are your friends", "who are my friends", "who are you friends with", "who are you friends with", "do you have any friends", "do you have friends", "any friend requests", "do you have any friend requests", "have you got any friends",
        "who can you be friends with", "who can i add as a friend", "who can i friend",
    ]
    .contains(&line)
        || ["show me ", "show ", "open ", "see ", "check ", "pull up ", "bring up ", "look at ", "view ", "list "].iter().filter_map(|v| line.strip_prefix(v)).any(|r| ["friends", "friends list", "friend list", "friends page", "friend requests"].contains(&bare(r).as_str()))
    {
        return Some(Ask { what: "list".into(), who: String::new() });
    }
    // Not friends any more
    for v in ["unfriend ", "stop being friends with ", "stop being friend with ", "dont be friends with "] {
        if let Some(who) = line.strip_prefix(v) {
            return one("remove", who);
        }
    }
    for v in ["remove ", "delete ", "drop ", "take "] {
        if let Some(rest) = line.strip_prefix(v) {
            for tail in [" as a friend", " as your friend", " as my friend", " from your friends list", " from my friends list", " from the friends list", " from your friends", " from my friends", " from friends", " off your friends list", " off my friends list", " off the friends list"] {
                if let Some(who) = rest.strip_suffix(tail) {
                    return one("remove", who);
                }
            }
        }
    }
    if ["dont ", "do not ", "never "].iter().any(|n| line.starts_with(n)) {
        return None;
    }
    // Somebody who's asked
    for (verbs, what) in [(&["accept ", "approve ", "say yes to "][..], "accept"), (&["decline ", "reject ", "refuse ", "ignore ", "turn down ", "deny ", "say no to "][..], "decline")] {
        for v in verbs {
            let Some(rest) = line.strip_prefix(v) else { continue };
            let r = bare(rest);
            if ["friend request", "request", "friendship"].contains(&r.as_str()) && rest.contains("friend") {
                return Some(Ask { what: what.into(), who: String::new() });
            }
            for head in ["friend request from ", "request from ", "friendship from "] {
                if let Some(who) = r.strip_prefix(head) {
                    return if head.starts_with("friend") { one(what, who) } else { known(what, who) };
                }
            }
            for tail in [" friend request", " friends request", " as a friend", " as your friend", " as my friend", " friendship", " request to be friends"] {
                if let Some(who) = rest.strip_suffix(tail) {
                    return one(what, who);
                }
            }
            return known(what, rest.strip_suffix(" request").unwrap_or(rest));
        }
    }
    // Asking somebody
    if let Some(rest) = line.strip_prefix("add ") {
        for tail in [" as a friend", " as your friend", " as my friend", " as friend", " to your friends list", " to my friends list", " to the friends list", " to your friends", " to my friends", " to friends"] {
            if let Some(who) = rest.strip_suffix(tail) {
                return one("add", who);
            }
        }
        return known("add", rest);
    }
    if let Some(who) = line.strip_prefix("befriend ").or_else(|| line.strip_prefix("friend ")) {
        // (One of the people who live here is somebody to go and talk to.)
        return known("add", who).or_else(|| if journal::named(who).is_some() { None } else { one("add", who) });
    }
    for v in ["send ", "give "] {
        if let Some(rest) = line.strip_prefix(v) {
            if let Some(who) = rest.strip_suffix(" a friend request") {
                return one("add", who);
            }
            if let Some(who) = rest.strip_prefix("a friend request to ").or_else(|| rest.strip_prefix("friend request to ")) {
                return one("add", who);
            }
        }
    }
    if let Some(rest) = line.strip_prefix("ask ") {
        if let Some(who) = [" to be friends", " to be your friend", " to be my friend", " to be friends with you", " to be friends with me"].iter().find_map(|t| rest.strip_suffix(t)) {
            return known("add", who);
        }
    }
    ["make friends with ", "be friends with ", "become friends with ", "become friend with ", "be friend with "].iter().find_map(|v| line.strip_prefix(v)).and_then(|who| known("add", who))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_are_friends_once_each_has_said_so() {
        let (mut a, mut b) = (Value::Null, Value::Null);
        let (ann, bo) = (("1", "Ann"), ("2", "Bo"));
        assert!(change(&mut a, &b, ann, bo, "accept", "t1").unwrap_err().contains("hasn't asked"));
        assert!(change(&mut a, &b, ann, bo, "add", "t1").unwrap().contains("asked Bo"));
        assert!(change(&mut a, &b, ann, bo, "add", "t1").unwrap_err().contains("already asked"));
        assert_eq!((standing("1", &a, "2", &b), standing("2", &b, "1", &a)), (Standing::Sent, Standing::Asks));
        // No thanks; and Ann still only sees that they've asked.
        change(&mut b, &a, bo, ann, "decline", "t2").unwrap();
        assert_eq!((standing("1", &a, "2", &b), standing("2", &b, "1", &a)), (Standing::Sent, Standing::Nothing));
        // On second thoughts
        assert!(change(&mut b, &a, bo, ann, "add", "t3").unwrap().contains("friends now"));
        assert_eq!((standing("1", &a, "2", &b), since("1", &a, "2", &b).as_deref()), (Standing::Friends, Some("t3")));
        assert!(change(&mut a, &b, ann, bo, "add", "t4").unwrap_err().contains("already"));
        // And off again: Bo's side's still there, but it isn't put to Ann as if Bo had just asked.
        change(&mut a, &b, ann, bo, "remove", "t5").unwrap();
        assert_eq!((standing("1", &a, "2", &b), standing("2", &b, "1", &a)), (Standing::Nothing, Standing::Sent));
        change(&mut b, &a, bo, ann, "remove", "t6").unwrap();
        assert!(change(&mut b, &a, bo, ann, "remove", "t6").unwrap_err().contains("aren't friends"));
    }

    #[test]
    fn plain_words_are_understood() {
        let names = ["Sam".to_string(), "Mary Lou".to_string()];
        for (said, what, who) in [
            ("add Sam as a friend", "add", "Sam"),
            ("Can you add sam to your friends list please?", "add", "Sam"),
            ("add Mary Lou", "add", "Mary Lou"),
            ("friend Sam", "add", "Sam"),
            ("befriend mary lou", "add", "Mary Lou"),
            ("go make friends with Sam", "add", "Sam"),
            ("send Sam a friend request", "add", "Sam"),
            ("send a friend request to Sam", "add", "Sam"),
            ("ask Sam to be your friend", "add", "Sam"),
            ("add Zed as a friend", "add", "zed"),
            ("accept Sam's friend request", "accept", "Sam"),
            ("accept the friend request", "accept", ""),
            ("accept the friend request from Mary Lou", "accept", "Mary Lou"),
            ("accept Sam", "accept", "Sam"),
            ("decline Sam's request", "decline", "Sam"),
            ("say no to Sam", "decline", "Sam"),
            ("unfriend Sam", "remove", "Sam"),
            ("remove Mary Lou from your friends", "remove", "Mary Lou"),
            ("who are your friends?", "list", ""),
            ("show me your friends list", "list", ""),
        ] {
            assert_eq!(hear(said, &names), Some(Ask { what: what.into(), who: who.into() }), "{said}");
            assert!(might_be(said), "{said}");
        }
        for said in ["make friends with the barista", "make friends with Dave", "befriend Dave", "go with your friend to the bar", "add milk to the coffee", "accept the loan", "add coins to savings", "don't add Sam", "talk to Sam", "decline the offer", "make friends"] {
            assert_eq!(hear(said, &names), None, "{said}");
        }
        assert!(nobody("larry").contains("journal") && nobody("Zed").contains("Zed") && nobody("").starts_with("Who?"));
    }
}
