use std::collections::{BinaryHeap, HashMap};
use std::cmp::Ordering;

use crate::village::{seats, travel};
use crate::world::{BuildingKind, Race, TileKind, Traits, World, WORLD_H, WORLD_W};

pub const MAX_ROUTINE_BLOCKS: usize = 16;
pub const MAX_PENDING_ADHOC_PER_CHARACTER: usize = 20;
pub const MAX_SAY_LENGTH: usize = 140;
pub const DEFAULT_ADHOC_TTL_SECS: i64 = 900; // 15 minutes
pub const DEFAULT_ADHOC_DURATION_TICKS: u16 = 25; // ~5 seconds at 5 Hz

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentActionKind {
    MoveTo,
    Work,
    Socialize,
    Say,
    Rest,
    Explore,
    Stop,
    Chill,
    ChopWood,
    MineStone,
    BuildBoat,
    BuildHome,
    BuildWall,
    Follow,
    CreateItem,
    CreateStructure,
    EquipItem,
}

impl AgentActionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MoveTo => "MOVE_TO",
            Self::Work => "WORK",
            Self::Socialize => "SOCIALIZE",
            Self::Say => "SAY",
            Self::Rest => "REST",
            Self::Explore => "EXPLORE",
            Self::Stop => "STOP",
            Self::Chill => "CHILL",
            Self::ChopWood => "CHOP_WOOD",
            Self::MineStone => "MINE_STONE",
            Self::BuildBoat => "BUILD_BOAT",
            Self::BuildHome => "BUILD_HOME",
            Self::BuildWall => "BUILD_WALL",
            Self::Follow => "FOLLOW",
            Self::CreateItem => "CREATE_ITEM",
            Self::CreateStructure => "CREATE_STRUCTURE",
            Self::EquipItem => "EQUIP_ITEM",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_uppercase().replace([' ', '-'], "_").as_str() {
            "MOVE_TO" | "MOVE" | "WALK" | "GO" | "SAIL" => Ok(Self::MoveTo),
            "WORK" | "CRAFT" | "FORGE" => Ok(Self::Work),
            "SOCIALIZE" | "CHAT" | "HANGOUT" => Ok(Self::Socialize),
            "SAY" | "ANNOUNCE" | "SPEAK" | "TALK" => Ok(Self::Say),
            "REST" | "SLEEP" | "GO_HOME" => Ok(Self::Rest),
            "EXPLORE" | "WANDER" | "ROAM" => Ok(Self::Explore),
            "STOP" | "PAUSE" | "HOLD" | "WAIT" | "STAY" | "IDLE" => Ok(Self::Stop),
            "CHILL" | "RELAX" | "LOUNGE" => Ok(Self::Chill),
            "CHOP_WOOD" | "CHOP" | "HARVEST_WOOD" | "FELL_TREES" => Ok(Self::ChopWood),
            "MINE_STONE" | "MINE" | "QUARRY" | "GATHER_STONE" => Ok(Self::MineStone),
            "BUILD_BOAT" | "CRAFT_BOAT" | "BOAT" => Ok(Self::BuildBoat),
            "BUILD_HOME" | "BUILD_HOUSE" | "BUILD" | "BUILD_BUILDING" => Ok(Self::BuildHome),
            "BUILD_WALL" | "WALL" => Ok(Self::BuildWall),
            "FOLLOW" | "MEET" | "FIND" | "VISIT" => Ok(Self::Follow),
            "CREATE_ITEM" | "CRAFT_ITEM" | "MAKE_ITEM" => Ok(Self::CreateItem),
            "CREATE_STRUCTURE" | "BUILD_CUSTOM" | "CREATE_BUILDING" | "BUILD_STATUE"
            | "CREATE_MASCOT" => Ok(Self::CreateStructure),
            "EQUIP_ITEM" | "HOLD_ITEM" | "EQUIP" | "UNEQUIP_ITEM" => Ok(Self::EquipItem),
            other => Err(format!(
                "Unsupported action_type '{}'. Allowed: MOVE_TO, SAY, STOP, CHILL, CHOP_WOOD, MINE_STONE, BUILD_BOAT, BUILD_HOME, BUILD_WALL, FOLLOW, CREATE_ITEM, CREATE_STRUCTURE, EQUIP_ITEM, WORK, SOCIALIZE, REST, EXPLORE",
                other
            )),
        }
    }
}

pub fn encode_create_item_spec(
    name: &str,
    category: &str,
    description: &str,
    qty: u16,
    art: &str,
    hold_style: &str,
    equip: bool,
) -> String {
    let clean = |s: &str| s.replace('\x1f', " ").trim().to_string();
    format!(
        "{}\x1f{}\x1f{}\x1f{}\x1f{}\x1f{}\x1f{}",
        clean(name),
        clean(category),
        clean(description),
        qty.clamp(1, 64),
        clean(art),
        clean(hold_style),
        if equip { "1" } else { "0" }
    )
}

pub fn decode_create_item_spec(
    raw: &str,
) -> Option<(String, String, String, u16, String, String, bool)> {
    let mut parts = raw.split('\x1f');
    let name = parts.next()?.trim().to_string();
    let category = parts.next().unwrap_or("artifact").trim().to_string();
    let description = parts.next().unwrap_or("").trim().to_string();
    let qty = parts
        .next()
        .and_then(|s| s.trim().parse::<u16>().ok())
        .unwrap_or(1)
        .clamp(1, 64);
    let art = parts.next()?.trim().to_string();
    let hold_style = parts.next().unwrap_or("").trim().to_string();
    let equip = parts.next().map(|s| s.trim() != "0").unwrap_or(true);
    if name.is_empty() || art.is_empty() {
        return None;
    }
    Some((name, category, description, qty, art, hold_style, equip))
}

pub fn encode_create_structure_spec(name: &str, footprint: u8, art: &str) -> String {
    let clean = |s: &str| s.replace('\x1f', " ").trim().to_string();
    format!("{}\x1f{}\x1f{}", clean(name), footprint.clamp(1, 3), clean(art))
}

pub fn decode_create_structure_spec(raw: &str) -> Option<(String, u8, String)> {
    let mut parts = raw.split('\x1f');
    let name = parts.next()?.trim().to_string();
    let footprint = parts
        .next()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .unwrap_or(2)
        .clamp(1, 3);
    let art = parts.next()?.trim().to_string();
    if name.is_empty() || art.is_empty() {
        return None;
    }
    Some((name, footprint, art))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionTarget {
    Poi(String),
    Coords(usize, usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentAction {
    pub kind: AgentActionKind,
    pub target: Option<ActionTarget>,
    pub message: Option<String>,
    pub topic: Option<String>,
}

impl AgentAction {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(msg) = &self.message {
            if msg.chars().count() > MAX_SAY_LENGTH {
                return Err(format!(
                    "Message exceeds maximum length of {} characters",
                    MAX_SAY_LENGTH
                ));
            }
        }
        if self.kind == AgentActionKind::Say {
            let empty = self
                .message
                .as_deref()
                .map(|m| m.trim().is_empty())
                .unwrap_or(true);
            if empty {
                return Err("SAY action requires a non-empty 'message'".to_string());
            }
        }
        if self.kind == AgentActionKind::CreateItem {
            let spec = self
                .topic
                .as_deref()
                .and_then(decode_create_item_spec)
                .ok_or_else(|| "CREATE_ITEM requires 'name' and 'art' pixel-art expression".to_string())?;
            World::validate_hold_style(&spec.5, &spec.1)?;
            crate::pixel_art::validate_creation_art(&spec.4, false)?;
        }
        if self.kind == AgentActionKind::CreateStructure {
            let spec = self
                .topic
                .as_deref()
                .and_then(decode_create_structure_spec)
                .ok_or_else(|| {
                    "CREATE_STRUCTURE requires 'name' and 'art' pixel-art expression".to_string()
                })?;
            crate::pixel_art::validate_creation_art(&spec.2, true)?;
        }
        if let Some(ActionTarget::Coords(x, y)) = &self.target {
            if *x >= WORLD_W || *y >= WORLD_H {
                return Err(format!(
                    "Target coordinates ({}, {}) out of world bounds ({}x{})",
                    x, y, WORLD_W, WORLD_H
                ));
            }
        }
        Ok(())
    }

    pub fn summary(&self) -> String {
        let target_str = match &self.target {
            Some(ActionTarget::Poi(p)) => format!(" @ {}", p),
            Some(ActionTarget::Coords(x, y)) => format!(" @ ({},{})", x, y),
            None => String::new(),
        };
        match self.kind {
            AgentActionKind::Say => format!(
                "SAY{}: \"{}\"",
                target_str,
                self.message.as_deref().unwrap_or("")
            ),
            other => format!("{}{}", other.as_str(), target_str),
        }
    }
}

/// Raw routine block input before midnight wrap-around normalization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutineBlockInput {
    pub id: String,
    pub start_minute: u16,
    pub end_minute: u16,
    pub action: AgentAction,
    pub priority: i32,
}

/// Normalized non-overlapping routine block with `0 <= start_minute < end_minute <= 1440`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutineBlock {
    pub id: String,
    pub start_minute: u16,
    pub end_minute: u16,
    pub action: AgentAction,
    pub priority: i32,
}

/// Parse "HH:MM" (00:00..24:00) into minutes since midnight.
pub fn parse_hhmm(raw: &str) -> Result<u16, String> {
    let trimmed = raw.trim();
    if trimmed == "24:00" {
        return Ok(1440);
    }
    let (hh_s, mm_s) = trimmed
        .split_once(':')
        .ok_or_else(|| format!("Invalid time '{}'; expected HH:MM", raw))?;
    let hh: u16 = hh_s
        .parse()
        .map_err(|_| format!("Invalid hour in '{}'", raw))?;
    let mm: u16 = mm_s
        .parse()
        .map_err(|_| format!("Invalid minute in '{}'", raw))?;
    if hh > 23 || mm > 59 {
        return Err(format!("Time '{}' out of range (00:00..23:59)", raw));
    }
    Ok(hh * 60 + mm)
}

