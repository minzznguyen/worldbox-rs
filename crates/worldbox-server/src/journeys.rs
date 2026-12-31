//! Getting about for real. People's own characters are never put anywhere: whatever they're sent
//! to do, in the next building or at the far end of the map, they walk there (or drive), one area
//! after another by the roads and trails there are, and do it once they've got there. The only
//! thing that puts one straight down somewhere is [`WorldManager::teleport`], and that's done for
//! nobody but the person who plays them, when they've asked for just that.

use super::*;
use worldbox_core::village::{bar, health};
use worldbox_core::village::quest::Place;

use crate::errand_view::{Errand, Goal};
use crate::travel_view::Step;

/// Somebody on their way somewhere.
#[derive(Clone, Debug)]
pub struct Journey {
    /// Which one it is, so one that's been given up for another isn't gone on with.
    no: u64,
    /// The world they've got to so far.
    at: String,
    to: Spot,
    goal: Goal,
    /// What they'll do there, in the order they were asked.
    errands: Vec<Errand>,
    /// How often they've been held up on this stretch.
    tries: u8,
}

/// The most things somebody can have to do at the end of a journey.
const MOST: usize = 12;
/// How many times somebody who's got stuck looks for another way before giving up.
const TRIES: u8 = 3;
static JOURNEY_NO: AtomicU64 = AtomicU64::new(1);

/// What's come of the journeys of characters whose AI hasn't heard yet.
static ARRIVALS: std::sync::Mutex<std::collections::BTreeMap<Uuid, Vec<(i64, String)>>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// The latest that's come of each character's journeys, and when (in milliseconds), for the page; and
/// whether they've been taken somewhere, so that it's to look for them there.
static CAME_OF: std::sync::Mutex<std::collections::BTreeMap<Uuid, (i64, String, bool)>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

pub fn journey_word(character_id: Uuid) -> Value {
    CAME_OF.lock().ok().and_then(|w| w.get(&character_id).map(|(at, text, look)| json!({ "at": at, "text": text, "look": look }))).unwrap_or(Value::Null)
}

/// What's come of a character's journeys since it was last asked, for its AI.
pub fn arrivals(character_id: Uuid) -> Vec<String> {
    // (Nobody's interested in it ten minutes later.)
    let since = Utc::now().timestamp() - 600;
    let told = ARRIVALS.lock().ok().and_then(|mut a| a.remove(&character_id)).unwrap_or_default();
    told.into_iter().filter(|t| t.0 >= since).map(|t| t.1).collect()
}

/// Chance at the tables is the operating system's, not the world's own: nobody can work out what's next.
fn seed() -> u64 {
    let seed = Uuid::new_v4().as_u128();
    (seed >> 64) as u64 ^ seed as u64
}

fn gap(a: (usize, usize), b: (usize, usize)) -> usize {
    a.0.abs_diff(b.0).max(a.1.abs_diff(b.1))
}

fn on(u: &worldbox_core::Unit) -> (usize, usize) {
    (u.x.max(0.0) as usize, u.y.max(0.0) as usize)
}

impl WorldManager {
    /// Has everybody who's going somewhere keep going, for as long as the server's up.
    pub(super) fn keep_going(self: &Arc<Self>) {
        let mgr = Arc::clone(self);
        tokio::spawn(async move {
            let mut every = tokio::time::interval(Duration::from_millis(200));
            every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            let mut n = 0u32;
            loop {
                every.tick().await;
                n = n.wrapping_add(1);
                mgr.see_to_the_hurt().await;
                if n % 5 == 0 {
                    mgr.land_all_round().await;
                }
                if n % 25 == 0 {
                    mgr.collect_the_rent().await;
                }
                let going: Vec<Uuid> = mgr.journeys.lock().await.keys().copied().collect();
                for id in going {
                    mgr.advance(id).await;
                }
            }
        });
    }

    /// Has whoever's run out of health out on the map taken to town, where the hospital is, and tells
    /// whoever's come round there that they have (`village::health`, `AgentScheduler::came_round`).
    pub(super) async fn see_to_the_hurt(&self) {
        let open: Vec<Arc<WorldRuntime>> = self.worlds.read().await.values().cloned().collect();
        for rt in open {
            let down: Vec<u32> = {
                let world = rt.world.read().await;
                world.units.iter().filter(|u| u.is_down() && health::out_on_the_map(&world)).map(|u| u.id).collect()
            };
            if !down.is_empty() {
                let who: Vec<Uuid> = {
                    let sched = rt.scheduler.read().await;
                    sched.characters.values().filter(|c| down.contains(&c.unit_id)).filter_map(|c| Uuid::parse_str(&c.character_id).ok()).collect()
                };
                for id in who {
                    self.carry_to_town(id, &rt).await;
                }
            }
            for (id, text) in rt.woken().await {
                if let Ok(id) = Uuid::parse_str(&id) {
                    self.give_up_journey(id).await;
                    self.tell(id, &rt, text, true).await;
                    rt.flush_snapshot(true).await;
                }
            }
        }
    }

    /// Takes somebody with no health left to town. If there's no getting there, they come round where
    /// they are.
    async fn carry_to_town(&self, character_id: Uuid, from: &WorldRuntime) {
        let _road = self.roads.lock().await;
        self.give_up_journey(character_id).await;
        if let Err(why) = self.travel(character_id, Spot::TOWN, true).await {
            eprintln!("[{}] couldn't get {} to the hospital: {}", from.world_id, character_id, why);
            from.come_round_there(character_id).await;
        }
    }

    /// Tells whoever plays a character, and its AI, what's come of something, in the talk window.
    /// `look` is whether they've been taken somewhere, and the view's to go to them.
    async fn tell(&self, character_id: Uuid, rt: &WorldRuntime, text: String, look: bool) {
        if let Ok(mut words) = CAME_OF.lock() {
            let now = Utc::now().timestamp_millis();
            words.retain(|_, w| now - w.0 < 60_000);
            words.insert(character_id, (now, text.clone(), look));
        }
        if let Ok(mut told) = ARRIVALS.lock() {
            let told = told.entry(character_id).or_default();
            told.push((Utc::now().timestamp(), text.clone()));
            let old = told.len().saturating_sub(5);
            told.drain(..old);
        }
        if let Err(e) = self.store.add_talk(character_id, "agent", &text, true).await {
            eprintln!("[{}] couldn't say where {} got to: {}", rt.world_id, character_id, e);
        }
    }

