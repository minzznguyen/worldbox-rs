pub mod agent;
pub mod combat;
pub mod daytime;
pub mod norcal;
pub mod pixel_art;
pub mod redwood;
pub mod rng;
pub mod snapshot;
pub mod village;
pub mod village_interiors;
pub mod world;

pub use agent::{
    decode_create_item_spec, decode_create_structure_spec, encode_create_item_spec,
    encode_create_structure_spec, format_hhmm, parse_hhmm, resolve_action_target, resolve_poi,
    validate_and_normalize_routine, ActionTarget, ActiveBehavior, AdhocTask, AdhocTaskStatus,
    AgentAction, AgentActionKind, AgentCharacter, AgentScheduler, AgentStepEvent, RoutineBlock,
    RoutineBlockInput, DEFAULT_ADHOC_TTL_SECS, MAX_PENDING_ADHOC_PER_CHARACTER,
    MAX_ROUTINE_BLOCKS, MAX_SAY_LENGTH,
};
pub use pixel_art::{
    parse_pixel_art, validate_anim_motion, validate_animation_frames, validate_avatar_art,
    validate_creation_art, validate_pixel_art, validate_vfx_art, validate_vfx_motion,
    validate_vfx_placement, PixelArt, ART_APPLE, ART_ARMOR, ART_BOAT, ART_BOW, ART_FALLBACK_ITEM,
    ART_PICKAXE, ART_SHIELD, ART_STONE, ART_SWORD, ART_TORCH, ART_WOOD, MAX_ANIM_FPS,
    MAX_AVATAR_ART_DIM, MAX_EXTRA_ANIM_FRAMES, MAX_ITEM_ART_DIM, MAX_PALETTE_COLORS,
    MAX_STRUCT_ART_DIM, MAX_VFX_ART_DIM,
};
pub use village_interiors::{
    render_village_interior, village_interior_plane, village_interior_seats, village_interior_spots, village_room_and_fronts, RoomFront, INTERIOR_H,
    INTERIOR_PX_PER_TILE, INTERIOR_TILES_H, INTERIOR_TILES_W, INTERIOR_W,
};
pub use snapshot::{
    b64_decode, b64_encode, count_routine_work_minutes, OfflineAdhocSpec, OfflineAgentSpec,
    OfflineCatchupReport,
};
pub use world::{
    custom_structure_tile_rect, format_item_name_with_rarity, is_weapon_item, item_name_matches,
    strip_rarity_prefix, AttackAnim, AttackAnimKind, BlastEffect, BuildDecisionRequest,
    BuildingKind, CellState, ChatMessage, ChatPair, CustomItem, CustomStructure, Dragon,
    DragonScale, DragonState, GodPower, InteractionEvent, Inventory, ItemKind, ItemRarity, Kingdom,
    PlaneGrid, Race, TileKind, Traits, Unit, UnitAnim, VictoryInfo, World, WorldEvent, WorldFx,
    WorldGenConfig, WorldItem, WorldLayout, BOAT_WOOD_COST, BUILDING_STONE_COST,
    BUILDING_WOOD_COST, MAX_CHAT_MESSAGES, MAX_CUSTOM_ITEMS_PER_UNIT, MAX_CUSTOM_STRUCTURES,
    MAX_DRAGONS, MAX_INTERACTIONS, MAX_WORLD_FX, MAX_WORLD_ITEMS, WALL_STONE_COST, WORLD_H,
    WORLD_W,
};
pub use combat::{
    AbilitySlot, ActiveStatus, BattleLogEntry, BattleState, CombatIntent, FighterState, StatusKind,
    TurnOutcome, WeaponAbility,
};