pub fn format_hhmm(minute: u16) -> String {
    if minute >= 1440 {
        return "24:00".to_string();
    }
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// Validates and normalizes daily routine blocks:
/// - Splits midnight wrap-around blocks (e.g. 22:00..06:00 -> 22:00..24:00 and 00:00..06:00)
/// - Sorts by start_minute
/// - Rejects overlapping blocks with a clear error message
pub fn validate_and_normalize_routine(
    inputs: Vec<RoutineBlockInput>,
) -> Result<Vec<RoutineBlock>, String> {
    if inputs.len() > MAX_ROUTINE_BLOCKS {
        return Err(format!(
            "Routine has {} blocks; maximum allowed is {}",
            inputs.len(),
            MAX_ROUTINE_BLOCKS
        ));
    }

    let mut normalized = Vec::with_capacity(inputs.len() + 2);
    for blk in inputs {
        blk.action.validate()?;
        if blk.start_minute >= 1440 {
            return Err(format!(
                "Invalid start_minute {} (must be < 1440)",
                blk.start_minute
            ));
        }
        if blk.end_minute > 1440 {
            return Err(format!(
                "Invalid end_minute {} (must be <= 1440)",
                blk.end_minute
            ));
        }
        if blk.start_minute == blk.end_minute {
            return Err(format!(
                "Routine block '{}' has zero duration ({}..{})",
                blk.id,
                format_hhmm(blk.start_minute),
                format_hhmm(blk.end_minute)
            ));
        }

        if blk.start_minute < blk.end_minute {
            normalized.push(RoutineBlock {
                id: blk.id,
                start_minute: blk.start_minute,
                end_minute: blk.end_minute,
                action: blk.action,
                priority: blk.priority,
            });
        } else {
            // Midnight wrap-around: e.g., 22:00 (1320) -> 06:00 (360)
            normalized.push(RoutineBlock {
                id: format!("{}:part1", blk.id),
                start_minute: blk.start_minute,
                end_minute: 1440,
                action: blk.action.clone(),
                priority: blk.priority,
            });
            if blk.end_minute > 0 {
                normalized.push(RoutineBlock {
                    id: format!("{}:part2", blk.id),
                    start_minute: 0,
                    end_minute: blk.end_minute,
                    action: blk.action,
                    priority: blk.priority,
                });
            }
        }
    }

    normalized.sort_by_key(|b| (b.start_minute, b.end_minute));

    for pair in normalized.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        if a.end_minute > b.start_minute {
            return Err(format!(
                "Overlapping routine blocks: {}..{} overlaps with {}..{}",
                format_hhmm(a.start_minute),
                format_hhmm(a.end_minute),
                format_hhmm(b.start_minute),
                format_hhmm(b.end_minute)
            ));
        }
    }

    Ok(normalized)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdhocTaskStatus {
    Pending,
    Running,
    Completed,
    Expired,
    Cancelled,
}

impl AdhocTaskStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Expired => "expired",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "running" => Self::Running,
            "completed" => Self::Completed,
            "expired" => Self::Expired,
            "cancelled" => Self::Cancelled,
            _ => Self::Pending,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdhocTask {
    pub id: String,
    pub character_id: String,
    pub execute_at_epoch_secs: i64,
    pub ttl_seconds: i64,
    pub action: AgentAction,
    pub status: AdhocTaskStatus,
    pub created_at_epoch_secs: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveBehavior {
    Emergency {
        reason: String,
    },
    Adhoc {
        task_id: String,
        action: AgentAction,
        ticks_remaining: u16,
        announced: bool,
    },
    Routine {
        block_id: String,
        action: AgentAction,
    },
    Idle,
}

impl ActiveBehavior {
    pub fn tier_name(&self) -> &'static str {
        match self {
            Self::Emergency { .. } => "EMERGENCY",
            Self::Adhoc { .. } => "AD-HOC",
            Self::Routine { .. } => "ROUTINE",
            Self::Idle => "IDLE",
        }
    }

    pub fn label(&self) -> String {
        match self {
            Self::Emergency { reason } => format!("Emergency: {}", reason),
            Self::Adhoc { action, .. } => format!("Ad-hoc: {}", action.summary()),
            Self::Routine { action, .. } => format!("Routine: {}", action.summary()),
            Self::Idle => "Idle / Autonomous".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AgentCharacter {
    pub character_id: String,
    pub user_id: String,
    pub unit_id: u32,
    pub name: String,
    pub race: Race,
    pub bio: String,
    pub home: (usize, usize),
    pub routine: Vec<RoutineBlock>,
    pub active: ActiveBehavior,
    pub last_spoken: Option<String>,
}

/// Events emitted by `AgentScheduler::step` so the server can persist state transitions
/// to Supabase and broadcast deltas to WebSocket spectators.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentStepEvent {
    AdhocStarted {
        character_id: String,
        task_id: String,
        summary: String,
    },
    AdhocCompleted {
        character_id: String,
        task_id: String,
        summary: String,
    },
    AdhocExpired {
        character_id: String,
        task_id: String,
    },
    RoutineStarted {
        character_id: String,
        block_id: String,
        summary: String,
    },
    EmergencyTriggered {
        character_id: String,
        reason: String,
    },
    CharacterSpoke {
        character_id: String,
        speaker_name: String,
        message: String,
        x: usize,
        y: usize,
    },
}

/// Min-heap key for due ad-hoc tasks (earliest `execute_at`, then FIFO by `created_at`).
#[derive(Debug, Clone, Eq, PartialEq)]
struct DueHeapItem {
    execute_at: i64,
    created_at: i64,
    task_id: String,
}

impl Ord for DueHeapItem {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reverse ordering so BinaryHeap behaves as a min-heap
        other
            .execute_at
            .cmp(&self.execute_at)
            .then_with(|| other.created_at.cmp(&self.created_at))
            .then_with(|| other.task_id.cmp(&self.task_id))
    }
}

impl PartialOrd for DueHeapItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Deterministic 4-tier priority behavior scheduler for personal AI characters:
/// Tier 0: Emergency (fire nearby)
/// Tier 1: Ad-hoc one-time scheduled task (within TTL)
/// Tier 2: Daily routine block (matching current HH:MM minute)
/// Tier 3: Idle / autonomous worldbox-core fallback
#[derive(Debug, Default)]
pub struct AgentScheduler {
    pub characters: HashMap<String, AgentCharacter>,
    pub adhoc_tasks: HashMap<String, AdhocTask>,
    due_heap: BinaryHeap<DueHeapItem>,
    /// Is this world open country, where people are out of doors and walk from place to place? (In
    /// town they're kept inside the buildings, but for whoever's been sent out.)
    pub open_country: bool,
    /// Who's out on foot, and where they're going.
    walks: HashMap<String, Walk>,
    /// Who's run out of health and come round again, and what they're to be told about it.
    came_round: Vec<(String, String)>,
}

/// Somebody out of doors: the way they're walking, and what they do at the end of it.
#[derive(Debug, Clone, Default)]
struct Walk {
    way: Vec<(usize, usize)>,
    /// How much of it they've walked.
    done: usize,
    /// The building they're going into, if they are.
    into: Option<(usize, usize)>,
    /// How long they've been getting no nearer the next bit of it, and how near they've got.
    held_up: u32,
    near: Option<f32>,
    /// What they're going to sit on when they get there.
    sit: Option<Sit>,
}

/// Somewhere to sit at the end of a walk.
#[derive(Debug, Clone)]
enum Sit {
    /// This, out of doors.
    On(seats::Bench),
    /// Whatever there is of this kind.
    Any(String),
}

/// The walks people were in the middle of (`AgentScheduler::walks`).
#[derive(Debug, Clone, Default)]
pub struct Walks(HashMap<String, Walk>);

impl AgentScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whoever's come round after running out of health, since this was last asked: which character,
    /// and what to tell them.
    pub fn came_round(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut self.came_round)
    }

    pub fn anybody_came_round(&self) -> bool {
        !self.came_round.is_empty()
    }

    /// Has somebody with no health left come round, wherever they are.
    pub fn come_round_here(&mut self, world: &mut World, character_id: &str) {
        let Some(unit_id) = self.characters.get(character_id).map(|c| c.unit_id) else { return };
        self.walks.remove(character_id);
        if let Some(told) = crate::village::health::come_round(world, unit_id) {
            self.came_round.push((character_id.to_string(), told));
        }
    }

    /// Whether somebody's come round and hasn't been told so yet.
    pub fn just_came_round(&self, character_id: &str) -> bool {
        self.came_round.iter().any(|(id, _)| id == character_id)
    }

    /// Sees to whoever's out of health. In a place with no hospital that isn't a town, they lie where
    /// they are until whoever keeps the map takes them to one.
    fn see_to_the_hurt(&mut self, world: &mut World) {
        if !world.units.iter().any(|u| u.is_down()) {
            return;
        }
        let down: Vec<(String, u32)> = self.characters.values().filter(|c| world.units.iter().any(|u| u.id == c.unit_id && u.is_down())).map(|c| (c.character_id.clone(), c.unit_id)).collect();
        for (id, unit_id) in down {
            self.walks.remove(&id);
            if crate::village::health::out_on_the_map(world) {
                continue;
            }
            if let Some(told) = crate::village::health::come_round(world, unit_id) {
                self.came_round.push((id, told));
            }
        }
    }

    pub fn register_character(
        &mut self,
        world: &mut World,
        character_id: String,
        user_id: String,
        name: String,
        race: Race,
        bio: String,
        preferred_home: Option<(usize, usize)>,
        routine: Vec<RoutineBlock>,
    ) -> Result<&AgentCharacter, String> {
        let home = find_walkable_tile(world, preferred_home.unwrap_or((WORLD_W / 2, WORLD_H / 2)))
            .ok_or_else(|| "Could not find walkable tile on map for character".to_string())?;

        let unit_id = world
            .spawn_unit(race, home.0 as f32 + 0.5, home.1 as f32 + 0.5, Traits(0))
            .ok_or_else(|| "World unit limit reached".to_string())?;

        if let Some(unit) = world.units.iter_mut().find(|u| u.id == unit_id) {
            unit.name = name.clone();
            if user_id != crate::village::residents::RESIDENT_USER_ID {
                unit.who = crate::village::auction::tag(&character_id);
            }
            unit.target_x = home.0 as f32 + 0.5;
            unit.target_y = home.1 as f32 + 0.5;
        }

        let agent = AgentCharacter {
            character_id: character_id.clone(),
            user_id,
            unit_id,
            name,
            race,
            bio,
            home,
            routine,
            active: ActiveBehavior::Idle,
            last_spoken: None,
        };
        self.characters.insert(character_id.clone(), agent);
        Ok(self.characters.get(&character_id).unwrap())
    }

    pub fn set_routine(
        &mut self,
        character_id: &str,
        inputs: Vec<RoutineBlockInput>,
    ) -> Result<Vec<RoutineBlock>, String> {
        let normalized = validate_and_normalize_routine(inputs)?;
        let ch = self
            .characters
            .get_mut(character_id)
            .ok_or_else(|| format!("Character '{}' not found in world", character_id))?;
        ch.routine = normalized.clone();
        Ok(normalized)
    }

    pub fn schedule_adhoc(&mut self, task: AdhocTask) -> Result<(), String> {
        task.action.validate()?;
        if !self.characters.contains_key(&task.character_id) {
            return Err(format!(
                "Character '{}' not found in world",
                task.character_id
            ));
        }
        let pending_count = self
            .adhoc_tasks
            .values()
            .filter(|t| t.character_id == task.character_id && t.status == AdhocTaskStatus::Pending)
            .count();
        if pending_count >= MAX_PENDING_ADHOC_PER_CHARACTER {
            return Err(format!(
                "Character already has {} pending ad-hoc tasks (max {})",
                pending_count, MAX_PENDING_ADHOC_PER_CHARACTER
            ));
        }

        self.due_heap.push(DueHeapItem {
            execute_at: task.execute_at_epoch_secs,
            created_at: task.created_at_epoch_secs,
            task_id: task.id.clone(),
        });
        self.adhoc_tasks.insert(task.id.clone(), task);
        Ok(())
    }

    pub fn cancel_adhoc(&mut self, task_id: &str) -> Result<(), String> {
        let task = self
            .adhoc_tasks
            .get_mut(task_id)
            .ok_or_else(|| format!("Ad-hoc task '{}' not found", task_id))?;
        if task.status != AdhocTaskStatus::Pending {
            return Err(format!(
                "Cannot cancel task '{}' with status '{}'",
                task_id,
                task.status.as_str()
            ));
        }
        task.status = AdhocTaskStatus::Cancelled;
        Ok(())
    }

    /// The units of those who are out on foot, and so aren't to be put inside.
    pub fn out_of_doors(&self) -> Vec<u32> {
        self.walks.keys().filter_map(|id| self.characters.get(id)).map(|c| c.unit_id).collect()
    }

    /// Where everybody out on foot is going, to go on from when the world's been shut and opened again.
    pub fn walks(&self) -> Walks {
        Walks(self.walks.clone())
    }

    pub fn walk_on_from(&mut self, walks: Walks) {
        self.walks = walks.0;
    }

    /// Somebody's left this world.
    pub fn gone(&mut self, character_id: &str) {
        self.characters.remove(character_id);
        self.walks.remove(character_id);
        self.adhoc_tasks.retain(|_, t| t.character_id != character_id);
    }

    /// Sends a character off on foot to a tile, going outside first if they're indoors, and into the
    /// building there if there is one. False if there's no getting anywhere near it.
    pub fn walk(&mut self, world: &mut World, character_id: &str, to: (usize, usize)) -> bool {
        let Some(unit_id) = self.characters.get(character_id).map(|c| c.unit_id) else { return false };
        let into = building_at(world, to).filter(|&(x, y)| world.interior_plane(x, y).is_some());
        let inside = world.units.iter().find(|u| u.id == unit_id).and_then(|u| u.inside_home);
        if into.is_some() && inside == into {
            return true;
        }
        if inside.is_some() {
            let quiet = world.events.len();
            if !world.exit_home(unit_id) {
                return false;
            }
            world.events.truncate(quiet);
        }
        let Some(from) = world.units.iter().find(|u| u.id == unit_id).map(|u| (u.x as usize, u.y as usize)) else { return false };
        let step = crate::village::travel::footing(world, from);
        // (Up off a bench, they walk away from it.)
        let beside = step.0.abs_diff(from.0) <= 2 && step.1.abs_diff(from.1) <= 2 && world.tile(from.0, from.1).is_land_walkable();
        if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) {
            (u.seat, u.hold_ticks, u.active_anim) = (None, 0, None);
            // (Some doorsteps are over the water.)
            if step != from && !beside {
                (u.x, u.y) = (step.0 as f32 + 0.5, step.1 as f32 + 0.5);
            }
        }
        let from = step;
        // A building's gone up to by its front.
        let goal = into.map_or(to, |(x, y)| (x, (y + 1).min(WORLD_H - 2)));
        let by = world.units.iter().find(|u| u.id == unit_id).map_or(travel::By::Foot, travel::By::of);
        let way = travel::path_by(world, from, goal, by);
        let end = way.last().copied().unwrap_or(from);
        let near = end.0.abs_diff(goal.0).max(end.1.abs_diff(goal.1)) <= if into.is_some() { 14 } else { 8 };
        self.walks.insert(
            character_id.to_string(),
            Walk { way, into: into.filter(|_| near), ..Default::default() },
        );
        near
    }

    /// Whether a character's on the way somewhere (or passed out halfway there).
    pub fn walking(&self, character_id: &str) -> bool {
        self.walks.get(character_id).is_some_and(|w| w.done < w.way.len() || w.into.is_some() || w.sit.is_some())
    }

    /// Has a character go no further. Whether they were going anywhere.
    pub fn stop(&mut self, world: &mut World, character_id: &str) -> bool {
        let was = self.walking(character_id);
        let Some(unit_id) = self.characters.get(character_id).map(|c| c.unit_id) else { return false };
        if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id && u.inside_home.is_none()) {
            (u.target_x, u.target_y) = (u.x, u.y);
            if was {
                self.walks.insert(character_id.to_string(), Walk::default());
            }
        }
        was
    }

    /// Puts a character straight down somewhere, in the building there if there is one, with no
    /// going there at all. (Only ever because the person who plays them asked for just that.)
    pub fn put_down(&mut self, world: &mut World, character_id: &str, at: (usize, usize)) -> bool {
        let Some(unit_id) = self.characters.get(character_id).map(|c| c.unit_id) else { return false };
        if go_inside(world, unit_id, at) {
            self.walks.remove(character_id);
            return true;
        }
        let quiet = world.events.len();
        if world.units.iter().any(|u| u.id == unit_id && u.inside_home.is_some()) && !world.exit_home(unit_id) {
            return false;
        }
        world.events.truncate(quiet);
        let (x, y) = crate::village::travel::footing(world, at);
        let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) else { return false };
        (u.x, u.y) = (x as f32 + 0.5, y as f32 + 0.5);
        (u.target_x, u.target_y) = (u.x, u.y);
        (u.seat, u.hold_ticks, u.active_anim) = (None, 0, None);
        self.walks.insert(character_id.to_string(), Walk::default());
        true
    }

    /// Sits a character down: on the kind of seat they were asked to (`want`, or anything), in the
    /// building at `place` if that was said, and otherwise the nearest there is. Whatever room
    /// they're in comes first; a bench outside, or a building in the country, they walk to.
    pub fn sit(&mut self, world: &mut World, character_id: &str, want: &str, place: Option<(usize, usize)>, now: i64) -> Result<String, String> {
        let id = self.characters.get(character_id).map(|c| c.unit_id).ok_or("They aren't in the world right now.")?;
        let ui = crate::village::bar::awake(world, id, now)?;
        let choice = seats::choose(world, &world.units[ui], want, place)?;
        let name = world.units[ui].name.clone();
        let seats::Choice::Here(seat) = choice else {
            // (On foot from here: a car goes back where it's kept.)
            let left = crate::village::car_lot::put_away(world, id).map_or(String::new(), |(i, at)| format!(" The {} is back {at}.", crate::village::car_lot::STOCK[i].name));
            return match choice {
                seats::Choice::In(at) if !self.open_country && !world.units[ui].own_mind && world.units[ui].inside_home.is_some() => {
                    world.enter_home(id, at.0, at.1);
                    seats::take_any(world, id, want)
                }
                seats::Choice::In(at) => {
                    let there = world.custom_house_at(at.0, at.1).map_or(String::new(), |c| c.name.clone());
                    if !self.walk(world, character_id, at) {
                        return Err(format!("{name} couldn't find a way to a seat."));
                    }
                    if let Some(w) = self.walks.get_mut(character_id) {
                        w.sit = Some(Sit::Any(want.to_string()));
                    }
                    Ok(format!("{name} is on the way into the {} to sit down.{left}", there.trim_start_matches("The ")))
                }
                seats::Choice::Out(bench) => {
                    if !self.walk(world, character_id, (bench.x as usize, bench.y as usize)) {
                        return Err(format!("{name} couldn't find a way to a seat."));
                    }
                    if let Some(w) = self.walks.get_mut(character_id) {
                        w.sit = Some(Sit::On(bench));
                    }
                    Ok(format!("{name} is going to sit {}.{left}", seats::on(bench.what)))
                }
                seats::Choice::Here(_) => unreachable!(),
            };
        };
        seats::take(world, id, seat)
    }

    /// Has somebody on their way somewhere sit down when they get there.
    pub fn sit_when_there(&mut self, character_id: &str, want: &str) {
        if let Some(w) = self.walks.get_mut(character_id) {
            w.sit = Some(Sit::Any(want.to_string()));
        }
    }

    /// Whether a character gets about by walking just now.
    fn on_foot(&self, character_id: &str) -> bool {
        self.open_country || self.walks.contains_key(character_id)
    }

    /// One step of a walk: on along the way, and in at the door.
    fn walk_on(&mut self, world: &mut World, character_id: &str, unit_id: u32) {
        let solid = world.solid_within(20);
        let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) else { return };
        if u.inside_home.is_some() {
            if self.walks.remove(character_id).is_some() {
                u.agent_controlled = self.open_country;
            }
            return;
        }
        let w = self.walks.entry(character_id.to_string()).or_default();
        // (They go where they're told, and don't stop to fell trees or put up houses.)
        u.agent_controlled = true;
        (u.detour_ticks, u.chop_ticks) = (0, 0);
        u.home_timer = u.home_timer.max(1);
        if u.hold_ticks > 0 {
            return;
        }
        // (Sat down, they stay sat down.)
        if u.seat == Some(seats::OUTSIDE) {
            (u.target_x, u.target_y) = (u.x, u.y);
            return;
        }
        let (ux, uy) = (u.x, u.y);
        let car = crate::village::car_lot::driving(u).is_some();
        let gap = |t: (usize, usize)| (t.0 as f32 + 0.5 - ux).hypot(t.1 as f32 + 0.5 - uy);
        let was = w.done;
        // (A car goes right up to each turning, or it's in the ditch on the way round.)
        let close = if car { 0.5 } else { 1.2 };
        while w.done < w.way.len() && gap(w.way[w.done]) < close {
            w.done += 1;
        }
        if w.done < w.way.len() {
            // (Held up on something for a couple of seconds: a step over it.)
            let next = w.way[w.done];
            let near = w.near.filter(|_| w.done == was);
            if near.map_or(true, |n| gap(next) < n - 0.05) {
                (w.held_up, w.near) = (0, Some(gap(next)));
            } else {
                w.held_up += 1;
            }
            if w.held_up > 20 {
                w.held_up = 0;
                let (dx, dy) = (next.0 as f32 + 0.5 - ux, next.1 as f32 + 0.5 - uy);
                let step = (1.5 / dx.hypot(dy).max(0.01)).min(1.0);
                (u.x, u.y) = (ux + dx * step, uy + dy * step);
            }
            let aim = w.way[(w.done + 1).min(w.way.len() - 1)];
            // (A car goes to each turning, and round it.)
            let middle = (aim.0 as f32 + 0.5, aim.1 as f32 + 0.5);
            let aim = if !car && gap(aim) < gap(next) + 1.5 && solid.clear((ux, uy), middle) { aim } else { next };
            (u.target_x, u.target_y) = (aim.0 as f32 + 0.5, aim.1 as f32 + 0.5);
            return;
        }
        let sit = w.sit.take();
        if let Some((hx, hy)) = w.into.take() {
            self.walks.remove(character_id);
            u.agent_controlled = self.open_country;
            if world.enter_home(unit_id, hx, hy) {
                if let Some(Sit::Any(want)) = sit {
                    let _ = seats::take_any(world, unit_id, &want).or_else(|_| seats::take_any(world, unit_id, ""));
                }
            }
            return;
        }
        match sit {
            Some(Sit::On(bench)) => {
                (w.way, w.done, w.held_up) = (Vec::new(), 0, 0);
                seats::settle_on(u, bench);
                return;
            }
            Some(Sit::Any(want)) => {
                (w.way, w.done, w.held_up) = (Vec::new(), 0, 0);
                let _ = self.sit(world, character_id, &want, None, 0);
                return;
            }
            None => {}
        }
        // There: and there they stay, standing or parked, till they decide on somewhere else.
        (w.way, w.done, w.held_up) = (Vec::new(), 0, 0);
        (u.target_x, u.target_y) = (u.x, u.y);
    }

    pub fn step(
        &mut self,
        world: &mut World,
        now_epoch_secs: i64,
        minute_of_day: u16,
    ) -> Vec<AgentStepEvent> {
        world.town_minute = Some(minute_of_day);
        // (Whoever's from before that was written down.)
        for u in world.units.iter_mut().filter(|u| u.own_mind && u.who.is_empty()) {
            if let Some(c) = self.characters.values().find(|c| c.unit_id == u.id) {
                u.who = crate::village::auction::tag(&c.character_id);
            }
        }
        crate::village::bar::sober_up(world, now_epoch_secs);
        self.see_to_the_hurt(world);
        crate::village::music::step(world, now_epoch_secs);
        crate::village::auction::step(world, now_epoch_secs);
        crate::village::land::step(world, now_epoch_secs);
        crate::village::storage::step(world, now_epoch_secs);
        let mut events = Vec::new();

        // 1. Pop all due ad-hoc tasks from the min-heap; expire stale ones, queue ready ones per character.
        let mut due_by_char: HashMap<String, Vec<String>> = HashMap::new();
        while let Some(top) = self.due_heap.peek() {
            if top.execute_at > now_epoch_secs {
                break;
            }
            let item = self.due_heap.pop().unwrap();
            if let Some(task) = self.adhoc_tasks.get_mut(&item.task_id) {
                if task.status != AdhocTaskStatus::Pending {
                    continue;
                }
                if now_epoch_secs > task.execute_at_epoch_secs + task.ttl_seconds {
                    task.status = AdhocTaskStatus::Expired;
                    events.push(AgentStepEvent::AdhocExpired {
                        character_id: task.character_id.clone(),
                        task_id: task.id.clone(),
                    });
                } else {
                    due_by_char
                        .entry(task.character_id.clone())
                        .or_default()
                        .push(task.id.clone());
                }
            }
        }

        // Collect character IDs deterministically
        let mut char_ids: Vec<String> = self.characters.keys().cloned().collect();
        char_ids.sort();

        for char_id in char_ids {
            let (unit_id, home, race, name) = {
                let c = &self.characters[&char_id];
                (c.unit_id, c.home, c.race, c.name.clone())
            };

            // Respawn unit if it died so persistent personal AI characters stay alive in the town
            let unit_pos = match world.units.iter().find(|u| u.id == unit_id) {
                Some(u) => (u.x, u.y),
                None => {
                    if let Some(new_id) = world.spawn_unit(
                        race,
                        home.0 as f32 + 0.5,
                        home.1 as f32 + 0.5,
                        Traits(0),
                    ) {
                        if let Some(u) = world.units.iter_mut().find(|u| u.id == new_id) {
                            u.name = name.clone();
                        }
                        if let Some(c) = self.characters.get_mut(&char_id) {
                            c.unit_id = new_id;
                        }
                        (home.0 as f32 + 0.5, home.1 as f32 + 0.5)
                    } else {
                        continue;
                    }
                }
            };

            let ux = (unit_pos.0 as usize).min(WORLD_W - 1);
            let uy = (unit_pos.1 as usize).min(WORLD_H - 1);

            // Passed out: nothing happens until they wake. What's due waits for them (until its TTL).
            if world.units.iter().any(|u| u.id == unit_id && u.is_out()) {
                for tid in due_by_char.remove(&char_id).unwrap_or_default() {
                    if let Some(t) = self.adhoc_tasks.get(&tid) {
                        self.due_heap.push(DueHeapItem {
                            execute_at: t.execute_at_epoch_secs,
                            created_at: t.created_at_epoch_secs,
                            task_id: t.id.clone(),
                        });
                    }
                }
                continue;
            }

            // Tier 0: Emergency (fire on or adjacent to character)
            if is_fire_nearby(world, ux, uy) {
                let was_emergency = matches!(
                    self.characters[&char_id].active,
                    ActiveBehavior::Emergency { .. }
                );
                // Re-queue any due ad-hoc tasks for next tick (until TTL)
                if let Some(due_ids) = due_by_char.remove(&char_id) {
                    for tid in due_ids {
                        if let Some(t) = self.adhoc_tasks.get(&tid) {
                            self.due_heap.push(DueHeapItem {
                                execute_at: t.execute_at_epoch_secs,
                                created_at: t.created_at_epoch_secs,
                                task_id: t.id.clone(),
                            });
                        }
                    }
                }
                let escape = find_safe_tile_away_from_fire(world, ux, uy).unwrap_or(home);
                set_unit_target(world, self.characters[&char_id].unit_id, escape);
                if !was_emergency {
                    let reason = "Fleeing nearby fire".to_string();
                    self.characters.get_mut(&char_id).unwrap().active =
                        ActiveBehavior::Emergency {
                            reason: reason.clone(),
                        };
                    events.push(AgentStepEvent::EmergencyTriggered {
                        character_id: char_id.clone(),
                        reason,
                    });
                }
                continue;
            }

            // If we were in Emergency and fire is gone, clear it
            if matches!(
                self.characters[&char_id].active,
                ActiveBehavior::Emergency { .. }
            ) {
                self.characters.get_mut(&char_id).unwrap().active = ActiveBehavior::Idle;
            }

            // People's own characters go where they've decided to: nothing here picks for them.
            let own = self.characters[&char_id].user_id != crate::village::residents::RESIDENT_USER_ID;
            let mut outside = false;
            if let Some(u) = world.units.iter_mut().find(|u| u.id == unit_id) {
                u.own_mind = own;
                outside = own && u.inside_home.is_none();
            }
            // (A plan for the day they've made themselves is their own idea too.)
            let planned = self.characters[&char_id].routine.iter().any(|b| minute_of_day >= b.start_minute && minute_of_day < b.end_minute);
            // Out on foot: on they go. (In open country, everybody is.)
            if self.open_country || (outside && !planned) || self.walks.contains_key(&char_id) {
                self.walk_on(world, &char_id, unit_id);
            }

            // Tier 1: Active or newly due Ad-hoc Task
            let is_running_adhoc = matches!(
                self.characters[&char_id].active,
                ActiveBehavior::Adhoc { .. }
            );

            if !is_running_adhoc {
                if let Some(mut due_ids) = due_by_char.remove(&char_id) {
                    let first_id = due_ids.remove(0);
                    // Put remaining same-minute tasks back onto the heap for FIFO execution after this one
                    for rest_id in due_ids {
                        if let Some(t) = self.adhoc_tasks.get(&rest_id) {
                            self.due_heap.push(DueHeapItem {
                                execute_at: t.execute_at_epoch_secs,
                                created_at: t.created_at_epoch_secs,
                                task_id: t.id.clone(),
                            });
                        }
                    }
                    if let Some(task) = self.adhoc_tasks.get_mut(&first_id) {
                        task.status = AdhocTaskStatus::Running;
                        let action = task.action.clone();
                        let summary = action.summary();
                        let task_id = task.id.clone();
                        if goes_somewhere(action.kind) && action.target.is_some() {
                            let door = resolve_action_target(world, &action.target, home);
                            // Walked to in open country, and in town if it's somewhere out of doors.
                            let out = matches!(action.target, Some(ActionTarget::Coords(..))) && building_at(world, door).is_none();
                            if self.open_country || out || own {
                                self.walk(world, &char_id, door);
                            } else if go_inside(world, unit_id, door) {
                                self.walks.remove(&char_id);
                            }
                        }
                        self.characters.get_mut(&char_id).unwrap().active =
                            ActiveBehavior::Adhoc {
                                task_id,
                                action,
                                ticks_remaining: DEFAULT_ADHOC_DURATION_TICKS,
                                announced: false,
                            };
                        events.push(AgentStepEvent::AdhocStarted {
                            character_id: char_id.clone(),
                            task_id: first_id,
                            summary,
                        });
                    }
                }
            } else if let Some(due_ids) = due_by_char.remove(&char_id) {
                // Already executing an ad-hoc task; keep extra due tasks queued
                for tid in due_ids {
                    if let Some(t) = self.adhoc_tasks.get(&tid) {
                        self.due_heap.push(DueHeapItem {
                            execute_at: t.execute_at_epoch_secs,
                            created_at: t.created_at_epoch_secs,
                            task_id: t.id.clone(),
                        });
                    }
                }
            }

            // Step active Ad-hoc task if present
            if let ActiveBehavior::Adhoc {
                task_id,
                action,
                ticks_remaining,
                announced,
            } = self.characters[&char_id].active.clone()
            {
                // Something said to somebody is said from where they are, not walked over with.
                let to = spoken_to(world, &action, &name);
                let from_here = to.is_some() || (action.kind == AgentActionKind::Say && action.target.is_none());
                let target_tile = if from_here { (ux, uy) } else { resolve_action_target(world, &action.target, home) };
                if !from_here && !self.on_foot(&char_id) {
                    set_unit_target(world, self.characters[&char_id].unit_id, target_tile);
                }

                let dist_sq = (ux as isize - target_tile.0 as isize).pow(2)
                    + (uy as isize - target_tile.1 as isize).pow(2);
                let arrived = dist_sq <= 9;

                // (It doesn't start till they're there.)
                let next_ticks = if own && goes_somewhere(action.kind) && self.walking(&char_id) { ticks_remaining } else { ticks_remaining.saturating_sub(1) };
                let mut new_announced = announced;
                if !announced && (arrived || action.target.is_none() || next_ticks == 0) {
                    if let Some(msg) = &action.message {
                        if !msg.trim().is_empty() {
                            self.characters.get_mut(&char_id).unwrap().last_spoken =
                                Some(msg.clone());
                            // Into the World Chat, and over their head
                            if let Some(ui) = world.units.iter().position(|u| u.id == unit_id) {
                                let _ = world.push_chat_message(ui, to.as_deref(), msg);
                            }
                            events.push(AgentStepEvent::CharacterSpoke {
                                character_id: char_id.clone(),
                                speaker_name: name.clone(),
                                message: msg.clone(),
                                x: ux,
                                y: uy,
                            });
                        }
                    }
                    new_announced = true;
                }

                if next_ticks == 0 {
                    if let Some(task) = self.adhoc_tasks.get_mut(&task_id) {
                        task.status = AdhocTaskStatus::Completed;
                    }
                    events.push(AgentStepEvent::AdhocCompleted {
                        character_id: char_id.clone(),
                        task_id,
                        summary: action.summary(),
                    });
                    self.characters.get_mut(&char_id).unwrap().active = ActiveBehavior::Idle;
                    // Fall through to immediately resume matching Routine on the same tick!
                } else {
                    self.characters.get_mut(&char_id).unwrap().active = ActiveBehavior::Adhoc {
                        task_id,
                        action,
                        ticks_remaining: next_ticks,
                        announced: new_announced,
                    };
                    continue;
                }
            }

            // (The day's routine is for when they're in town.)
            // (In town, what they've planned waits till they've got to wherever they're off to.)
            let under_way = matches!(self.characters[&char_id].active, ActiveBehavior::Routine { .. });
            if self.open_country || (self.on_foot(&char_id) && !(own && planned && (under_way || !self.walking(&char_id)))) {
                self.characters.get_mut(&char_id).unwrap().active = ActiveBehavior::Idle;
                continue;
            }

            // Tier 2: Daily Routine lookup for current HH:MM minute_of_day
            let matched_block = self.characters[&char_id]
                .routine
                .iter()
                .find(|b| minute_of_day >= b.start_minute && minute_of_day < b.end_minute)
                .cloned();

            if let Some(block) = matched_block {
                // The town's own residents never leave their place (they're kept inside it);
                // everyone else heads for wherever the routine says.
                let resident = if self.characters[&char_id].user_id
                    == crate::village::residents::RESIDENT_USER_ID
                {
                    crate::village::residents::resident_index(&name)
                } else {
                    None
                };
                let kept_in = match resident {
                    Some(ri) => crate::village::residents::steer(world, unit_id, ri),
                    None => None,
                };
                let target_tile = match kept_in {
                    Some(door) => door,
                    None => resolve_action_target(world, &block.action.target, home),
                };
                if !own {
                    set_unit_target(world, self.characters[&char_id].unit_id, target_tile);
                }

                let already_in_block = matches!(
                    &self.characters[&char_id].active,
                    ActiveBehavior::Routine { block_id, .. } if block_id == &block.id
                );
                if !already_in_block {
                    let summary = block.action.summary();
                    if own && self.walking(&char_id) {
                        continue;
                    }
                    if resident.is_none() && goes_somewhere(block.action.kind) && block.action.target.is_some() {
                        if own {
                            self.walk(world, &char_id, target_tile);
                        } else {
                            go_inside(world, unit_id, target_tile);
                        }
                    }
                    self.characters.get_mut(&char_id).unwrap().active = ActiveBehavior::Routine {
                        block_id: block.id.clone(),
                        action: block.action.clone(),
                    };
                    events.push(AgentStepEvent::RoutineStarted {
                        character_id: char_id.clone(),
                        block_id: block.id,
                        summary,
                    });
                }
            } else {
                // Tier 3: Idle / autonomous fallback
                self.characters.get_mut(&char_id).unwrap().active = ActiveBehavior::Idle;
            }
        }

        events
    }
}