    /// Tells every place that's open on the map who owns what land there now: that's kept with the town.
    async fn land_all_round(&self) {
        let open: Vec<(String, Arc<WorldRuntime>)> = self.worlds.read().await.iter().map(|(k, v)| (k.clone(), Arc::clone(v))).collect();
        // First, what's been done at a house out there (a lock turned, a car put away) that the town
        // has yet to hear of.
        for (id, area) in &open {
            if !area.world.read().await.land.has_news() {
                continue;
            }
            let spot = Spot::from_world_id(id);
            let cut = id.split("__").next().unwrap_or(id).to_string();
            let town = open.iter().map(|(t, _)| t.clone()).find(|t| Spot::from_world_id(t).is_town() && crate::sheet::world_of(t, spot) == *id);
            // (One with a name so long that it's cut short here can't be told what it is, till it's open.)
            let Some(town) = town.or(Some(cut).filter(|t| t.len() < 46 - spot.slug().map_or(0, str::len))) else { continue };
            let Ok(town) = self.get_or_start(&town, None).await else { continue };
            let news = area.world.write().await.land.tell();
            town.world.write().await.land.hear_news(&news);
            *town.dirty.write().await = true;
        }
        for (town, rt) in open.iter().filter(|(id, _)| Spot::from_world_id(id).is_town()) {
            let land = {
                let world = rt.world.read().await;
                let behind = |o: &worldbox_core::village::land::Land| o.rev != world.land.rev;
                let mut any = false;
                for (id, area) in &open {
                    let spot = Spot::from_world_id(id);
                    any |= !spot.is_town() && crate::sheet::world_of(town, spot) == *id && behind(&area.world.read().await.land);
                }
                any.then(|| world.land.clone())
            };
            let Some(land) = land else { continue };
            for (id, area) in &open {
                let spot = Spot::from_world_id(id);
                if !spot.is_town() && crate::sheet::world_of(town, spot) == *id && area.world.read().await.land.rev != land.rev {
                    let mut world = area.world.write().await;
                    world.land.take_from(&land);
                    land::step(&mut world, Utc::now().timestamp());
                    drop(world);
                    *area.dirty.write().await = true;
                }
            }
        }
    }

    /// Has the rent paid on every locker that it's come due on, in the towns that are open, whether or
    /// not there's anybody looking.
    async fn collect_the_rent(&self) {
        let open: Vec<(String, Arc<WorldRuntime>)> = self.worlds.read().await.iter().filter(|(id, _)| Spot::from_world_id(id).is_town()).map(|(k, v)| (k.clone(), Arc::clone(v))).collect();
        for (id, rt) in open {
            let due = worldbox_core::village::storage::due(&*rt.world.read().await, Utc::now().timestamp());
            if due.is_empty() {
                continue;
            }
            let mut round = vec![id.clone()];
            round.extend(crate::sheet::worlds_round(&id));
            for rec in self.store.list_characters_in_worlds(&round).await.unwrap_or_default() {
                if due.contains(&auction::tag(&rec.id.to_string())) && crate::sheet::town_of(&rec) == id {
                    if let Err(e) = self.settle(rec.id).await {
                        eprintln!("[{id}] the rent on {}'s locker couldn't be seen to: {e}", rec.name);
                    }
                }
            }
        }
    }

    /// A character's own house, or land, or somebody's house by its name: where that is.
    async fn land_meant(&self, rec: &CharacterRecord, text: &str) -> Result<(Spot, Goal), String> {
        let rt = self.get_or_start(&crate::sheet::town_of(rec), None).await?;
        let world = rt.world.read().await;
        let (p, house) = crate::land_view::find(&world, &auction::tag(&rec.id.to_string()), text, Utc::now().timestamp())?;
        Ok((p.spot, house.map_or(Goal::At(p.x, p.y + 2), Goal::In)))
    }

    /// The names of the houses people have built round a character's town.
    pub async fn houses(&self, rec: &CharacterRecord) -> Vec<String> {
        match self.running(&crate::sheet::town_of(rec)).await {
            Some(rt) => crate::land_view::houses(&*rt.world.read().await),
            None => Vec::new(),
        }
    }

    /// Walt's board, as a character sees it. (It's in town, wherever they are.)
    pub async fn land_board(&self, town: &str, character_id: Option<Uuid>) -> Result<Value, String> {
        let rt = self.get_or_start(town, None).await?;
        let who = character_id.map(|id| auction::tag(&id.to_string()));
        let board = crate::land_view::board(&*rt.world.read().await, who.as_deref());
        Ok(board)
    }

    /// Before land's sold: whether somebody hasn't built on it already, in a world from before there
    /// was any for sale. If they have, it's off Walt's list from now on.
    async fn look_at_the_ground(&self, rec: &CharacterRecord, errand: &Errand) -> Result<(), String> {
        let ask = match errand {
            Errand::Land(ask) => ask.clone(),
            Errand::Said(said) => match crate::land_view::hear(said, &[]) {
                Some(crate::land_view::Heard::Do(ask)) => ask,
                _ => return Ok(()),
            },
            _ => return Ok(()),
        };
        if ask.what != "buy" {
            return Ok(());
        }
        let town = crate::sheet::town_of(rec);
        let rt = self.get_or_start(&town, None).await?;
        let Ok(p) = land::choose(&*rt.world.read().await, &ask.lot) else { return Ok(()) };
        let id = crate::sheet::world_of(&town, p.spot);
        let built = match self.running(&id).await {
            Some(rt) => land::built_on(&*rt.world.read().await, p),
            None => match self.store.get_world_snapshot(&id).await? {
                Some(snap) => World::from_snapshot_b64_with_speed(&snap.state_b64).is_ok_and(|(w, _)| land::built_on(&w, p)),
                None => false,
            },
        };
        if !built {
            return Ok(());
        }
        rt.world.write().await.land.shut(p.code);
        *rt.dirty.write().await = true;
        Err(format!("There's something standing on {} already, so Walt's taken it off his list. Pick another lot.", p.address()))
    }

    async fn journey(&self, character_id: Uuid) -> Option<Journey> {
        self.journeys.lock().await.get(&character_id).cloned()
    }

    /// Where a character's on the way to, if they are.
    pub async fn on_the_way(&self, character_id: Uuid) -> Option<String> {
        let j = self.journey(character_id).await?;
        Some(j.goal.bound_for(j.to))
    }

    /// Whatever a character was going to do, they aren't now (they're off to do something else).
    pub async fn give_up_journey(&self, character_id: Uuid) -> bool {
        self.journeys.lock().await.remove(&character_id).is_some()
    }

