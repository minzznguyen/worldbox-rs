//! Pioneer Bank as the page and an AI see it: a character's account, how it's kept on their sheet,
//! and the things that can be done with it by name. Shared with the game's server-free mode
//! (local.rs), like `bar_view` and `shop_view`.

use serde_json::{json, Value};
use worldbox_core::village::bank::{self, Account, Entry, COIN};
use worldbox_core::village::bar;
use worldbox_core::{Unit, World};

/// An account as it's kept with the character (`null` or missing if they've never had one).
pub fn load(v: &Value) -> Account {
    let n = |k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0);
    let on = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    Account {
        open: on("open"),
        savings: n("savings").max(0),
        paid_at: n("paid_at"),
        owed: n("owed").max(0),
        lent: n("lent").max(0),
        charged_at: n("charged_at"),
        charged_hours: n("charged_hours").max(0),
        due: n("due"),
        trusted: n("trusted").clamp(0, 1000),
        late: on("late"),
        book: v
            .get("book")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|e| Some(Entry { at: e.get(0)?.as_i64()?, what: e.get(1)?.as_str()?.to_string(), change: e.get(2)?.as_i64()? }))
            .collect(),
    }
}

pub fn save(a: &Account) -> Value {
    json!({
        "open": a.open, "savings": a.savings, "paid_at": a.paid_at,
        "owed": a.owed, "lent": a.lent, "charged_at": a.charged_at, "charged_hours": a.charged_hours, "due": a.due,
        "trusted": a.trusted, "late": a.late,
        "book": a.book.iter().map(|e| json!([e.at, e.what, e.change])).collect::<Vec<_>>(),
    })
}

/// In coins, to the hundredth, rounded towards nothing (so it never says there's more than there is).
fn in_coins(money: i64) -> f64 {
    (money / (COIN / 100)) as f64 / 100.0
}

/// How a character stands with the bank.
pub fn view(world: &World, u: &Unit, account: &Account, now: i64) -> Value {
    let a = account.settled(now);
    json!({
        "in_town": bank::bank_at(world).is_some(),
        "in_bank": bank::in_bank(world, u),
        "open": a.open,
        "savings": in_coins(a.savings),
        "savings_pct": bank::SAVINGS_PCT,
        "earns_up_to": bank::EARNS_UP_TO,
        "owed": in_coins(a.owed),
        // (Whole coins to clear it, since that's what's in a purse.)
        "to_clear": (a.owed + COIN - 1) / COIN,
        "due": if a.owed > 0 { json!(bank::due_in(a.due, now)) } else { Value::Null },
        "overdue": a.owed > 0 && a.late,
        "limit": a.limit(),
        "most_lent": bank::MOST_LENT,
        "loan_pct": bank::LOAN_PCT,
        "loan_days": bank::LOAN_DAYS,
        "day_minutes": bank::DAY_SECS / 60,
        "book": a.book.iter().rev().map(|e| json!({ "at": e.at, "what": e.what, "change": in_coins(e.change) })).collect::<Vec<_>>(),
    })
}

/// Something to do at the bank.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ask {
    /// "open", "deposit", "withdraw", "borrow", "repay", "go" or "leave".
    pub what: String,
    /// How many coins; `None` for all of them.
    pub amount: Option<i64>,
}

impl Ask {
    /// What's asked by the page or an AI: `amount` is a whole number of coins, or "all".
    pub fn one(what: &str, amount: &Value) -> Result<Self, String> {
        let all = amount.as_str().is_some_and(|s| matches!(s.trim().to_ascii_lowercase().as_str(), "all" | "everything"));
        let n = match amount {
            Value::Number(n) => n.as_i64().or_else(|| n.as_f64().filter(|f| f.fract() == 0.0).map(|f| f as i64)),
            Value::String(s) => s.trim().parse().ok(),
            _ => None,
        };
        let ask = |amount| Ok(Ask { what: what.to_string(), amount });
        match what {
            "open" => ask(None),
            "repay" if amount.is_null() => ask(None),
            "deposit" | "withdraw" | "repay" if all => ask(None),
            "deposit" | "withdraw" | "repay" | "borrow" => match n {
                Some(n) if n > 0 => ask(Some(n)),
                _ => Err("Say how many coins, as a whole number.".to_string()),
            },
            other => Err(format!("'{}' isn't something to do at the bank.", other)),
        }
    }
}