/// Who something's said to, if its target is the name of somebody else in the world.
pub fn spoken_to(world: &World, action: &AgentAction, speaker: &str) -> Option<String> {
    match (&action.kind, &action.target) {
        (AgentActionKind::Say, Some(ActionTarget::Poi(who))) => world
            .units
            .iter()
            .find(|u| u.name.eq_ignore_ascii_case(who.trim()) && !u.name.eq_ignore_ascii_case(speaker))
            .map(|u| u.name.clone()),
        _ => None,
    }
}

pub fn resolve_action_target(
    world: &World,
    target: &Option<ActionTarget>,
    home: (usize, usize),
) -> (usize, usize) {
    match target {
        Some(ActionTarget::Coords(x, y)) => {
            find_walkable_tile(world, (*x, *y)).unwrap_or(home)
        }
        Some(ActionTarget::Poi(poi)) => resolve_poi(world, poi, home),
        None => home,
    }
}

/// What places are called besides their own names.
const POIS: [&str; 87] = [
    "home", "house", "town_hall", "townhall", "city_hall", "gun_shop", "gun_store", "guns", "gunsmith", "sporting_goods", "bank", "pioneer_bank", "the_bank", "mansion", "lurve",
    "lurve_mansion", "village", "village_square", "square", "town_square", "center", "fountain", "well", "village_fountain", "cafe", "bakery", "coffee", "village_cafe", "auction", "auctions",
    "auction_house", "auctioneer", "shop", "store", "general_store", "market", "mart", "grocer", "grocery", "grocery_store", "groceries", "supermarket", "library", "studio", "art_studio",
    "books", "library_studio", "construction", "construction_company", "builder", "builders", "walt", "foreman",
    "storage", "public_storage", "storage_facility", "storage_unit", "stowaway", "locker", "lockers",
    "pet_shop", "pet_store", "pets", "muddy_paw", "the_muddy_paw", "animal_shop", "critter_kit", "hospital", "the_hospital", "emergency_room", "nurse", "nurse_jojo", "jojo", "doctor", "inn", "tavern", "lodge", "village_inn", "shrine", "dock", "pier", "harbor", "forge", "workshop", "forest", "woods", "beach",
];

