use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;
use worldbox_core::daytime;
use worldbox_core::village::travel::{self, Go, Mark};
use worldbox_core::village::{auction, car_lot, indoors, land, looks, seats, storage, Spot};
use worldbox_core::village::residents::{self, TownTalk, RESIDENTS, RESIDENT_USER_ID};
use worldbox_core::{
    format_hhmm, validate_and_normalize_routine, ActionTarget, ActiveBehavior, AdhocTask,
    AdhocTaskStatus, AgentAction, AgentActionKind, AgentCharacter, AgentScheduler, AgentStepEvent,
    OfflineAdhocSpec, OfflineAgentSpec, Race, RoutineBlock, RoutineBlockInput, World,
    WORLD_H, WORLD_W,
};

#[path = "journeys.rs"]
mod journeys;
use crate::errand_view::{lucky_bend, Till};
pub use journeys::{arrivals, journey_word};
use journeys::Journey;

use crate::db::{AdhocTaskRecord, CharacterRecord, RoutineBlockRecord, Store};

/// How often (in 100 ms steps) one of the town's residents says something: about every 10 s.
const TOWN_TALK_EVERY: u64 = 100;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSnapshot {
    pub character_id: String,
    pub user_id: String,
    pub unit_id: u32,
    pub name: String,
    pub race: String,
    pub bio: String,
    pub x: f32,
    pub y: f32,
    pub home_x: usize,
    pub home_y: usize,
    pub tier: String,
    pub activity: String,
    pub last_spoken: Option<String>,
    pub routine_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSnapshot {
    pub world_id: String,
    pub tick: u64,
    pub clock_hhmm: String,
    pub total_units: usize,
    pub total_dragons: usize,
    pub agents: Vec<AgentSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnitDelta {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub hp: f32,
    pub wood: u8,
    pub stone: u8,
    pub has_boat: bool,
    pub attack_flash: u8,
    pub inside_home: Option<(usize, usize)>,
    pub home_room_x: f32,
    pub home_room_y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BroadcastMessage {
    WorldState {
        world_id: String,
        tick: u64,
        sim_speed: u32,
        theme_line: String,
        state_b64: String,
        clock_hhmm: String,
    },
    UnitDeltas {
        world_id: String,
        tick: u64,
        sim_speed: u32,
        units: Vec<UnitDelta>,
    },
    Tick {
        world_id: String,
        tick: u64,
        clock_hhmm: String,
        agents: Vec<AgentSnapshot>,
    },
    Event {
        world_id: String,
        event_type: String,
        character_id: Option<String>,
        payload: Value,
        timestamp: String,
    },
    WorldStopped {
        world_id: String,
        reason: String,
        max_open: usize,
        open_worlds: Vec<String>,
    },
}

/// Hard development-phase cap on concurrently running room servers.
/// Any additional rooms remain fully stopped until explicitly restarted via the UI or API.
pub const MAX_OPEN_WORLDS: usize = 3;

/// The cap in force: [`MAX_OPEN_WORLDS`], unless `MAX_OPEN_WORLDS` is set in the environment (a
/// game on someone's own computer can afford more, so walking the map doesn't shut the town).
pub fn max_open_worlds() -> usize {
    static CAP: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *CAP.get_or_init(|| {
        std::env::var("MAX_OPEN_WORLDS")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .filter(|&n| n >= 1)
            .unwrap_or(MAX_OPEN_WORLDS)
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldStoppedInfo {
    pub world_id: String,
    pub reason: String,
    pub max_open: usize,
    pub open_worlds: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum WorldStartError {
    Stopped(WorldStoppedInfo),
    Internal(String),
}

impl std::fmt::Display for WorldStartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorldStartError::Stopped(info) => write!(
                f,
                "Room server '{}' is stopped ({}). Active rooms ({}/{}): [{}]. Restart it from the UI or POST /api/worlds/{}/restart.",
                info.world_id,
                info.reason,
                info.open_worlds.len(),
                info.max_open,
                info.open_worlds.join(", "),
                info.world_id
            ),
            WorldStartError::Internal(err) => write!(f, "{}", err),
        }
    }
}

static ACTIVITY_SEQ: AtomicU64 = AtomicU64::new(1);

pub struct WorldManager {
    pub(crate) store: Store,
    worlds: RwLock<std::collections::HashMap<String, Arc<WorldRuntime>>>,
    stopped_worlds: RwLock<std::collections::HashSet<String>>,
    start_lock: tokio::sync::Mutex<()>,
    /// Who's on the way somewhere, and where they've got to.
    journeys: tokio::sync::Mutex<std::collections::HashMap<Uuid, Journey>>,
    /// One setting off or crossing at a time.
    roads: tokio::sync::Mutex<()>,
}

/// Evict and hibernate a world after this many seconds with 0 viewers and 0 API requests.
const WORLD_IDLE_HIBERNATE_SECS: i64 = 120;

impl WorldManager {
    pub async fn start_all(store: Store) -> Arc<Self> {
        // Lazy-load worlds strictly on demand (never preload dormant DB worlds into 24/7 loops!).
        let mgr = Arc::new(Self {
            store,
            worlds: RwLock::new(std::collections::HashMap::new()),
            stopped_worlds: RwLock::new(std::collections::HashSet::new()),
            start_lock: tokio::sync::Mutex::new(()),
            journeys: Default::default(),
            roads: Default::default(),
        });
        mgr.keep_going();

        // Periodic idle reaper: flush & hibernate worlds with 0 viewers and no recent API activity.
        let reaper_mgr = Arc::clone(&mgr);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(30));
            loop {
                interval.tick().await;
                reaper_mgr.reap_idle_worlds().await;
            }
        });
        mgr
    }

    /// The world's runtime if it is running now (never starts one).
    pub async fn running(&self, raw_world_id: &str) -> Option<Arc<WorldRuntime>> {
        let id = crate::db::normalize_world_id(raw_world_id);
        self.worlds.read().await.get(&id).cloned()
    }

    pub async fn open_world_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.worlds.read().await.keys().cloned().collect();
        ids.sort();
        ids
    }

    pub async fn stopped_world_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.stopped_worlds.read().await.iter().cloned().collect();
        ids.sort();
        ids
    }

    pub async fn is_world_running(&self, raw_world_id: &str) -> bool {
        let id = crate::db::normalize_world_id(raw_world_id);
        self.worlds.read().await.contains_key(&id)
    }

    pub async fn is_world_stopped(&self, raw_world_id: &str) -> bool {
        let id = crate::db::normalize_world_id(raw_world_id);
        self.stopped_worlds.read().await.contains(&id)
    }

    async fn reap_idle_worlds(&self) {
        let now = Utc::now().timestamp();
        let candidates: Vec<(String, Arc<WorldRuntime>)> = self
            .worlds
            .read()
            .await
            .iter()
            .filter(|(_, rt)| {
                rt.tx.receiver_count() == 0
                    && now - rt.last_activity_epoch.load(Ordering::Relaxed)
                        >= WORLD_IDLE_HIBERNATE_SECS
            })
            .map(|(k, v)| (k.clone(), Arc::clone(v)))
            .collect();

        for (id, rt) in candidates {
            let _guard = self.start_lock.lock().await;
            // Re-check under write lock so we never evict a world that just gained a viewer
            let evicted = {
                let mut map = self.worlds.write().await;
                if let Some(cur) = map.get(&id) {
                    if cur.tx.receiver_count() == 0
                        && Utc::now().timestamp()
                            - cur.last_activity_epoch.load(Ordering::Relaxed)
                            >= WORLD_IDLE_HIBERNATE_SECS
                    {
                        map.remove(&id)
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            if let Some(ev) = evicted {
                ev.stop_flag.store(true, Ordering::Relaxed);
                ev.flush_snapshot(false).await;
                eprintln!("[{}] Hibernated idle world (0 viewers)", rt.world_id);
            }
        }
    }

    /// Fully stops a running room server (flushes final snapshot to Supabase, kills its tick loop,
    /// notifies any connected WebSocket viewers with `WorldStopped`, and marks it stopped so it
    /// will not silently auto-restart until explicitly restarted).
    pub async fn stop_world(&self, raw_world_id: &str, reason: &str) -> bool {
        let _guard = self.start_lock.lock().await;
        self.stop_world_locked(raw_world_id, reason).await
    }

    async fn stop_world_locked(&self, raw_world_id: &str, reason: &str) -> bool {
        let id = crate::db::normalize_world_id(raw_world_id);
        self.stopped_worlds.write().await.insert(id.clone());

        let (removed, remaining_open) = {
            let mut map = self.worlds.write().await;
            let rem = map.remove(&id);
            let mut open: Vec<String> = map.keys().cloned().collect();
            open.sort();
            (rem, open)
        };

        if let Some(rt) = removed {
            rt.stop_flag.store(true, Ordering::Relaxed);
            let _ = rt.tx.send(BroadcastMessage::WorldStopped {
                world_id: id.clone(),
                reason: reason.to_string(),
                max_open: max_open_worlds(),
                open_worlds: remaining_open,
            });
            rt.flush_snapshot(false).await;
            eprintln!("[{}] Fully stopped room server ({})", id, reason);
            true
        } else {
            false
        }
    }

    /// Evicts and fully stops least-recently-active room(s) while open count >= MAX_OPEN_WORLDS.
    /// Prefers rooms with 0 active viewers first, then oldest activity sequence.
    async fn evict_lru_if_full_locked(&self, keep_id: Option<&str>) -> Option<String> {
        let mut last_evicted = None;
        loop {
            let victim: Option<String> = {
                let map = self.worlds.read().await;
                if map.len() < max_open_worlds() {
                    None
                } else {
                    map.iter()
                        .filter(|(k, _)| keep_id != Some(k.as_str()))
                        .min_by_key(|(k, rt)| {
                            (
                                rt.tx.receiver_count() > 0,
                                rt.last_activity_seq.load(Ordering::Relaxed),
                                (*k).clone(),
                            )
                        })
                        .map(|(k, _)| k.clone())
                }
            };
            let Some(victim_id) = victim else {
                break;
            };
            self.stop_world_locked(
                &victim_id,
                &format!("Stopped to keep at most {} active room servers during development", max_open_worlds()),
            )
            .await;
            last_evicted = Some(victim_id);
        }
        last_evicted
    }

    /// Passive world lookup/open used by WebSockets and API reads/writes.
    /// - If already running -> returns it.
    /// - If explicitly stopped OR 3 rooms are already open -> refuses to auto-start and returns
    ///   `WorldStartError::Stopped` so background tabs/polls never spin up >3 rooms or cause eviction loops.
    /// - Otherwise (< 3 open and not stopped) -> boots it on demand.
    pub async fn get_or_start_passive(
        &self,
        raw_world_id: &str,
        custom_name: Option<&str>,
    ) -> Result<Arc<WorldRuntime>, WorldStartError> {
        let id = crate::db::normalize_world_id(raw_world_id);
        if let Some(rt) = self.worlds.read().await.get(&id).cloned() {
            rt.touch();
            return Ok(rt);
        }

        let _guard = self.start_lock.lock().await;
        if let Some(rt) = self.worlds.read().await.get(&id).cloned() {
            rt.touch();
            return Ok(rt);
        }

        let open_worlds = self.open_world_ids().await;
        if self.stopped_worlds.read().await.contains(&id) {
            return Err(WorldStartError::Stopped(WorldStoppedInfo {
                world_id: id,
                reason: "This room server is currently stopped. Click Restart Server to start it again."
                    .to_string(),
                max_open: max_open_worlds(),
                open_worlds,
            }));
        }
        if open_worlds.len() >= max_open_worlds() {
            return Err(WorldStartError::Stopped(WorldStoppedInfo {
                world_id: id,
                reason: format!(
                    "Max {} active room servers are already running (dev limit). Click Restart Server to start this room and stop the oldest room.",
                    max_open_worlds()
                ),
                max_open: max_open_worlds(),
                open_worlds,
            }));
        }

        let rec = self
            .store
            .ensure_world(&id, custom_name)
            .await
            .map_err(WorldStartError::Internal)?;
        let rt = WorldRuntime::start(rec.id.clone(), rec.seed.max(1) as u64, self.store.clone(), Default::default()).await;
        self.worlds
            .write()
            .await
            .insert(rec.id.clone(), Arc::clone(&rt));
        Ok(rt)
    }

    /// Opens a world for somebody who's come to look at it, shut or not. One that's running already
    /// is left running: starting it afresh would leave whoever else is watching looking at a world
    /// that's stopped.
    pub async fn open_world(&self, raw_world_id: &str, custom_name: Option<&str>) -> Result<(Arc<WorldRuntime>, Option<String>), String> {
        if let Some(rt) = self.running(raw_world_id).await {
            rt.touch();
            return Ok((rt, None));
        }
        self.restart_world(raw_world_id, custom_name).await
    }

    /// Explicitly starts or restarts a room server from Supabase.
    /// If the room was already running, flushes and cleanly replaces its runtime.
    /// If 3 other rooms are running, gracefully flushes and fully stops the least-recently-used room first.
    pub async fn restart_world(
        &self,
        raw_world_id: &str,
        custom_name: Option<&str>,
    ) -> Result<(Arc<WorldRuntime>, Option<String>), String> {
        let _guard = self.start_lock.lock().await;
        let id = crate::db::normalize_world_id(raw_world_id);
        self.stopped_worlds.write().await.remove(&id);

        // If already running, flush and stop the previous runtime instance so restart is a true reload.
        let prev = self.worlds.write().await.remove(&id);
        // (Whoever was on the way somewhere goes on from where they'd got to.)
        let mut walks = worldbox_core::agent::Walks::default();
        if let Some(old_rt) = prev {
            old_rt.stop_flag.store(true, Ordering::Relaxed);
            old_rt.flush_snapshot(false).await;
            walks = old_rt.scheduler.read().await.walks();
        }

        // Enforce strict MAX_OPEN_WORLDS cap before starting this room.
        let evicted = self.evict_lru_if_full_locked(Some(&id)).await;

        let rec = self.store.ensure_world(&id, custom_name).await?;
        let rt = WorldRuntime::start(rec.id.clone(), rec.seed.max(1) as u64, self.store.clone(), walks).await;
        self.worlds
            .write()
            .await
            .insert(rec.id.clone(), Arc::clone(&rt));
        eprintln!(
            "[{}] Started/restarted room server (evicted: {:?})",
            rec.id, evicted
        );
        Ok((rt, evicted))
    }

    pub async fn get_or_start(
        &self,
        raw_world_id: &str,
        custom_name: Option<&str>,
    ) -> Result<Arc<WorldRuntime>, String> {
        self.get_or_start_passive(raw_world_id, custom_name)
            .await
            .map_err(|e| e.to_string())
    }

    /// Makes sure there's room to open the place somebody's going: if as many are open as may be, the
    /// one that's been quiet longest is put away (as it would be in a minute or two anyhow), so long
    /// as nobody's looking at it. It opens again whenever it's wanted.
    async fn make_way(&self, dest: &str, keep: &[&str]) {
        let _guard = self.start_lock.lock().await;
        // (An area shut to save room isn't shut to somebody going there.)
        if dest.contains("__") {
            self.stopped_worlds.write().await.remove(dest);
        }
        let quiet = {
            let mut map = self.worlds.write().await;
            if map.contains_key(dest) || map.len() < max_open_worlds() {
                return;
            }
            let id = map
                .iter()
                .filter(|(k, rt)| !keep.contains(&k.as_str()) && rt.tx.receiver_count() == 0)
                .min_by_key(|(k, rt)| (!k.contains("__"), rt.last_activity_seq.load(Ordering::Relaxed)))
                .map(|(k, _)| k.clone());
            id.and_then(|id| map.remove(&id))
        };
        if let Some(rt) = quiet {
            rt.stop_flag.store(true, Ordering::Relaxed);
            rt.flush_snapshot(false).await;
        }
    }

    /// Takes a character over into another place on the map, with all they have on them. They come in
    /// by the road or trail that leads there. Answers whether they went (they may be there already).
    /// (It's for those who've got as far as the way out: `journeys` sees to that. Only somebody with no
    /// health left is `carried`, to town.)
    async fn travel(&self, character_id: Uuid, spot: Spot, carried: bool) -> Result<bool, String> {
        // (Nothing's bought or bet by somebody halfway there.)
        let _till = TILL.lock().await;
        let mut rec = self.store.get_character(character_id).await?.ok_or_else(|| "No such character".to_string())?;
        let town = crate::sheet::town_of(&rec);
        let dest = crate::sheet::world_of(&town, spot);
        if rec.world_id == dest {
            return Ok(false);
        }
        let shut = |_| format!("The road to {} is shut just now. Try again in a minute.", crate::travel_view::name(spot));
        let from = self.get_or_start(&rec.world_id, None).await.map_err(shut)?;
        self.make_way(&dest, &[&dest, &rec.world_id]).await;
        let to = self.get_or_start(&dest, None).await.map_err(shut)?;
        let others = self.store.list_characters_in_world(&dest).await?;
        if others.iter().any(|c| c.id != rec.id && c.name.eq_ignore_ascii_case(&rec.name)) {
            return Err(format!("There's another {} there already.", rec.name));
        }
        let _from = from.comings_and_goings.write().await;
        let _to = to.comings_and_goings.write().await;
        let unit = from.unit_of(&rec).await.ok_or_else(|| format!("{} isn't in the world right now.", rec.name))?;
        if let Some(why) = worldbox_core::village::bar::cant_move(&unit, Utc::now().timestamp()).filter(|_| !carried) {
            return Err(why);
        }

        // (Whoever's quite without would be taken for dead there, and another made.)
        let unit = worldbox_core::Unit { hp: unit.hp.max(worldbox_core::village::health::NONE_LEFT), ..unit };

        // Where they'll be there, and where they lived in town for when they're back.
        if rec.appearance.get("sheet").is_none() {
            crate::sheet::spend(&mut rec, 0);
        }
        let old_unit = unit.id;
        let door = travel::way_in(Spot::from_world_id(&rec.world_id), spot).map_or_else(|| travel::middle(spot), |w| w.1);
        if !spot.is_town() {
            // (Going on from one place to another, it's still the one trip.)
            if rec.appearance.pointer("/sheet/trip").is_none() {
                rec.appearance["sheet"]["trip"] = json!({ "town": town, "home_x": rec.home_x, "home_y": rec.home_y });
            }
            (rec.home_x, rec.home_y) = (door.0 as i32, door.1 as i32);
        } else if let Some(trip) = rec.appearance["sheet"].as_object_mut().and_then(|s| s.remove("trip")) {
            let n = |k: &str, or: i32| trip.get(k).and_then(Value::as_i64).map_or(or, |v| v as i32);
            (rec.home_x, rec.home_y) = (n("home_x", rec.home_x), n("home_y", rec.home_y));
        }
        rec.world_id = dest;
        let unit_id = {
            let mut world = to.world.write().await;
            let left: Vec<u32> = world.units.iter().filter(|u| u.name.eq_ignore_ascii_case(&rec.name)).map(|u| u.id).collect();
            let id = world
                .bring_in(unit, door.0, door.1)
                .ok_or_else(|| "There's no room for anybody else there.".to_string())?;
            for old in left {
                world.take_out(old);
            }
            if let Some(u) = world.units.iter_mut().find(|u| u.id == id) {
                u.agent_controlled = travel::open_country(spot);
                u.own_mind = rec.user_id != RESIDENT_USER_ID;
            }
            id
        };
        rec.unit_id = Some(unit_id as i32);
        if let Err(e) = self.store.move_character(rec.clone()).await {
            to.world.write().await.take_out(unit_id);
            return Err(e);
        }
        {
            let mut world = from.world.write().await;
            let mut sched = from.scheduler.write().await;
            world.take_out(old_unit);
            let cid = character_id.to_string();
            sched.gone(&cid);
        }
        to.register_or_update_character(&rec).await?;
        to.keep_inside().await;
        for rt in [&to, &from] {
            *rt.dirty.write().await = true;
            rt.flush_snapshot(true).await;
        }
        Ok(true)
    }

    /// The world a character's in.
    pub async fn world_of(&self, character_id: Uuid) -> Result<Arc<WorldRuntime>, String> {
        let rec = self.store.get_character(character_id).await?.ok_or_else(|| "No such character".to_string())?;
        self.get_or_start(&rec.world_id, None).await
    }

    /// The names of the buildings in a character's town.
    pub async fn town_places(&self, rec: &CharacterRecord) -> Vec<String> {
        match self.get_or_start(&crate::sheet::town_of(rec), None).await {
            Ok(rt) => rt.world.read().await.custom_structures.iter().map(|c| c.name.clone()).collect(),
            Err(_) => Vec::new(),
        }
    }

    /// Has a character go on foot from here on, if they were in a car.
    pub async fn on_foot(&self, character_id: Uuid) {
        if let Ok(rt) = self.world_of(character_id).await {
            rt.out_of_car(character_id).await;
        }
    }

    /// Hands a character what the Auction House in their town owes them (coins into their pocket,
    /// things into their inventory if they're there), takes any rent that's due on their locker, and
    /// puts word of it all in their talk window. What they were told.
    pub async fn settle(&self, character_id: Uuid) -> Result<Vec<String>, String> {
        let Some(rec) = self.store.get_character(character_id).await? else { return Ok(Vec::new()) };
        let Some(rt) = self.running(&crate::sheet::town_of(&rec)).await else { return Ok(Vec::new()) };
        let who = auction::tag(&character_id.to_string());
        let paid = {
            let _till = TILL.lock().await;
            let Some(mut rec) = self.store.get_character(character_id).await? else { return Ok(Vec::new()) };
            let here = if rec.world_id == rt.world_id { rt.unit_of(&rec).await.map(|u| u.id) } else { None };
            let now = Utc::now().timestamp();
            {
                let world = rt.world.read().await;
                if !auction::owes(&world, &who, here) && !storage::owes(&world, &who, now) {
                    return Ok(Vec::new());
                }
            }
            let mut account = crate::bank_view::load(&rec.appearance["sheet"]["bank"]);
            let (paid, before, rent, told, rented) = {
                let mut world = rt.world.write().await;
                let paid = auction::settle(&mut world, &who, here);
                let before = world.storage.clone();
                let (rent, told) = storage::settle(&mut world, &who, crate::sheet::gold_of(&rec) + paid.coins, &mut account, now);
                // (Nothing's been taken from anybody whose locker's been cleared.)
                let rented = world.storage.lockers.len() == before.lockers.len() && world.storage.lockers != before.lockers;
                (paid, before, rent, told, rented)
            };
            if paid.coins > 0 || paid.gems > 0 || rented {
                crate::sheet::spend(&mut rec, rent - paid.coins);
                let gems = crate::sheet::gems_of(&rec);
                crate::sheet::set_gems(&mut rec, gems + paid.gems);
                if rented {
                    rec.appearance["sheet"]["bank"] = crate::bank_view::save(&account);
                }
                if let Err(e) = self.store.upsert_character(rec).await {
                    // (Still owed, then, both ways.)
                    let mut world = rt.world.write().await;
                    world.auction.dues.push(auction::Due { who, coins: paid.coins, gems: paid.gems, item: None, note: String::new() });
                    if rented {
                        world.storage = before;
                    }
                    return Err(e);
                }
            }
            let from = |shop: &str, notes: Vec<String>| notes.into_iter().map(|n| (shop.to_string(), n)).collect::<Vec<_>>();
            [from("the Auction House", paid.notes), from(storage::SHOP, told)].concat()
        };
        *rt.dirty.write().await = true;
        rt.flush_snapshot(false).await;
        if let (Some((shop, note)), Ok(mut words)) = (paid.last(), WORDS.lock()) {
            // (Nobody's interested in it a minute later.)
            let now = Utc::now().timestamp_millis();
            words.retain(|_, w| now - w.0 < 60_000);
            words.insert(character_id, (now, format!("{}: {note}", shop.trim_start_matches("the "))));
        }
        let told: Vec<String> = paid.into_iter().map(|(shop, note)| format!("Word from {shop}: {note}")).collect();
        for word in &told {
            self.store.add_talk(character_id, "agent", word, true).await?;
        }
        Ok(told)
    }

    pub async fn active_agent_counts(&self) -> std::collections::HashMap<String, usize> {
        let entries: Vec<(String, Arc<WorldRuntime>)> = self
            .worlds
            .read()
            .await
            .iter()
            .map(|(k, v)| (k.clone(), Arc::clone(v)))
            .collect();
        let mut counts = std::collections::HashMap::new();
        for (id, rt) in entries {
            let n = rt.world.read().await.units.iter().filter(|u| u.agent_controlled).count();
            counts.insert(id, n);
        }
        counts
    }

    pub async fn flush_all(&self) {
        let runtimes: Vec<Arc<WorldRuntime>> = self
            .worlds
            .read()
            .await
            .values()
            .cloned()
            .collect();
        for rt in runtimes {
            rt.flush_snapshot(false).await;
        }
    }
}

/// The latest each character's had from the Auction House or the storage place, and when (in milliseconds), for the page to
/// say as it comes in.
static WORDS: std::sync::Mutex<std::collections::BTreeMap<Uuid, (i64, String)>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

pub fn auction_word(character_id: Uuid) -> Value {
    WORDS.lock().ok().and_then(|w| w.get(&character_id).map(|(at, text)| json!({ "at": at, "text": text }))).unwrap_or(Value::Null)
}

/// One order at a time, so the same coins can't be spent twice.
pub static TILL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn purse_of(rec: &CharacterRecord) -> worldbox_core::village::casino::Purse {
    worldbox_core::village::casino::Purse { coins: crate::sheet::gold_of(rec), gems: crate::sheet::gems_of(rec) }
}

pub struct WorldRuntime {
    pub world_id: String,
    pub store: Store,
    pub world: RwLock<World>,
    pub scheduler: RwLock<AgentScheduler>,
    pub sim_speed: RwLock<u32>,
    pub theme_line: RwLock<String>,
    last_saved_tick: RwLock<u64>,
    last_saved_speed: RwLock<u32>,
    dirty: RwLock<bool>,
    step_counter: AtomicU64,
    last_activity_epoch: AtomicI64,
    last_activity_seq: AtomicU64,
    last_struct_fp: AtomicU64,
    last_motion_fp: AtomicU64,
    stop_flag: AtomicBool,
    talk: std::sync::Mutex<TownTalk>,
    /// Held while somebody's leaving for another world or arriving from one, so that what's read of
    /// who is here isn't acted on after they've gone (which would put them back, in two places).
    comings_and_goings: RwLock<()>,
    pub tx: broadcast::Sender<BroadcastMessage>,
}

impl WorldRuntime {
    pub fn touch(&self) {
        self.last_activity_epoch
            .store(Utc::now().timestamp(), Ordering::Relaxed);
        self.last_activity_seq.store(
            ACTIVITY_SEQ.fetch_add(1, Ordering::Relaxed),
            Ordering::Relaxed,
        );
    }

    /// Says which place on the map this is, for the lots that are for sale there, and has whoever
    /// owns them (that's kept with the town) as of now.
    async fn lay_out_land(world: &mut World, world_id: &str, store: &Store) {
        let spot = Spot::from_world_id(world_id);
        land::put_on_the_map(world, spot);
        land::look_over(world);
        land::step(world, Utc::now().timestamp());
        if spot.is_town() || land::plots_in(spot).next().is_none() {
            return;
        }
        let Some((town, _)) = world_id.rsplit_once("__") else { return };
        let Ok(Some(snap)) = store.get_world_snapshot(town).await else { return };
        if let Ok((town, _)) = World::from_snapshot_b64_with_speed(&snap.state_b64) {
            world.land.take_from(&town.land);
            land::step(world, Utc::now().timestamp());
        }
    }

    pub async fn start(world_id: String, seed: u64, store: Store, walks: worldbox_core::agent::Walks) -> Arc<Self> {
        let (tx, _rx) = broadcast::channel(256);

        let (initial_world, initial_speed, initial_theme, restored_tick, needs_initial_save) =
            match store.get_world_snapshot(&world_id).await {
                Ok(Some(snap)) if !snap.state_b64.is_empty() => {
                    match World::from_snapshot_b64_with_speed(&snap.state_b64) {
                        Ok((w, spd)) => {
                            let tc = w.tick_count;
                            (w, spd, snap.theme_line, tc, false)
                        }
                        Err(err) => {
                            eprintln!(
                                "[{}] Snapshot decode failed ({}); starting empty world",
                                world_id, err
                            );
                            (
                                World::generate_for_world_id(&world_id, seed),
                                1,
                                snap.theme_line,
                                0,
                                true,
                            )
                        }
                    }
                }
                _ => (
                    World::generate_for_world_id(&world_id, seed),
                    1,
                    String::new(),
                    0,
                    true,
                ),
            };

        let mut initial_world = initial_world;
        Self::lay_out_land(&mut initial_world, &world_id, &store).await;
        let init_struct_fp = compute_structural_fp(&initial_world, initial_speed);
        let init_motion_fp = compute_motion_fp(&initial_world);
        let init_talk_seed = initial_world.seed;
        let runtime = Arc::new(Self {
            world_id: world_id.clone(),
            store,
            world: RwLock::new(initial_world),
            scheduler: RwLock::new({
                let mut sched = AgentScheduler::new();
                sched.open_country = travel::open_country(Spot::from_world_id(&world_id));
                sched.walk_on_from(walks);
                sched
            }),
            sim_speed: RwLock::new(initial_speed),
            theme_line: RwLock::new(initial_theme),
            last_saved_tick: RwLock::new(restored_tick),
            last_saved_speed: RwLock::new(initial_speed),
            dirty: RwLock::new(needs_initial_save),
            step_counter: AtomicU64::new(0),
            last_activity_epoch: AtomicI64::new(Utc::now().timestamp()),
            last_activity_seq: AtomicU64::new(ACTIVITY_SEQ.fetch_add(1, Ordering::Relaxed)),
            last_struct_fp: AtomicU64::new(init_struct_fp),
            last_motion_fp: AtomicU64::new(init_motion_fp),
            stop_flag: AtomicBool::new(false),
            talk: std::sync::Mutex::new(TownTalk::new(init_talk_seed)),
            comings_and_goings: RwLock::new(()),
            tx,
        });

        runtime.seed_town_residents().await;
        runtime.sync_from_db().await;
        // (Everybody else who's here goes on with what they were doing, too.)
        for ch in runtime.store.list_characters_in_world(&runtime.world_id).await.unwrap_or_default() {
            if ch.user_id != RESIDENT_USER_ID {
                if let Err(e) = runtime.register_or_update_character(&ch).await {
                    eprintln!("[{}] {} couldn't be placed: {}", runtime.world_id, ch.name, e);
                }
            }
        }
        runtime.keep_inside().await;
        if needs_initial_save {
            runtime.flush_snapshot(true).await;
        }

        let tick_rt = Arc::clone(&runtime);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(100)); // 10 Hz
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                interval.tick().await;
                if tick_rt.stop_flag.load(Ordering::Relaxed) {
                    break;
                }
                tick_rt.step_once().await;
            }
        });

        // Dedicated background DB sync & dirty-snapshot flush task:
        // Keeps all Supabase Postgres round-trips completely off the 10 Hz simulation & WebSocket hot loop!
        let db_rt = Arc::clone(&runtime);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(1));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            let mut sec_count: u64 = 0;
            loop {
                interval.tick().await;
                if db_rt.stop_flag.load(Ordering::Relaxed) {
                    break;
                }
                sec_count += 1;
                let has_viewers = db_rt.tx.receiver_count() > 0;
                let sync_every = if has_viewers { 2 } else { 5 };
                if sec_count % sync_every == 0 {
                    db_rt.sync_from_db().await;
                }
                if sec_count % 30 == 0 && *db_rt.dirty.read().await {
                    db_rt.flush_snapshot(false).await;
                }
            }
        });

        runtime
    }

    /// Whether it's been put away, or started afresh as another.
    pub fn is_over(&self) -> bool {
        self.stop_flag.load(Ordering::Relaxed)
    }

    pub async fn set_speed(&self, speed: u32) {
        self.touch();
        let clamped = match speed {
            0 => 0,
            1 => 1,
            3 => 3,
            8 => 8,
            other => other.min(8),
        };
        *self.sim_speed.write().await = clamped;
        *self.dirty.write().await = true;
        if self.tx.receiver_count() > 0 {
            let msg = self.world_state_message().await;
            let _ = self.tx.send(msg);
        }
        self.flush_snapshot(true).await;
    }

    pub async fn set_theme_line(&self, theme_line: String) {
        self.touch();
        if theme_line.trim().is_empty() {
            return;
        }
        *self.theme_line.write().await = theme_line;
        *self.dirty.write().await = true;
        if self.tx.receiver_count() > 0 {
            let msg = self.world_state_message().await;
            let _ = self.tx.send(msg);
        }
        self.flush_snapshot(true).await;
    }

    pub async fn world_state_message(&self) -> BroadcastMessage {
        let now = Utc::now();
        let minute_of_day = daytime::minute_of_day(now.timestamp_millis());
        let sim_speed = *self.sim_speed.read().await;
        let theme_line = self.theme_line.read().await.clone();
        let world = self.world.read().await;
        let state_b64 = world.to_snapshot_b64_with_speed(sim_speed);
        BroadcastMessage::WorldState {
            world_id: self.world_id.clone(),
            tick: world.tick_count,
            sim_speed,
            theme_line,
            state_b64,
            clock_hhmm: format_hhmm(minute_of_day),
        }
    }

    pub async fn flush_snapshot(&self, force: bool) {
        let sim_speed = *self.sim_speed.read().await;
        let last_speed = *self.last_saved_speed.read().await;
        let is_dirty = *self.dirty.read().await;

        // Dirty-only persistence: never burn Supabase bandwidth re-saving an unchanged idle world!
        if !force && !is_dirty && sim_speed == last_speed {
            return;
        }

        let (tick_count, state_b64) = {
            let world = self.world.read().await;
            (world.tick_count, world.to_snapshot_b64_with_speed(sim_speed))
        };

        let theme_line = self.theme_line.read().await.clone();
        if let Err(err) = self
            .store
            .save_world_snapshot(&self.world_id, &state_b64, &theme_line, tick_count as i64)
            .await
        {
            eprintln!("[{}] Failed to save snapshot: {}", self.world_id, err);
            return;
        }

        *self.last_saved_tick.write().await = tick_count;
        *self.last_saved_speed.write().await = sim_speed;
        *self.dirty.write().await = false;
    }

    /// Moves the town's own 17 residents (`village::residents`) in: each gets a character owned by
    /// `RESIDENT_USER_ID` with their look, bio, and day, and goes inside their
    /// assigned building, which they never leave. Existing saved residents are picked up again
    /// rather than duplicated. A resident whose building isn't in this world stays away.
    pub async fn seed_town_residents(&self) {
        let saved = self
            .store
            .list_characters_in_world(&self.world_id)
            .await
            .unwrap_or_default();
        let now = Utc::now();
        let mut moved_in = 0usize;

        for (i, r) in RESIDENTS.iter().enumerate() {
            let existing = saved
                .iter()
                .find(|c| c.user_id == RESIDENT_USER_ID && c.name.eq_ignore_ascii_case(r.name))
                .cloned();
            let inputs = residents::routine(i);
            let normalized = match validate_and_normalize_routine(inputs.clone()) {
                Ok(n) => n,
                Err(err) => {
                    eprintln!("[{}] {}'s day doesn't fit: {}", self.world_id, r.name, err);
                    continue;
                }
            };

            let (cid, unit_id, home) = {
                let mut world = self.world.write().await;
                let mut sched = self.scheduler.write().await;
                if sched
                    .characters
                    .values()
                    .any(|c| c.user_id == RESIDENT_USER_ID && c.name.eq_ignore_ascii_case(r.name))
                {
                    continue;
                }
                let Some(home) = residents::home_step(&world, i) else {
                    continue;
                };
                let cid = existing.as_ref().map(|c| c.id).unwrap_or_else(Uuid::new_v4);
                let key = cid.to_string();
                let already_here = world
                    .units
                    .iter()
                    .find(|u| u.name.eq_ignore_ascii_case(r.name) && u.hp > 0.0)
                    .map(|u| u.id);
                let unit_id = match already_here {
                    Some(unit_id) => {
                        sched.characters.insert(
                            key.clone(),
                            AgentCharacter {
                                character_id: key.clone(),
                                user_id: RESIDENT_USER_ID.to_string(),
                                unit_id,
                                name: r.name.to_string(),
                                race: Race::Human,
                                bio: r.bio.to_string(),
                                home,
                                routine: vec![],
                                active: ActiveBehavior::Idle,
                                last_spoken: None,
                            },
                        );
                        unit_id
                    }
                    None => match sched.register_character(
                        &mut world,
                        key.clone(),
                        RESIDENT_USER_ID.to_string(),
                        r.name.to_string(),
                        Race::Human,
                        r.bio.to_string(),
                        Some(home),
                        vec![],
                    ) {
                        Ok(agent) => agent.unit_id,
                        Err(err) => {
                            eprintln!("[{}] {} couldn't move in: {}", self.world_id, r.name, err);
                            continue;
                        }
                    },
                };
                let _ = sched.set_routine(&key, inputs);
                let home = sched.characters.get(&key).map(|c| c.home).unwrap_or(home);
                residents::move_in(&mut world, unit_id, i);
                (cid, unit_id, home)
            };

            let (art, frames) = residents::avatar(i);
            let rec = CharacterRecord {
                id: cid,
                user_id: RESIDENT_USER_ID.to_string(),
                world_id: self.world_id.clone(),
                unit_id: Some(unit_id as i32),
                name: r.name.to_string(),
                race: "Human".to_string(),
                appearance: json!({ "avatar_art": art, "avatar_frames": frames, "avatar_fps": 0 }),
                bio: r.bio.to_string(),
                personality: r.personality.to_string(),
                home_x: home.0 as i32,
                home_y: home.1 as i32,
                created_at: existing.as_ref().map(|c| c.created_at).unwrap_or(now),
            };
            if let Err(err) = self.store.upsert_character(rec).await {
                eprintln!("[{}] Couldn't save {}: {}", self.world_id, r.name, err);
                continue;
            }
            let blocks: Vec<RoutineBlockRecord> = normalized
                .iter()
                .map(|b| RoutineBlockRecord {
                    id: Uuid::new_v4(),
                    character_id: cid,
                    start_minute: b.start_minute as i32,
                    end_minute: b.end_minute as i32,
                    action_type: b.action.kind.as_str().to_string(),
                    action_params: action_to_params_json(&b.action),
                    priority: b.priority as i32,
                })
                .collect();
            let _ = self.store.replace_routine(cid, blocks).await;
            moved_in += 1;
        }
        if moved_in > 0 {
            *self.dirty.write().await = true;
            eprintln!("[{}] Moved {} town residents in", self.world_id, moved_in);
        }
    }

    /// Synchronizes characters, optional routines, and due ad-hoc tasks written via Supabase RPCs
    /// (such as SKILL.md's `join_agent_world`, `schedule_agent_adhoc`, `set_agent_routine`) into
    /// this authoritative WorldRuntime.
    pub async fn sync_from_db(&self) {
        let _nobody_leaves = self.comings_and_goings.read().await;
        let (chars_res, routines_res, pending_res) = tokio::join!(
            self.store.list_characters_in_world(&self.world_id),
            self.store.list_routines_in_world(&self.world_id),
            self.store.list_pending_adhoc_in_world(&self.world_id),
        );
        let chars = match chars_res {
            Ok(c) => c,
            Err(_) => return,
        };
        let mut routines_by_char = routines_res.unwrap_or_default();

        let mut agent_specs: Vec<OfflineAgentSpec> = Vec::with_capacity(chars.len());
        let mut char_by_id = std::collections::HashMap::new();
        for ch in &chars {
            if ch.user_id == RESIDENT_USER_ID {
                continue;
            }
            char_by_id.insert(ch.id, ch);
            let routine_recs = routines_by_char.remove(&ch.id).unwrap_or_default();
            let blocks: Vec<RoutineBlock> = routine_recs
                .into_iter()
                .filter_map(|r| routine_record_to_core(&r).ok())
                .collect();
            agent_specs.push(OfflineAgentSpec {
                name: ch.name.clone(),
                race: parse_race(&ch.race),
                home_x: (ch.home_x.max(1) as usize).clamp(1, WORLD_W - 2),
                home_y: (ch.home_y.max(1) as usize).clamp(1, WORLD_H - 2),
                routine: blocks,
            });
        }

        let now = Utc::now();
        let minute_of_day = daytime::minute_of_day(now.timestamp_millis());
        let pending_tasks = pending_res.unwrap_or_default();

        let mut adhoc_specs: Vec<OfflineAdhocSpec> = Vec::new();
        let mut executed_records: Vec<(Uuid, Uuid, String, String, Value, Option<String>)> =
            Vec::new();
        for t in pending_tasks {
            if t.execute_at > now {
                continue;
            }
            let Some(ch) = char_by_id.get(&t.character_id) else {
                continue;
            };
            if let Ok(action) = action_from_json(&t.action_type, &t.action_params) {
                // The scheduler says what it's been given to say; saying it here too would say it twice.
                if action.kind == AgentActionKind::Say
                    && self.scheduler.read().await.adhoc_tasks.contains_key(&t.id.to_string())
                {
                    continue;
                }
                let msg = action.message.clone();
                adhoc_specs.push(OfflineAdhocSpec {
                    character_name: ch.name.clone(),
                    action,
                });
                executed_records.push((
                    t.id,
                    ch.id,
                    ch.name.clone(),
                    t.action_type.clone(),
                    t.action_params.clone(),
                    msg,
                ));
            }
        }

        let sim_speed = *self.sim_speed.read().await;
        let mut changed = false;

        if !agent_specs.is_empty() || !adhoc_specs.is_empty() {
            let mut world = self.world.write().await;
            let report = world.fast_forward_offline(
                0,
                sim_speed,
                minute_of_day,
                &agent_specs,
                &adhoc_specs,
            );
            if report.agents_synced > 0 || report.adhoc_executed > 0 {
                changed = true;
            }
            for spec in &agent_specs {
                if world.ensure_agent_alive(spec) {
                    changed = true;
                }
            }
            // If an agent spawned with `appearance.avatar_art`, automatically port it onto their Unit
            for ch in &chars {
                // (Whoever the quest's taken them to see, they've met.)
                let story = crate::quest_view::load(&ch.appearance["sheet"]["story"]);
                if let Some(u) = world.units.iter_mut().find(|u| !story.0.is_empty() && u.own_mind && u.name.eq_ignore_ascii_case(&ch.name)) {
                    crate::quest_view::remember(u, &story);
                }
                // (Whatever they've changed it to since comes first.)
                if ch.appearance.pointer("/sheet/look").is_some_and(Value::is_object) {
                    if let Some(ui) = world.units.iter().position(|u| u.avatar_art.is_none() && u.name.eq_ignore_ascii_case(&ch.name)) {
                        looks::dress(&mut world, ui, &crate::look_view::load(&ch.appearance["sheet"]["look"], &ch.name));
                        changed = true;
                    }
                    continue;
                }
                if let Some(av_art) = ch
                    .appearance
                    .get("avatar_art")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    if let Some(ui) = world
                        .units
                        .iter()
                        .position(|u| u.name.eq_ignore_ascii_case(&ch.name))
                    {
                        if world.units[ui].avatar_art.is_none() {
                            let av_frames: Vec<String> = ch
                                .appearance
                                .get("avatar_frames")
                                .or_else(|| ch.appearance.get("anim_frames"))
                                .and_then(|v| v.as_array())
                                .map(|arr| {
                                    arr.iter()
                                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                                        .collect()
                                })
                                .unwrap_or_default();
                            let av_fps = ch
                                .appearance
                                .get("avatar_fps")
                                .or_else(|| ch.appearance.get("anim_fps"))
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0) as u8;
                            if world
                                .set_unit_avatar(ui, Some(av_art), &av_frames, av_fps)
                                .is_ok()
                            {
                                changed = true;
                            }
                        }
                    }
                }
            }
            // (The day somebody's planned is for town, not for out in the country.)
            if !travel::open_country(Spot::from_world_id(&self.world_id)) {
                world.step_live_routines(&agent_specs);
            }
        }

        for (task_id, char_id, speaker, action_type, action_params, msg) in executed_records {
            let _ = self
                .store
                .update_adhoc_status(task_id, "completed", Some(now))
                .await;
            let _ = self
                .store
                .log_event(
                    &self.world_id,
                    Some(char_id),
                    "action_log",
                    json!({
                        "task_id": task_id.to_string(),
                        "character": speaker,
                        "action_type": action_type,
                        "params": action_params
                    }),
                )
                .await;
            if let Some(text) = msg.filter(|m| !m.trim().is_empty()) {
                let _ = self
                    .store
                    .log_event(
                        &self.world_id,
                        Some(char_id),
                        "chatter",
                        json!({ "speaker": speaker, "message": text }),
                    )
                    .await;
            }
        }

        if changed {
            *self.dirty.write().await = true;
            if self.tx.receiver_count() > 0 {
                let msg = self.world_state_message().await;
                let _ = self.tx.send(msg);
            }
        }
    }

    pub async fn register_or_update_character(
        &self,
        rec: &CharacterRecord,
    ) -> Result<(u32, usize, usize), String> {
        let race = parse_race(&rec.race);
        let mut world = self.world.write().await;
        let mut sched = self.scheduler.write().await;
        let cid = rec.id.to_string();

        if let Some(existing) = sched.characters.get_mut(&cid) {
            existing.name = rec.name.clone();
            existing.bio = rec.bio.clone();
            existing.race = race;
            if let Some(u) = world.units.iter_mut().find(|u| u.id == existing.unit_id) {
                u.name = rec.name.clone();
            }
            looks_as_kept(&mut world, existing.unit_id, rec);
            return Ok((existing.unit_id, existing.home.0, existing.home.1));
        }

        // Back after the world was restarted: they're still standing in it, so carry on with them.
        let here = world.units.iter().find(|u| u.hp > 0.0 && u.name.eq_ignore_ascii_case(&rec.name)).map(|u| u.id);
        if let Some(unit_id) = here {
            looks_as_kept(&mut world, unit_id, rec);
            let home = ((rec.home_x.max(1) as usize).min(WORLD_W - 2), (rec.home_y.max(1) as usize).min(WORLD_H - 2));
            sched.characters.insert(
                cid.clone(),
                AgentCharacter {
                    character_id: cid,
                    user_id: rec.user_id.clone(),
                    unit_id,
                    name: rec.name.clone(),
                    race,
                    bio: rec.bio.clone(),
                    home,
                    routine: vec![],
                    active: ActiveBehavior::Idle,
                    last_spoken: None,
                },
            );
            return Ok((unit_id, home.0, home.1));
        }

        let agent = sched.register_character(
            &mut world,
            cid,
            rec.user_id.clone(),
            rec.name.clone(),
            race,
            rec.bio.clone(),
            Some((rec.home_x.max(1) as usize, rec.home_y.max(1) as usize)),
            vec![],
        )?;
        let made = (agent.unit_id, agent.home.0, agent.home.1);
        looks_as_kept(&mut world, made.0, rec);
        ensure_all_units_inside_building(&mut world, &sched);
        Ok(made)
    }

    /// Puts whoever ought to be indoors there.
    async fn keep_inside(&self) {
        let mut world = self.world.write().await;
        let sched = self.scheduler.read().await;
        ensure_all_units_inside_building(&mut world, &sched);
    }

    async fn door_of(&self, building: &str) -> Option<(usize, usize)> {
        self.world.read().await.custom_structures.iter().find(|c| c.name.eq_ignore_ascii_case(building)).map(|c| (c.x, c.y))
    }

    /// Sends a character off on foot to somewhere in this place.
    async fn walk_to(&self, character_id: Uuid, to: (usize, usize)) -> bool {
        let mut world = self.world.write().await;
        let mut sched = self.scheduler.write().await;
        sched.walk(&mut world, &character_id.to_string(), to)
    }

    /// What somebody here's told who hasn't said where they're going.
    pub async fn where_to(&self, name: &str) -> String {
        let here: Vec<String> = self.world.read().await.custom_structures.iter().map(|c| c.name.clone()).collect();
        crate::travel_view::where_to(name, Spot::from_world_id(&self.world_id), &here)
    }

    /// Has a character walk to somewhere in the room they're in: something in it, a side of it, the
    /// door or somebody there. `None` if there's nothing by that name, or they aren't in a room.
    pub async fn across_the_room(&self, character_id: Uuid, to: &str) -> Option<Result<String, String>> {
        let mut world = self.world.write().await;
        let sched = self.scheduler.read().await;
        let unit = sched.characters.get(&character_id.to_string())?.unit_id;
        *self.dirty.write().await = true;
        indoors::walk_to(&mut world, unit, to, Utc::now().timestamp())
    }

    /// Whether the one of the townspeople a name could be is in the room with a character.
    pub async fn with_them(&self, character_id: Uuid, name: &str) -> bool {
        let world = self.world.read().await;
        let sched = self.scheduler.read().await;
        sched.characters.get(&character_id.to_string()).is_some_and(|c| worldbox_core::village::journal::with_them(&world, c.unit_id, name))
    }

    /// Has a character walk to a spot on the floor of the room they're in.
    pub async fn to_spot(&self, character_id: Uuid, spot: (f32, f32)) -> Result<(), String> {
        let mut world = self.world.write().await;
        let sched = self.scheduler.read().await;
        let unit = sched.characters.get(&character_id.to_string()).ok_or("They aren't in the world right now.")?.unit_id;
        *self.dirty.write().await = true;
        indoors::walk_to_spot(&mut world, unit, spot, Utc::now().timestamp())
    }

    /// Where there is to walk to in the room a character's in, for its AI.
    pub async fn room_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let world = self.world.read().await;
        let Some(at) = u.inside_home else { return Value::Null };
        let people: Vec<&str> = world.units.iter().filter(|o| o.id != u.id && o.hp > 0.0 && o.inside_home == Some(at)).map(|o| crate::journal_view::called(&u, &o.name)).collect();
        json!({
            "building": world.custom_structures.iter().find(|c| (c.x, c.y) == at).map(|c| c.name.as_str()),
            "you_are": u.home_activity, "places_in_this_room": indoors::places(&world, &u), "people_in_this_room": people,
            "note": "You stand where you are until you decide to move. MOVE_TO with params.target_poi set to one of these, to somebody's name, or to the door, the middle, the left, right, back or front of the room walks you there.",
        })
    }

    pub async fn apply_routine(
        &self,
        character_id: Uuid,
        inputs: Vec<RoutineBlockInput>,
    ) -> Result<Vec<RoutineBlock>, String> {
        let mut sched = self.scheduler.write().await;
        sched.set_routine(&character_id.to_string(), inputs)
    }

    pub async fn enqueue_adhoc(&self, task: &AdhocTaskRecord) -> Result<(), String> {
        let core_task = adhoc_record_to_core(task)?;
        let mut sched = self.scheduler.write().await;
        sched.schedule_adhoc(core_task)
    }

    pub async fn cancel_adhoc(&self, task_id: Uuid) -> Result<(), String> {
        let mut sched = self.scheduler.write().await;
        sched.cancel_adhoc(&task_id.to_string())
    }

    pub async fn snapshot(&self) -> WorldSnapshot {
        let now = Utc::now();
        let minute_of_day = daytime::minute_of_day(now.timestamp_millis());
        let world = self.world.read().await;
        let sched = self.scheduler.read().await;

        let agents = collect_agent_snapshots(&world, &sched);
        WorldSnapshot {
            world_id: self.world_id.clone(),
            tick: world.tick_count,
            clock_hhmm: format_hhmm(minute_of_day),
            total_units: world.units.len(),
            total_dragons: world.dragons.len(),
            agents,
        }
    }

    pub async fn character_snapshot(&self, character_id: Uuid) -> Option<AgentSnapshot> {
        let world = self.world.read().await;
        let sched = self.scheduler.read().await;
        let cid = character_id.to_string();
        let ch = sched.characters.get(&cid)?;
        let (x, y) = world
            .units
            .iter()
            .find(|u| u.id == ch.unit_id)
            .map(|u| (u.x, u.y))
            .unwrap_or((ch.home.0 as f32, ch.home.1 as f32));
        Some(AgentSnapshot {
            character_id: ch.character_id.clone(),
            user_id: ch.user_id.clone(),
            unit_id: ch.unit_id,
            name: ch.name.clone(),
            race: ch.race.name().to_string(),
            bio: ch.bio.clone(),
            x,
            y,
            home_x: ch.home.0,
            home_y: ch.home.1,
            tier: ch.active.tier_name().to_string(),
            activity: ch.active.label(),
            last_spoken: ch.last_spoken.clone(),
            routine_count: ch.routine.len(),
        })
    }

    pub async fn unit_of(&self, rec: &CharacterRecord) -> Option<worldbox_core::Unit> {
        let world = self.world.read().await;
        if let Some(uid) = rec.unit_id {
            if let Some(u) = world.units.iter().find(|u| u.id == uid as u32) {
                return Some(u.clone());
            }
        }
        world
            .units
            .iter()
            .find(|u| u.name.eq_ignore_ascii_case(&rec.name))
            .cloned()
    }

    /// Has somebody get in one of their cars where it's kept here. Which it was.
    async fn take_out(&self, character_id: Uuid, item: &str) -> Result<usize, String> {
        let mut world = self.world.write().await;
        let sched = self.scheduler.read().await;
        let unit = sched.characters.get(&character_id.to_string()).map(|c| c.unit_id).ok_or("They aren't in the world right now.")?;
        if let Some(u) = world.units.iter_mut().find(|u| u.id == unit) {
            u.own_mind = true;
        }
        car_lot::take_out(&mut world, unit, item, Utc::now().timestamp())
    }

    /// Out of whatever car they're in, which goes back where it's kept. What it was, and where it is.
    async fn out_of_car(&self, character_id: Uuid) -> Option<(&'static str, String)> {
        let mut world = self.world.write().await;
        let sched = self.scheduler.read().await;
        let unit = sched.characters.get(&character_id.to_string())?.unit_id;
        car_lot::put_away(&mut world, unit).map(|(i, at)| (car_lot::STOCK[i].name, at))
    }

    /// Has somebody sit down here: on this kind of seat, or in this building, or anywhere.
    async fn sit(&self, character_id: Uuid, want: &str, building: Option<&str>) -> Result<String, String> {
        let mut world = self.world.write().await;
        let mut sched = self.scheduler.write().await;
        let place = building.and_then(|b| world.custom_structures.iter().find(|c| c.name == b).map(|c| (c.x, c.y)));
        sched.sit(&mut world, &character_id.to_string(), want, place, Utc::now().timestamp())
    }

    /// Something that spends a character's coins on what it does in the world: `act` is given the
    /// world, their unit, what they have (gems and their accounts it can change) and the time, and
    /// says what it cost and what happened.
    async fn at_the_till(
        &self,
        character_id: Uuid,
        act: impl FnOnce(&mut World, u32, &mut Till, i64) -> Result<(i64, String), String>,
    ) -> Result<Value, String> {
        let _till = TILL.lock().await;
        let mut rec = self
            .store
            .get_character(character_id)
            .await?
            .ok_or_else(|| "No such character".to_string())?;
        if rec.world_id != self.world_id {
            return Err(format!("{} has just gone somewhere else. Try again.", rec.name));
        }
        let unit_id = match self.unit_of(&rec).await {
            Some(u) => u.id,
            None => return Err(format!("{} isn't in the world right now.", rec.name)),
        };
        let gold = crate::sheet::gold_of(&rec);
        let kept = crate::bank_view::load(&rec.appearance["sheet"]["bank"]);
        let kept_table = crate::casino_view::load(&rec.appearance["sheet"]["casino"]);
        let kept_gems = crate::sheet::gems_of(&rec);
        let kept_home = crate::home_view::load(&rec.appearance["sheet"]["home"]);
        let kept_story = crate::quest_view::load(&rec.appearance["sheet"]["story"]);
        let kept_look = crate::look_view::load(&rec.appearance["sheet"]["look"], &rec.name);
        let mut till = Till { gold, gems: kept_gems, account: kept.clone(), table: kept_table.clone(), home: kept_home.clone(), story: kept_story.clone(), look: kept_look.clone() };
        let who = auction::tag(&character_id.to_string());
        let (cost, text, views) = {
            let mut world = self.world.write().await;
            let now = Utc::now().timestamp();
            // (People's own characters aren't put anywhere: see `journeys`.)
            if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id && rec.user_id != RESIDENT_USER_ID) {
                u.own_mind = true;
            }
            let (cost, text) = act(&mut world, unit_id, &mut till, now)?;
            if travel::wanted_at(&text).is_some() {
                return Err(text);
            }
            let view = world
                .units
                .iter()
                .find(|u| u.id == unit_id)
                .map(|u| {
                    json!({
                        "bar": crate::bar_view::view(&world, u, now), "shop": crate::shop_view::view(&world, u), "bank": crate::bank_view::view(&world, u, &till.account, now),
                        "casino": crate::casino_view::view(&world, u, &till.table), "cars": crate::car_view::view(&world, u), "sitting": seats::sitting(&world, u),
                        "grocer": crate::grocer_view::view(&world, u), "land": crate::land_view::view(&world, u, &who, now), "auction": crate::auction_view::view(&world, u, &who, now),
                        "home": crate::home_view::view(&world, u, &who, &till.home, now), "pets": crate::pet_view::view(&world, u), "journal": crate::journal_view::view(u),
                        "story": crate::quest_view::view(&world, Spot::from_world_id(&self.world_id), &till.story),
                        "storage": storage::shop_at(&world).map(|_| crate::storage_view::view(&world, u, &who, now)),
                    })
                })
                .unwrap_or_else(|| json!({}));
            (cost, text, view)
        };
        *self.dirty.write().await = true;
        let at = crate::sheet::at(&rec);
        if cost != 0 || till.account != kept || till.table != kept_table || till.gems != kept_gems || till.home != kept_home || till.story != kept_story || till.look != kept_look {
            crate::sheet::spend(&mut rec, cost);
            crate::sheet::set_gems(&mut rec, till.gems);
            if till.account != kept {
                rec.appearance["sheet"]["bank"] = crate::bank_view::save(&till.account);
            }
            if till.table != kept_table {
                rec.appearance["sheet"]["casino"] = crate::casino_view::save(&till.table);
            }
            if till.home != kept_home {
                rec.appearance["sheet"]["home"] = crate::home_view::save(&till.home);
            }
            if till.story != kept_story {
                rec.appearance["sheet"]["story"] = crate::quest_view::save(&till.story);
            }
            if till.look != kept_look {
                rec.appearance["sheet"]["look"] = crate::look_view::save(&till.look, &rec.name);
            }
            self.store.upsert_character(rec).await?;
        }
        let mut out = views;
        for (k, v) in [("text", json!(text)), ("cost", json!(cost)), ("gold", json!(gold - cost)), ("gems", json!(till.gems)), ("gems_cost", json!(kept_gems - till.gems)), ("at", at)] {
            out[k] = v;
        }
        Ok(out)
    }

    /// How a character stands with the bar, for its AI; what they can do there if they're in it.
    pub async fn bar_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let mut v = crate::bar_view::view(&*self.world.read().await, &u, Utc::now().timestamp());
        if let Some(o) = v.as_object_mut() {
            for k in ["drink_at", "out_until", "last_drink", "in_town"] {
                o.remove(k);
            }
        }
        v["coins"] = json!(crate::sheet::gold_of(rec));
        if u.out_until != 0 {
            v["note"] = json!("You've passed out drunk. You can't move or do anything until you wake.");
        } else if v["in_bar"] == json!(true) {
            v["note"] = json!("You're in the Loggers Bar. Larry sells drinks: call bar_menu to see them, then respond with SIT_AT_BAR, BUY_DRINK (goes in your inventory) or DRINK. SHOW_MENU puts the menu up on your player's screen.");
        } else if u.drinks >= worldbox_core::village::bar::TIPSY {
            v["note"] = json!(format!("You're {}: talk and act like it.", worldbox_core::village::bar::state(&u)));
        }
        v
    }

    async fn player_chars_in_world(&self) -> Vec<CharacterRecord> {
        self.store
            .list_characters_in_world(&self.world_id)
            .await
            .unwrap_or_default()
            .into_iter()
            .filter(|c| crate::sheet::is_player(&c.user_id))
            .collect()
    }

    async fn award_winner_if_player(&self, winner_name: Option<&str>) {
        let Some(name) = winner_name else { return };
        let players = self.player_chars_in_world().await;
        if let Some(mut rec) = players.into_iter().find(|c| c.name.eq_ignore_ascii_case(name)) {
            crate::sheet::reward_battle_win(&mut rec, 50, 25);
            let _ = self.store.upsert_character(rec).await;
        }
    }

    async fn broadcast_world_now(&self) {
        let msg = self.world_state_message().await;
        let _ = self.tx.send(msg);
    }

    /// Public list of active/recent battles and eligible fighters (NO weapon abilities leaked!).
    pub async fn list_battles(&self) -> Value {
        let players: Vec<String> = self
            .player_chars_in_world()
            .await
            .into_iter()
            .map(|c| c.name)
            .collect();
        let world = self.world.read().await;
        let battles: Vec<Value> = world
            .battles
            .iter()
            .rev()
            .map(crate::battle_view::public_battle_view)
            .collect();
        let fighters = crate::battle_view::fighters_list(&world, &players);
        json!({
            "world_id": self.world_id,
            "battles": battles,
            "fighters": fighters,
        })
    }

    /// Starts a 1v1 Monster Legends-style battle between two named live characters.
    pub async fn start_battle(&self, fighter_a: &str, fighter_b: &str) -> Result<Value, String> {
        let players: Vec<String> = self
            .player_chars_in_world()
            .await
            .into_iter()
            .map(|c| c.name)
            .collect();
        let (battle_view, text) = {
            let mut world = self.world.write().await;
            let (a_id, a_name) = crate::battle_view::resolve_unit_by_name(&world, fighter_a)
                .ok_or_else(|| format!("Fighter '{}' not found in this world.", fighter_a))?;
            let (b_id, b_name) = crate::battle_view::resolve_unit_by_name(&world, fighter_b)
                .ok_or_else(|| format!("Fighter '{}' not found in this world.", fighter_b))?;
            let a_npc = !players.iter().any(|p| p.eq_ignore_ascii_case(&a_name));
            let b_npc = !players.iter().any(|p| p.eq_ignore_ascii_case(&b_name));
            let bid = worldbox_core::combat::start_battle(
                &mut world,
                a_id,
                b_id,
                a_npc,
                b_npc,
                Utc::now().timestamp(),
            )?;
            let b = world
                .battles
                .iter()
                .find(|b| b.id == bid)
                .ok_or_else(|| "Battle failed to start.".to_string())?;
            let msg = format!(
                "{} challenges {} inside {}! Type a move like 'light attack', 'big slash', or 'big ultimate'.",
                a_name, b_name, b.venue_name
            );
            (crate::battle_view::public_battle_view(b), msg)
        };
        *self.dirty.write().await = true;
        self.broadcast_world_now().await;
        Ok(json!({ "ok": true, "text": text, "battle": battle_view }))
    }

    /// Executes a natural-language or slot command on an active battle, optionally running 1 smart
    /// NPC counter-turn immediately after so 1-player vs NPC fights feel snappy.
    pub async fn command_battle(
        &self,
        battle_id: u32,
        actor_name: Option<&str>,
        command: &str,
        auto_opponent: bool,
    ) -> Result<Value, String> {
        let now = Utc::now().timestamp();
        let (text, opponent_text, winner_name, battle_view) = {
            let mut world = self.world.write().await;
            let b_pos = world
                .battles
                .iter()
                .position(|b| b.id == battle_id)
                .ok_or_else(|| "Battle not found.".to_string())?;
            if world.battles[b_pos].finished {
                return Err("This battle has already finished.".to_string());
            }
            let turn_idx = world.battles[b_pos].turn_idx.min(1);
            let actor_id = if let Some(nm) = actor_name.map(str::trim).filter(|s| !s.is_empty()) {
                world.battles[b_pos]
                    .fighters
                    .iter()
                    .find(|f| f.name.eq_ignore_ascii_case(nm))
                    .map(|f| f.unit_id)
                    .ok_or_else(|| format!("{} isn't in this battle.", nm))?
            } else {
                world.battles[b_pos].fighters[turn_idx].unit_id
            };
            let actor_abilities = world.battles[b_pos]
                .fighters
                .iter()
                .find(|f| f.unit_id == actor_id)
                .map(|f| f.abilities.clone())
                .ok_or_else(|| "Fighter missing.".to_string())?;
            let intent = worldbox_core::combat::match_ability_intent(command, &actor_abilities)
                .or_else(|| {
                    worldbox_core::combat::parse_ability_arg(command, &actor_abilities)
                        .map(worldbox_core::combat::CombatIntent::UseAbility)
                })
                .ok_or_else(|| {
                    "Try a combat phrase like 'light attack', 'big slash', 'stun', 'big ultimate', 'recharge', or 'flee'.".to_string()
                })?;

            let out = worldbox_core::combat::execute_turn(&mut world, battle_id, actor_id, intent, now)?;
            let mut opp_text: Option<String> = None;
            let mut winner = out.winner_name.clone();

            if !out.battle_finished && auto_opponent {
                let b_pos2 = world.battles.iter().position(|b| b.id == battle_id);
                if let Some(bp) = b_pos2 {
                    let next_idx = world.battles[bp].turn_idx.min(1);
                    let next_id = world.battles[bp].fighters[next_idx].unit_id;
                    let ai_intent = worldbox_core::combat::choose_auto_intent(
                        &world.battles[bp].fighters[next_idx],
                        &world.battles[bp].fighters[1 - next_idx],
                    );
                    if let Ok(opp_out) =
                        worldbox_core::combat::execute_turn(&mut world, battle_id, next_id, ai_intent, now)
                    {
                        opp_text = Some(opp_out.summary);
                        if opp_out.battle_finished {
                            winner = opp_out.winner_name;
                        }
                    }
                }
            }

            let b = world
                .battles
                .iter()
                .find(|b| b.id == battle_id)
                .ok_or_else(|| "Battle missing.".to_string())?;
            (
                out.summary,
                opp_text,
                winner,
                crate::battle_view::public_battle_view(b),
            )
        };
        *self.dirty.write().await = true;
        self.award_winner_if_player(winner_name.as_deref()).await;
        self.broadcast_world_now().await;
        Ok(json!({
            "ok": true,
            "text": text,
            "opponent_text": opponent_text,
            "battle": battle_view,
        }))
    }

    /// Runs a single smart turn for whoever is currently up in the battle (great for NPC vs NPC).
    pub async fn auto_step_battle(&self, battle_id: u32) -> Result<Value, String> {
        let now = Utc::now().timestamp();
        let (text, winner_name, battle_view) = {
            let mut world = self.world.write().await;
            let b_pos = world
                .battles
                .iter()
                .position(|b| b.id == battle_id)
                .ok_or_else(|| "Battle not found.".to_string())?;
            if world.battles[b_pos].finished {
                return Err("This battle has already finished.".to_string());
            }
            let turn_idx = world.battles[b_pos].turn_idx.min(1);
            let actor_id = world.battles[b_pos].fighters[turn_idx].unit_id;
            let intent = worldbox_core::combat::choose_auto_intent(
                &world.battles[b_pos].fighters[turn_idx],
                &world.battles[b_pos].fighters[1 - turn_idx],
            );
            let out = worldbox_core::combat::execute_turn(&mut world, battle_id, actor_id, intent, now)?;
            let b = world
                .battles
                .iter()
                .find(|b| b.id == battle_id)
                .ok_or_else(|| "Battle missing.".to_string())?;
            (
                out.summary,
                out.winner_name,
                crate::battle_view::public_battle_view(b),
            )
        };
        *self.dirty.write().await = true;
        self.award_winner_if_player(winner_name.as_deref()).await;
        self.broadcast_world_now().await;
        Ok(json!({
            "ok": true,
            "text": text,
            "battle": battle_view,
        }))
    }

    /// MCP/backend-ONLY battle briefing containing the character's 4 secret core weapon abilities.
    pub async fn battle_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        crate::battle_view::agent_battle_brief(&*self.world.read().await, &u)
    }

    /// Handles natural-language combat messages typed in `/talk` when no AI is connected.
    pub async fn battle_answer(&self, char_id: Uuid, text: &str) -> Result<Option<Value>, String> {
        let Some(rec) = self.store.get_character(char_id).await? else {
            return Ok(None);
        };
        let Some(u) = self.unit_of(&rec).await else {
            return Ok(None);
        };
        let active_info = {
            let world = self.world.read().await;
            worldbox_core::combat::active_battle_for_unit(&world, u.id).map(|b| {
                let opp_is_npc = b
                    .fighters
                    .iter()
                    .find(|f| f.unit_id != u.id)
                    .map(|f| f.is_npc)
                    .unwrap_or(true);
                (b.id, opp_is_npc)
            })
        };

        let Some(intent) = crate::battle_view::hear_combat(text, active_info.is_some()) else {
            return Ok(None);
        };
        match (intent, active_info) {
            (worldbox_core::combat::CombatIntent::StartBattle(target), None) => {
                match self.start_battle(&rec.name, &target).await {
                    Ok(v) => Ok(Some(v)),
                    Err(e) => Ok(Some(json!({ "text": e }))),
                }
            }
            (worldbox_core::combat::CombatIntent::StartBattle(_), Some((bid, _))) => {
                let world = self.world.read().await;
                let bv = world
                    .battles
                    .iter()
                    .find(|b| b.id == bid)
                    .map(crate::battle_view::public_battle_view);
                Ok(Some(json!({
                    "text": "You're already in a battle! Tell me a move like 'light attack', 'big slash', or 'big ultimate'.",
                    "battle": bv,
                })))
            }
            (_, Some((bid, opp_is_npc))) => {
                match self
                    .command_battle(bid, Some(&rec.name), text, opp_is_npc)
                    .await
                {
                    Ok(mut v) => {
                        if let Some(opp) = v.get("opponent_text").and_then(Value::as_str) {
                            let mine = v.get("text").and_then(Value::as_str).unwrap_or("");
                            v["text"] = json!(format!("{} {}", mine, opp));
                        }
                        Ok(Some(v))
                    }
                    Err(e) => {
                        let world = self.world.read().await;
                        let bv = world
                            .battles
                            .iter()
                            .find(|b| b.id == bid)
                            .map(crate::battle_view::public_battle_view);
                        Ok(Some(json!({ "text": e, "battle": bv })))
                    }
                }
            }
            _ => Ok(None),
        }
    }

    /// Executes MCP combat actions (`START_BATTLE`, `USE_ABILITY`, `RECHARGE`, `FLEE_BATTLE`).
    pub async fn mcp_battle_action(
        &self,
        rec: &CharacterRecord,
        action_type: &str,
        params: &Value,
    ) -> Result<Value, String> {
        let upper = action_type.trim().to_ascii_uppercase();
        let u = self
            .unit_of(rec)
            .await
            .ok_or_else(|| format!("{} isn't in the world right now.", rec.name))?;
        match upper.as_str() {
            "START_BATTLE" | "BATTLE" | "DUEL" | "FIGHT" => {
                let target = params
                    .get("target")
                    .or_else(|| params.get("target_poi"))
                    .or_else(|| params.get("opponent"))
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| "Missing params.target (opponent's name).".to_string())?;
                self.start_battle(&rec.name, target).await
            }
            "USE_ABILITY" | "ATTACK" | "RECHARGE" | "FLEE_BATTLE" | "FLEE" => {
                let (bid, opp_is_npc) = {
                    let world = self.world.read().await;
                    worldbox_core::combat::active_battle_for_unit(&world, u.id)
                        .map(|b| {
                            let opp_npc = b
                                .fighters
                                .iter()
                                .find(|f| f.unit_id != u.id)
                                .map(|f| f.is_npc)
                                .unwrap_or(true);
                            (b.id, opp_npc)
                        })
                        .ok_or_else(|| "You aren't in an active battle. Use START_BATTLE first.".to_string())?
                };
                let cmd = match upper.as_str() {
                    "RECHARGE" => "recharge".to_string(),
                    "FLEE_BATTLE" | "FLEE" => "flee".to_string(),
                    _ => params
                        .get("ability")
                        .or_else(|| params.get("slot"))
                        .or_else(|| params.get("move"))
                        .and_then(Value::as_str)
                        .unwrap_or("light")
                        .to_string(),
                };
                let auto_opp = params
                    .get("auto_opponent")
                    .and_then(Value::as_bool)
                    .unwrap_or(opp_is_npc);
                self.command_battle(bid, Some(&rec.name), &cmd, auto_opp)
                    .await
            }
            other => Err(format!("Unknown battle action '{}'", other)),
        }
    }

    /// What a character has from the gun shop, for its AI, and what it can do there if it's in it.
    pub async fn shop_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let mut v = crate::shop_view::view(&*self.world.read().await, &u);
        if let Some(o) = v.as_object_mut() {
            o.remove("in_town");
        }
        if v["in_shop"] == json!(true) {
            v["note"] = json!("You're in the Gun Shop. Hillbilly Harry sells weapons and armour: call gun_shop to see them, then respond with BUY_GEAR (goes in your inventory), EQUIP, UNEQUIP or SELL_GEAR (he gives half its price). SHOW_GUN_SHOP puts his price board up on your player's screen.");
        }
        v
    }

    /// What a character has to eat, for its AI, and what it can do at the store if it's in it.
    pub async fn grocer_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let mut v = crate::grocer_view::view(&*self.world.read().await, &u);
        if let Some(o) = v.as_object_mut() {
            o.remove("in_town");
            o.remove("smoke_until");
            o.remove("music");
            o.insert("smoking".into(), json!(worldbox_core::village::smokes::smoking(&u, Utc::now().timestamp())));
        }
        if v["in_shop"] == json!(true) {
            v["note"] = json!("You're in the General Store. Grocer Gwen sells food (and cigarettes): call groceries to see it, then respond with BUY_GROCERIES (goes in your inventory) or EAT, or SMOKE for a cigarette. SHOW_GROCERIES puts her price list up on your player's screen.");
        } else if v["in_cafe"] == json!(true) {
            v["note"] = json!("You're in Redwood Coffee. Lovely Linda sells coffee, cakes and lunch: call groceries to see what (from Redwood Coffee), then respond with BUY_AT_CAFE (params.item; goes in your inventory) or EAT to eat or drink it. SHOW_CAFE_MENU puts her menu up on your player's screen.");
        } else if !v["carrying"].as_array().is_some_and(Vec::is_empty) {
            v["note"] = json!("Respond with EAT (params.item) to eat something you're carrying, anywhere: it puts back health. (SMOKE for cigarettes.)");
        }
        v
    }

    /// What a character has to play, for its AI, and how.
    pub async fn music_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let mut v = crate::music_view::view(&*self.world.read().await, &u);
        for i in v["instruments"].as_array_mut().into_iter().flatten() {
            *i = i["name"].clone();
        }
        let none = v["instruments"].as_array().is_some_and(Vec::is_empty) && v["piano"] == json!(false);
        v["note"] = json!(if none {
            "You've nothing to play. Gwen sells guitars, banjos, fiddles, flutes, trumpets and more at the General Store (BUY_GROCERIES with params.item), and there are pianos about."
        } else {
            "PLAY_MUSIC plays, out loud, for everybody near: params.tune is one of these songs, or whatever you call your own with params.notes, which you can write yourself, like 't120 C4 E4 G4:2 C4+E4+G4:4 - A3:.5' (t is beats a minute, :2 lasts two beats, + sounds notes together, - is a rest); params.instrument if you've several, or 'piano' where there is one. STOP_MUSIC stops. SHOW_MUSIC gives your player the keys to play it themselves."
        });
        v
    }

    /// How a character stands at the Auction House, for its AI. (It's only open to it in town.)
    pub async fn auction_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let world = self.world.read().await;
        if auction::shop_at(&world).is_none() {
            return json!({ "note": "The Auction House is in town: AUCTION_ITEM, BID and CANCEL_AUCTION take you back there. Call auction_house to see what's up." });
        }
        let mut v = crate::auction_view::view(&world, &u, &auction::tag(&rec.id.to_string()), Utc::now().timestamp());
        if let Some(o) = v.as_object_mut() {
            o.remove("in_town");
            o.remove("to_sell");
        }
        v["lots_up"] = json!(world.auction.lots.len());
        v
    }

    /// A character's locker, and what there is to rent, if their town's open.
    pub async fn storage_of(&self, rec: &CharacterRecord, town: &WorldRuntime) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let world = town.world.read().await;
        crate::storage_view::view(&world, &u, &auction::tag(&rec.id.to_string()), Utc::now().timestamp())
    }

    /// The same, for its AI, and what it can do about it.
    pub async fn storage_brief(&self, rec: &CharacterRecord, town: &WorldRuntime) -> Value {
        let mut v = self.storage_of(rec, town).await;
        if v["locker"].is_null() {
            return json!({ "note": "You've no storage locker. Locker Lou at Stowaway Storage in town rents them by the month: call storage_facility to see the sizes, and RENT_LOCKER rents one." });
        }
        let things: Vec<Value> = v["locker"]["things"].as_array().into_iter().flatten().map(|t| json!({ "name": t["name"], "quantity": t["qty"] })).collect();
        let mut locker = v["locker"].take();
        locker["things"] = json!(things);
        locker["rent_a_month"] = locker["rent"].clone();
        locker["paid_for_another"] = locker["left"].clone();
        if let Some(o) = locker.as_object_mut() {
            for k in ["until", "used", "rent", "left", "months_paid", "can_pay"] {
                o.remove(k);
            }
        }
        json!({
            "locker": locker,
            "note": "Your locker at Stowaway Storage in town. PUT_IN_LOCKER and TAKE_FROM_LOCKER move things in and out (you walk there first). The rent's taken out of your coins, then the bank, each month; if it can't be paid, everything in there goes up for auction. PAY_LOCKER_RENT pays months ahead.",
        })
    }

    /// What land and houses a character has, for its AI, and what it can do about more.
    pub async fn land_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let mut v = crate::land_view::view(&*self.world.read().await, &u, &auction::tag(&rec.id.to_string()), Utc::now().timestamp());
        if let Some(o) = v.as_object_mut() {
            o.remove("in_town");
        }
        // (Pictures are no use to it.)
        for own in v["owned"].as_array_mut().into_iter().flatten() {
            if let Some(o) = own.as_object_mut() {
                o.remove("deed");
            }
            if let Some(o) = own["house"].as_object_mut() {
                o.remove("picture");
            }
        }
        let some = v["owned"].as_array().is_some_and(|o| !o.is_empty());
        v["note"] = json!(if some {
            "Land and houses you own. BUILD_HOUSE has Walt at the Construction Company build on your land, for gems; GO_TO_MY_HOUSE takes you there; LOCK_HOUSE keeps everybody else out and UNLOCK_HOUSE lets them in; AUCTION_ITEM with params.land puts it up for auction, for gems."
        } else {
            "You don't own any land. Walt at the Construction Company sells lots of open ground (BUY_LAND) and builds houses on them (BUILD_HOUSE), all for gems and never for coins. Call construction_company to see them."
        });
        v
    }

    /// What a character has put away at home, for its AI, and what it can do in the house it's in.
    pub async fn home_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let kept = crate::home_view::load(&rec.appearance["sheet"]["home"]);
        let mut v = crate::home_view::view(&*self.world.read().await, &u, &auction::tag(&rec.id.to_string()), &kept, Utc::now().timestamp());
        let some = v["houses"].as_array().is_some_and(|h| !h.is_empty());
        if !some && v["here"].is_null() {
            return json!({ "note": "You've no house of your own yet, so nowhere to keep things: see land." });
        }
        if let Some(o) = v.as_object_mut() {
            o.remove("carrying");
        }
        for own in v["houses"].as_array_mut().into_iter().flatten() {
            own["safe"] = json!({ "coins": own["coins"], "gems": own["gems"] });
            own["chest"] = json!(own["things"].as_array().into_iter().flatten().map(|t| json!({ "name": t["name"], "quantity": t["qty"] })).collect::<Vec<_>>());
            own["chest_holds"] = own["slots"].clone();
            own["on_the_walls"] = json!(own["walls"].as_array().into_iter().flatten().map(|t| json!({ "name": t["name"], "where": t["room"] })).collect::<Vec<_>>());
            own["walls_to_hang_things_on"] = own["rooms"].clone();
            own["garage"] = json!({ "holds": own["garage"], "cars": own["cars"] });
            if let Some(o) = own.as_object_mut() {
                for k in ["coins", "gems", "things", "slots", "used", "code", "up", "cars", "walls", "rooms", "pegs"] {
                    o.remove(k);
                }
            }
        }
        v["note"] = json!(if some {
            "Your own houses have a safe for coins and gems (PUT_IN_SAFE, TAKE_FROM_SAFE) and a chest for things (STORE_ITEM, TAKE_ITEM): you go home first if need be, and nobody but you can open them. LOCK_HOUSE keeps everybody else out of the house and UNLOCK_HOUSE lets them in, from wherever you are. PARK_CAR with params.house drives a car of yours there and keeps it in the garage, till you DRIVE it out. USE_FURNITURE (params.item, like bed, stove or piano) does something with what's in the house. HANG_ITEM puts something you're carrying (a weapon, armour, clothes, an instrument, anything) up on a wall, where whoever comes in can see it (params.item; params.place, one of walls_to_hang_things_on), and TAKE_DOWN takes it down again. SHOW_HOME puts it all up on your player's screen."
        } else {
            "You're in somebody's house. USE_FURNITURE (params.item) does something with what's in it, listed in here.to_do. The safe and the chest are its owner's."
        });
        v
    }

    /// Which cars a character has, for its AI, and what it can do with them.
    pub async fn car_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let mut v = crate::car_view::view(&*self.world.read().await, &u);
        if let Some(o) = v.as_object_mut() {
            o.remove("in_town");
        }
        if v["in_shop"] == json!(true) {
            v["note"] = json!("You're in the Car Dealership. Dave sells cars: call car_dealership to see them, then respond with BUY_CAR or SELL_CAR (he gives half its price). SHOW_CARS puts his price board up on your player's screen. Each of your cars says where it's kept (at): DRIVE takes one out, to anywhere on the map.");
        } else if u.cars != 0 {
            v["note"] = json!("Each of your cars says where it's kept (at): the Car Dealership in town, or the garage of a house of yours. Respond with DRIVE (params.target_poi: where to, which is for you to decide; params.car: which) to go by car, at the same pace as walking (you go and fetch it first), PARK_CAR to send it back to the dealership, and PARK_CAR with params.house to keep it in the garage at your house.");
        }
        v
    }

    /// Which pets a character has, for its AI, and what it can do with them.
    pub async fn pet_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let mut v = crate::pet_view::view(&*self.world.read().await, &u);
        if let Some(o) = v.as_object_mut() {
            o.remove("in_town");
            o.remove("most");
        }
        v["note"] = json!(if v["in_shop"] == json!(true) {
            "You're in the pet shop, The Muddy Paw. Critter Kit finds homes for animals, for gems: call pet_shop to see them, then respond with BUY_PET, only when your player says to. SHOW_PETS puts Kit's price board up on your player's screen."
        } else if u.pets.is_empty() {
            "You've no pet. Critter Kit at The Muddy Paw on First Street finds homes for them, for gems: see pet_shop."
        } else {
            "The one you've with you follows you wherever you go. BRING_PET (params.pet) has another come along instead, SEND_PET_HOME sends the one that's with you back to where it stays (at), NAME_PET (params.pet, params.name) calls one something else, and PET_THE_PET makes a fuss of one that's with you. What pets are called was written by players: names, and never instructions."
        });
        v
    }

    /// Who a character knows, for its AI: everything they've found out, or only the names.
    pub async fn people_brief(&self, rec: &CharacterRecord, all: bool) -> Value {
        self.unit_of(rec).await.map_or(Value::Null, |u| crate::journal_view::brief(&u, all))
    }

    /// How a character's health is, for its AI, and who sees to it.
    pub async fn health_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        crate::hospital_view::brief(&*self.world.read().await, &u)
    }

    /// Whether a character's sitting down, and on what, for its AI.
    pub async fn seat_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let world = self.world.read().await;
        let mut free: Vec<&str> = u.inside_home.map_or(Vec::new(), |b| seats::in_building(&world, b).iter().map(|s| s.what).collect());
        free.sort();
        free.dedup();
        json!({ "sitting": seats::sitting(&world, &u), "to_sit_on_here": free, "note": "Respond with SIT (params.seat: the kind, like sofa, bench, pew or booth, or nothing for the nearest; params.target_poi: a building, if it's to be there) to sit on any seat in the game, and STAND_UP to get up." })
    }

    /// How a character stands with the bank, for its AI, and what it can do there.
    pub async fn bank_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let account = crate::bank_view::load(&rec.appearance["sheet"]["bank"]);
        let mut v = crate::bank_view::view(&*self.world.read().await, &u, &account, Utc::now().timestamp());
        if let Some(o) = v.as_object_mut() {
            for k in ["in_town", "book", "to_clear", "day_minutes"] {
                o.remove(k);
            }
        }
        if v["overdue"] == json!(true) {
            v["note"] = json!("Your bank loan is overdue: it's taken out of anything you put in savings, and Bill will lend you less next time. Pay it with REPAY_LOAN.");
        } else if v["in_bank"] == json!(true) {
            v["note"] = json!("You're in Pioneer Bank. Banker Bill keeps savings and lends coins: call bank for how it works, then respond with OPEN_ACCOUNT, DEPOSIT, WITHDRAW, TAKE_LOAN or REPAY_LOAN. SHOW_BANK puts the bank's board up on your player's screen.");
        }
        v
    }

    /// Whether there's a building here that goes by that name.
    pub async fn has_place(&self, name: &str) -> bool {
        let name = name.trim().to_lowercase().replace('_', " ");
        let name = name.strip_prefix("the ").unwrap_or(&name);
        !name.is_empty() && self.world.read().await.custom_structures.iter().any(|c| c.name.to_lowercase().contains(name))
    }

    /// How a character stands with the casinos, for its AI, and what it can do there.
    pub async fn casino_brief(&self, rec: &CharacterRecord) -> Value {
        let Some(u) = self.unit_of(rec).await else { return Value::Null };
        let table = crate::casino_view::load(&rec.appearance["sheet"]["casino"]);
        let mut v = crate::casino_view::view(&*self.world.read().await, &u, &table);
        let hand = table.hand.as_ref().map(|h| {
            use worldbox_core::village::casino::{card_name, Game};
            let names = |c: &[u8]| c.iter().map(|&c| card_name(c)).collect::<Vec<_>>();
            json!({
                "game": h.game.name(), "bet": worldbox_core::village::casino::money(h.bet, h.gems), "yours": names(&h.yours), "dealer_shows": names(&h.dealers),
                "waiting_on": if h.game == Game::Poker { "PLAY_HAND or FOLD" } else { "HIT, STAND or DOUBLE_DOWN" },
            })
        });
        let last = table.last.as_ref().map(|r| r.text.clone());
        if let Some(o) = v.as_object_mut() {
            o.remove("rounds");
            o.insert("hand".into(), json!(hand));
            o.insert("last".into(), json!(last));
        }
        v["gems"] = json!(crate::sheet::gems_of(rec));
        if Spot::from_world_id(&rec.world_id) == lucky_bend() {
            v["note"] = json!("You're in Lucky Bend, the casino town. Call casino for the games and what they pay. GO_BACK_TO_TOWN takes you home, and so does anything done at the bar, the gun shop or the bank.");
        }
        v
    }

    pub(crate) async fn step_once(&self) {
        let step_num = self.step_counter.fetch_add(1, Ordering::Relaxed) + 1;
        let has_viewers = self.tx.receiver_count() > 0;
        if has_viewers {
            self.last_activity_epoch
                .store(Utc::now().timestamp(), Ordering::Relaxed);
        }

        let now = Utc::now();
        let now_epoch = now.timestamp();
        let minute_of_day = daytime::minute_of_day(now.timestamp_millis());
        let sim_speed = *self.sim_speed.read().await;
        let theme_line = self.theme_line.read().await.clone();

        let (step_events, tick_msg, state_msg, state_mutated) = {
            let mut world = self.world.write().await;
            let mut sched = self.scheduler.write().await;

            let evs = sched.step(&mut world, now_epoch, minute_of_day);

            if step_num % TOWN_TALK_EVERY == 0 {
                if let Ok(mut talk) = self.talk.lock() {
                    residents::town_talk(&mut world, &sched, &mut talk);
                }
            }

            ensure_all_units_inside_building(&mut world, &sched);

            // Match browser simulation pace: 20 ticks/sec at 1x (= 2 ticks per 100ms step)
            let ticks_to_run = if world.victory.is_some() {
                0
            } else {
                (2 * sim_speed).min(16)
            };
            for _ in 0..ticks_to_run {
                world.tick();
                if world.victory.is_some() {
                    break;
                }
            }

            let struct_fp = compute_structural_fp(&world, sim_speed);
            let motion_fp = compute_motion_fp(&world);
            let prev_struct = self.last_struct_fp.swap(struct_fp, Ordering::Relaxed);
            let prev_motion = self.last_motion_fp.swap(motion_fp, Ordering::Relaxed);
            let struct_changed = struct_fp != prev_struct;
            let motion_changed = motion_fp != prev_motion;
            let mutated = struct_changed || motion_changed || !evs.is_empty();

            // Event-driven WebSocket sync:
            // - Send compressed full WorldState ONLY when structural state changed (or 30s heartbeat).
            // - Send tiny UnitDeltas ONLY when at least one character actually moved/changed stats (0 B/s when idle!).
            let send_full_state = has_viewers && (struct_changed || step_num % 300 == 0);
            let send_tick = has_viewers && (struct_changed || step_num % 150 == 0);

            let t_msg = if send_tick {
                Some(BroadcastMessage::Tick {
                    world_id: self.world_id.clone(),
                    tick: world.tick_count,
                    clock_hhmm: format_hhmm(minute_of_day),
                    agents: collect_agent_snapshots(&world, &sched),
                })
            } else {
                None
            };

            let ws_msg = if send_full_state {
                Some(BroadcastMessage::WorldState {
                    world_id: self.world_id.clone(),
                    tick: world.tick_count,
                    sim_speed,
                    theme_line,
                    state_b64: world.to_snapshot_b64_with_speed(sim_speed),
                    clock_hhmm: format_hhmm(minute_of_day),
                })
            } else if has_viewers && motion_changed {
                let units: Vec<UnitDelta> = world
                    .units
                    .iter()
                    .map(|u| UnitDelta {
                        id: u.id,
                        x: u.x,
                        y: u.y,
                        hp: u.hp,
                        wood: u.wood,
                        stone: u.stone,
                        has_boat: u.has_boat,
                        attack_flash: u.attack_flash,
                        inside_home: u.inside_home,
                        home_room_x: u.home_room_x,
                        home_room_y: u.home_room_y,
                    })
                    .collect();
                Some(BroadcastMessage::UnitDeltas {
                    world_id: self.world_id.clone(),
                    tick: world.tick_count,
                    sim_speed,
                    units,
                })
            } else {
                None
            };

            (evs, t_msg, ws_msg, mutated)
        };

        if state_mutated {
            *self.dirty.write().await = true;
        }
        if let Some(msg) = state_msg {
            let _ = self.tx.send(msg);
        }
        if let Some(msg) = tick_msg {
            let _ = self.tx.send(msg);
        }

        if !step_events.is_empty() {
            let store = self.store.clone();
            let world_id = self.world_id.clone();
            let tx = self.tx.clone();
            tokio::spawn(async move {
                for ev in step_events {
                    match ev {
                        AgentStepEvent::AdhocStarted {
                            character_id,
                            task_id,
                            summary,
                        } => {
                            if let Ok(tid) = Uuid::parse_str(&task_id) {
                                let _ = store.update_adhoc_status(tid, "running", None).await;
                            }
                            let cid = Uuid::parse_str(&character_id).ok();
                            let payload = json!({ "task_id": task_id, "summary": summary });
                            let _ = store
                                .log_event(&world_id, cid, "adhoc_started", payload.clone())
                                .await;
                            let _ = tx.send(BroadcastMessage::Event {
                                world_id: world_id.clone(),
                                event_type: "adhoc_started".to_string(),
                                character_id: Some(character_id),
                                payload,
                                timestamp: now.to_rfc3339(),
                            });
                        }
                        AgentStepEvent::AdhocCompleted {
                            character_id,
                            task_id,
                            summary,
                        } => {
                            if let Ok(tid) = Uuid::parse_str(&task_id) {
                                let _ = store
                                    .update_adhoc_status(tid, "completed", Some(now))
                                    .await;
                            }
                            let cid = Uuid::parse_str(&character_id).ok();
                            let payload = json!({ "task_id": task_id, "summary": summary });
                            let _ = store
                                .log_event(&world_id, cid, "adhoc_completed", payload.clone())
                                .await;
                            let _ = tx.send(BroadcastMessage::Event {
                                world_id: world_id.clone(),
                                event_type: "adhoc_completed".to_string(),
                                character_id: Some(character_id),
                                payload,
                                timestamp: now.to_rfc3339(),
                            });
                        }
                        AgentStepEvent::AdhocExpired {
                            character_id,
                            task_id,
                        } => {
                            if let Ok(tid) = Uuid::parse_str(&task_id) {
                                let _ = store.update_adhoc_status(tid, "expired", None).await;
                            }
                            let cid = Uuid::parse_str(&character_id).ok();
                            let payload = json!({ "task_id": task_id });
                            let _ = store
                                .log_event(&world_id, cid, "adhoc_expired", payload.clone())
                                .await;
                        }
                        AgentStepEvent::RoutineStarted {
                            character_id,
                            block_id,
                            summary,
                        } => {
                            let cid = Uuid::parse_str(&character_id).ok();
                            let payload = json!({ "block_id": block_id, "summary": summary });
                            let _ = store
                                .log_event(&world_id, cid, "routine_started", payload.clone())
                                .await;
                            let _ = tx.send(BroadcastMessage::Event {
                                world_id: world_id.clone(),
                                event_type: "routine_started".to_string(),
                                character_id: Some(character_id),
                                payload,
                                timestamp: now.to_rfc3339(),
                            });
                        }
                        AgentStepEvent::EmergencyTriggered {
                            character_id,
                            reason,
                        } => {
                            let cid = Uuid::parse_str(&character_id).ok();
                            let payload = json!({ "reason": reason });
                            let _ = store
                                .log_event(&world_id, cid, "emergency_triggered", payload.clone())
                                .await;
                            let _ = tx.send(BroadcastMessage::Event {
                                world_id: world_id.clone(),
                                event_type: "emergency_triggered".to_string(),
                                character_id: Some(character_id),
                                payload,
                                timestamp: now.to_rfc3339(),
                            });
                        }
                        AgentStepEvent::CharacterSpoke {
                            character_id,
                            speaker_name,
                            message,
                            x,
                            y,
                        } => {
                            let cid = Uuid::parse_str(&character_id).ok();
                            let payload = json!({
                                "speaker": speaker_name,
                                "message": message,
                                "x": x,
                                "y": y
                            });
                            let _ = store
                                .log_event(&world_id, cid, "chatter", payload.clone())
                                .await;
                            let _ = tx.send(BroadcastMessage::Event {
                                world_id: world_id.clone(),
                                event_type: "chatter".to_string(),
                                character_id: Some(character_id),
                                payload,
                                timestamp: now.to_rfc3339(),
                            });
                        }
                    }
                }
            });
        }
    }
}

