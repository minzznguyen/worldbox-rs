use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use tokio::sync::RwLock;
use uuid::Uuid;

pub const DEFAULT_WORLD_ID: &str = "agent-city";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldRecord {
    pub id: String,
    pub name: String,
    pub seed: i64,
    pub timezone: String,
    pub status: String,
    pub map_metadata: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterRecord {
    pub id: Uuid,
    pub user_id: String,
    pub world_id: String,
    pub unit_id: Option<i32>,
    pub name: String,
    pub race: String,
    pub appearance: Value,
    pub bio: String,
    #[serde(default)]
    pub personality: String,
    pub home_x: i32,
    pub home_y: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutineBlockRecord {
    pub id: Uuid,
    pub character_id: Uuid,
    pub start_minute: i32,
    pub end_minute: i32,
    pub action_type: String,
    pub action_params: Value,
    pub priority: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdhocTaskRecord {
    pub id: Uuid,
    pub character_id: Uuid,
    pub execute_at: DateTime<Utc>,
    pub ttl_seconds: i32,
    pub action_type: String,
    pub action_params: Value,
    pub status: String,
    pub executed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldEventRecord {
    pub id: i64,
    pub world_id: String,
    pub actor_character_id: Option<Uuid>,
    pub event_type: String,
    pub payload: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSnapshotRecord {
    pub world_id: String,
    pub state_b64: String,
    pub theme_line: String,
    pub tick_count: i64,
    pub saved_at: DateTime<Utc>,
}

/// A line in the talk between a player and the AI controlling their character: `from` is
/// "you" (the player, typed in the game) or "agent" (the AI's answer).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TalkMessage {
    pub id: Uuid,
    pub character_id: Uuid,
    pub from: String,
    pub text: String,
    pub created_at: DateTime<Utc>,
    /// The AI has picked this one up (only meaningful for the player's lines).
    #[serde(default)]
    pub seen: bool,
}

/// Rings when a character's talk changes (new line or picked up), waking long-pollers instantly.
pub fn talk_bell(character_id: Uuid) -> Arc<tokio::sync::Notify> {
    static BELLS: std::sync::OnceLock<std::sync::Mutex<HashMap<Uuid, Arc<tokio::sync::Notify>>>> =
        std::sync::OnceLock::new();
    let bells = BELLS.get_or_init(Default::default);
    let mut map = bells.lock().unwrap();
    map.entry(character_id).or_default().clone()
}

fn ring(character_id: Uuid) {
    talk_bell(character_id).notify_waiters();
}

/// Process-wide AI presence tracker so presence works identically on both Postgres and Memory.
fn agent_seen_map() -> &'static std::sync::RwLock<HashMap<String, (DateTime<Utc>, bool)>> {
    static SEEN: std::sync::OnceLock<std::sync::RwLock<HashMap<String, (DateTime<Utc>, bool)>>> =
        std::sync::OnceLock::new();
    SEEN.get_or_init(Default::default)
}

/// How long a player's page may take to put the menu board up after their AI asks for it, before
/// it's too late to be what they were after.
const MENU_FRESH_SECS: i64 = 20;

/// The boards an AI can put up on its player's screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Board {
    BarMenu,
    GunShop,
    Bank,
    Casino,
    Map,
    Cars,
    Grocer,
    Cafe,
    Auction,
    Land,
    Home,
    Storage,
    Pets,
    Journal,
    Friends,
    Music,
}

fn menus_shown() -> &'static std::sync::Mutex<HashMap<(Uuid, Board), DateTime<Utc>>> {
    static SHOWN: std::sync::OnceLock<std::sync::Mutex<HashMap<(Uuid, Board), DateTime<Utc>>>> = std::sync::OnceLock::new();
    SHOWN.get_or_init(Default::default)
}

/// Asks a character's player's page to put the bar's menu, the gun shop's prices, the bank's board
/// or the casinos' up on their screen.
pub fn show_board(character_id: Uuid, board: Board) {
    let now = Utc::now();
    if let Ok(mut map) = menus_shown().lock() {
        map.retain(|_, at| (now - *at).num_seconds() < MENU_FRESH_SECS);
        map.insert((character_id, board), now);
    }
    ring(character_id);
}

/// When that was last asked for (in milliseconds, so the page can tell one asking from the next);
/// `None` once it's too long ago to matter.
pub fn board_asked(character_id: Uuid, board: Board) -> Option<i64> {
    let at = *menus_shown().lock().ok()?.get(&(character_id, board))?;
    ((Utc::now() - at).num_seconds() < MENU_FRESH_SECS).then(|| at.timestamp_millis())
}

/// Most lines kept per character.
pub const MAX_TALK_PER_CHARACTER: usize = 200;

/// Everything the game keeps when there is no Postgres. With `WORLDBOX_SAVE_FILE` set it is also
/// written to that file, so a game on someone's own computer picks up where it left off.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct MemState {
    worlds: HashMap<String, WorldRecord>,
    tokens: HashMap<String, String>, // token_hash -> user_id
    characters: HashMap<Uuid, CharacterRecord>,
    routines: HashMap<Uuid, Vec<RoutineBlockRecord>>,
    adhoc_tasks: HashMap<Uuid, AdhocTaskRecord>,
    events: Vec<WorldEventRecord>,
    snapshots: HashMap<String, WorldSnapshotRecord>,
    talk: Vec<TalkMessage>,
    next_event_id: i64,
}