/// Whether there's anywhere in the world that goes by this name.
pub fn is_a_place(world: &World, poi: &str) -> bool {
    let plain = poi.trim().to_ascii_lowercase();
    let plain = plain.strip_prefix("the ").unwrap_or(&plain).to_string();
    let norm = plain.replace([' ', '-'], "_");
    let more = ["barracks", "garrison", "arena", "smith", "temple", "boat_shop", "boatwright", "boatwright_shop", "coast", "sand"];
    !plain.is_empty() && (POIS.contains(&norm.as_str()) || more.contains(&norm.as_str()) || world.custom_structures.iter().any(|c| c.name.to_ascii_lowercase().contains(&plain.replace('_', " "))))
}

pub fn resolve_poi(world: &World, poi: &str, home: (usize, usize)) -> (usize, usize) {
    let norm = poi.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    let find_struct = |keywords: &[&str]| -> Option<(usize, usize)> {
        let mut best: Option<((usize, usize), usize)> = None;
        for cs in &world.custom_structures {
            let lname = cs.name.to_ascii_lowercase();
            if keywords.iter().any(|kw| lname.contains(kw)) {
                let d = home.0.abs_diff(cs.x) + home.1.abs_diff(cs.y);
                if best.map(|(_, bd)| d < bd).unwrap_or(true) {
                    best = Some(((cs.x, cs.y), d));
                }
            }
        }
        best.map(|(p, _)| p)
    };
    // The middle of town: the village square, or in a kingdom world the nearest town hall.
    let square = || {
        if !world.custom_structures.is_empty() {
            world.village_square_tile()
        } else {
            find_nearest_building(world, home, |b| matches!(b, BuildingKind::TownHall))
                .or_else(|| find_walkable_tile(world, (WORLD_W / 2, WORLD_H / 2)))
                .unwrap_or(home)
        }
    };
    match norm.as_str() {
        "home" | "house" => home,
        // A village with a Town Hall building sends people to its door; otherwise to the square.
        "town_hall" | "townhall" | "city_hall" => {
            find_struct(&["town hall", "city hall"]).unwrap_or_else(square)
        }
        "gun_shop" | "gun_store" | "guns" | "gunsmith" | "sporting_goods" => {
            find_struct(&["gun"]).unwrap_or_else(|| world.village_square_tile())
        }
        "bank" | "pioneer_bank" | "the_bank" => {
            find_struct(&["bank"]).unwrap_or_else(|| world.village_square_tile())
        }
        "mansion" | "lurve" | "lurve_mansion" => {
            find_struct(&["lurve", "mansion"]).unwrap_or_else(|| world.village_square_tile())
        }
        "village" | "village_square" | "square" | "town_square" | "center" => square(),
        "fountain" | "well" | "village_fountain" => {
            find_struct(&["fountain", "well"]).unwrap_or_else(|| world.village_square_tile())
        }
        "cafe" | "bakery" | "coffee" | "village_cafe" => {
            find_struct(&["cafe", "bakery", "coffee"]).unwrap_or_else(|| world.village_square_tile())
        }
        "construction" | "construction_company" | "builder" | "builders" | "walt" | "foreman" => {
            find_struct(&["construction company"]).unwrap_or_else(|| world.village_square_tile())
        }
        "storage" | "public_storage" | "storage_facility" | "storage_unit" | "stowaway" | "locker" | "lockers" => {
            find_struct(&["stowaway"]).unwrap_or_else(|| world.village_square_tile())
        }
        "pet_shop" | "pet_store" | "pets" | "muddy_paw" | "the_muddy_paw" | "animal_shop" | "critter_kit" => {
            find_struct(&["muddy paw"]).unwrap_or_else(|| world.village_square_tile())
        }
        "hospital" | "the_hospital" | "emergency_room" | "nurse" | "nurse_jojo" | "jojo" | "doctor" => {
            find_struct(&["hospital"]).unwrap_or_else(|| world.village_square_tile())
        }
        "auction" | "auctions" | "auction_house" | "auctioneer" => {
            find_struct(&["auction"]).unwrap_or_else(|| world.village_square_tile())
        }
        "shop" | "store" | "general_store" | "market" | "mart" | "grocer" | "grocery" | "grocery_store" | "groceries" | "supermarket" => find_struct(&["general store"])
            .or_else(|| find_struct(&["store", "shop", "market"]))
            .unwrap_or_else(|| world.village_square_tile()),
        "library" | "studio" | "art_studio" | "books" | "library_studio" => {
            find_struct(&["library", "studio", "book"])
                .unwrap_or_else(|| world.village_square_tile())
        }
        "inn" | "tavern" | "lodge" | "village_inn" | "shrine" | "temple" => {
            find_struct(&["inn", "tavern", "lodge"])
                .or_else(|| {
                    find_nearest_building(world, home, |b| {
                        matches!(b, BuildingKind::HealingShrine | BuildingKind::House)
                    })
                })
                .unwrap_or_else(|| world.village_square_tile())
        }
        "dock" | "boat_shop" | "boatwright" | "boatwright_shop" | "pier" | "harbor" => {
            find_struct(&["boatwright", "dock", "pier", "boat"])
                .or_else(|| find_nearest_tile(world, home, |t| t == TileKind::Sand))
                .unwrap_or(home)
        }
        "forge" | "workshop" | "smith" => {
            find_struct(&["forge", "smith", "workshop", "boatwright"])
                .or_else(|| find_nearest_building(world, home, |b| matches!(b, BuildingKind::Forge)))
                .unwrap_or_else(|| world.village_square_tile())
        }
        "barracks" | "garrison" | "arena" => {
            find_nearest_building(world, home, |b| {
                matches!(
                    b,
                    BuildingKind::Barracks | BuildingKind::HolyOrder | BuildingKind::BarbarianHall
                )
            })
            .unwrap_or_else(|| world.village_square_tile())
        }
        "forest" | "woods" => find_nearest_tile(world, home, |t| t == TileKind::Forest)
            .unwrap_or(home),
        "beach" | "coast" | "sand" => {
            find_nearest_tile(world, home, |t| t == TileKind::Sand).unwrap_or(home)
        }
        _ => {
            let plain = poi.trim().to_ascii_lowercase();
            if !plain.is_empty() {
                if let Some(pos) = find_struct(&[plain.as_str()]) {
                    return pos;
                }
            }
            if !world.custom_structures.is_empty() {
                world.village_square_tile()
            } else {
                find_nearest_building(world, home, |b| matches!(b, BuildingKind::TownHall))
                    .unwrap_or(home)
            }
        }
    }
}

