use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use chrono::{Timelike, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;
use worldbox_core::village::residents::{self, TownTalk, RESIDENTS, RESIDENT_USER_ID};
use worldbox_core::{
    format_hhmm, validate_and_normalize_routine, ActionTarget, ActiveBehavior, AdhocTask,
    AdhocTaskStatus, AgentAction, AgentActionKind, AgentCharacter, AgentScheduler, AgentStepEvent,
    OfflineAdhocSpec, OfflineAgentSpec, Race, RoutineBlock, RoutineBlockInput, World,
    WORLD_H, WORLD_W,
};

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
    store: Store,
    worlds: RwLock<std::collections::HashMap<String, Arc<WorldRuntime>>>,
    stopped_worlds: RwLock<std::collections::HashSet<String>>,
    start_lock: tokio::sync::Mutex<()>,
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
        });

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
                max_open: MAX_OPEN_WORLDS,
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
                if map.len() < MAX_OPEN_WORLDS {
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
                "Stopped to keep at most 3 active room servers during development",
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
                max_open: MAX_OPEN_WORLDS,
                open_worlds,
            }));
        }
        if open_worlds.len() >= MAX_OPEN_WORLDS {
            return Err(WorldStartError::Stopped(WorldStoppedInfo {
                world_id: id,
                reason: format!(
                    "Max {} active room servers are already running (dev limit). Click Restart Server to start this room and stop the oldest room.",
                    MAX_OPEN_WORLDS
                ),
                max_open: MAX_OPEN_WORLDS,
                open_worlds,
            }));
        }

        let rec = self
            .store
            .ensure_world(&id, custom_name)
            .await
            .map_err(WorldStartError::Internal)?;
        let rt = WorldRuntime::start(rec.id.clone(), rec.seed.max(1) as u64, self.store.clone()).await;
        self.worlds
            .write()
            .await
            .insert(rec.id.clone(), Arc::clone(&rt));
        Ok(rt)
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
        if let Some(old_rt) = prev {
            old_rt.stop_flag.store(true, Ordering::Relaxed);
            old_rt.flush_snapshot(false).await;
        }

        // Enforce strict MAX_OPEN_WORLDS cap before starting this room.
        let evicted = self.evict_lru_if_full_locked(Some(&id)).await;

        let rec = self.store.ensure_world(&id, custom_name).await?;
        let rt = WorldRuntime::start(rec.id.clone(), rec.seed.max(1) as u64, self.store.clone()).await;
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

    pub async fn start(world_id: String, seed: u64, store: Store) -> Arc<Self> {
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

        let init_struct_fp = compute_structural_fp(&initial_world, initial_speed);
        let init_motion_fp = compute_motion_fp(&initial_world);
        let init_talk_seed = initial_world.seed;
        let runtime = Arc::new(Self {
            world_id: world_id.clone(),
            store,
            world: RwLock::new(initial_world),
            scheduler: RwLock::new(AgentScheduler::new()),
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
            tx,
        });

        runtime.seed_town_residents().await;
        runtime.sync_from_db().await;
        {
            let mut world = runtime.world.write().await;
            ensure_all_units_inside_building(&mut world);
        }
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
        let minute_of_day = (now.hour() * 60 + now.minute()) as u16;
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

    /// Moves the town's own 15 residents (`village::residents`) in: each gets a character owned by
    /// `RESIDENT_USER_ID` with their look, bio, and Pacific-time day, and goes inside their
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
        let minute_of_day = (now.hour() * 60 + now.minute()) as u16;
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
            world.step_live_routines(&agent_specs);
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
            return Ok((existing.unit_id, existing.home.0, existing.home.1));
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
        ensure_all_units_inside_building(&mut world);
        Ok((agent.unit_id, agent.home.0, agent.home.1))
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
        let minute_of_day = (now.hour() * 60 + now.minute()) as u16;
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

    async fn step_once(&self) {
        let step_num = self.step_counter.fetch_add(1, Ordering::Relaxed) + 1;
        let has_viewers = self.tx.receiver_count() > 0;
        if has_viewers {
            self.last_activity_epoch
                .store(Utc::now().timestamp(), Ordering::Relaxed);
        }

        let now = Utc::now();
        let now_epoch = now.timestamp();
        let minute_of_day = (now.hour() * 60 + now.minute()) as u16;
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

            ensure_all_units_inside_building(&mut world);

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
        u.held_item_id.hash(&mut h);
        u.custom_items.len().hash(&mut h);
        for it in &u.custom_items {
            it.id.hash(&mut h);
            it.qty.hash(&mut h);
            it.rarity.to_u8().hash(&mut h);
        }
        u.avatar_art.as_deref().unwrap_or("").len().hash(&mut h);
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
        ((u.home_room_x * 100.0).round() as i32).hash(&mut h);
        ((u.home_room_y * 100.0).round() as i32).hash(&mut h);
    }
    h.finish()
}

/// Ensures every alive character in the world is inside an enterable building (and stays there
/// without timing out). Town residents always go to their assigned building; other characters go
/// to the nearest enterable building.
fn ensure_all_units_inside_building(world: &mut World) {
    let outside: Vec<(u32, String, f32, f32)> = world
        .units
        .iter()
        .filter(|u| u.hp > 0.0 && u.inside_home.is_none())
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
            .filter(|cs| world.interior_plane(cs.x, cs.y).is_some())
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