/// Does it, with `gold` coins in their pocket. Returns what left the pocket (less than nothing if
/// coins came out of the bank) and what happened.
pub fn act(world: &mut World, unit_id: u32, account: &mut Account, ask: &Ask, gold: i64, now: i64) -> Result<(i64, String), String> {
    let done = match ask.what.as_str() {
        "go" => return bank::go(world, unit_id, now).map(|text| (0, text)),
        "leave" => return bank::leave(world, unit_id, now).map(|text| (0, text)),
        "open" => bank::open(world, unit_id, account, now),
        "deposit" => bank::deposit(world, unit_id, account, ask.amount, gold, now),
        "withdraw" => bank::withdraw(world, unit_id, account, ask.amount, now),
        "borrow" => bank::borrow(world, unit_id, account, ask.amount, now),
        "repay" => bank::repay(world, unit_id, account, ask.amount, gold, now),
        other => Err(format!("'{}' isn't something to do at the bank.", other)),
    }?;
    Ok((done.cost, done.text))
}

/// What a line typed to a character wants of the bank.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    /// The bank's board: what it offers, and how much of it they want.
    Board,
    /// How much they have, or owe.
    Balance,
    Do(Ask),
}

impl Heard {
    /// Whether the board's to be put up for it.
    pub fn shows(&self) -> bool {
        !matches!(self, Heard::Do(_))
    }
}

const COINS: &[&str] = &["coin", "coins", "gold", "money", "cash"];

/// The first number in a line, in digits or words, and the word after it.
pub fn number(words: &[&str]) -> Option<(i64, String)> {
    const ONES: [&str; 20] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen",
        "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
    ];
    const TENS: [&str; 8] = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    let ones = |w: &str| ONES.iter().position(|o| *o == w).map(|i| i as i64);
    let tens = |w: &str| TENS.iter().position(|t| *t == w).map(|i| (i as i64 + 2) * 10);
    let after = |i: usize| words.get(i).copied().unwrap_or("").to_string();
    // "5 thousand", "ten thousand", "2 million"
    let lots = |n: i64, k: usize| {
        let times = match words.get(k).copied() {
            Some("thousand" | "grand" | "k") => 1_000,
            Some("million") => 1_000_000,
            _ => return Some((n, after(k))),
        };
        Some((n.saturating_mul(times), after(k + 1)))
    };
    for (i, w) in words.iter().enumerate() {
        if let Ok(n) = w.parse::<i64>() {
            return lots(n, i + 1);
        }
        // "10k", "2m"
        if let Some((n, times)) = w.strip_suffix('k').map(|n| (n, 1_000)).or_else(|| w.strip_suffix('m').map(|n| (n, 1_000_000))) {
            if let Ok(n) = n.parse::<i64>() {
                return Some((n.saturating_mul(times), after(i + 1)));
            }
        }
        if *w == "a" && matches!(words.get(i + 1), Some(&"thousand" | &"million")) {
            return lots(1, i + 1);
        }
        let hundred = |k: usize| words.get(k) == Some(&"hundred");
        let a_coin = *w == "a" && words.get(i + 1).is_some_and(|n| *n == "coin");
        if a_coin {
            return Some((1, after(i + 1)));
        }
        if (*w == "a" && !hundred(i + 1)) || (*w != "a" && ones(w).is_none() && tens(w).is_none()) {
            continue;
        }
        let (mut n, mut k) = (0, i);
        if hundred(i + 1) {
            n = ones(w).unwrap_or(1) * 100;
            k = i + 2;
            if words.get(k) == Some(&"and") && words.get(k + 1).is_some_and(|w| ones(w).or(tens(w)).is_some()) {
                k += 1;
            }
        }
        if let Some(t) = words.get(k).and_then(|w| tens(w)) {
            n += t;
            k += 1;
        }
        if let Some(o) = words.get(k).and_then(|w| ones(w)) {
            n += o;
            k += 1;
        }
        return lots(n, k);
    }
    None
}