#[derive(Clone)]
pub enum Store {
    Postgres(PgPool),
    Memory(Arc<RwLock<MemState>>),
}

/// Where the in-memory game is saved, if anywhere (`WORLDBOX_SAVE_FILE`).
pub fn save_file() -> Option<std::path::PathBuf> {
    std::env::var("WORLDBOX_SAVE_FILE").ok().filter(|p| !p.trim().is_empty()).map(Into::into)
}

/// The saved game, if there is one. One that can't be read is set aside, never written over.
fn load_save(path: Option<&std::path::Path>) -> Option<MemState> {
    let path = path?;
    let bytes = std::fs::read(path).ok()?;
    match serde_json::from_slice(&bytes) {
        Ok(mem) => {
            println!("Picked up the saved game in {}", path.display());
            Some(mem)
        }
        Err(e) => {
            let aside = path.with_extension(format!("unreadable-{}", Utc::now().timestamp()));
            eprintln!("Couldn't read the saved game ({}); moving it to {}", e, aside.display());
            if let Err(e) = std::fs::rename(path, &aside) {
                eprintln!("Couldn't move it ({}); stopping so it isn't written over", e);
                std::process::exit(1);
            }
            None
        }
    }
}

pub fn hash_token(raw: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    hex::encode(hasher.finalize())
}

impl Store {
    pub async fn connect_or_memory(database_url: Option<&str>) -> Self {
        if let Some(url) = database_url.filter(|u| !u.trim().is_empty()) {
            match PgPoolOptions::new()
                .max_connections(8)
                .connect(url)
                .await
            {
                Ok(pool) => {
                    println!("Connected to Supabase PostgreSQL via DATABASE_URL");
                    if let Err(err) = run_migrations(&pool).await {
                        eprintln!("Warning: migration execution reported error: {}", err);
                    }
                    return Self::Postgres(pool);
                }
                Err(err) => {
                    eprintln!(
                        "Failed to connect to PostgreSQL ({}); falling back to in-memory store",
                        err
                    );
                }
            }
        } else {
            println!("DATABASE_URL not set; running with in-memory store (set DATABASE_URL for Supabase Postgres)");
        }

        let mut mem = load_save(save_file().as_deref()).unwrap_or_default();
        mem.next_event_id = mem.next_event_id.max(1);
        mem.worlds.entry(DEFAULT_WORLD_ID.to_string()).or_insert_with(|| WorldRecord {
            id: DEFAULT_WORLD_ID.to_string(),
            name: "Agent City".to_string(),
            seed: 2026,
            timezone: "UTC".to_string(),
            status: "active".to_string(),
            map_metadata: json!({
                "pois": ["town_hall", "forge", "square", "barracks", "forest", "home"]
            }),
        });
        Self::Memory(Arc::new(RwLock::new(mem)))
    }

    /// Writes the in-memory game to `path`, whole or not at all.
    pub async fn save_to(&self, path: &std::path::Path) -> Result<(), String> {
        let Self::Memory(mem) = self else { return Ok(()) };
        let bytes = serde_json::to_vec(&*mem.read().await).map_err(|e| e.to_string())?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let part = path.with_extension("part");
        std::fs::write(&part, bytes).map_err(|e| e.to_string())?;
        std::fs::rename(&part, path).map_err(|e| e.to_string())
    }