fn find_nearest_building<F: Fn(BuildingKind) -> bool>(
    world: &World,
    origin: (usize, usize),
    pred: F,
) -> Option<(usize, usize)> {
    let mut best: Option<((usize, usize), usize)> = None;
    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            let b = world.buildings[y * WORLD_W + x];
            if pred(b) && world.tiles[y * WORLD_W + x].is_walkable() {
                let d = origin.0.abs_diff(x) + origin.1.abs_diff(y);
                if best.map(|(_, bd)| d < bd).unwrap_or(true) {
                    best = Some(((x, y), d));
                }
            }
        }
    }
    best.map(|(p, _)| p)
}

fn find_nearest_tile<F: Fn(TileKind) -> bool>(
    world: &World,
    origin: (usize, usize),
    pred: F,
) -> Option<(usize, usize)> {
    let mut best: Option<((usize, usize), usize)> = None;
    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            if pred(world.tiles[y * WORLD_W + x]) {
                let d = origin.0.abs_diff(x) + origin.1.abs_diff(y);
                if best.map(|(_, bd)| d < bd).unwrap_or(true) {
                    best = Some(((x, y), d));
                }
            }
        }
    }
    best.map(|(p, _)| p)
}

pub fn find_walkable_tile(world: &World, near: (usize, usize)) -> Option<(usize, usize)> {
    let cx = near.0.clamp(1, WORLD_W - 2);
    let cy = near.1.clamp(1, WORLD_H - 2);
    let solid = world.solid();
    let free = |x: usize, y: usize| world.tiles[y * WORLD_W + x].is_land_walkable() && !solid.on(x, y);

    if free(cx, cy) {
        return Some((cx, cy));
    }
    let mut fallback_water: Option<(usize, usize)> = None;
    if world.tiles[cy * WORLD_W + cx].is_walkable() {
        fallback_water = Some((cx, cy));
    }

    for r in 1..80isize {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                let nx = cx as isize + dx;
                let ny = cy as isize + dy;
                if nx >= 1 && ny >= 1 && nx < (WORLD_W - 1) as isize && ny < (WORLD_H - 1) as isize {
                    let (ux, uy) = (nx as usize, ny as usize);
                    let t = world.tiles[uy * WORLD_W + ux];
                    if free(ux, uy) {
                        return Some((ux, uy));
                    }
                    if fallback_water.is_none() && t.is_walkable() {
                        fallback_water = Some((ux, uy));
                    }
                }
            }
        }
    }
    fallback_water
}