    async fn who(&self, character_id: Uuid) -> Result<(CharacterRecord, Arc<WorldRuntime>, worldbox_core::Unit), String> {
        let rec = self.store.get_character(character_id).await?.ok_or_else(|| "No such character".to_string())?;
        let rt = self.get_or_start(&rec.world_id, None).await?;
        let unit = rt.unit_of(&rec).await.ok_or_else(|| format!("{} isn't in the world right now.", rec.name))?;
        if let Some(why) = bar::cant_move(&unit, Utc::now().timestamp()) {
            return Err(why);
        }
        Ok((rec, rt, unit))
    }

    /// Sends a character somewhere: to a place on the map or a building in it, out by one of the
    /// roads, home to town, or outside. They go by the ways there are, all the way.
    pub async fn go(&self, character_id: Uuid, go: &Go) -> Result<Value, String> {
        let (rec, rt, unit) = self.who(character_id).await?;
        let here = Spot::from_world_id(&rec.world_id);
        let name = rec.name.clone();
        let text = match go {
            // (Nobody picks for them.)
            Go::Explore => return Err(rt.where_to(&name).await),
            Go::Stop => {
                let _road = self.roads.lock().await;
                let was = self.give_up_journey(character_id).await;
                if !rt.stop_walking(character_id).await && !was {
                    return Err(format!("{name} isn't going anywhere."));
                }
                format!("{name} stopped.")
            }
            Go::Outside => {
                let Some((x, y)) = unit.inside_home else { return Err(format!("{name} is outside already.")) };
                let _road = self.roads.lock().await;
                self.give_up_journey(character_id).await;
                rt.walk_to(character_id, (x, y + 3)).await;
                format!("{name} went outside.")
            }
            go => {
                let (to, goal) = Goal::meant(here, go)?;
                return self.set_off(character_id, to, goal, None).await;
            }
        };
        self.say_at(character_id, text).await
    }

    /// Walks a character to what their own player's clicked on in the place they're in: into a
    /// building, over the ground, across a room or out at the door. Whatever they were off to do,
    /// they aren't now.
    pub async fn step_to(&self, character_id: Uuid, world_id: &str, step: Step) -> Result<Value, String> {
        let (rec, rt, unit) = self.who(character_id).await?;
        // (Clicked just as they went off somewhere else: it isn't there any more.)
        if rec.world_id != world_id {
            return Err(String::new());
        }
        let to = match step {
            Step::Out => return self.go(character_id, &Go::Outside).await,
            Step::Across(x, y) => {
                self.give_up_journey(character_id).await;
                rt.to_spot(character_id, (x, y)).await?;
                return self.say_at(character_id, String::new()).await;
            }
            Step::In(x, y) => {
                let name = Step::building(&*rt.world.read().await, (x, y));
                if let Some(b) = name {
                    return self.set_off(character_id, Spot::from_world_id(&rec.world_id), Goal::In(b), None).await;
                }
                (x, y)
            }
            Step::To(x, y) => (x, y),
        };
        let gets_there = {
            let _road = self.roads.lock().await;
            self.give_up_journey(character_id).await;
            // (Nobody takes the wheel after a few drinks.)
            if unit.drinks >= bar::TIPSY {
                rt.out_of_car(character_id).await;
            }
            rt.walk_to(character_id, to).await
        };
        self.say_at(character_id, Step::off(&rec.name, gets_there)).await
    }

    /// What a character's asked to do, done: here and now if it's done here, and otherwise once
    /// they've gone where it is.
    pub async fn run(&self, character_id: Uuid, errand: Errand) -> Result<Value, String> {
        self.see_to(character_id, errand, false).await
    }

    /// `arrived` is for somebody who's gone there to do it.
    async fn see_to(&self, character_id: Uuid, errand: Errand, arrived: bool) -> Result<Value, String> {
        // (What they're owed first: they may be about to spend it.)
        let auctions = matches!(&errand, Errand::Auction(_)) || matches!(&errand, Errand::Said(s) if crate::auction_view::hear(s).is_some());
        if auctions {
            self.settle(character_id).await?;
        }
        // (Lockers are kept with the world, and what they cost with the character: both are saved at once.)
        let lockers = matches!(&errand, Errand::Storage(_)) || matches!(&errand, Errand::Said(s) if crate::storage_view::hear(s, true).is_some());
        if lockers {
            self.settle(character_id).await?;
        }
        let land = matches!(&errand, Errand::Land(_)) || matches!(&errand, Errand::Said(s) if crate::land_view::hear(s, &[]).is_some_and(|h| !h.shows()));
        match &errand {
            Errand::Drive(which, go) => return self.drive_off(character_id, *which, go, arrived).await,
            Errand::Sit(want) => {
                let rt = self.who(character_id).await?.1;
                let text = rt.sit(character_id, want, None).await?;
                return self.say_at(character_id, text).await;
            }
            _ => {}
        }
        let rec = self.store.get_character(character_id).await?.ok_or_else(|| "No such character".to_string())?;
        if let Errand::Casino(ask) = &errand {
            ask.check(&rec.name, &crate::casino_view::load(&rec.appearance["sheet"]["casino"]), &purse_of(&rec))?;
        }
        if land {
            self.look_at_the_ground(&rec, &errand).await?;
        }
        let here = Spot::from_world_id(&rec.world_id);
        let away = errand.spot().filter(|s| *s != here);
        // Asked from somewhere else on the map, it's looked into first: there's no sense in going all
        // that way to be told they can't afford it.
        let said = match away {
            Some(spot) => self.asked_from_afar(&rec, spot, &errand).await?,
            None => {
                let rt = self.get_or_start(&rec.world_id, None).await?;
                let done = rt.at_the_till(character_id, |world, unit_id, till, now| errand.act(world, unit_id, &auction::tag(&character_id.to_string()), till, seed(), now)).await;
                match done {
                    Ok(done) => {
                        if auctions || land || lockers {
                            // (Coins are saved at once, so what they were for is too.)
                            rt.flush_snapshot(false).await;
                        }
                        return Ok(done);
                    }
                    Err(why) => why,
                }
            }
        };
        match travel::wanted_at(&said).map(str::to_string) {
            Some(shop) if arrived => Err(format!("{} couldn't get into {}.", rec.name, travel::the(&shop))),
            Some(shop) => self.set_off(character_id, errand.spot().unwrap_or(here), Goal::In(shop), Some(errand)).await,
            None if away.is_some() => self.say_at(character_id, said).await,
            None => Err(said),
        }
    }