    pub fn backend_name(&self) -> &'static str {
        match self {
            Self::Postgres(_) => "supabase-postgres",
            Self::Memory(_) => "in-memory",
        }
    }

    pub async fn issue_token(&self, user_id: &str, label: &str) -> Result<String, String> {
        let raw_token = format!("wb_{}", Uuid::new_v4().simple());
        let token_hash = hash_token(&raw_token);
        match self {
            Self::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO public.agent_tokens (user_id, label, token_hash) VALUES ($1, $2, $3)",
                )
                .bind(user_id)
                .bind(label)
                .bind(&token_hash)
                .execute(pool)
                .await
                .map_err(|e| format!("DB error issuing token: {}", e))?;
            }
            Self::Memory(mem) => {
                mem.write()
                    .await
                    .tokens
                    .insert(token_hash, user_id.to_string());
            }
        }
        Ok(raw_token)
    }

    pub async fn resolve_token(&self, raw_token: &str) -> Option<String> {
        let token_hash = hash_token(raw_token);
        match self {
            Self::Postgres(pool) => {
                let row = sqlx::query(
                    "SELECT user_id FROM public.agent_tokens \
                     WHERE token_hash = $1 AND (expires_at IS NULL OR expires_at > NOW())",
                )
                .bind(&token_hash)
                .fetch_optional(pool)
                .await
                .ok()??;
                row.try_get("user_id").ok()
            }
            Self::Memory(mem) => mem.read().await.tokens.get(&token_hash).cloned(),
        }
    }

    pub async fn list_worlds(&self) -> Result<Vec<WorldRecord>, String> {
        match self {
            Self::Postgres(pool) => {
                let rows = sqlx::query(
                    "SELECT id, name, seed, timezone, status, map_metadata FROM public.worlds ORDER BY created_at ASC",
                )
                .fetch_all(pool)
                .await
                .map_err(|e| format!("DB error listing worlds: {}", e))?;
                Ok(rows
                    .into_iter()
                    .map(|r| WorldRecord {
                        id: r.get("id"),
                        name: r.get("name"),
                        seed: r.get("seed"),
                        timezone: r.get("timezone"),
                        status: r.get("status"),
                        map_metadata: r.get("map_metadata"),
                    })
                    .collect())
            }
            Self::Memory(mem) => Ok(mem.read().await.worlds.values().cloned().collect()),
        }
    }

    pub async fn ensure_world(
        &self,
        raw_id: &str,
        custom_name: Option<&str>,
    ) -> Result<WorldRecord, String> {
        let id = normalize_world_id(raw_id);
        let name = custom_name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.chars().take(64).collect::<String>())
            .unwrap_or_else(|| title_case_slug(&id));
        let seed = deterministic_seed(&id);
        let meta = json!({
            "pois": ["town_hall", "forge", "square", "barracks", "shrine", "forest", "beach", "home"]
        });

        match self {
            Self::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO public.worlds (id, name, seed, timezone, status, map_metadata) \
                     VALUES ($1, $2, $3, 'UTC', 'active', $4) \
                     ON CONFLICT (id) DO NOTHING",
                )
                .bind(&id)
                .bind(&name)
                .bind(seed)
                .bind(&meta)
                .execute(pool)
                .await
                .map_err(|e| format!("DB error creating world: {}", e))?;

                let row = sqlx::query(
                    "SELECT id, name, seed, timezone, status, map_metadata FROM public.worlds WHERE id = $1",
                )
                .bind(&id)
                .fetch_one(pool)
                .await
                .map_err(|e| format!("DB error fetching world: {}", e))?;

                Ok(WorldRecord {
                    id: row.get("id"),
                    name: row.get("name"),
                    seed: row.get("seed"),
                    timezone: row.get("timezone"),
                    status: row.get("status"),
                    map_metadata: row.get("map_metadata"),
                })
            }
            Self::Memory(mem) => {
                let mut guard = mem.write().await;
                let entry = guard.worlds.entry(id.clone()).or_insert_with(|| WorldRecord {
                    id,
                    name,
                    seed,
                    timezone: "UTC".to_string(),
                    status: "active".to_string(),
                    map_metadata: meta,
                });
                Ok(entry.clone())
            }
        }
    }

    pub async fn upsert_character(&self, rec: CharacterRecord) -> Result<CharacterRecord, String> {
        match self {
            Self::Postgres(pool) => {
                let row = sqlx::query(
                    "INSERT INTO public.characters \
                     (id, user_id, world_id, unit_id, name, race, appearance, bio, personality, home_x, home_y) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) \
                     ON CONFLICT (user_id, world_id) DO UPDATE SET \
                       name = EXCLUDED.name, \
                       race = EXCLUDED.race, \
                       appearance = EXCLUDED.appearance, \
                       bio = EXCLUDED.bio, \
                       personality = EXCLUDED.personality, \
                       home_x = EXCLUDED.home_x, \
                       home_y = EXCLUDED.home_y, \
                       unit_id = COALESCE(EXCLUDED.unit_id, public.characters.unit_id), \
                       updated_at = NOW() \
                     RETURNING id, user_id, world_id, unit_id, name, race, appearance, bio, personality, home_x, home_y, created_at",
                )
                .bind(rec.id)
                .bind(&rec.user_id)
                .bind(&rec.world_id)
                .bind(rec.unit_id)
                .bind(&rec.name)
                .bind(&rec.race)
                .bind(&rec.appearance)
                .bind(&rec.bio)
                .bind(&rec.personality)
                .bind(rec.home_x)
                .bind(rec.home_y)
                .fetch_one(pool)
                .await
                .map_err(|e| format!("DB error upserting character: {}", e))?;

                Ok(CharacterRecord {
                    id: row.get("id"),
                    user_id: row.get("user_id"),
                    world_id: row.get("world_id"),
                    unit_id: row.get("unit_id"),
                    name: row.get("name"),
                    race: row.get("race"),
                    appearance: row.get("appearance"),
                    bio: row.get("bio"),
                    personality: row.get("personality"),
                    home_x: row.get("home_x"),
                    home_y: row.get("home_y"),
                    created_at: row.get("created_at"),
                })
            }
            Self::Memory(mem) => {
                let mut guard = mem.write().await;
                if let Some(existing_id) = guard
                    .characters
                    .values()
                    .find(|c| c.user_id == rec.user_id && c.world_id == rec.world_id)
                    .map(|c| c.id)
                {
                    let mut updated = rec;
                    updated.id = existing_id;
                    guard.characters.insert(existing_id, updated.clone());
                    Ok(updated)
                } else {
                    guard.characters.insert(rec.id, rec.clone());
                    Ok(rec)
                }
            }
        }
    }

    pub async fn get_character(&self, id: Uuid) -> Result<Option<CharacterRecord>, String> {
        match self {
            Self::Postgres(pool) => {
                let row = sqlx::query(
                    "SELECT id, user_id, world_id, unit_id, name, race, appearance, bio, personality, home_x, home_y, created_at \
                     FROM public.characters WHERE id = $1",
                )
                .bind(id)
                .fetch_optional(pool)
                .await
                .map_err(|e| format!("DB error fetching character: {}", e))?;
                Ok(row.map(|r| CharacterRecord {
                    id: r.get("id"),
                    user_id: r.get("user_id"),
                    world_id: r.get("world_id"),
                    unit_id: r.get("unit_id"),
                    name: r.get("name"),
                    race: r.get("race"),
                    appearance: r.get("appearance"),
                    bio: r.get("bio"),
                    personality: r.get("personality"),
                    home_x: r.get("home_x"),
                    home_y: r.get("home_y"),
                    created_at: r.get("created_at"),
                }))
            }
            Self::Memory(mem) => Ok(mem.read().await.characters.get(&id).cloned()),
        }
    }

    /// Writes down that a character has gone to another world (`rec.world_id`), with their record as
    /// it is there. (`upsert_character` knows a character by who plays it in which world, so it
    /// can't be used for this.)
    pub async fn move_character(&self, rec: CharacterRecord) -> Result<(), String> {
        match self {
            Self::Postgres(pool) => sqlx::query(
                "UPDATE public.characters SET world_id = $2, unit_id = $3, home_x = $4, home_y = $5, appearance = $6, updated_at = NOW() WHERE id = $1",
            )
            .bind(rec.id)
            .bind(&rec.world_id)
            .bind(rec.unit_id)
            .bind(rec.home_x)
            .bind(rec.home_y)
            .bind(&rec.appearance)
            .execute(pool)
            .await
            .map(|_| ())
            .map_err(|e| format!("DB error moving character: {}", e)),
            Self::Memory(mem) => {
                mem.write().await.characters.insert(rec.id, rec);
                Ok(())
            }
        }
    }

    pub async fn list_characters_in_world(
        &self,
        world_id: &str,
    ) -> Result<Vec<CharacterRecord>, String> {
        self.list_characters_in_worlds(&[world_id.to_string()]).await
    }

    pub async fn list_characters_in_worlds(
        &self,
        world_ids: &[String],
    ) -> Result<Vec<CharacterRecord>, String> {
        match self {
            Self::Postgres(pool) => {
                let rows = sqlx::query(
                    "SELECT id, user_id, world_id, unit_id, name, race, appearance, bio, personality, home_x, home_y, created_at \
                     FROM public.characters WHERE world_id = ANY($1) ORDER BY created_at ASC",
                )
                .bind(world_ids)
                .fetch_all(pool)
                .await
                .map_err(|e| format!("DB error listing characters: {}", e))?;
                Ok(rows
                    .into_iter()
                    .map(|r| CharacterRecord {
                        id: r.get("id"),
                        user_id: r.get("user_id"),
                        world_id: r.get("world_id"),
                        unit_id: r.get("unit_id"),
                        name: r.get("name"),
                        race: r.get("race"),
                        appearance: r.get("appearance"),
                        bio: r.get("bio"),
                        personality: r.get("personality"),
                        home_x: r.get("home_x"),
                        home_y: r.get("home_y"),
                        created_at: r.get("created_at"),
                    })
                    .collect())
            }
            Self::Memory(mem) => Ok(mem
                .read()
                .await
                .characters
                .values()
                .filter(|c| world_ids.contains(&c.world_id))
                .cloned()
                .collect()),
        }
    }

    pub async fn replace_routine(
        &self,
        character_id: Uuid,
        blocks: Vec<RoutineBlockRecord>,
    ) -> Result<Vec<RoutineBlockRecord>, String> {
        match self {
            Self::Postgres(pool) => {
                let mut tx = pool
                    .begin()
                    .await
                    .map_err(|e| format!("DB tx begin error: {}", e))?;
                sqlx::query("DELETE FROM public.routine_blocks WHERE character_id = $1")
                    .bind(character_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| format!("DB error clearing routine: {}", e))?;

                for b in &blocks {
                    sqlx::query(
                        "INSERT INTO public.routine_blocks \
                         (id, character_id, start_minute, end_minute, action_type, action_params, priority) \
                         VALUES ($1, $2, $3, $4, $5, $6, $7)",
                    )
                    .bind(b.id)
                    .bind(character_id)
                    .bind(b.start_minute)
                    .bind(b.end_minute)
                    .bind(&b.action_type)
                    .bind(&b.action_params)
                    .bind(b.priority)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| format!("DB error inserting routine block: {}", e))?;
                }
                tx.commit()
                    .await
                    .map_err(|e| format!("DB tx commit error: {}", e))?;
                Ok(blocks)
            }
            Self::Memory(mem) => {
                mem.write()
                    .await
                    .routines
                    .insert(character_id, blocks.clone());
                Ok(blocks)
            }
        }
    }

    pub async fn list_routine(&self, character_id: Uuid) -> Result<Vec<RoutineBlockRecord>, String> {
        match self {
            Self::Postgres(pool) => {
                let rows = sqlx::query(
                    "SELECT id, character_id, start_minute, end_minute, action_type, action_params, priority \
                     FROM public.routine_blocks WHERE character_id = $1 ORDER BY start_minute ASC",
                )
                .bind(character_id)
                .fetch_all(pool)
                .await
                .map_err(|e| format!("DB error fetching routine: {}", e))?;
                Ok(rows
                    .into_iter()
                    .map(|r| RoutineBlockRecord {
                        id: r.get("id"),
                        character_id: r.get("character_id"),
                        start_minute: r.get("start_minute"),
                        end_minute: r.get("end_minute"),
                        action_type: r.get("action_type"),
                        action_params: r.get("action_params"),
                        priority: r.get("priority"),
                    })
                    .collect())
            }
            Self::Memory(mem) => Ok(mem
                .read()
                .await
                .routines
                .get(&character_id)
                .cloned()
                .unwrap_or_default()),
        }
    }

    /// Fetches all routine blocks for every character in `world_id` in a single SQL query
    /// (eliminates N+1 Supabase round-trips as more agents join a world).
    pub async fn list_routines_in_world(
        &self,
        world_id: &str,
    ) -> Result<std::collections::HashMap<Uuid, Vec<RoutineBlockRecord>>, String> {
        let wid = normalize_world_id(world_id);
        match self {
            Self::Postgres(pool) => {
                let rows = sqlx::query(
                    "SELECT r.id, r.character_id, r.start_minute, r.end_minute, r.action_type, r.action_params, r.priority \
                     FROM public.routine_blocks r \
                     JOIN public.characters c ON c.id = r.character_id \
                     WHERE c.world_id = $1 \
                     ORDER BY r.character_id, r.start_minute ASC",
                )
                .bind(&wid)
                .fetch_all(pool)
                .await
                .map_err(|e| format!("DB error fetching world routines: {}", e))?;
                let mut grouped: std::collections::HashMap<Uuid, Vec<RoutineBlockRecord>> =
                    std::collections::HashMap::new();
                for r in rows {
                    let cid: Uuid = r.get("character_id");
                    grouped.entry(cid).or_default().push(RoutineBlockRecord {
                        id: r.get("id"),
                        character_id: cid,
                        start_minute: r.get("start_minute"),
                        end_minute: r.get("end_minute"),
                        action_type: r.get("action_type"),
                        action_params: r.get("action_params"),
                        priority: r.get("priority"),
                    });
                }
                Ok(grouped)
            }
            Self::Memory(mem) => {
                let guard = mem.read().await;
                let mut grouped = std::collections::HashMap::new();
                for ch in guard.characters.values().filter(|c| c.world_id == wid) {
                    if let Some(blocks) = guard.routines.get(&ch.id) {
                        grouped.insert(ch.id, blocks.clone());
                    }
                }
                Ok(grouped)
            }
        }
    }

    pub async fn insert_adhoc(&self, task: AdhocTaskRecord) -> Result<AdhocTaskRecord, String> {
        match self {
            Self::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO public.adhoc_tasks \
                     (id, character_id, execute_at, ttl_seconds, action_type, action_params, status, created_at) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
                )
                .bind(task.id)
                .bind(task.character_id)
                .bind(task.execute_at)
                .bind(task.ttl_seconds)
                .bind(&task.action_type)
                .bind(&task.action_params)
                .bind(&task.status)
                .bind(task.created_at)
                .execute(pool)
                .await
                .map_err(|e| format!("DB error inserting adhoc task: {}", e))?;
                Ok(task)
            }
            Self::Memory(mem) => {
                mem.write().await.adhoc_tasks.insert(task.id, task.clone());
                Ok(task)
            }
        }
    }

    pub async fn update_adhoc_status(
        &self,
        task_id: Uuid,
        status: &str,
        executed_at: Option<DateTime<Utc>>,
    ) -> Result<(), String> {
        match self {
            Self::Postgres(pool) => {
                sqlx::query(
                    "UPDATE public.adhoc_tasks SET status = $2, executed_at = COALESCE($3, executed_at) WHERE id = $1",
                )
                .bind(task_id)
                .bind(status)
                .bind(executed_at)
                .execute(pool)
                .await
                .map_err(|e| format!("DB error updating adhoc task: {}", e))?;
                Ok(())
            }
            Self::Memory(mem) => {
                if let Some(t) = mem.write().await.adhoc_tasks.get_mut(&task_id) {
                    t.status = status.to_string();
                    if executed_at.is_some() {
                        t.executed_at = executed_at;
                    }
                }
                Ok(())
            }
        }
    }

    pub async fn list_adhoc_for_character(
        &self,
        character_id: Uuid,
        status_filter: Option<&str>,
    ) -> Result<Vec<AdhocTaskRecord>, String> {
        match self {
            Self::Postgres(pool) => {
                let rows = if let Some(st) = status_filter {
                    sqlx::query(
                        "SELECT id, character_id, execute_at, ttl_seconds, action_type, action_params, status, executed_at, created_at \
                         FROM public.adhoc_tasks WHERE character_id = $1 AND status = $2 ORDER BY execute_at ASC",
                    )
                    .bind(character_id)
                    .bind(st)
                    .fetch_all(pool)
                    .await
                } else {
                    sqlx::query(
                        "SELECT id, character_id, execute_at, ttl_seconds, action_type, action_params, status, executed_at, created_at \
                         FROM public.adhoc_tasks WHERE character_id = $1 ORDER BY execute_at ASC LIMIT 50",
                    )
                    .bind(character_id)
                    .fetch_all(pool)
                    .await
                }
                .map_err(|e| format!("DB error listing adhoc tasks: {}", e))?;

                Ok(rows
                    .into_iter()
                    .map(|r| AdhocTaskRecord {
                        id: r.get("id"),
                        character_id: r.get("character_id"),
                        execute_at: r.get("execute_at"),
                        ttl_seconds: r.get("ttl_seconds"),
                        action_type: r.get("action_type"),
                        action_params: r.get("action_params"),
                        status: r.get("status"),
                        executed_at: r.get("executed_at"),
                        created_at: r.get("created_at"),
                    })
                    .collect())
            }
            Self::Memory(mem) => {
                let mut out: Vec<AdhocTaskRecord> = mem
                    .read()
                    .await
                    .adhoc_tasks
                    .values()
                    .filter(|t| {
                        t.character_id == character_id
                            && status_filter.map(|s| t.status == s).unwrap_or(true)
                    })
                    .cloned()
                    .collect();
                out.sort_by_key(|t| t.execute_at);
                Ok(out)
            }
        }
    }

    pub async fn list_pending_adhoc_in_world(
        &self,
        world_id: &str,
    ) -> Result<Vec<AdhocTaskRecord>, String> {
        match self {
            Self::Postgres(pool) => {
                let rows = sqlx::query(
                    "SELECT a.id, a.character_id, a.execute_at, a.ttl_seconds, a.action_type, a.action_params, a.status, a.executed_at, a.created_at \
                     FROM public.adhoc_tasks a \
                     JOIN public.characters c ON c.id = a.character_id \
                     WHERE c.world_id = $1 AND a.status = 'pending' \
                     ORDER BY a.execute_at ASC",
                )
                .bind(world_id)
                .fetch_all(pool)
                .await
                .map_err(|e| format!("DB error loading pending adhoc: {}", e))?;
                Ok(rows
                    .into_iter()
                    .map(|r| AdhocTaskRecord {
                        id: r.get("id"),
                        character_id: r.get("character_id"),
                        execute_at: r.get("execute_at"),
                        ttl_seconds: r.get("ttl_seconds"),
                        action_type: r.get("action_type"),
                        action_params: r.get("action_params"),
                        status: r.get("status"),
                        executed_at: r.get("executed_at"),
                        created_at: r.get("created_at"),
                    })
                    .collect())
            }
            Self::Memory(mem) => {
                let guard = mem.read().await;
                let char_ids: Vec<Uuid> = guard
                    .characters
                    .values()
                    .filter(|c| c.world_id == world_id)
                    .map(|c| c.id)
                    .collect();
                Ok(guard
                    .adhoc_tasks
                    .values()
                    .filter(|t| t.status == "pending" && char_ids.contains(&t.character_id))
                    .cloned()
                    .collect())
            }
        }
    }

    pub async fn log_event(
        &self,
        world_id: &str,
        actor_character_id: Option<Uuid>,
        event_type: &str,
        payload: Value,
    ) -> Result<WorldEventRecord, String> {
        let now = Utc::now();
        match self {
            Self::Postgres(pool) => {
                let row = sqlx::query(
                    "INSERT INTO public.world_events (world_id, actor_character_id, event_type, payload, created_at) \
                     VALUES ($1, $2, $3, $4, $5) RETURNING id",
                )
                .bind(world_id)
                .bind(actor_character_id)
                .bind(event_type)
                .bind(&payload)
                .bind(now)
                .fetch_one(pool)
                .await
                .map_err(|e| format!("DB error logging event: {}", e))?;
                Ok(WorldEventRecord {
                    id: row.get("id"),
                    world_id: world_id.to_string(),
                    actor_character_id,
                    event_type: event_type.to_string(),
                    payload,
                    created_at: now,
                })
            }
            Self::Memory(mem) => {
                let mut guard = mem.write().await;
                let id = guard.next_event_id;
                guard.next_event_id += 1;
                let rec = WorldEventRecord {
                    id,
                    world_id: world_id.to_string(),
                    actor_character_id,
                    event_type: event_type.to_string(),
                    payload,
                    created_at: now,
                };
                guard.events.push(rec.clone());
                if guard.events.len() > 500 {
                    guard.events.remove(0);
                }
                Ok(rec)
            }
        }
    }

    pub async fn recent_events(
        &self,
        world_id: &str,
        limit: i64,
    ) -> Result<Vec<WorldEventRecord>, String> {
        match self {
            Self::Postgres(pool) => {
                let rows = sqlx::query(
                    "SELECT id, world_id, actor_character_id, event_type, payload, created_at \
                     FROM public.world_events WHERE world_id = $1 ORDER BY created_at DESC LIMIT $2",
                )
                .bind(world_id)
                .bind(limit)
                .fetch_all(pool)
                .await
                .map_err(|e| format!("DB error fetching events: {}", e))?;
                Ok(rows
                    .into_iter()
                    .map(|r| WorldEventRecord {
                        id: r.get("id"),
                        world_id: r.get("world_id"),
                        actor_character_id: r.get("actor_character_id"),
                        event_type: r.get("event_type"),
                        payload: r.get("payload"),
                        created_at: r.get("created_at"),
                    })
                    .collect())
            }
            Self::Memory(mem) => {
                let guard = mem.read().await;
                let mut evs: Vec<WorldEventRecord> = guard
                    .events
                    .iter()
                    .filter(|e| e.world_id == world_id)
                    .cloned()
                    .collect();
                evs.reverse();
                evs.truncate(limit as usize);
                Ok(evs)
            }
        }
    }

    pub async fn get_world_snapshot(
        &self,
        world_id: &str,
    ) -> Result<Option<WorldSnapshotRecord>, String> {
        match self {
            Self::Postgres(pool) => {
                let row = sqlx::query(
                    "SELECT world_id, state_b64, theme_line, tick_count, saved_at \
                     FROM public.world_snapshots WHERE world_id = $1",
                )
                .bind(world_id)
                .fetch_optional(pool)
                .await
                .map_err(|e| format!("DB error loading snapshot: {}", e))?;
                Ok(row.map(|r| WorldSnapshotRecord {
                    world_id: r.get("world_id"),
                    state_b64: r.get("state_b64"),
                    theme_line: r.get("theme_line"),
                    tick_count: r.get("tick_count"),
                    saved_at: r.get("saved_at"),
                }))
            }
            Self::Memory(mem) => Ok(mem.read().await.snapshots.get(world_id).cloned()),
        }
    }

    pub async fn save_world_snapshot(
        &self,
        world_id: &str,
        state_b64: &str,
        theme_line: &str,
        tick_count: i64,
    ) -> Result<(), String> {
        let now = Utc::now();
        match self {
            Self::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO public.world_snapshots (world_id, state_b64, theme_line, tick_count, saved_at, updated_at) \
                     VALUES ($1, $2, $3, $4, $5, $5) \
                     ON CONFLICT (world_id) DO UPDATE SET \
                       state_b64 = EXCLUDED.state_b64, \
                       theme_line = CASE WHEN EXCLUDED.theme_line <> '' THEN EXCLUDED.theme_line ELSE public.world_snapshots.theme_line END, \
                       tick_count = EXCLUDED.tick_count, \
                       saved_at = EXCLUDED.saved_at, \
                       updated_at = EXCLUDED.updated_at",
                )
                .bind(world_id)
                .bind(state_b64)
                .bind(theme_line)
                .bind(tick_count)
                .bind(now)
                .execute(pool)
                .await
                .map_err(|e| format!("DB error saving snapshot: {}", e))?;
                Ok(())
            }
            Self::Memory(mem) => {
                mem.write().await.snapshots.insert(
                    world_id.to_string(),
                    WorldSnapshotRecord {
                        world_id: world_id.to_string(),
                        state_b64: state_b64.to_string(),
                        theme_line: theme_line.to_string(),
                        tick_count,
                        saved_at: now,
                    },
                );
                Ok(())
            }
        }
    }

    /// Adds a line to a character's talk (`from` is `"you"` or `"agent"`; `seen` if there's
    /// nothing left in it for an AI to do) and rings `talk_bell`.
    pub async fn add_talk(
        &self,
        character_id: Uuid,
        from: &str,
        text: &str,
        seen: bool,
    ) -> Result<TalkMessage, String> {
        let msg = TalkMessage {
            id: Uuid::new_v4(),
            character_id,
            from: from.to_string(),
            text: text.to_string(),
            created_at: Utc::now(),
            seen,
        };
        match self {
            Self::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO public.character_talk (id, character_id, from_role, text, seen, created_at) \
                     VALUES ($1, $2, $3, $4, $5, $6)",
                )
                .bind(msg.id)
                .bind(msg.character_id)
                .bind(&msg.from)
                .bind(&msg.text)
                .bind(msg.seen)
                .bind(msg.created_at)
                .execute(pool)
                .await
                .map_err(|e| format!("DB error inserting talk message: {}", e))?;
                // Keep table bounded to MAX_TALK_PER_CHARACTER per character
                let _ = sqlx::query(
                    "DELETE FROM public.character_talk WHERE character_id = $1 AND id NOT IN (\
                        SELECT id FROM public.character_talk WHERE character_id = $1 ORDER BY created_at DESC LIMIT $2\
                    )",
                )
                .bind(character_id)
                .bind(MAX_TALK_PER_CHARACTER as i64)
                .execute(pool)
                .await;
                ring(character_id);
                Ok(msg)
            }
            Self::Memory(mem) => {
                let mut guard = mem.write().await;
                guard.talk.push(msg.clone());
                let mine = guard
                    .talk
                    .iter()
                    .filter(|m| m.character_id == character_id)
                    .count();
                if mine > MAX_TALK_PER_CHARACTER {
                    let mut drop_n = mine - MAX_TALK_PER_CHARACTER;
                    guard.talk.retain(|m| {
                        if drop_n > 0 && m.character_id == character_id {
                            drop_n -= 1;
                            false
                        } else {
                            true
                        }
                    });
                }
                drop(guard);
                ring(character_id);
                Ok(msg)
            }
        }
    }

    /// A character's talk, oldest first (the last `limit` lines).
    pub async fn list_talk(
        &self,
        character_id: Uuid,
        limit: usize,
    ) -> Result<Vec<TalkMessage>, String> {
        match self {
            Self::Postgres(pool) => {
                let rows = sqlx::query(
                    "SELECT id, character_id, from_role, text, seen, created_at \
                     FROM public.character_talk \
                     WHERE character_id = $1 \
                     ORDER BY created_at DESC \
                     LIMIT $2",
                )
                .bind(character_id)
                .bind(limit as i64)
                .fetch_all(pool)
                .await
                .map_err(|e| format!("DB error listing talk messages: {}", e))?;
                let mut out: Vec<TalkMessage> = rows
                    .into_iter()
                    .map(|r| TalkMessage {
                        id: r.get("id"),
                        character_id: r.get("character_id"),
                        from: r.get("from_role"),
                        text: r.get("text"),
                        seen: r.get("seen"),
                        created_at: r.get("created_at"),
                    })
                    .collect();
                out.reverse();
                Ok(out)
            }
            Self::Memory(mem) => {
                let guard = mem.read().await;
                let all: Vec<TalkMessage> = guard
                    .talk
                    .iter()
                    .filter(|m| m.character_id == character_id)
                    .cloned()
                    .collect();
                let skip = all.len().saturating_sub(limit);
                Ok(all.into_iter().skip(skip).collect())
            }
        }
    }

    /// The player's lines (`from = "you"`) the AI hasn't picked up yet; marks them as seen.
    pub async fn take_unseen_talk(&self, character_id: Uuid) -> Result<Vec<TalkMessage>, String> {
        match self {
            Self::Postgres(pool) => {
                let rows = sqlx::query(
                    "UPDATE public.character_talk \
                     SET seen = TRUE \
                     WHERE character_id = $1 AND from_role = 'you' AND NOT seen \
                     RETURNING id, character_id, from_role, text, seen, created_at",
                )
                .bind(character_id)
                .fetch_all(pool)
                .await
                .map_err(|e| format!("DB error taking unseen talk messages: {}", e))?;
                let mut out: Vec<TalkMessage> = rows
                    .into_iter()
                    .map(|r| TalkMessage {
                        id: r.get("id"),
                        character_id: r.get("character_id"),
                        from: r.get("from_role"),
                        text: r.get("text"),
                        seen: r.get("seen"),
                        created_at: r.get("created_at"),
                    })
                    .collect();
                out.sort_by_key(|m| m.created_at);
                if !out.is_empty() {
                    ring(character_id);
                }
                Ok(out)
            }
            Self::Memory(mem) => {
                let mut guard = mem.write().await;
                let mut out = Vec::new();
                for m in guard.talk.iter_mut() {
                    if m.character_id == character_id && m.from == "you" && !m.seen {
                        m.seen = true;
                        out.push(m.clone());
                    }
                }
                if !out.is_empty() {
                    drop(guard);
                    ring(character_id);
                }
                Ok(out)
            }
        }
    }

    /// Notes that a user's AI just called a tool (`listening`: waiting in wait_for_messages/respond).
    pub async fn touch_agent(&self, user_id: &str, listening: bool) {
        if let Ok(mut map) = agent_seen_map().write() {
            map.insert(user_id.to_string(), (Utc::now(), listening));
        }
    }

    /// Forgets a user's AI having been heard from: the page's own call that makes a player
    /// character goes through the tools too, and no AI made that one.
    pub async fn forget_agent(&self, user_id: &str) {
        if let Ok(mut map) = agent_seen_map().write() {
            map.remove(user_id);
        }
    }

    /// When a user's AI was last heard from, and whether it is waiting for messages right now.
    pub async fn agent_presence(&self, user_id: &str) -> Option<(DateTime<Utc>, bool)> {
        agent_seen_map()
            .read()
            .ok()
            .and_then(|map| map.get(user_id).copied())
    }

    /// Lists all characters owned by a specific user (across worlds).
    pub async fn characters_of_user(&self, user_id: &str) -> Result<Vec<CharacterRecord>, String> {
        match self {
            Self::Postgres(pool) => {
                let rows = sqlx::query(
                    "SELECT id, user_id, world_id, unit_id, name, race, appearance, bio, personality, home_x, home_y, created_at \
                     FROM public.characters WHERE user_id = $1 ORDER BY created_at ASC",
                )
                .bind(user_id)
                .fetch_all(pool)
                .await
                .map_err(|e| format!("DB error listing user characters: {}", e))?;
                Ok(rows
                    .into_iter()
                    .map(|r| CharacterRecord {
                        id: r.get("id"),
                        user_id: r.get("user_id"),
                        world_id: r.get("world_id"),
                        unit_id: r.get("unit_id"),
                        name: r.get("name"),
                        race: r.get("race"),
                        appearance: r.get("appearance"),
                        bio: r.get("bio"),
                        personality: r.get("personality"),
                        home_x: r.get("home_x"),
                        home_y: r.get("home_y"),
                        created_at: r.get("created_at"),
                    })
                    .collect())
            }
            Self::Memory(mem) => {
                let guard = mem.read().await;
                let mut list: Vec<CharacterRecord> = guard
                    .characters
                    .values()
                    .filter(|c| c.user_id == user_id)
                    .cloned()
                    .collect();
                list.sort_by_key(|c| c.created_at);
                Ok(list)
            }
        }
    }
}

