use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use chrono::{Timelike, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;
use worldbox_core::{
    format_hhmm, ActionTarget, AdhocTask, AdhocTaskStatus, AgentAction, AgentActionKind,
    AgentScheduler, AgentStepEvent, OfflineAdhocSpec, OfflineAgentSpec, Race, RoutineBlock,
    RoutineBlockInput, World, WorldGenConfig, WORLD_H, WORLD_W,
};

use crate::db::{AdhocTaskRecord, CharacterRecord, RoutineBlockRecord, Store};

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
}

pub struct WorldManager {
    store: Store,
    worlds: RwLock<std::collections::HashMap<String, Arc<WorldRuntime>>>,
}

impl WorldManager {
    pub async fn start_all(store: Store) -> Arc<Self> {
        let mgr = Arc::new(Self {
            store: store.clone(),
            worlds: RwLock::new(std::collections::HashMap::new()),
        });
        if let Ok(existing) = store.list_worlds().await {
            for w in existing {
                let _ = mgr.get_or_start(&w.id, Some(&w.name)).await;
            }
        }
        let _ = mgr.get_or_start("agent-city", Some("Agent City")).await;
        mgr
    }

    pub async fn get_or_start(
        &self,
        raw_world_id: &str,
        custom_name: Option<&str>,
    ) -> Result<Arc<WorldRuntime>, String> {
        let id = crate::db::normalize_world_id(raw_world_id);
        if let Some(rt) = self.worlds.read().await.get(&id).cloned() {
            return Ok(rt);
        }
        let rec = self.store.ensure_world(&id, custom_name).await?;
        let mut map = self.worlds.write().await;
        if let Some(rt) = map.get(&rec.id).cloned() {
            return Ok(rt);
        }
        let rt = WorldRuntime::start(rec.id.clone(), rec.seed.max(1) as u64, self.store.clone()).await;
        map.insert(rec.id.clone(), Arc::clone(&rt));
        Ok(rt)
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
    pub tx: broadcast::Sender<BroadcastMessage>,
}

impl WorldRuntime {
    pub async fn start(world_id: String, seed: u64, store: Store) -> Arc<Self> {
        let (tx, _rx) = broadcast::channel(256);

        let (initial_world, initial_speed, initial_theme, restored_tick) =
            match store.get_world_snapshot(&world_id).await {
                Ok(Some(snap)) if !snap.state_b64.is_empty() => {
                    match World::from_snapshot_b64_with_speed(&snap.state_b64) {
                        Ok((w, spd)) => {
                            let tc = w.tick_count;
                            (w, spd, snap.theme_line, tc)
                        }
                        Err(err) => {
                            eprintln!(
                                "[{}] Snapshot decode failed ({}); starting empty world",
                                world_id, err
                            );
                            (
                                World::generate_empty_with_config(seed, &WorldGenConfig::classic()),
                                1,
                                snap.theme_line,
                                0,
                            )
                        }
                    }
                }
                _ => (
                    World::generate_empty_with_config(seed, &WorldGenConfig::classic()),
                    1,
                    String::new(),
                    0,
                ),
            };

        let runtime = Arc::new(Self {
            world_id: world_id.clone(),
            store,
            world: RwLock::new(initial_world),
            scheduler: RwLock::new(AgentScheduler::new()),
            sim_speed: RwLock::new(initial_speed),
            theme_line: RwLock::new(initial_theme),
            last_saved_tick: RwLock::new(restored_tick),
            last_saved_speed: RwLock::new(initial_speed),
            dirty: RwLock::new(false),
            step_counter: AtomicU64::new(0),
            tx,
        });

        runtime.sync_from_db().await;

        let tick_rt = Arc::clone(&runtime);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(100)); // 10 Hz
            loop {
                interval.tick().await;
                tick_rt.step_once().await;
            }
        });

        runtime
    }

    pub async fn set_speed(&self, speed: u32) {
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
        let last_tick = *self.last_saved_tick.read().await;
        let last_speed = *self.last_saved_speed.read().await;
        let is_dirty = *self.dirty.read().await;

        let (tick_count, state_b64) = {
            let world = self.world.read().await;
            if !force && !is_dirty && world.tick_count == last_tick && sim_speed == last_speed {
                return;
            }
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

    /// Synchronizes characters, optional routines, and due ad-hoc tasks written via Supabase RPCs
    /// (such as SKILL.md's `join_agent_world`, `schedule_agent_adhoc`, `set_agent_routine`) into
    /// this authoritative WorldRuntime.
    pub async fn sync_from_db(&self) {
        let chars = match self.store.list_characters_in_world(&self.world_id).await {
            Ok(c) => c,
            Err(_) => return,
        };

        let mut agent_specs: Vec<OfflineAgentSpec> = Vec::with_capacity(chars.len());
        let mut char_by_id = std::collections::HashMap::new();
        for ch in &chars {
            char_by_id.insert(ch.id, ch);
            let routine_recs = self.store.list_routine(ch.id).await.unwrap_or_default();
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
        let pending_tasks = self
            .store
            .list_pending_adhoc_in_world(&self.world_id)
            .await
            .unwrap_or_default();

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

    async fn step_once(&self) {
        let step_num = self.step_counter.fetch_add(1, Ordering::Relaxed) + 1;
        let has_viewers = self.tx.receiver_count() > 0;

        // Poll Supabase for newly joined characters, routines, and due ad-hoc tasks
        let sync_interval = if has_viewers { 16 } else { 100 };
        if step_num % sync_interval == 0 {
            self.sync_from_db().await;
        }

        let now = Utc::now();
        let now_epoch = now.timestamp();
        let minute_of_day = (now.hour() * 60 + now.minute()) as u16;
        let sim_speed = *self.sim_speed.read().await;
        let send_full_state = has_viewers && step_num % 10 == 0;
        let theme_line = if send_full_state {
            self.theme_line.read().await.clone()
        } else {
            String::new()
        };

        let (step_events, tick_msg, state_msg) = {
            let mut world = self.world.write().await;
            let mut sched = self.scheduler.write().await;

            let evs = sched.step(&mut world, now_epoch, minute_of_day);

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

            let t_msg = if send_full_state {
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
            } else if has_viewers {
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

            (evs, t_msg, ws_msg)
        };

        if let Some(msg) = state_msg {
            let _ = self.tx.send(msg);
        }
        if let Some(msg) = tick_msg {
            let _ = self.tx.send(msg);
        }

        // Persist authoritative snapshot to Supabase every ~5s (or immediately when dirty)
        if step_num % 50 == 0 || *self.dirty.read().await {
            self.flush_snapshot(false).await;
        }

        for ev in step_events {
            match ev {
                AgentStepEvent::AdhocStarted {
                    character_id,
                    task_id,
                    summary,
                } => {
                    if let Ok(tid) = Uuid::parse_str(&task_id) {
                        let _ = self.store.update_adhoc_status(tid, "running", None).await;
                    }
                    let cid = Uuid::parse_str(&character_id).ok();
                    let payload = json!({ "task_id": task_id, "summary": summary });
                    let _ = self
                        .store
                        .log_event(&self.world_id, cid, "adhoc_started", payload.clone())
                        .await;
                    let _ = self.tx.send(BroadcastMessage::Event {
                        world_id: self.world_id.clone(),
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
                        let _ = self
                            .store
                            .update_adhoc_status(tid, "completed", Some(now))
                            .await;
                    }
                    let cid = Uuid::parse_str(&character_id).ok();
                    let payload = json!({ "task_id": task_id, "summary": summary });
                    let _ = self
                        .store
                        .log_event(&self.world_id, cid, "adhoc_completed", payload.clone())
                        .await;
                    let _ = self.tx.send(BroadcastMessage::Event {
                        world_id: self.world_id.clone(),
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
                        let _ = self.store.update_adhoc_status(tid, "expired", None).await;
                    }
                    let cid = Uuid::parse_str(&character_id).ok();
                    let payload = json!({ "task_id": task_id });
                    let _ = self
                        .store
                        .log_event(&self.world_id, cid, "adhoc_expired", payload.clone())
                        .await;
                }
                AgentStepEvent::RoutineStarted {
                    character_id,
                    block_id,
                    summary,
                } => {
                    let cid = Uuid::parse_str(&character_id).ok();
                    let payload = json!({ "block_id": block_id, "summary": summary });
                    let _ = self
                        .store
                        .log_event(&self.world_id, cid, "routine_started", payload.clone())
                        .await;
                    let _ = self.tx.send(BroadcastMessage::Event {
                        world_id: self.world_id.clone(),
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
                    let _ = self
                        .store
                        .log_event(&self.world_id, cid, "emergency_triggered", payload.clone())
                        .await;
                    let _ = self.tx.send(BroadcastMessage::Event {
                        world_id: self.world_id.clone(),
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
                    let _ = self
                        .store
                        .log_event(&self.world_id, cid, "chatter", payload.clone())
                        .await;
                    let _ = self.tx.send(BroadcastMessage::Event {
                        world_id: self.world_id.clone(),
                        event_type: "chatter".to_string(),
                        character_id: Some(character_id),
                        payload,
                        timestamp: now.to_rfc3339(),
                    });
                }
            }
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