fn is_fire_nearby(world: &World, x: usize, y: usize) -> bool {
    for dy in -2isize..=2 {
        for dx in -2isize..=2 {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx >= 0 && ny >= 0 && nx < WORLD_W as isize && ny < WORLD_H as isize {
                if world.fire[ny as usize * WORLD_W + nx as usize] > 0 {
                    return true;
                }
            }
        }
    }
    false
}

fn find_safe_tile_away_from_fire(world: &World, x: usize, y: usize) -> Option<(usize, usize)> {
    for r in 4..12isize {
        for &(dx, dy) in &[(r, 0), (-r, 0), (0, r), (0, -r), (r, r), (-r, -r)] {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx >= 1 && ny >= 1 && nx < (WORLD_W - 1) as isize && ny < (WORLD_H - 1) as isize {
                let (ux, uy) = (nx as usize, ny as usize);
                if world.tiles[uy * WORLD_W + ux].is_land_walkable() && !is_fire_nearby(world, ux, uy) {
                    return Some((ux, uy));
                }
            }
        }
    }
    None
}

fn goes_somewhere(kind: AgentActionKind) -> bool {
    matches!(kind, AgentActionKind::MoveTo | AgentActionKind::Work | AgentActionKind::Socialize)
}

/// The building that stands on a tile.
fn building_at(world: &World, tile: (usize, usize)) -> Option<(usize, usize)> {
    world
        .custom_structures
        .iter()
        .find(|s| {
            crate::world::custom_structure_tile_rect(s.x, s.y, s.footprint)
                .is_some_and(|(x0, y0, x1, y1)| (x0..=x1).contains(&tile.0) && (y0..=y1).contains(&tile.1))
        })
        .map(|s| (s.x, s.y))
}

/// Sent to a building with rooms inside, a character goes in (everyone in town is kept indoors,
/// so that's the only way from one place to another). False if that isn't what's there.
pub fn go_inside(world: &mut World, unit_id: u32, tile: (usize, usize)) -> bool {
    let Some((hx, hy)) = building_at(world, tile) else {
        return false;
    };
    if world.units.iter().any(|u| u.id == unit_id && u.inside_home == Some((hx, hy))) {
        return true;
    }
    world.interior_plane(hx, hy).is_some() && world.enter_home(unit_id, hx, hy)
}