/// Makes out what a line typed to a character wants of the bank ("put 20 coins in the bank",
/// "take out a loan", "how much have I saved?"), if anything. As with the bar and the gun shop,
/// this is how the game itself follows such a line when there's no AI playing the character.
pub fn hear(said: &str) -> Option<Heard> {
    let digits: String = {
        // "1,000" is one number
        let c: Vec<char> = said.chars().collect();
        (0..c.len())
            .filter(|&i| !(c[i] == ',' && i > 0 && c[i - 1].is_ascii_digit() && c.get(i + 1).is_some_and(char::is_ascii_digit)))
            .map(|i| c[i])
            .collect()
    };
    let line = format!(" {} ", bar::plain(&digits));
    let has = |any: &[&str]| any.iter().any(|w| line.contains(&format!(" {} ", w)));
    if has(&["dont", "do not", "never", "rob", "robbing", "river bank", "bank of the", "snow bank"]) {
        return None;
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    let bank = has(&["bank", "banks", "banker", "pioneer bank", "account", "savings", "vault"]);
    let loan = has(&["loan", "loans", "debt", "debts"]);
    let coin = has(COINS);
    let found = number(&words);
    // (A number of something else isn't an amount: "put 2 beers in the vault".)
    let amount = found.as_ref().filter(|(_, next)| {
        next.is_empty() || COINS.contains(&next.as_str())
            || ["in", "into", "to", "from", "out", "of", "at", "on", "off", "back", "please", "with", "and", "more", "for", "now", "worth", "then", "bucks"].contains(&next.as_str())
    });
    let all = has(&["all", "everything", "all of it", "the lot", "my coins", "your coins", "every coin", "the rest"]) && found.is_none();
    let some = |what: &str| match amount {
        Some((n, _)) => Heard::Do(Ask { what: what.to_string(), amount: Some(*n) }),
        None if all && what != "borrow" => Heard::Do(Ask { what: what.to_string(), amount: None }),
        None => Heard::Board,
    };
    let plain = |what: &str| Some(Heard::Do(Ask { what: what.to_string(), amount: None }));
    let ends_in_amount = amount.is_some_and(|(_, next)| next.is_empty() || next == "please");

    // Loans
    let owe = has(&["owe", "owed", "owing"]);
    if has(&["how much", "what", "whats"]) && (owe || (loan && has(&["left", "due", "pay"]))) {
        return Some(Heard::Balance);
    }
    let bank_owed = bank || loan || owe || has(&["bill", "what you borrowed", "what i borrowed"]);
    if (has(&["repay", "pay back", "pay off", "paying back", "clear", "settle"]) || (has(&["pay"]) && has(&["back", "off", "loan", "debt", "owe"]))) && bank_owed {
        return Some(match amount {
            Some((n, _)) => Heard::Do(Ask { what: "repay".to_string(), amount: Some(*n) }),
            None => Heard::Do(Ask { what: "repay".to_string(), amount: None }),
        });
    }
    if (has(&["borrow", "lend me", "lend you"]) && (bank || loan || coin || ends_in_amount))
        || (loan && has(&["take", "get", "want", "need", "ask for", "apply for", "have", "give me", "request", "take out"]))
    {
        return Some(some("borrow"));
    }
    if loan {
        return Some(Heard::Board);
    }

    // Savings
    if has(&["open", "set up", "start", "make", "create", "get"]) && has(&["account", "bank account", "savings account"]) && !coin && found.is_none() {
        return plain("open");
    }
    if bank && (has(&["balance", "statement", "passbook"]) || (has(&["how much", "how many", "whats", "what is", "check"]) && !has(&["interest", "rate", "rates"]) && (coin || has(&["account", "savings", "saved", "in the bank"])))) {
        return Some(Heard::Balance);
    }
    let into = has(&["in the bank", "into the bank", "in bank", "to the bank", "at the bank", "in savings", "into savings", "in the vault", "into the vault", "with the bank", "with bill"])
        || (bank && has(&["account", "savings"]) && has(&["in", "into", "to"]));
    let out_of = bank && has(&["out", "from"]);
    let sum = amount.is_some() || all || coin;
    if has(&["deposit"]) && (bank || sum) {
        return Some(some("deposit"));
    }
    if has(&["withdraw"]) && (bank || sum) {
        return Some(some("withdraw"));
    }
    if sum && out_of && has(&["take", "get", "pull", "grab", "draw", "bring", "fetch", "collect", "move"]) {
        return Some(some("withdraw"));
    }
    if sum && into && has(&["put", "save", "stash", "store", "pay", "add", "bring", "take", "keep", "give", "leave", "move", "stick"]) {
        return Some(some("deposit"));
    }
    if words.first() == Some(&"bank") && sum && words.len() <= 6 {
        return Some(some("deposit"));
    }
    if words.len() <= 8 {
        if has(&["leave the bank", "out of the bank", "exit the bank"]) {
            return plain("leave");
        }
        if has(&["to the bank", "to bank", "into the bank", "in the bank", "visit the bank", "to see bill", "visit bill", "see the banker", "visit the banker", "to see banker bill", "to pioneer bank", "visit pioneer bank"])
            && has(&["go", "walk", "run", "head", "visit", "get", "lets", "come", "see", "back"])
        {
            return plain("go");
        }
    }
    if bank && has(&["show me", "let me see", "interest", "rate", "rates", "what can", "how does", "options", "savings", "account", "board", "open the bank", "offer", "offers"]) {
        return Some(Heard::Board);
    }
    None
}

/// Does what a line asks of the bank, if it's about the bank at all: what left their pocket and
/// what came of it.
pub fn answer(world: &mut World, unit_id: u32, account: &mut Account, said: &str, gold: i64, now: i64) -> Option<(i64, String)> {
    let heard = hear(said)?;
    bank::bank_at(world)?;
    let name = world.units.iter().find(|u| u.id == unit_id)?.name.clone();
    let a = account.settled(now);
    Some(match heard {
        Heard::Board => (0, format!(
            "Here's what Banker Bill offers: {}% a town day on savings, and loans of up to {} coins at {}% a day. Put in how many coins and pick what to do with them.",
            bank::SAVINGS_PCT, a.limit(), bank::LOAN_PCT
        )),
        Heard::Balance => {
            let owes = if a.owed > 0 { format!(", and owes it {}, due {}", bank::coins(a.owed), bank::due_in(a.due, now)) } else { String::new() };
            let has = if a.open { format!("{} has {} in the bank", name, bank::coins(a.savings)) } else { format!("{} doesn't have a bank account yet", name) };
            (0, format!("{}{}.", has, owes))
        }
        Heard::Do(ask) => act(world, unit_id, account, &ask, gold, now).unwrap_or_else(|why| (0, why)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        let on = |what: &str, amount: Option<i64>| Some(Heard::Do(Ask { what: what.into(), amount }));
        for (said, want) in [
            ("open a bank account", on("open", None)),
            ("go to the bank and open an account", on("open", None)),
            ("get a savings account", on("open", None)),
            ("put 20 coins in the bank", on("deposit", Some(20))),
            ("deposit 1,250 coins", on("deposit", Some(1250))),
            ("deposit twenty five coins", on("deposit", Some(25))),
            ("go to the bank and deposit fifty", on("deposit", Some(50))),
            ("put all your coins in the bank", on("deposit", None)),
            ("deposit everything", on("deposit", None)),
            ("save a hundred and twenty coins in my account", on("deposit", Some(120))),
            ("bank 10 coins", on("deposit", Some(10))),
            ("take 10 coins out of the bank", on("withdraw", Some(10))),
            ("withdraw 5", on("withdraw", Some(5))),
            ("withdraw all my money", on("withdraw", None)),
            ("get everything out of the bank", on("withdraw", None)),
            ("take out a loan", Some(Heard::Board)),
            ("I want a loan", Some(Heard::Board)),
            ("take out a loan of 40 coins", on("borrow", Some(40))),
            ("get a 30 coin loan from the bank", on("borrow", Some(30))),
            ("borrow 30", on("borrow", Some(30))),
            ("borrow thirty coins from Bill", on("borrow", Some(30))),
            ("borrow some money", Some(Heard::Board)),
            ("pay back the loan", on("repay", None)),
            ("pay off your loan", on("repay", None)),
            ("pay 10 coins off the loan", on("repay", Some(10))),
            ("pay the bank back", on("repay", None)),
            ("how much do I owe?", Some(Heard::Balance)),
            ("what do you owe the bank", Some(Heard::Balance)),
            ("how much money is in the bank?", Some(Heard::Balance)),
            ("what's my bank balance", Some(Heard::Balance)),
            ("put some money in the bank", Some(Heard::Board)),
            ("show me the bank", Some(Heard::Board)),
            ("what interest does the bank pay?", Some(Heard::Board)),
            ("go to the bank", on("go", None)),
            ("leave the bank", on("leave", None)),
            ("get out of the bank", on("leave", None)),
        ] {
            assert_eq!(hear(said), want, "{}", said);
        }
        for said in [
            "walk to the coffee shop", "say hi to Bill", "borrow an axe", "can I borrow your hat", "have 2 beers", "buy a shotgun", "buy 3 stouts",
            "don't take out a loan", "rob the bank", "walk along the river bank", "how are you?", "put your hat on", "save the town", "pay Larry",
            "put 2 beers in the vault", "go to the bar", "open the door", "how much is a stout?", "sell everything", "sell all your weapons", "take out your gun",
        ] {
            assert_eq!(hear(said), None, "{}", said);
        }
    }

    #[test]
    fn a_character_with_no_ai_can_still_bank() {
        const NOW: i64 = 1_700_000_000;
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let id = world.spawn_unit(worldbox_core::Race::Human, 100.5, 70.5, worldbox_core::Traits(worldbox_core::Traits::IMMORTAL)).unwrap();
        world.units.iter_mut().find(|u| u.id == id).unwrap().name = "Guest".into();
        let (mut gold, mut account) = (100, Account::default());
        let mut tell = |world: &mut World, account: &mut Account, said: &str, now: i64| {
            let (cost, text) = answer(world, id, account, said, gold, now).unwrap();
            gold -= cost;
            // As it's kept: written down and read back
            *account = load(&save(account));
            (text, gold)
        };
        let see = |world: &World, a: &Account, now: i64| view(world, world.units.iter().find(|u| u.id == id).unwrap(), a, now);
        assert_eq!(see(&world, &account, NOW)["open"], json!(false));
        assert_eq!(see(&world, &load(&Value::Null), NOW)["limit"], json!(50));
        assert!(tell(&mut world, &mut account, "how much is in my bank account", NOW).0.contains("doesn't have a bank account yet"));
        let (text, left) = tell(&mut world, &mut account, "put 80 coins in the bank", NOW);
        assert!(left == 20 && text.contains("opened an account and put 80 coins in the bank"), "{text}");
        let day = NOW + bank::DAY_SECS;
        assert_eq!(see(&world, &account, day)["savings"], json!(82.4));
        assert_eq!(tell(&mut world, &mut account, "borrow 500 coins", day).1, 20, "too much");
        assert_eq!(tell(&mut world, &mut account, "borrow 40 coins", day).1, 60);
        let v = see(&world, &account, day);
        assert_eq!((&v["owed"], &v["to_clear"], &v["overdue"]), (&json!(42.0), &json!(42), &json!(false)));
        assert!(tell(&mut world, &mut account, "how much do I owe", day).0.contains("owes it 42 coins"));
        let (text, left) = tell(&mut world, &mut account, "pay back the loan", day);
        assert!(left == 18 && text.contains("paid off the loan"), "{text}");
        assert_eq!(see(&world, &account, day)["limit"], json!(100));
        assert_eq!(tell(&mut world, &mut account, "take everything out of the bank", day).1, 100);
        assert_eq!(see(&world, &account, day)["savings"], json!(0.4));
        assert!(see(&world, &account, day)["book"].as_array().unwrap().len() >= 5);
        assert!(answer(&mut world, id, &mut account, "how are you?", 0, day).is_none());
    }

    #[test]
    fn asking_takes_whole_coins() {
        assert_eq!(Ask::one("deposit", &json!("all")).unwrap().amount, None);
        assert_eq!(Ask::one("deposit", &json!(12)).unwrap().amount, Some(12));
        assert_eq!(Ask::one("repay", &Value::Null).unwrap().amount, None);
        for (what, amount) in [("deposit", json!(-5)), ("deposit", json!(0)), ("withdraw", json!(1.5)), ("deposit", Value::Null), ("borrow", json!("all")), ("steal", json!(5))] {
            assert!(Ask::one(what, &amount).is_err(), "{what} {amount}");
        }
    }
}