    /// What'd be said to a character about something if they were in the place it's done, though not
    /// in the building: which building that is, or why it can't be done. Nothing comes of it.
    async fn asked_from_afar(&self, rec: &CharacterRecord, spot: Spot, errand: &Errand) -> Result<String, String> {
        let unit = self.who(rec.id).await?.2;
        let dest = crate::sheet::world_of(&crate::sheet::town_of(rec), spot);
        self.make_way(&dest, &[&dest, &rec.world_id]).await;
        let there = self.get_or_start(&dest, None).await?;
        let copy = there.world.read().await.to_snapshot_b64_with_speed(1);
        let mut world = World::from_snapshot_b64_with_speed(&copy).map_err(|_| "Try that again in a minute.".to_string())?.0;
        let (x, y) = travel::middle(spot);
        let unit_id = world.bring_in(unit, x, y).ok_or_else(|| "There's no room for anybody else there.".to_string())?;
        if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) {
            u.own_mind = true;
        }
        let mut till = Till {
            gold: crate::sheet::gold_of(rec),
            gems: crate::sheet::gems_of(rec),
            account: crate::bank_view::load(&rec.appearance["sheet"]["bank"]),
            table: crate::casino_view::load(&rec.appearance["sheet"]["casino"]),
            home: crate::home_view::load(&rec.appearance["sheet"]["home"]),
            story: crate::quest_view::load(&rec.appearance["sheet"]["story"]),
            look: crate::look_view::load(&rec.appearance["sheet"]["look"], &rec.name),
        };
        let who = auction::tag(&rec.id.to_string());
        Ok(match errand.act(&mut world, unit_id, &who, &mut till, seed(), Utc::now().timestamp()) {
            Ok((_, text)) => text,
            Err(why) if why.is_empty() => return Err(why),
            Err(why) => why,
        })
    }

    /// Something said about a character, with how it stands now, for the page.
    async fn say_at(&self, character_id: Uuid, text: String) -> Result<Value, String> {
        let rec = self.store.get_character(character_id).await?.ok_or_else(|| "No such character".to_string())?;
        let rt = self.get_or_start(&rec.world_id, None).await?;
        let mut out = rt.at_the_till(character_id, |_, _, _, _| Ok((0, text))).await?;
        out["trip"] = json!(true);
        Ok(out)
    }

    /// Starts a character off for somewhere, to do something there if there's something to do.
    async fn set_off(&self, character_id: Uuid, to: Spot, goal: Goal, errand: Option<Errand>) -> Result<Value, String> {
        let text = {
            let _road = self.roads.lock().await;
            let (rec, rt, unit) = self.who(character_id).await?;
            let name = rec.name.clone();
            let here = Spot::from_world_id(&rec.world_id);
            let end = if here == to { Some(rt.goal_tile(&rec, &goal).await.ok_or_else(|| format!("There's no {} here.", if let Goal::In(b) = &goal { b } else { "such place" }))?) } else { None };
            let there = match (&goal, end) {
                (Goal::In(_) | Goal::Home, Some(door)) => unit.inside_home == Some(door),
                (Goal::All, Some(_)) => errand.is_none(),
                _ => false,
            };
            if let Some(why) = self.locked_out(&rec, &goal).await {
                return Err(why);
            }
            let what = match &goal {
                Goal::Home if here == to => rt.building_at(end.unwrap_or_default()).await.map_or(String::new(), |b| travel::the(&b)),
                goal => goal.called(to),
            };
            if there {
                self.give_up_journey(character_id).await;
                return Err(match &goal {
                    Goal::In(_) => format!("{name} is in {what} already."),
                    Goal::Home => format!("{name} is home already."),
                    _ => format!("{name} is in {} already.", crate::travel_view::name(to)),
                });
            }
            // Something more to do where they're going already: they'll do that too.
            if let Some(more) = &errand {
                let mut journeys = self.journeys.lock().await;
                if let Some(j) = journeys.get_mut(&character_id).filter(|j| j.to == to && j.goal == goal && !j.errands.is_empty()) {
                    if matches!(more, Errand::Quest(..)) && j.errands.contains(more) {
                        return Err(format!("{name} is on the way there already."));
                    }
                    if j.errands.len() >= MOST {
                        return Err(format!("{name} has enough to see to at {what} already."));
                    }
                    // (Driving off comes last, or the rest wouldn't be done.)
                    match j.errands.last() {
                        Some(Errand::Drive(..)) if matches!(more, Errand::Drive(..)) => *j.errands.last_mut().unwrap() = more.clone(),
                        Some(Errand::Drive(..)) => j.errands.insert(j.errands.len() - 1, more.clone()),
                        _ => j.errands.push(more.clone()),
                    }
                    let bound = goal.bound_for(to);
                    let text = format!("{name} is on the way to {bound} already, and will do that too.");
                    drop(journeys);
                    drop(_road);
                    return self.say_at(character_id, text).await;
                }
            }
            // (Nobody takes the wheel after a few drinks.)
            let left = if unit.drinks >= bar::TIPSY { rt.out_of_car(character_id).await } else { None };
            let car = car_lot::driving(&unit).filter(|_| left.is_none()).map(|i| car_lot::STOCK[i].name);
            let j = Journey { no: JOURNEY_NO.fetch_add(1, Ordering::Relaxed), at: rec.world_id.clone(), to, goal, errands: errand.into_iter().collect(), tries: 0 };
            if !self.leg(&rt, &rec, &j).await {
                self.give_up_journey(character_id).await;
                rt.stop_walking(character_id).await;
                return Err(format!("{name} couldn't find a way there."));
            }
            let mut text = travel::setting_out(&name, here, to, &what, car, travel::how_long(here, on(&unit), to, end));
            text += j.errands.first().map_or("", Errand::note);
            self.journeys.lock().await.insert(character_id, j);
            left.map_or(text.clone(), |(c, at)| format!("{name} has had too much to drink to drive, so the {c} is back {at}. {text}"))
        };
        self.say_at(character_id, text).await
    }

    /// Why a character can't go where they're off to, if that's a house that's locked to them.
    async fn locked_out(&self, rec: &CharacterRecord, goal: &Goal) -> Option<String> {
        let Goal::In(house) = goal else { return None };
        let rt = self.get_or_start(&crate::sheet::town_of(rec), None).await.ok()?;
        let world = rt.world.read().await;
        land::locked_out(&world, &auction::tag(&rec.id.to_string()), house)
    }

    /// Sends a character on the next stretch of a journey: to where they're going if it's here, or
    /// else to the way out. Whether there's a way.
    async fn leg(&self, rt: &WorldRuntime, rec: &CharacterRecord, j: &Journey) -> bool {
        let here = Spot::from_world_id(&rt.world_id);
        let to = if here == j.to { rt.goal_tile(rec, &j.goal).await } else { travel::route(here, j.to).first().and_then(|next| travel::way_out(here, *next)) };
        match to {
            Some(to) => rt.walk_to(rec.id, to).await,
            None => false,
        }
    }

    /// Looks to somebody's journey: if they've come to the end of a stretch of it, on they go to the
    /// next, and if that was the last, they do what they came for.
    pub async fn advance(&self, character_id: Uuid) {
        let Some(j) = self.journey(character_id).await else { return };
        // (Nobody's left standing about because the place was shut on them.)
        if self.running(&j.at).await.is_none() {
            self.make_way(&j.at, &[&j.at]).await;
        }
        let Ok(rt) = self.get_or_start(&j.at, None).await else { return };
        rt.touch();
        if rt.is_walking(character_id).await {
            return;
        }
        let done = {
            let _road = self.roads.lock().await;
            // (They may have been sent somewhere else meanwhile.)
            if self.journey(character_id).await.map(|now| (now.no, now.at)) != Some((j.no, j.at.clone())) || rt.is_walking(character_id).await {
                return;
            }
            let rec = match self.store.get_character(character_id).await {
                Ok(Some(rec)) if rec.world_id == j.at => rec,
                Ok(_) => {
                    self.give_up_journey(character_id).await;
                    return;
                }
                Err(_) => return,
            };
            let Some(unit) = rt.unit_of(&rec).await else { return };
            // (They were carried off to the hospital on the way: that was the end of it.)
            if rt.scheduler.read().await.just_came_round(&character_id.to_string()) {
                return;
            }
            // (Passed out on the way, they go on when they wake.)
            if bar::cant_move(&unit, Utc::now().timestamp()).is_some() {
                return;
            }
            let here = Spot::from_world_id(&j.at);
            let mut held_up = None;
            let mut there = false;
            let mut next = j.clone();
            if here == j.to {
                let end = rt.goal_tile(&rec, &j.goal).await;
                there = match (&j.goal, end) {
                    (Goal::In(_) | Goal::Home, Some(door)) => unit.inside_home == Some(door),
                    (_, Some(end)) => gap(on(&unit), end) <= 8,
                    _ => false,
                };
            } else if let Some(on_to) = travel::route(here, j.to).first().copied() {
                if travel::way_out(here, on_to).is_some_and(|out| unit.inside_home.is_none() && gap(on(&unit), out) <= 8) {
                    match self.travel(character_id, on_to, false).await {
                        Ok(_) => {
                            let town = crate::sheet::town_of(&rec);
                            next.at = crate::sheet::world_of(&town, on_to);
                            next.tries = 0;
                            let (Ok(Some(rec)), Ok(rt)) = (self.store.get_character(character_id).await, self.get_or_start(&next.at, None).await) else { return };
                            let off = self.leg(&rt, &rec, &next).await;
                            self.journeys.lock().await.insert(character_id, next);
                            if off {
                                return;
                            }
                            held_up = Some(format!("{} couldn't find a way on from {}.", rec.name, crate::travel_view::name(on_to)));
                        }
                        Err(why) => held_up = Some(why),
                    }
                }
            }
            if !there && held_up.is_none() {
                // Not there yet, for whatever reason: on they go, unless there's no getting any further.
                let mut again = j.clone();
                again.tries += 1;
                if again.tries <= TRIES && self.leg(&rt, &rec, &again).await {
                    self.journeys.lock().await.insert(character_id, again);
                    return;
                }
                held_up = Some(self.locked_out(&rec, &j.goal).await.unwrap_or_else(|| format!("{} couldn't get any further.", rec.name)));
            }
            self.give_up_journey(character_id).await;
            match held_up {
                Some(why) => Err(why),
                None => {
                    let what = j.goal.called(j.to);
                    let car = car_lot::driving(&unit).map(|i| car_lot::STOCK[i].name);
                    let car_note = land::about_the_car(&*rt.world.read().await, &unit);
                    Ok(if j.goal == Goal::Home { format!("{} got home.", rec.name) } else { travel::arrived(&rec.name, j.to, &what, car) + car_note })
                }
            }
        };
        let mut text = String::new();
        match done {
            Ok(there) if j.errands.is_empty() => text = there,
            Err(why) => text = why,
            Ok(_) => {
                for errand in j.errands {
                    let came = match self.see_to(character_id, errand, true).await {
                        Ok(done) => done["text"].as_str().unwrap_or_default().to_string(),
                        Err(why) => why,
                    };
                    if !came.is_empty() && !text.ends_with(&came) {
                        text = format!("{text} {came}").trim().to_string();
                    }
                }
            }
        }
        if text.is_empty() {
            return;
        }
        self.tell(character_id, &rt, text, false).await;
    }

    /// Puts a character straight down somewhere, with no going there: fast travel. This is only for
    /// the person who plays them, when they've clicked the place on the map: neither the game nor an
    /// AI ever does it.
    pub async fn teleport(&self, character_id: Uuid, go: &Go) -> Result<Value, String> {
        let text = {
            let _road = self.roads.lock().await;
            let (rec, _, _) = self.who(character_id).await?;
            let (to, goal) = Goal::meant(Spot::from_world_id(&rec.world_id), go)?;
            if let Some(why) = self.locked_out(&rec, &goal).await {
                return Err(why);
            }
            self.give_up_journey(character_id).await;
            self.travel(character_id, to, false).await?;
            let (rec, rt, _) = self.who(character_id).await?;
            let tile = rt.goal_tile(&rec, &goal).await.ok_or_else(|| "There's no such place there.".to_string())?;
            if !rt.put_down(character_id, tile).await {
                return Err(format!("There's no room for {} there.", rec.name));
            }
            rt.flush_snapshot(true).await;
            goal.teleported(&rec.name, to)
        };
        let mut out = self.say_at(character_id, text).await?;
        out["teleported"] = json!(true);
        Ok(out)
    }

    /// Sends a character somewhere in one of their cars (`ask.to` as for [`Self::go`]). It's fetched
    /// from where it's kept first, unless they're out in it already. With no `to`, they're sat in it
    /// outside there, and where it goes is for them to say.
    pub async fn drive(&self, character_id: Uuid, ask: &crate::car_view::Ask) -> Result<Value, String> {
        let (rec, rt, unit) = self.who(character_id).await?;
        let here = Spot::from_world_id(&rec.world_id);
        let which = car_lot::could_drive(&*rt.world.read().await, &unit, &ask.item)?;
        let out = car_lot::driving(&unit) == Some(which);
        let home = {
            let town = self.get_or_start(&crate::sheet::town_of(&rec), None).await?;
            let world = town.world.read().await;
            crate::land_view::house_meant(&world, &auction::tag(&rec.id.to_string()), &ask.to, Utc::now().timestamp())
        };
        let go = match ask.to.trim() {
            _ if home.is_some() => home.unwrap_or(Go::Home),
            // (Out of the dealership and no further.)
            "" if !out => Go::Outside,
            "" => return Err(rt.where_to(&rec.name).await),
            to => crate::travel_view::place(to, here, &self.town_places(&rec).await)?,
        };
        let go = match go {
            // (The north of where they are now, not of where the car is.)
            Go::Way(edge) => match crate::travel_view::way(here, edge)? {
                Spot::TOWN => Go::Home,
                spot => Go::To(spot, Mark::All),
            },
            Go::Explore => return Err(rt.where_to(&rec.name).await),
            other => other,
        };
        if out || go == Go::Stop {
            return self.go(character_id, &go).await;
        }
        self.drive_off(character_id, which, &go, false).await
    }

    async fn drive_off(&self, character_id: Uuid, which: usize, go: &Go, arrived: bool) -> Result<Value, String> {
        let (rec, rt, unit) = self.who(character_id).await?;
        let car = car_lot::STOCK[which].name;
        let (spot, place) = car_lot::kept_at(&*rt.world.read().await, &unit, which);
        let fetch = || self.set_off(character_id, spot, Goal::In(place.clone()), Some(Errand::Drive(which, go.clone())));
        if Spot::from_world_id(&rec.world_id) != spot {
            return fetch().await;
        }
        match rt.take_out(character_id, car).await {
            Ok(_) => {}
            Err(why) if travel::wanted_at(&why).is_some() && !arrived => return fetch().await,
            Err(why) if travel::wanted_at(&why).is_some() => return Err(format!("{} couldn't get into {}.", rec.name, travel::the(&place))),
            Err(why) => return Err(why),
        }
        let mut done = match self.go(character_id, go).await {
            Ok(done) => done,
            Err(why) => {
                // (Not left sitting in it in the showroom, or the garage.)
                rt.out_of_car(character_id).await;
                return Err(why);
            }
        };
        if *go == Go::Outside {
            done["text"] = json!(format!("{} has the {car} out in front of {}. {}", rec.name, if spot.is_town() && place == car_lot::SHOP { travel::the(&place) } else { place.clone() }, rt.where_to(&rec.name).await));
        }
        Ok(done)
    }

    /// Has a character sit down on a kind of seat (or any): in the building or the place `to` names,
    /// going there first, or wherever's nearest.
    pub async fn sit(&self, character_id: Uuid, want: &str, to: &str) -> Result<Value, String> {
        let (rec, rt, _) = self.who(character_id).await?;
        let mut building = None;
        if !to.trim().is_empty() {
            let called = bar::plain(to);
            let called = called.strip_prefix("the ").unwrap_or(&called).to_string();
            building = rt.world.read().await.custom_structures.iter().map(|c| c.name.clone()).find(|n| format!(" {} ", bar::plain(n)).contains(&format!(" {called} ")));
            if building.is_none() {
                // Off there, and to sit when they've got there
                let here = Spot::from_world_id(&rec.world_id);
                let go = crate::travel_view::place(to, here, &self.town_places(&rec).await)?;
                return match Goal::meant(here, &go) {
                    Ok((spot, goal)) => self.set_off(character_id, spot, goal, Some(Errand::Sit(want.to_string()))).await,
                    Err(_) => self.go(character_id, &go).await,
                };
            }
        }
        let text = {
            let _road = self.roads.lock().await;
            let text = rt.sit(character_id, want, building.as_deref()).await?;
            if rt.is_walking(character_id).await {
                self.give_up_journey(character_id).await;
            }
            text
        };
        self.say_at(character_id, text).await
    }

    /// What to do about a line a character's player typed that's about the shops, the bank or the
    /// bar; `None` if it isn't.
    pub async fn hear(&self, character_id: Uuid, said: &str) -> Option<Value> {
        match self.run(character_id, Errand::Said(said.to_string())).await {
            Ok(done) => Some(done),
            Err(why) if why.is_empty() => None,
            Err(why) => Some(json!({ "text": why })),
        }
    }

    /// Something at the bar, the gun shop, the store, the bank, the dealership, the Auction House or
    /// a casino, gone to first if need be.
    pub async fn bar_act(&self, character_id: Uuid, ask: &crate::bar_view::Ask) -> Result<Value, String> {
        self.run(character_id, Errand::Bar(ask.clone())).await
    }

    pub async fn shop_act(&self, character_id: Uuid, ask: &crate::shop_view::Ask) -> Result<Value, String> {
        self.run(character_id, Errand::Shop(ask.clone())).await
    }

    /// Whether they're in the café, where "the menu" is Linda's.
    pub async fn in_cafe(&self, rec: &CharacterRecord) -> bool {
        let Some(rt) = self.running(&rec.world_id).await else { return false };
        let Some(u) = rt.unit_of(rec).await else { return false };
        let world = rt.world.read().await;
        worldbox_core::village::cafe::in_shop(&world, &u)
    }

    /// Whether they've an instrument on them, and whether there's a piano where they are.
    pub async fn has_to_play(&self, rec: &CharacterRecord) -> (bool, bool) {
        let Some(rt) = self.running(&rec.world_id).await else { return (false, false) };
        let Some(u) = rt.unit_of(rec).await else { return (false, false) };
        let world = rt.world.read().await;
        (!worldbox_core::village::music::carried(&u).is_empty(), worldbox_core::village::music::piano_here(&world, &u))
    }

    pub async fn grocer_act(&self, character_id: Uuid, ask: &crate::grocer_view::Ask) -> Result<Value, String> {
        self.run(character_id, Errand::Grocer(ask.clone())).await
    }

    pub async fn bank_act(&self, character_id: Uuid, ask: &crate::bank_view::Ask) -> Result<Value, String> {
        self.run(character_id, Errand::Bank(ask.clone())).await
    }

    pub async fn auction_act(&self, character_id: Uuid, ask: &crate::auction_view::Ask) -> Result<Value, String> {
        if ask.gems.is_some() {
            // (Said before they set out, and not when they get there.)
            let (_, rt, unit) = self.who(character_id).await?;
            let why = crate::auction_view::wrong_money(&*rt.world.read().await, unit.id, &auction::tag(&character_id.to_string()), ask);
            if let Some(why) = why {
                return Err(why);
            }
        }
        self.run(character_id, Errand::Auction(ask.clone())).await
    }

    pub async fn storage_act(&self, character_id: Uuid, ask: &crate::storage_view::Ask) -> Result<Value, String> {
        self.run(character_id, Errand::Storage(ask.clone())).await
    }

    /// How a character stands at the storage place in their town, wherever they are.
    pub async fn storage_of(&self, rec: &CharacterRecord) -> Result<Value, String> {
        let town = self.get_or_start(&crate::sheet::town_of(rec), None).await?;
        let rt = self.get_or_start(&rec.world_id, None).await?;
        Ok(rt.storage_of(rec, &town).await)
    }

    pub async fn land_act(&self, character_id: Uuid, ask: &crate::land_view::Ask) -> Result<Value, String> {
        if ask.what == "visit" {
            let rec = self.store.get_character(character_id).await?.ok_or_else(|| "No such character".to_string())?;
            let (to, goal) = self.land_meant(&rec, &ask.lot).await?;
            return self.set_off(character_id, to, goal, None).await;
        }
        self.run(character_id, Errand::Land(ask.clone())).await
    }

    pub async fn pet_act(&self, character_id: Uuid, ask: &crate::pet_view::Ask) -> Result<Value, String> {
        self.run(character_id, Errand::Pet(ask.clone())).await
    }

    /// A word with one of the townspeople, who they go to first, or a look at who's in their journal.
    pub async fn people_act(&self, character_id: Uuid, ask: &crate::journal_view::Ask) -> Result<Value, String> {
        let mut ask = ask.clone();
        if ask.round() {
            let (rec, _, unit) = self.who(character_id).await?;
            let town = self.get_or_start(&crate::sheet::town_of(&rec), None).await?;
            let next = worldbox_core::village::journal::next_to_meet(&*town.world.read().await, &unit)?;
            ask = crate::journal_view::Ask::of(next).saying(&ask.words);
        }
        self.run(character_id, Errand::People(ask)).await
    }

    /// Something at the hospital, which they go to first.
    pub async fn hospital_act(&self, character_id: Uuid, ask: &crate::hospital_view::Ask) -> Result<Value, String> {
        self.run(character_id, Errand::Hospital(ask.clone())).await
    }

    /// A change to how a character looks, wherever they are, and a new picture of them for the page.
    pub async fn look_act(&self, character_id: Uuid, ask: &crate::look_view::Ask) -> Result<Value, String> {
        let was = self.store.get_character(character_id).await?;
        let mut done = self.run(character_id, Errand::Look(ask.clone())).await?;
        let rec = self.store.get_character(character_id).await?.ok_or_else(|| "No such character".to_string())?;
        let look = |r: &CharacterRecord| r.appearance.pointer("/sheet/look").cloned().unwrap_or(Value::Null);
        if was.as_ref().map(look) != Some(look(&rec)) {
            // (It's changed whether or not there's a picture to be had of it.)
            if let Ok(Some((_, at))) = self.take_portrait(rec).await {
                done["portrait_at"] = json!(at);
            }
        }
        Ok(done)
    }

    /// Takes a snapshot of a player character as they are right now and saves it with them (it stays
    /// the same until it is retaken). `None` when they aren't in the world to be pictured.
    pub async fn take_portrait(&self, rec: CharacterRecord) -> Result<Option<(Vec<u8>, String)>, String> {
        let rt = self.get_or_start(&rec.world_id, None).await?;
        let png = crate::selfie::render_portrait_png(&*rt.world.read().await, &rec.name)?;
        let Some(png) = png else { return Ok(None) };
        // (It takes a moment to draw, and they may have spent something or gone somewhere since.)
        let _still = crate::sim::TILL.lock().await;
        let mut rec = self.store.get_character(rec.id).await?.unwrap_or(rec);
        let at = Utc::now().to_rfc3339();
        if !rec.appearance.is_object() {
            rec.appearance = json!({});
        }
        rec.appearance["portrait_png"] = json!(worldbox_core::b64_encode(&png));
        rec.appearance["portrait_at"] = json!(at);
        self.store.upsert_character(rec).await?;
        Ok(Some((png, at)))
    }

    /// The next of the main quest, or a word with somebody about it. They go to where it is first,
    /// if they aren't there.
    pub async fn quest_act(&self, character_id: Uuid, ask: &crate::quest_view::Ask) -> Result<Value, String> {
        let (rec, rt, unit) = self.who(character_id).await?;
        let here = Spot::from_world_id(&rec.world_id);
        let story = crate::quest_view::load(&rec.appearance["sheet"]["story"]);
        if !self.has_the_quest(&rec).await {
            return Err("There's no such quest in this world.".to_string());
        }
        let way = ask.way(&*rt.world.read().await, &unit, here, &story)?;
        match way {
            None => self.run(character_id, Errand::Quest(ask.clone(), here)).await,
            Some((place, then)) => {
                let goal = match place {
                    Place::With(_, shop) => Goal::In(shop.to_string()),
                    Place::Stones(_) => place.tile().map_or(Goal::All, |(x, y)| Goal::At(x, y)),
                };
                self.set_off(character_id, place.spot(), goal, Some(Errand::Quest(then, place.spot()))).await
            }
        }
    }

    /// Whether the main quest's to be had where a character's from.
    pub async fn has_the_quest(&self, rec: &CharacterRecord) -> bool {
        match self.get_or_start(&crate::sheet::town_of(rec), None).await {
            Ok(town) => worldbox_core::village::quest::offered(&*town.world.read().await, Spot::TOWN),
            Err(_) => false,
        }
    }

    /// What a character's pets are called.
    pub async fn pets_of(&self, rec: &CharacterRecord) -> Vec<String> {
        let Some(rt) = self.running(&rec.world_id).await else { return Vec::new() };
        rt.unit_of(rec).await.map_or(Vec::new(), |u| crate::pet_view::names(&u))
    }

    /// Something with their safe, their chest or the furniture, at home (gone to first) or in the
    /// house they're in.
    pub async fn home_act(&self, character_id: Uuid, ask: &crate::home_view::Ask) -> Result<Value, String> {
        let (_, rt, unit) = self.who(character_id).await?;
        let ask = ask.clone().at(&*rt.world.read().await, unit.id, &auction::tag(&character_id.to_string()), Utc::now().timestamp())?;
        if let Some(p) = ask.lot.and_then(land::plot) {
            // (Where it is has to have heard whose it is.)
            let rec = self.store.get_character(character_id).await?.ok_or_else(|| "No such character".to_string())?;
            let town = crate::sheet::town_of(&rec);
            let dest = crate::sheet::world_of(&town, p.spot);
            self.make_way(&dest, &[&dest, &rec.world_id, &town]).await;
            self.get_or_start(&town, None).await?;
            self.get_or_start(&dest, None).await?;
            self.land_all_round().await;
        }
        let done = self.run(character_id, Errand::Home(ask)).await;
        self.land_all_round().await;
        done
    }

    /// Whether a character's in a house somebody had built, and whether they've one of their own.
    pub async fn at_home(&self, rec: &CharacterRecord) -> (bool, bool) {
        if self.running(&rec.world_id).await.is_none() {
            // (Nobody's been looking at where they are, so it's been put away.)
            let town = crate::sheet::town_of(rec);
            self.make_way(&rec.world_id, &[&rec.world_id, &town]).await;
        }
        let Ok(rt) = self.get_or_start(&rec.world_id, None).await else { return (false, false) };
        let Some(u) = rt.unit_of(rec).await else { return (false, false) };
        let world = rt.world.read().await;
        let owns = worldbox_core::village::at_home::houses(&world, &auction::tag(&rec.id.to_string()), Utc::now().timestamp()).next().is_some();
        (worldbox_core::village::at_home::house_in(&world, &u).is_some(), owns)
    }

    pub async fn car_act(&self, character_id: Uuid, ask: &crate::car_view::Ask) -> Result<Value, String> {
        if ask.what == "drive" {
            return self.drive(character_id, ask).await;
        }
        if ask.at_home() {
            // Into the garage of a house of theirs: driven there, unless that's where they are.
            let (_, rt, unit) = self.who(character_id).await?;
            let (which, _, house) = car_lot::to_garage(&*rt.world.read().await, &unit, &auction::tag(&character_id.to_string()), &ask.item, &ask.to, Utc::now().timestamp())?;
            let there = car_lot::driving(&unit) == Some(which) && unit.inside_home.is_some() && unit.inside_home == rt.door_of(&house).await;
            if !there {
                let ask = crate::car_view::Ask { what: "drive".to_string(), item: car_lot::STOCK[which].name.to_string(), to: house };
                return self.drive(character_id, &ask).await;
            }
        }
        self.run(character_id, Errand::Car(ask.clone())).await
    }

    pub async fn casino_act(&self, character_id: Uuid, ask: &crate::casino_view::Ask) -> Result<Value, String> {
        if *ask == crate::casino_view::Ask::Home {
            let rec = self.store.get_character(character_id).await?.ok_or_else(|| "No such character".to_string())?;
            if Spot::from_world_id(&rec.world_id).is_town() {
                return Err(format!("{} is in town already.", rec.name));
            }
            return self.go(character_id, &Go::Home).await;
        }
        self.run(character_id, Errand::Casino(ask.clone())).await
    }

    /// Waits for somebody who's run out of health to come round. What they were told.
    #[cfg(test)]
    pub async fn until_they_come_round(&self, character_id: Uuid) -> String {
        for _ in 0..500 {
            if let Some(told) = arrivals(character_id).into_iter().find(|t| t.contains("ran out of health")) {
                return told;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        String::new()
    }

    /// Gets a character where they're going without the wait, a step at a time all the same: for the
    /// tests. What was said when they got there.
    #[cfg(test)]
    pub async fn hurry(&self, character_id: Uuid) -> String {
        for _ in 0..200_000 {
            let Some(j) = self.journey(character_id).await else { break };
            let rt = self.get_or_start(&j.at, None).await.unwrap();
            if rt.is_walking(character_id).await {
                for _ in 0..20 {
                    rt.step_once().await;
                }
            } else {
                self.advance(character_id).await;
            }
        }
        assert!(self.journey(character_id).await.is_none(), "still on the way");
        // (On a busy computer the town's own clock may have got there first, and be just about to say so,
        // or whoever asked may have been told already.)
        for _ in 0..30 {
            if let Some(told) = arrivals(character_id).pop() {
                return told;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        journey_word(character_id)["text"].as_str().unwrap_or_default().to_string()
    }
}

impl WorldRuntime {
    /// The tile somebody's going to in this world.
    async fn goal_tile(&self, rec: &CharacterRecord, goal: &Goal) -> Option<(usize, usize)> {
        match goal {
            Goal::All => Some(travel::middle(Spot::from_world_id(&self.world_id))),
            Goal::At(x, y) => Some((*x, *y)),
            Goal::In(b) => self.door_of(b).await,
            Goal::Home => {
                let world = self.world.read().await;
                let far = |c: &worldbox_core::CustomStructure| (c.x as i32 - rec.home_x).pow(2) + (c.y as i32 - rec.home_y).pow(2);
                world.custom_structures.iter().filter(|c| world.interior_plane(c.x, c.y).is_some()).min_by_key(|c| far(c)).map(|c| (c.x, c.y))
            }
        }
    }

    /// Who's come round after running out of health, and what they're to be told.
    async fn woken(&self) -> Vec<(String, String)> {
        // (Only looked at, mostly: there's hardly ever anybody.)
        if !self.scheduler.read().await.anybody_came_round() {
            return Vec::new();
        }
        self.scheduler.write().await.came_round()
    }

    /// Has somebody with no health left come round right where they are.
    async fn come_round_there(&self, character_id: Uuid) {
        let mut world = self.world.write().await;
        self.scheduler.write().await.come_round_here(&mut world, &character_id.to_string());
    }

    async fn building_at(&self, door: (usize, usize)) -> Option<String> {
        self.world.read().await.custom_structures.iter().find(|c| (c.x, c.y) == door).map(|c| c.name.clone())
    }

    /// Whether a character's on the way to somewhere in this world.
    pub async fn is_walking(&self, character_id: Uuid) -> bool {
        self.scheduler.read().await.walking(&character_id.to_string())
    }

    async fn stop_walking(&self, character_id: Uuid) -> bool {
        let mut world = self.world.write().await;
        self.scheduler.write().await.stop(&mut world, &character_id.to_string())
    }

    async fn put_down(&self, character_id: Uuid, at: (usize, usize)) -> bool {
        let mut world = self.world.write().await;
        self.scheduler.write().await.put_down(&mut world, &character_id.to_string(), at)
    }
}