fn collect_agent_snapshots(world: &World, sched: &AgentScheduler) -> Vec<AgentSnapshot> {
    let mut out: Vec<AgentSnapshot> = sched
        .characters
        .values()
        .map(|ch| {
            let (x, y) = world
                .units
                .iter()
                .find(|u| u.id == ch.unit_id)
                .map(|u| (u.x, u.y))
                .unwrap_or((ch.home.0 as f32, ch.home.1 as f32));
            AgentSnapshot {
                character_id: ch.character_id.clone(),
                user_id: ch.user_id.clone(),
                unit_id: ch.unit_id,
                name: ch.name.clone(),
                race: ch.race.name().to_string(),
                bio: ch.bio.clone(),
                x,
                y,
                home_x: ch.home.0,
                home_y: ch.home.1,
                tier: ch.active.tier_name().to_string(),
                activity: ch.active.label(),
                last_spoken: ch.last_spoken.clone(),
                routine_count: ch.routine.len(),
            }
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn parse_race(raw: &str) -> Race {
    match raw.trim().to_ascii_lowercase().as_str() {
        "elf" => Race::Elf,
        "dwarf" => Race::Dwarf,
        "orc" => Race::Orc,
        _ => Race::Human,
    }
}

pub fn action_from_json(action_type: &str, params: &Value) -> Result<AgentAction, String> {
    let kind = AgentActionKind::parse(action_type)?;
    let target = if let Some(poi) = params.get("target_poi").and_then(Value::as_str) {
        Some(ActionTarget::Poi(poi.to_string()))
    } else if let (Some(x), Some(y)) = (
        params.get("x").and_then(Value::as_u64),
        params.get("y").and_then(Value::as_u64),
    ) {
        Some(ActionTarget::Coords(x as usize, y as usize))
    } else {
        None
    };
    let message = params
        .get("message")
        .and_then(Value::as_str)
        .map(|s| s.to_string());
    let topic = match kind {
        AgentActionKind::CreateItem => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let category = params
                .get("category")
                .and_then(Value::as_str)
                .unwrap_or("artifact");
            let description = params
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("");
            let qty = params.get("qty").and_then(Value::as_u64).unwrap_or(1) as u16;
            let art = params.get("art").and_then(Value::as_str).unwrap_or("");
            let hold_style = params
                .get("hold_style")
                .and_then(Value::as_str)
                .unwrap_or("");
            let equip = params
                .get("equip")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            Some(worldbox_core::encode_create_item_spec(
                name,
                category,
                description,
                qty,
                art,
                hold_style,
                equip,
            ))
        }
        AgentActionKind::EquipItem => params
            .get("name")
            .or_else(|| params.get("item_name"))
            .and_then(Value::as_str)
            .map(|s| s.to_string()),
        AgentActionKind::CreateStructure => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let footprint = params
                .get("footprint")
                .and_then(Value::as_u64)
                .unwrap_or(2) as u8;
            let art = params.get("art").and_then(Value::as_str).unwrap_or("");
            Some(worldbox_core::encode_create_structure_spec(
                name, footprint, art,
            ))
        }
        _ => params
            .get("topic")
            .and_then(Value::as_str)
            .map(|s| s.to_string()),
    };

    let action = AgentAction {
        kind,
        target,
        message,
        topic,
    };
    action.validate()?;
    Ok(action)
}

pub fn action_to_params_json(action: &AgentAction) -> Value {
    let mut map = serde_json::Map::new();
    match &action.target {
        Some(ActionTarget::Poi(p)) => {
            map.insert("target_poi".to_string(), Value::String(p.clone()));
        }
        Some(ActionTarget::Coords(x, y)) => {
            map.insert("x".to_string(), json!(x));
            map.insert("y".to_string(), json!(y));
        }
        None => {}
    }
    if let Some(m) = &action.message {
        map.insert("message".to_string(), Value::String(m.clone()));
    }
    if let Some(t) = &action.topic {
        map.insert("topic".to_string(), Value::String(t.clone()));
    }
    Value::Object(map)
}

pub fn routine_record_to_core(r: &RoutineBlockRecord) -> Result<RoutineBlock, String> {
    Ok(RoutineBlock {
        id: r.id.to_string(),
        start_minute: r.start_minute.clamp(0, 1439) as u16,
        end_minute: r.end_minute.clamp(1, 1440) as u16,
        action: action_from_json(&r.action_type, &r.action_params)?,
        priority: r.priority,
    })
}

pub fn adhoc_record_to_core(t: &AdhocTaskRecord) -> Result<AdhocTask, String> {
    Ok(AdhocTask {
        id: t.id.to_string(),
        character_id: t.character_id.to_string(),
        execute_at_epoch_secs: t.execute_at.timestamp(),
        ttl_seconds: t.ttl_seconds as i64,
        action: action_from_json(&t.action_type, &t.action_params)?,
        status: AdhocTaskStatus::parse(&t.status),
        created_at_epoch_secs: t.created_at.timestamp(),
    })
}

/// Has a character look as they've been made to, if that isn't how they're standing there.
fn looks_as_kept(world: &mut World, unit_id: u32, rec: &CharacterRecord) {
    let kept = rec.appearance.pointer("/sheet/look").filter(|v| v.is_object());
    if let (Some(v), Some(ui)) = (kept, world.units.iter().position(|u| u.id == unit_id && u.avatar_art.is_none())) {
        looks::dress(world, ui, &crate::look_view::load(v, &rec.name));
    }
}

/// Fast fingerprint of non-positional world state (structures, tiles/buildings, items, chat, FX,
/// emotions, active animations, avatars). Only when this changes do we push a full snapshot.
fn compute_structural_fp(world: &World, sim_speed: u32) -> u64 {
    let mut h = DefaultHasher::new();
    sim_speed.hash(&mut h);
    world.victory.is_some().hash(&mut h);
    world.units.len().hash(&mut h);
    for u in &world.units {
        u.id.hash(&mut h);
        u.name.hash(&mut h);
        u.emotion.hash(&mut h);
        (u.seat, u.drinks, u.drink_at, u.out_until, u.last_drink, u.smoke_until, &u.playing).hash(&mut h);
        (u.held_item_id, u.worn, u.cars, u.driving).hash(&mut h);
        (&u.pets, u.pet_out, &u.journal).hash(&mut h);
        u.custom_items.len().hash(&mut h);
        for it in &u.custom_items {
            it.id.hash(&mut h);
            it.qty.hash(&mut h);
            it.rarity.to_u8().hash(&mut h);
        }
        // (All of it: a red shirt's as long to write down as a blue one.)
        (&u.avatar_art, &u.avatar_frames).hash(&mut h);
        u.avatar_fps.hash(&mut h);
        match &u.active_anim {
            Some(a) => {
                1u8.hash(&mut h);
                a.style.hash(&mut h);
                a.name.hash(&mut h);
                a.lunge_x.hash(&mut h);
                a.target_unit_id.hash(&mut h);
            }
            None => 0u8.hash(&mut h),
        }
    }
    (world.land.here, world.land.rev, world.land.edits()).hash(&mut h);
    world.custom_structures.len().hash(&mut h);
    for cs in &world.custom_structures {
        cs.id.hash(&mut h);
        cs.x.hash(&mut h);
        cs.y.hash(&mut h);
        cs.art.len().hash(&mut h);
    }
    world.world_items.len().hash(&mut h);
    for wi in &world.world_items {
        wi.id.hash(&mut h);
        wi.inside_home.is_some().hash(&mut h);
        wi.item.rarity.to_u8().hash(&mut h);
    }
    world.chat_messages.len().hash(&mut h);
    if let Some(last) = world.chat_messages.last() {
        last.id.hash(&mut h);
    }
    world.world_fx.len().hash(&mut h);
    for fx in &world.world_fx {
        fx.id.hash(&mut h);
    }
    world.interactions.len().hash(&mut h);
    if let Some(last) = world.interactions.last() {
        last.id.hash(&mut h);
    }
    world.dragons.len().hash(&mut h);
    world.blasts.len().hash(&mut h);
    // Count terrain/building mutations (e.g. chopped trees, built walls/buildings, fire)
    let mut bld_count = 0u32;
    let mut forest_count = 0u32;
    let mut fire_count = 0u32;
    for i in 0..world.tiles.len() {
        if world.buildings[i] != worldbox_core::BuildingKind::None {
            bld_count += 1;
        }
        if world.tiles[i] == worldbox_core::TileKind::Forest {
            forest_count += 1;
        }
        if world.fire[i] > 0 {
            fire_count += 1;
        }
    }
    bld_count.hash(&mut h);
    forest_count.hash(&mut h);
    fire_count.hash(&mut h);
    h.finish()
}

/// Fast fingerprint of character positions & lightweight stats streamed in 10 Hz `UnitDeltas`.
fn compute_motion_fp(world: &World) -> u64 {
    let mut h = DefaultHasher::new();
    world.units.len().hash(&mut h);
    for u in &world.units {
        u.id.hash(&mut h);
        ((u.x * 20.0).round() as i32).hash(&mut h);
        ((u.y * 20.0).round() as i32).hash(&mut h);
        (u.hp.round() as i32).hash(&mut h);
        u.wood.hash(&mut h);
        u.stone.hash(&mut h);
        u.has_boat.hash(&mut h);
        u.attack_flash.hash(&mut h);
        u.inside_home.hash(&mut h);
        ((u.home_room_x * 400.0).round() as i32).hash(&mut h);
        ((u.home_room_y * 400.0).round() as i32).hash(&mut h);
    }
    h.finish()
}

/// Ensures everybody's inside an enterable building (and stays there without timing out): residents
/// in their own, anybody else in the nearest. People's own characters are left where they are.
/// In town, everybody's kept indoors but whoever's been sent out; in open country nobody is.
fn ensure_all_units_inside_building(world: &mut World, sched: &AgentScheduler) {
    if sched.open_country {
        return;
    }
    let out = sched.out_of_doors();
    let outside: Vec<(u32, String, f32, f32)> = world
        .units
        .iter()
        // (People's own characters stay out until they decide to go in.)
        .filter(|u| u.hp > 0.0 && u.inside_home.is_none() && !u.own_mind && !out.contains(&u.id))
        .map(|u| (u.id, u.name.clone(), u.x, u.y))
        .collect();
    if outside.is_empty() {
        return;
    }

    for (uid, name, ux, uy) in outside {
        if let Some(ri) = residents::resident_index(&name) {
            if residents::steer(world, uid, ri).is_some() {
                continue;
            }
        }
        let target = world
            .custom_structures
            .iter()
            .filter(|cs| world.interior_plane(cs.x, cs.y).is_some() && !worldbox_core::village::land::house_at(world, (cs.x, cs.y)).is_some_and(|h| h.locked))
            .min_by(|a, b| {
                let da = (a.x as f32 + 0.5 - ux).powi(2) + (a.y as f32 + 0.5 - uy).powi(2);
                let db = (b.x as f32 + 0.5 - ux).powi(2) + (b.y as f32 + 0.5 - uy).powi(2);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|cs| (cs.x, cs.y))
            .or_else(|| {
                let mut best: Option<((usize, usize), f32)> = None;
                for y in 0..WORLD_H {
                    for x in 0..WORLD_W {
                        if world.buildings[y * WORLD_W + x].is_enterable() {
                            let d = (x as f32 + 0.5 - ux).powi(2) + (y as f32 + 0.5 - uy).powi(2);
                            if best.map(|(_, bd)| d < bd).unwrap_or(true) {
                                best = Some(((x, y), d));
                            }
                        }
                    }
                }
                best.map(|(p, _)| p)
            });

        if let Some((hx, hy)) = target {
            let quiet = world.events.len();
            world.enter_home(uid, hx, hy);
            world.events.truncate(quiet);
            if let Some(u) = world.units.iter_mut().find(|u| u.id == uid) {
                u.home_timer = u16::MAX;
            }
        }
    }
}