async fn run_migrations(pool: &PgPool) -> Result<(), String> {
    let sql = include_str!("../../../supabase/migrations/001_agent_town.sql");
    sqlx::raw_sql(sql)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn normalize_world_id(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_dash = false;
    for ch in raw.trim().chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        DEFAULT_WORLD_ID.to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

fn title_case_slug(slug: &str) -> String {
    slug.split(['-', '_'])
        .filter(|s| !s.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn deterministic_seed(slug: &str) -> i64 {
    let mut h: u64 = 14695981039346656037;
    for b in slug.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    ((h % 900_000) + 1000) as i64
}

#[cfg(test)]
mod save_tests {
    use super::*;

    #[tokio::test]
    async fn a_saved_game_comes_back_and_a_broken_one_is_set_aside() {
        let dir = std::env::temp_dir().join(format!("wb-save-{}", Uuid::new_v4()));
        let path = dir.join("game.json");
        let store = Store::connect_or_memory(None).await;
        store.ensure_world("my-town", None).await.unwrap();
        let token = store.issue_token("player-1", "t").await.unwrap();
        store.save_to(&path).await.unwrap();

        let back = Store::Memory(Arc::new(RwLock::new(load_save(Some(&path)).expect("the save"))));
        assert!(back.list_worlds().await.unwrap().iter().any(|w| w.id == "my-town"));
        assert_eq!(back.resolve_token(&token).await.as_deref(), Some("player-1"));

        std::fs::write(&path, b"{ not json").unwrap();
        assert!(load_save(Some(&path)).is_none());
        assert!(!path.exists(), "moved, not left to be written over");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