fn set_unit_target(world: &mut World, unit_id: u32, tile: (usize, usize)) {
    if let Some(unit) = world.units.iter_mut().find(|u| u.id == unit_id) {
        unit.target_x = tile.0 as f32 + 0.5;
        unit.target_y = tile.1 as f32 + 0.5;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the world on until somebody's where they're going, or `secs` are up. How long it took.
    fn run(sched: &mut AgentScheduler, world: &mut World, secs: usize, there: impl Fn(&crate::world::Unit) -> bool) -> Option<f32> {
        for i in 0..secs * 10 {
            sched.step(world, 1_700_000_000 + i as i64 / 10, 600);
            world.tick();
            world.tick();
            if there(&world.units[0]) {
                return Some(i as f32 / 10.0);
            }
        }
        None
    }

    /// From each way into each place on the map to each way out of it, on foot and by car: they get
    /// there, a step at a time, in one piece and with what they had.
    #[test]
    fn everywhere_can_be_crossed_safely() {
        use crate::village::{travel, Spot};
        let slug_seed = |slug: &str| (slug.bytes().fold(14695981039346656037u64, |h, b| (h ^ b as u64).wrapping_mul(1099511628211)) % 900_000 + 1000) as u64;
        let spots: Vec<Spot> = Spot::all().into_iter().filter(|s| !s.is_town()).collect();
        let cross = |spot: Spot| {
            let id = format!("norcal-town__{}", spot.slug().unwrap());
            let made = World::generate_for_world_id(&id, slug_seed(&id));
            let start = made.to_snapshot_b64_with_speed(1);
            let doors: Vec<(usize, usize)> = Spot::all().into_iter().filter(|s| *s != spot && travel::route(*s, spot).len() == 1).map(|s| travel::way_in(s, spot).unwrap().1).collect();
            let mut bad = Vec::new();
            let mut trips: Vec<_> = doors.iter().flat_map(|a| doors.iter().map(move |b| (*a, *b))).filter(|t| t.0 != t.1).collect();
            trips.extend(doors.iter().map(|d| (*d, travel::middle(spot))));
            // (By turns on foot and by car.)
            for (n, &(from, to)) in trips.iter().enumerate() {
                let mut world = World::from_snapshot_b64_with_speed(&start).unwrap().0;
                let mut sched = AgentScheduler::new();
                sched.open_country = travel::open_country(spot);
                sched.register_character(&mut world, "c".into(), "player".into(), "Wanda".into(), Race::Human, String::new(), Some(from), vec![]).unwrap();
                let uid = sched.characters["c"].unit_id;
                let u = world.units.iter_mut().find(|u| u.id == uid).unwrap();
                (u.own_mind, u.cars, u.driving) = (true, 1 << 3, if n % 2 == 0 { 4 } else { 0 });
                let car = u.driving;
                assert!(sched.walk(&mut world, "c", to), "{id}: from {from:?} to {to:?}");
                let (mut was, mut hp) = (from, 100.0);
                let mut done = false;
                for i in 0..2500 {
                    sched.step(&mut world, 1_700_000_000 + i / 10, 600);
                    world.tick();
                    world.tick();
                    let Some(u) = world.units.iter().find(|u| u.id == uid) else {
                        bad.push(format!("{id}: from {from:?} to {to:?}: lost at {was:?} on {:?}, car {car}, hp {hp}, near {:?} {:?}", world.tile(was.0, was.1), world.units.iter().filter(|u| (u.x - was.0 as f32).hypot(u.y - was.1 as f32) < 12.0).map(|u| (u.name.clone(), u.race)).collect::<Vec<_>>(), world.events.iter().rev().take(2).map(|e| e.text.clone()).collect::<Vec<_>>()));
                        break;
                    };
                    (was, hp) = ((u.x as usize, u.y as usize), u.hp);
                    if !sched.walking("c") {
                        let gap = was.0.abs_diff(to.0).max(was.1.abs_diff(to.1));
                        if gap > 8 || u.hp < 100.0 || u.driving != car {
                            bad.push(format!("{id}: from {from:?} to {to:?}: at {was:?}, hp {}, car {}", u.hp, u.driving));
                        }
                        done = true;
                        break;
                    }
                }
                if !done && bad.is_empty() {
                    bad.push(format!("{id}: from {from:?} to {to:?}: still at {was:?}"));
                }
            }
            bad
        };
        let bad: Vec<String> = std::thread::scope(|s| {
            let all: Vec<_> = spots.chunks(spots.len().div_ceil(6)).map(|some| s.spawn(move || some.iter().flat_map(|&s| cross(s)).collect::<Vec<_>>())).collect();
            all.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// People's own characters are never moved about: from one building to the next in town they go
    /// out at the door, over the ground and in, at their own pace, however it is they're asked.
    #[test]
    fn nobody_is_put_anywhere_in_town() {
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let mut sched = AgentScheduler::new();
        sched.register_character(&mut world, "c".into(), "player".into(), "Wanda".into(), Race::Human, String::new(), None, vec![]).unwrap();
        world.units[0].traits.add(Traits::IMMORTAL);
        let at = |w: &World, n: &str| w.custom_structures.iter().find(|s| s.name == n).map(|s| (s.x, s.y)).unwrap();
        let (bar, store, bank) = (at(&world, "Loggers Bar"), at(&world, "General Store"), at(&world, "Pioneer Bank"));
        world.enter_home(1.max(world.units[0].id), bar.0, bar.1);
        sched.step(&mut world, 1_700_000_000, 600);
        let mut was = (world.units[0].x, world.units[0].y, world.units[0].inside_home);
        let mut steps = 0;
        let mut go = |sched: &mut AgentScheduler, world: &mut World, there: (usize, usize)| {
            for i in 0..3000 {
                sched.step(world, 1_700_000_000 + i / 10, 600);
                world.tick();
                world.tick();
                let u = &world.units[0];
                let far = (u.x - was.0).hypot(u.y - was.1);
                assert!(far < if u.inside_home == was.2 { 1.1 } else { 6.0 }, "{far} tiles at once, {was:?} to {:?}", (u.x, u.y, u.inside_home));
                was = (u.x, u.y, u.inside_home);
                steps += 1;
                if was.2 == Some(there) {
                    return i;
                }
            }
            panic!("never got to {there:?}: at {was:?}");
        };
        // Walked
        assert!(sched.walk(&mut world, "c", store));
        let took = go(&mut sched, &mut world, store);
        let far = (bar.0 as f32 - store.0 as f32).hypot(bar.1 as f32 - store.1 as f32);
        assert!(took as f32 / 10.0 > far / 4.0, "{far} tiles in {took} steps");
        // As something for them to do
        let task = |id: &str, to: &str| AdhocTask {
            id: id.into(),
            character_id: "c".into(),
            execute_at_epoch_secs: 1_700_000_000,
            ttl_seconds: 100_000,
            action: AgentAction { kind: AgentActionKind::MoveTo, target: Some(ActionTarget::Poi(to.into())), message: Some("Here I am".into()), topic: None },
            status: AdhocTaskStatus::Pending,
            created_at_epoch_secs: 1_700_000_000,
        };
        sched.schedule_adhoc(task("t", "Pioneer Bank")).unwrap();
        go(&mut sched, &mut world, bank);
        // As part of their day
        for a in sched.adhoc_tasks.values_mut() {
            a.status = AdhocTaskStatus::Completed;
        }
        sched.characters.get_mut("c").unwrap().active = ActiveBehavior::Idle;
        sched.characters.get_mut("c").unwrap().routine = vec![RoutineBlock {
            id: "r".into(),
            start_minute: 0,
            end_minute: 1440,
            action: AgentAction { kind: AgentActionKind::Work, target: Some(ActionTarget::Poi("Loggers Bar".into())), message: None, topic: None },
            priority: 0,
        }];
        go(&mut sched, &mut world, bar);
        // Told to stop, they do; and only put_down puts them anywhere
        assert!(sched.walk(&mut world, "c", bank) && sched.walking("c") && sched.stop(&mut world, "c") && !sched.walking("c"));
        assert!(sched.put_down(&mut world, "c", store) && world.units[0].inside_home == Some(store) && !sched.walking("c"));
        assert!(sched.put_down(&mut world, "c", (60, 100)) && world.units[0].inside_home.is_none());
        assert!((world.units[0].x - 60.5).hypot(world.units[0].y - 100.5) < 4.0);
        assert!(steps > 100);
    }

    #[test]
    fn in_open_country_people_walk_where_they_are_sent_and_stay_there() {
        use crate::village::{travel, Spot};
        for slug in ["frost-hollow", "dry-gulch", "summit-pass", "sunny-bluffs", "deer-creek"] {
            let spot = Spot::from_slug(slug).unwrap();
            let mut world = World::generate_area(7, spot);
            let mut sched = AgentScheduler { open_country: true, ..Default::default() };
            let (_, door) = travel::way_in(Spot::TOWN, spot).unwrap();
            sched.register_character(&mut world, "c".into(), "u".into(), "Wanda".into(), Race::Human, String::new(), Some(door), vec![]).unwrap();
            let to = travel::middle(spot);
            assert!(sched.walk(&mut world, "c", to), "{slug}");
            let near = move |u: &crate::world::Unit, by: f32| (u.x - to.0 as f32).hypot(u.y - to.1 as f32) < by;
            let took = run(&mut sched, &mut world, 120, |u| near(u, 4.0));
            assert!(took.is_some_and(|t| t > 6.0), "{slug}: {took:?}, at {},{}", world.units[0].x, world.units[0].y);
            // And there they stay: where to go next is for them to say.
            run(&mut sched, &mut world, 5, |_| false);
            let at = (world.units[0].x, world.units[0].y);
            assert_eq!(run(&mut sched, &mut world, 60, |u| (u.x - at.0).hypot(u.y - at.1) > 0.5), None, "{slug}: wandered off");
        }
    }

    #[test]
    fn people_go_in_and_out_of_the_buildings_on_foot() {
        use crate::village::{travel, Spot};
        for (slug, all) in [("frost-hollow", true), ("walnut-grove", true), ("granite-falls", true), ("north-ridge", true)] {
            let spot = Spot::from_slug(slug).unwrap();
            let mut world = World::generate_area(7, spot);
            let mut sched = AgentScheduler { open_country: all, ..Default::default() };
            sched.register_character(&mut world, "c".into(), "u".into(), "Wanda".into(), Race::Human, String::new(), Some(travel::middle(spot)), vec![]).unwrap();
            for name in travel::sights(spot) {
                let (x, y) = world.custom_structures.iter().find(|s| s.name == name).map(|s| (s.x, s.y)).unwrap();
                assert!(sched.walk(&mut world, "c", (x, y)), "{name}");
                assert!(world.units[0].inside_home.is_none());
                assert!(run(&mut sched, &mut world, 120, |u| u.inside_home == Some((x, y))).is_some(), "{name}: at {},{}", world.units[0].x, world.units[0].y);
            }
        }
    }

    #[test]
    fn a_car_goes_no_faster_than_walking_and_keeps_to_the_road() {
        use crate::village::car_lot;
        let across = |car: bool| {
            let mut world = World::generate_for_world_id("norcal-town", 7);
            let mut sched = AgentScheduler::default();
            sched.register_character(&mut world, "c".into(), "u".into(), "Wanda".into(), Race::Human, String::new(), None, vec![]).unwrap();
            let id = world.units[0].id;
            let shop = car_lot::shop_at(&world).unwrap();
            assert!(go_inside(&mut world, id, shop));
            if car {
                world.units[0].cars = 1 << 3;
                assert_eq!(car_lot::take_out(&mut world, id, "sedan", 0), Ok(3));
                assert_eq!(car_lot::at_the_wheel(&world.units[0]), None, "still in the showroom");
            }
            // The far side of town
            let to = world.custom_structures.iter().map(|c| (c.x, c.y)).max_by_key(|c| c.0.abs_diff(shop.0) + c.1.abs_diff(shop.1)).unwrap();
            assert!(sched.walk(&mut world, "c", to));
            let (mut on_road, mut steps) = (0, 0);
            for i in 0..2400 {
                sched.step(&mut world, 1_700_000_000 + i / 10, 600);
                world.tick();
                world.tick();
                let u = &world.units[0];
                if u.inside_home == Some(to) {
                    return (i as f32 / 10.0, on_road as f32 / steps as f32);
                }
                assert_eq!(car_lot::at_the_wheel(u).is_some(), car && u.inside_home.is_none());
                steps += 1;
                on_road += world.tile(u.x as usize, u.y as usize).is_paved() as i32;
            }
            panic!("never got there (car: {car}): {},{}", world.units[0].x, world.units[0].y);
        };
        let ((walked, _), (drove, road)) = (across(false), across(true));
        assert!((0.8..1.4).contains(&(drove / walked)), "{drove} s by car, {walked} on foot");
        assert!(walked > 30.0, "{walked} s across town is a sprint");
        assert!(road > 0.7, "only {road} of it on the road");
    }

    /// Nobody's sent anywhere by the game: a car stays where it was driven, and so does whoever
    /// went into a building, until they say otherwise.
    #[test]
    fn people_stay_where_they_took_themselves() {
        use crate::village::car_lot;
        let mut world = World::generate_for_world_id("norcal-town", 7);
        let mut sched = AgentScheduler::default();
        sched.register_character(&mut world, "c".into(), "u".into(), "Wanda".into(), Race::Human, String::new(), None, vec![]).unwrap();
        let id = world.units[0].id;
        world.units[0].traits.add(crate::Traits::IMMORTAL);
        world.units[0].cars = 1 << 11;
        car_lot::take_out(&mut world, id, "", 0).unwrap();
        let to = crate::village::travel::middle(crate::village::Spot::TOWN);
        assert!(sched.walk(&mut world, "c", to));
        assert!(run(&mut sched, &mut world, 200, |u| (u.x - to.0 as f32).hypot(u.y - to.1 as f32) < 4.0).is_some());
        run(&mut sched, &mut world, 5, |_| false);
        let at = (world.units[0].x, world.units[0].y);
        assert_eq!(run(&mut sched, &mut world, 90, |u| (u.x, u.y) != at || u.inside_home.is_some()), None, "drove off by itself");
        assert_eq!(car_lot::at_the_wheel(&world.units[0]), Some(11));
        let bank = crate::village::bar::place_of(&world, "Pioneer Bank").unwrap();
        assert!(sched.walk(&mut world, "c", bank));
        assert!(run(&mut sched, &mut world, 200, |u| u.inside_home == Some(bank)).is_some());
        let at = (world.units[0].home_room_x, world.units[0].home_room_y);
        assert_eq!(run(&mut sched, &mut world, 90, |u| u.inside_home != Some(bank) || (u.home_room_x, u.home_room_y) != at), None, "wandered about indoors");
    }

    fn sample_action(kind: AgentActionKind, poi: &str) -> AgentAction {
        AgentAction {
            kind,
            target: Some(ActionTarget::Poi(poi.to_string())),
            message: if kind == AgentActionKind::Say {
                Some("Hello town!".to_string())
            } else {
                None
            },
            topic: None,
        }
    }

    #[test]
    fn routine_normalizes_midnight_wrap_and_rejects_overlap() {
        let blocks = vec![
            RoutineBlockInput {
                id: "sleep".into(),
                start_minute: parse_hhmm("22:00").unwrap(),
                end_minute: parse_hhmm("06:00").unwrap(),
                action: sample_action(AgentActionKind::Rest, "home"),
                priority: 0,
            },
            RoutineBlockInput {
                id: "work".into(),
                start_minute: parse_hhmm("09:00").unwrap(),
                end_minute: parse_hhmm("17:00").unwrap(),
                action: sample_action(AgentActionKind::Work, "forge"),
                priority: 0,
            },
        ];
        let norm = validate_and_normalize_routine(blocks).expect("valid routine");
        assert_eq!(norm.len(), 3);
        assert_eq!((norm[0].start_minute, norm[0].end_minute), (0, 360));
        assert_eq!((norm[1].start_minute, norm[1].end_minute), (540, 1020));
        assert_eq!((norm[2].start_minute, norm[2].end_minute), (1320, 1440));

        // Overlapping block should fail
        let overlapping = vec![
            RoutineBlockInput {
                id: "a".into(),
                start_minute: 540,
                end_minute: 720,
                action: sample_action(AgentActionKind::Work, "forge"),
                priority: 0,
            },
            RoutineBlockInput {
                id: "b".into(),
                start_minute: 700,
                end_minute: 800,
                action: sample_action(AgentActionKind::Socialize, "square"),
                priority: 0,
            },
        ];
        assert!(validate_and_normalize_routine(overlapping).is_err());
    }

    #[test]
    fn adhoc_preempts_routine_and_resumes_after_completion() {
        let mut world = World::generate(2026);
        let mut sched = AgentScheduler::new();
        let routine = validate_and_normalize_routine(vec![RoutineBlockInput {
            id: "work".into(),
            start_minute: parse_hhmm("09:00").unwrap(),
            end_minute: parse_hhmm("17:00").unwrap(),
            action: sample_action(AgentActionKind::Work, "forge"),
            priority: 0,
        }])
        .unwrap();

        sched
            .register_character(
                &mut world,
                "char-1".into(),
                "user-1".into(),
                "Nova".into(),
                Race::Human,
                "Blacksmith AI".into(),
                None,
                routine,
            )
            .unwrap();

        // At 10:00 (minute 600), character enters Work routine
        let evs = sched.step(&mut world, 1_000, 600);
        assert!(evs
            .iter()
            .any(|e| matches!(e, AgentStepEvent::RoutineStarted { block_id, .. } if block_id == "work")));
        assert_eq!(sched.characters["char-1"].active.tier_name(), "ROUTINE");

        // Schedule an ad-hoc announcement for epoch 1010
        sched
            .schedule_adhoc(AdhocTask {
                id: "adhoc-1".into(),
                character_id: "char-1".into(),
                execute_at_epoch_secs: 1_010,
                ttl_seconds: 900,
                action: AgentAction {
                    kind: AgentActionKind::Say,
                    target: None,
                    message: Some("Fresh iron swords ready!".into()),
                    topic: None,
                },
                status: AdhocTaskStatus::Pending,
                created_at_epoch_secs: 1_000,
            })
            .unwrap();

        // At epoch 1010, ad-hoc preempts routine and speaks
        let evs = sched.step(&mut world, 1_010, 600);
        assert!(evs
            .iter()
            .any(|e| matches!(e, AgentStepEvent::AdhocStarted { task_id, .. } if task_id == "adhoc-1")));
        assert!(evs
            .iter()
            .any(|e| matches!(e, AgentStepEvent::CharacterSpoke { message, .. } if message == "Fresh iron swords ready!")));
        let said: Vec<_> = world.chat_messages.iter().map(|m| (m.speaker_name.as_str(), m.text.as_str())).collect();
        assert_eq!(said, [("Nova", "Fresh iron swords ready!")], "it's in the World Chat, once");
        assert_eq!(sched.characters["char-1"].active.tier_name(), "AD-HOC");

        // Step until ad-hoc finishes; it should mark completed and automatically resume Routine
        let mut completed = false;
        for t in 1..=DEFAULT_ADHOC_DURATION_TICKS {
            let evs = sched.step(&mut world, 1_010 + t as i64, 600);
            if evs
                .iter()
                .any(|e| matches!(e, AgentStepEvent::AdhocCompleted { task_id, .. } if task_id == "adhoc-1"))
            {
                completed = true;
                break;
            }
        }
        assert!(completed, "ad-hoc task should complete");
        assert_eq!(
            sched.adhoc_tasks["adhoc-1"].status,
            AdhocTaskStatus::Completed
        );
        assert_eq!(sched.characters["char-1"].active.tier_name(), "ROUTINE");
    }

    #[test]
    fn adhoc_past_ttl_expires_without_running() {
        let mut world = World::generate(2026);
        let mut sched = AgentScheduler::new();
        sched
            .register_character(
                &mut world,
                "char-1".into(),
                "user-1".into(),
                "Echo".into(),
                Race::Elf,
                "".into(),
                None,
                vec![],
            )
            .unwrap();

        sched
            .schedule_adhoc(AdhocTask {
                id: "stale-1".into(),
                character_id: "char-1".into(),
                execute_at_epoch_secs: 1_000,
                ttl_seconds: 60,
                action: sample_action(AgentActionKind::Say, "square"),
                status: AdhocTaskStatus::Pending,
                created_at_epoch_secs: 900,
            })
            .unwrap();

        // Advance past execute_at + ttl_seconds (1060)
        let evs = sched.step(&mut world, 2_000, 600);
        assert!(evs
            .iter()
            .any(|e| matches!(e, AgentStepEvent::AdhocExpired { task_id, .. } if task_id == "stale-1")));
        assert_eq!(sched.adhoc_tasks["stale-1"].status, AdhocTaskStatus::Expired);
    }

    #[test]
    fn fire_emergency_preempts_routine() {
        let mut world = World::generate(2026);
        let mut sched = AgentScheduler::new();
        let routine = validate_and_normalize_routine(vec![RoutineBlockInput {
            id: "rest".into(),
            start_minute: 0,
            end_minute: 1440,
            action: sample_action(AgentActionKind::Rest, "home"),
            priority: 0,
        }])
        .unwrap();

        let home = sched
            .register_character(
                &mut world,
                "char-1".into(),
                "user-1".into(),
                "Pyro".into(),
                Race::Dwarf,
                "".into(),
                None,
                routine,
            )
            .unwrap()
            .home;

        // Ignite fire right on character's tile
        world.fire[home.1 * WORLD_W + home.0] = 200;
        let evs = sched.step(&mut world, 1_000, 600);
        assert!(evs
            .iter()
            .any(|e| matches!(e, AgentStepEvent::EmergencyTriggered { .. })));
        assert_eq!(sched.characters["char-1"].active.tier_name(), "EMERGENCY");
    }
}
