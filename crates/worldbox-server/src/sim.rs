use std::sync::Arc;
use std::time::Duration;

use chrono::{Timelike, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;
use worldbox_core::{
    format_hhmm, ActionTarget, AdhocTask, AdhocTaskStatus, AgentAction, AgentActionKind,
    AgentScheduler, AgentStepEvent, Race, RoutineBlock, RoutineBlockInput, World,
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
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BroadcastMessage {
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
            let n = rt.scheduler.read().await.characters.len();
            counts.insert(id, n);
        }
        counts
    }
}

pub struct WorldRuntime {
    pub world_id: String,
    pub store: Store,
    pub world: RwLock<World>,
    pub scheduler: RwLock<AgentScheduler>,
    pub tx: broadcast::Sender<BroadcastMessage>,
}

impl WorldRuntime {
    pub async fn start(world_id: String, seed: u64, store: Store) -> Arc<Self> {
        let (tx, _rx) = broadcast::channel(256);
        let runtime = Arc::new(Self {
            world_id: world_id.clone(),
            store,
            world: RwLock::new(World::generate(seed)),
            scheduler: RwLock::new(AgentScheduler::new()),
            tx,
        });

        runtime.hydrate_from_store().await;

        let tick_rt = Arc::clone(&runtime);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(200)); // 5 Hz
            loop {
                interval.tick().await;
                tick_rt.step_once().await;
            }
        });

        runtime
    }

    async fn hydrate_from_store(&self) {
        let chars = match self.store.list_characters_in_world(&self.world_id).await {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Failed to hydrate characters: {}", e);
                return;
            }
        };

        for ch in chars {
            let routine_recs = self
                .store
                .list_routine(ch.id)
                .await
                .unwrap_or_default();
            let blocks: Vec<RoutineBlock> = routine_recs
                .into_iter()
                .filter_map(|r| routine_record_to_core(&r).ok())
                .collect();

            let race = parse_race(&ch.race);
            let mut world = self.world.write().await;
            let mut sched = self.scheduler.write().await;
            let _ = sched.register_character(
                &mut world,
                ch.id.to_string(),
                ch.user_id.clone(),
                ch.name.clone(),
                race,
                ch.bio.clone(),
                Some((ch.home_x.max(1) as usize, ch.home_y.max(1) as usize)),
                blocks,
            );
        }

        if let Ok(pending) = self.store.list_pending_adhoc_in_world(&self.world_id).await {
            let mut sched = self.scheduler.write().await;
            for t in pending {
                if let Ok(core_task) = adhoc_record_to_core(&t) {
                    let _ = sched.schedule_adhoc(core_task);
                }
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
        let now = Utc::now();
        let now_epoch = now.timestamp();
        let minute_of_day = (now.hour() * 60 + now.minute()) as u16;

        let (step_events, tick_msg) = {
            let mut world = self.world.write().await;
            let mut sched = self.scheduler.write().await;

            let evs = sched.step(&mut world, now_epoch, minute_of_day);
            world.tick();

            let msg = if world.tick_count % 2 == 0 {
                Some(BroadcastMessage::Tick {
                    world_id: self.world_id.clone(),
                    tick: world.tick_count,
                    clock_hhmm: format_hhmm(minute_of_day),
                    agents: collect_agent_snapshots(&world, &sched),
                })
            } else {
                None
            };
            (evs, msg)
        };

        if let Some(msg) = tick_msg {
            let _ = self.tx.send(msg);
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
    let topic = params
        .get("topic")
        .and_then(Value::as_str)
        .map(|s| s.to_string());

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
