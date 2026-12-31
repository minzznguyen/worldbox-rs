//! Monster Legends-style 1v1 turn-based combat system with 4 secret core abilities per weapon.
//!
//! Each weapon receives 4 backend-only core abilities (`Light`, `Heavy`, `Tactical`, `Ultimate`),
//! deterministically generated from its name, category, hold style, rarity, and seed so
//! `SNAPSHOT_VERSION` stays unchanged (v17) and existing snapshots load seamlessly.
//!
//! The 4 abilities are NEVER serialized to the frontend; players speak natural requests such as
//! `"Hey, please do big slash"`, `"Big ultimate"`, or `"Hey, do a light attack"` and the backend
//! (or the character's MCP AI agent) resolves them to the matching secret ability slot.

use crate::world::{is_weapon_item, ItemKind, ItemRarity, Unit, UnitAnim, World, WORLD_H, WORLD_W};

pub const MAX_BATTLES_SAVED: usize = 8;
pub const MAX_BATTLE_LOG: usize = 32;
pub const MAX_STAMINA: u8 = 100;
pub const LIGHT_STAMINA_RESTORE: u8 = 15;
pub const RECHARGE_STAMINA_RESTORE: u8 = 40;
pub const BURN_DAMAGE: f32 = 8.0;
pub const BLEED_DAMAGE: f32 = 6.0;
pub const WEAKEN_MULT: f32 = 0.75;

/// The 4 core Monster Legends-style ability slots every weapon possesses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AbilitySlot {
    Light = 0,
    Heavy = 1,
    Tactical = 2,
    Ultimate = 3,
}

impl AbilitySlot {
    pub const ALL: [AbilitySlot; 4] = [
        AbilitySlot::Light,
        AbilitySlot::Heavy,
        AbilitySlot::Tactical,
        AbilitySlot::Ultimate,
    ];

    #[inline]
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn as_str(self) -> &'static str {
        match self {
            AbilitySlot::Light => "light",
            AbilitySlot::Heavy => "heavy",
            AbilitySlot::Tactical => "tactical",
            AbilitySlot::Ultimate => "ultimate",
        }
    }

    pub fn from_str(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "light" | "basic" | "quick" | "1" | "slot1" | "slot 1" | "ability1" | "ability 1" => {
                Some(AbilitySlot::Light)
            }
            "heavy" | "strong" | "power" | "big" | "2" | "slot2" | "slot 2" | "ability2"
            | "ability 2" => Some(AbilitySlot::Heavy),
            "tactical" | "skill" | "special" | "control" | "status" | "3" | "slot3" | "slot 3"
            | "ability3" | "ability 3" => Some(AbilitySlot::Tactical),
            "ultimate" | "ult" | "finisher" | "super" | "4" | "slot4" | "slot 4" | "ability4"
            | "ability 4" => Some(AbilitySlot::Ultimate),
            _ => None,
        }
    }
}

/// Tactical status effects applied during 1v1 combat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Burn,
    Stun,
    Shield,
    Bleed,
    Weaken,
}

impl StatusKind {
    pub fn as_str(self) -> &'static str {
        match self {
            StatusKind::Burn => "burn",
            StatusKind::Stun => "stun",
            StatusKind::Shield => "shield",
            StatusKind::Bleed => "bleed",
            StatusKind::Weaken => "weaken",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            StatusKind::Burn => "Burn",
            StatusKind::Stun => "Stun",
            StatusKind::Shield => "Shield",
            StatusKind::Bleed => "Bleed",
            StatusKind::Weaken => "Weaken",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActiveStatus {
    pub kind: StatusKind,
    pub turns: u8,
    pub value: f32,
}

/// One of a weapon's 4 backend-only secret core abilities.
#[derive(Debug, Clone, PartialEq)]
pub struct WeaponAbility {
    pub slot: AbilitySlot,
    pub name: String,
    pub description: String,
    pub base_damage: f32,
    pub stamina_cost: u8,
    pub cooldown_turns: u8,
    pub status: Option<(StatusKind, u8)>,
    pub heal_amount: f32,
    pub vfx_color: String,
}

/// Natural-language or MCP combat intent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CombatIntent {
    StartBattle(String),
    UseAbility(AbilitySlot),
    Recharge,
    Flee,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FighterState {
    pub unit_id: u32,
    pub name: String,
    pub race: String,
    pub hp: f32,
    pub max_hp: f32,
    pub stamina: u8,
    pub max_stamina: u8,
    pub weapon_name: String,
    pub weapon_rarity: ItemRarity,
    pub abilities: [WeaponAbility; 4],
    pub cooldowns: [u8; 4],
    pub statuses: Vec<ActiveStatus>,
    pub is_npc: bool,
    pub total_damage_dealt: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BattleLogEntry {
    pub turn: u32,
    pub actor: String,
    pub summary: String,
    pub damage: f32,
    pub healed: f32,
    pub status_applied: Option<String>,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BattleState {
    pub id: u32,
    pub fighters: [FighterState; 2],
    pub turn_idx: usize,
    pub turn_number: u32,
    pub finished: bool,
    pub winner_idx: Option<usize>,
    pub venue_home: Option<(usize, usize)>,
    pub venue_name: String,
    pub log: Vec<BattleLogEntry>,
    pub started_at: i64,
    pub updated_at: i64,
}

impl BattleState {
    pub fn active_fighter(&self) -> &FighterState {
        &self.fighters[self.turn_idx.min(1)]
    }

    pub fn winner_name(&self) -> Option<&str> {
        self.winner_idx.map(|i| self.fighters[i.min(1)].name.as_str())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TurnOutcome {
    pub summary: String,
    pub actor_name: String,
    pub damage: f32,
    pub healed: f32,
    pub slot_used: Option<AbilitySlot>,
    pub battle_finished: bool,
    pub winner_name: Option<String>,
}

/// Rarity scaling factor matching the game's weapon rarity aura tiers.
pub fn rarity_multiplier(rarity: ItemRarity) -> f32 {
    match rarity {
        ItemRarity::Common => 1.0,
        ItemRarity::Uncommon => 1.15,
        ItemRarity::Epic => 1.32,
        ItemRarity::Legendary => 1.55,
    }
}

/// Returns the deterministic 4 secret core abilities for a weapon, or an empty Vec for non-weapons.
pub fn assign_weapon_abilities(
    name: &str,
    category: &str,
    hold_style: &str,
    rarity: ItemRarity,
    seed: u64,
) -> Vec<WeaponAbility> {
    if !is_weapon_item(category, hold_style, name) {
        return Vec::new();
    }
    build_four_abilities(name, rarity, seed).to_vec()
}

#[derive(Clone, Copy)]
enum WeaponTheme {
    Fire,
    Frost,
    Shadow,
    Storm,
    Venom,
    Steel,
}

fn detect_theme(name: &str) -> WeaponTheme {
    let lower = name.to_ascii_lowercase();
    let has = |keys: &[&str]| keys.iter().any(|k| lower.contains(k));
    if has(&[
        "solar", "fire", "flame", "ruby", "ember", "inferno", "sun", "lava", "dragon", "phoenix",
        "blaz",
    ]) {
        WeaponTheme::Fire
    } else if has(&[
        "frost", "ice", "snow", "cryo", "glacier", "winter", "cold", "blizzard", "chill", "arctic",
    ]) {
        WeaponTheme::Frost
    } else if has(&[
        "shadow", "void", "dark", "blood", "vamp", "night", "curse", "soul", "reaper", "obsidian",
        "dusk",
    ]) {
        WeaponTheme::Shadow
    } else if has(&[
        "thunder", "storm", "lightning", "volt", "spark", "shock", "tempest", "arc", "static",
    ]) {
        WeaponTheme::Storm
    } else if has(&[
        "poison", "venom", "toxic", "emerald", "thorn", "forest", "nature", "acid", "viper", "moss",
    ]) {
        WeaponTheme::Venom
    } else {
        WeaponTheme::Steel
    }
}

fn build_four_abilities(name: &str, rarity: ItemRarity, _seed: u64) -> [WeaponAbility; 4] {
    let mul = rarity_multiplier(rarity);
    let theme = detect_theme(name);
    // Derive variant from the weapon name so abilities remain identical across
    // inventory, auction, storage locker, house chest, and snapshot roundtrips.
    let name_hash = name.bytes().fold(0u64, |acc, b| acc.wrapping_mul(31).wrapping_add(b.to_ascii_lowercase() as u64));
    let variant = (name_hash % 2) as usize;

    let (
        light_names,
        heavy_names,
        tact_names,
        ult_names,
        tact_status,
        tact_heal,
        tact_dmg_base,
        ult_status,
        col_primary,
        col_ult,
        tact_desc,
        ult_desc,
    ) = match theme {
        WeaponTheme::Fire => (
            ["Ember Flick", "Cinder Jab"],
            ["Sunburst Cleave", "Blazing Overhead"],
            ["Scorching Arc", "Solar Flare"],
            ["Supernova Slash", "Inferno Cataclysm"],
            Some((StatusKind::Burn, 2)),
            0.0,
            18.0,
            Some((StatusKind::Burn, 2)),
            "#ff6622",
            "#ffe830",
            "Searing strike that ignites the target with Burn (2 turns).",
            "Blinding solar finisher that deals massive damage and applies Burn.",
        ),
        WeaponTheme::Frost => (
            ["Rime Cut", "Frost Poke"],
            ["Glacier Smash", "Permafrost Cleave"],
            ["Flash Freeze", "Ice Shackle"],
            ["Absolute Zero", "Blizzard Judgment"],
            Some((StatusKind::Stun, 1)),
            0.0,
            18.0,
            Some((StatusKind::Weaken, 2)),
            "#5ad8ff",
            "#9be8ff",
            "Chilling strike that freezes the target solid (Stun, 1 turn).",
            "Devastating frost burst that shatters resolve (Weaken, 2 turns).",
        ),
        WeaponTheme::Shadow => (
            ["Dusk Cut", "Umbral Jab"],
            ["Eclipse Rend", "Reaper Cleave"],
            ["Crimson Siphon", "Soul Drain"],
            ["Void Oblivion", "Nightfall Execution"],
            Some((StatusKind::Bleed, 2)),
            18.0 * mul,
            18.0,
            Some((StatusKind::Weaken, 2)),
            "#ba55ff",
            "#e04848",
            "Drains vitality to heal yourself and inflicts Bleed (2 turns).",
            "Crushing abyssal finisher that weakens the foe (2 turns).",
        ),
        WeaponTheme::Storm => (
            ["Static Snap", "Spark Thrust"],
            ["Thunder Cleave", "Volt Breaker"],
            ["Arc Paralysis", "Storm Surge"],
            ["Tempest Finale", "Skybreaker Strike"],
            Some((StatusKind::Stun, 1)),
            0.0,
            18.0,
            Some((StatusKind::Weaken, 2)),
            "#ffe830",
            "#68b4ff",
            "Electrifying bolt that stuns the opponent (1 turn).",
            "Cataclysmic lightning strike that weakens the opponent (2 turns).",
        ),
        WeaponTheme::Venom => (
            ["Thorn Nick", "Fang Tap"],
            ["Bramble Crush", "Toxic Cleave"],
            ["Venom Rend", "Viper Coil"],
            ["Plague Blossom", "Emerald Ruin"],
            Some((StatusKind::Bleed, 2)),
            0.0,
            18.0,
            Some((StatusKind::Weaken, 2)),
            "#38da72",
            "#259e50",
            "Lacerating toxin that inflicts Bleed (2 turns).",
            "Overwhelming virulent strike that weakens the target (2 turns).",
        ),
        WeaponTheme::Steel => (
            ["Quick Slash", "Swift Jab"],
            ["Heavy Cleave", "Power Strike"],
            ["Iron Guard", "Parry Counter"],
            ["Titan Breaker", "Grand Finale"],
            Some((StatusKind::Shield, 2)),
            0.0,
            12.0,
            Some((StatusKind::Bleed, 2)),
            "#d9dde6",
            "#f2c94c",
            "Defensive strike that raises a protective Shield (2 turns).",
            "Full-force finisher that carves deep and applies Bleed (2 turns).",
        ),
    };

    [
        WeaponAbility {
            slot: AbilitySlot::Light,
            name: light_names[variant].to_string(),
            description: "Fast basic attack. Costs 0 stamina and restores +15 stamina.".to_string(),
            base_damage: (14.0 * mul).round(),
            stamina_cost: 0,
            cooldown_turns: 0,
            status: None,
            heal_amount: 0.0,
            vfx_color: col_primary.to_string(),
        },
        WeaponAbility {
            slot: AbilitySlot::Heavy,
            name: heavy_names[variant].to_string(),
            description: "Strong heavy blow that hits hard with a brief cooldown.".to_string(),
            base_damage: (26.0 * mul).round(),
            stamina_cost: 25,
            cooldown_turns: 1,
            status: None,
            heal_amount: 0.0,
            vfx_color: col_primary.to_string(),
        },
        WeaponAbility {
            slot: AbilitySlot::Tactical,
            name: tact_names[variant].to_string(),
            description: tact_desc.to_string(),
            base_damage: (tact_dmg_base * mul).round(),
            stamina_cost: 30,
            cooldown_turns: 2,
            status: tact_status,
            heal_amount: tact_heal.round(),
            vfx_color: col_primary.to_string(),
        },
        WeaponAbility {
            slot: AbilitySlot::Ultimate,
            name: ult_names[variant].to_string(),
            description: ult_desc.to_string(),
            base_damage: (42.0 * mul).round(),
            stamina_cost: 45,
            cooldown_turns: 3,
            status: ult_status,
            heal_amount: 0.0,
            vfx_color: col_ult.to_string(),
        },
    ]
}

fn unarmed_abilities() -> [WeaponAbility; 4] {
    [
        WeaponAbility {
            slot: AbilitySlot::Light,
            name: "Quick Jab".to_string(),
            description: "Light punch that restores +15 stamina.".to_string(),
            base_damage: 12.0,
            stamina_cost: 0,
            cooldown_turns: 0,
            status: None,
            heal_amount: 0.0,
            vfx_color: "#d9dde6".to_string(),
        },
        WeaponAbility {
            slot: AbilitySlot::Heavy,
            name: "Haymaker".to_string(),
            description: "Heavy swinging punch with a 1-turn cooldown.".to_string(),
            base_damage: 22.0,
            stamina_cost: 25,
            cooldown_turns: 1,
            status: None,
            heal_amount: 0.0,
            vfx_color: "#f2c94c".to_string(),
        },
        WeaponAbility {
            slot: AbilitySlot::Tactical,
            name: "Brace & Counter".to_string(),
            description: "Tightens guard for a Shield (2 turns) and throws a quick blow.".to_string(),
            base_damage: 10.0,
            stamina_cost: 30,
            cooldown_turns: 2,
            status: Some((StatusKind::Shield, 2)),
            heal_amount: 0.0,
            vfx_color: "#68b4ff".to_string(),
        },
        WeaponAbility {
            slot: AbilitySlot::Ultimate,
            name: "Meteor Uppercut".to_string(),
            description: "All-out finisher that deals massive damage and applies Stun (1 turn).".to_string(),
            base_damage: 34.0,
            stamina_cost: 45,
            cooldown_turns: 3,
            status: Some((StatusKind::Stun, 1)),
            heal_amount: 0.0,
            vfx_color: "#ffe830".to_string(),
        },
    ]
}

fn builtin_weapon_rarity(kind: ItemKind) -> ItemRarity {
    match kind {
        ItemKind::DiamondSword => ItemRarity::Epic,
        ItemKind::IronSword | ItemKind::Bow => ItemRarity::Uncommon,
        _ => ItemRarity::Common,
    }
}

/// Resolves a unit's active weapon name, rarity, and 4 secret core abilities.
/// Priority: held custom weapon -> first custom weapon in inventory -> built-in weapon -> unarmed.
pub fn unit_weapon_kit(u: &Unit) -> (String, ItemRarity, [WeaponAbility; 4]) {
    let custom_opt = u
        .held_item_id
        .and_then(|hid| {
            u.custom_items
                .iter()
                .find(|it| it.id == hid && is_weapon_item(&it.category, &it.hold_style, &it.name))
        })
        .or_else(|| {
            u.custom_items
                .iter()
                .find(|it| is_weapon_item(&it.category, &it.hold_style, &it.name))
        });

    if let Some(it) = custom_opt {
        let abilities = if it.abilities.len() == 4 {
            [
                it.abilities[0].clone(),
                it.abilities[1].clone(),
                it.abilities[2].clone(),
                it.abilities[3].clone(),
            ]
        } else {
            build_four_abilities(&it.name, it.rarity, it.id as u64)
        };
        return (it.name.clone(), it.rarity, abilities);
    }

    if let Some(kind) = u.inventory.weapon {
        let rarity = builtin_weapon_rarity(kind);
        let name = format!("{} {}", rarity.label(), kind.name());
        let abilities = build_four_abilities(&name, rarity, kind.tier() as u64);
        return (name, rarity, abilities);
    }

    ("Unarmed".to_string(), ItemRarity::Common, unarmed_abilities())
}

fn clean_words(raw: &str) -> String {
    raw.to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c.is_whitespace() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn extract_opponent_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    let prefixes = [
        "pick a fight with ",
        "start a fight with ",
        "start a battle with ",
        "start battle with ",
        "go fight ",
        "please fight ",
        "can you fight ",
        "spar with ",
        "duel with ",
        "battle with ",
        "fight with ",
        "challenge ",
        "duel ",
        "battle ",
        "fight ",
        "attack ",
        "spar ",
    ];
    for p in prefixes {
        if let Some(idx) = lower.find(p) {
            let after = trimmed[idx + p.len()..].trim();
            let cleaned = after
                .trim_matches(|c: char| matches!(c, '.' | '!' | '?' | ',' | '"' | '\''))
                .split_whitespace()
                .take_while(|w| {
                    !matches!(
                        w.to_ascii_lowercase().trim_matches(|c: char| !c.is_ascii_alphanumeric()),
                        "please" | "now" | "right" | "tonight" | "today" | "at" | "in" | "for"
                    )
                })
                .collect::<Vec<_>>()
                .join(" ");
            let cleaned = cleaned.trim().to_string();
            if !cleaned.is_empty() && cleaned.len() <= 32 {
                // Avoid matching generic in-battle phrases like "attack now" or "attack them"
                let cl = cleaned.to_ascii_lowercase();
                if !matches!(cl.as_str(), "them" | "him" | "her" | "it" | "me" | "again" | "light" | "heavy") {
                    return Some(cleaned);
                }
            }
        }
    }
    None
}

/// Parses a natural-language chat line into a combat intent (starting a fight or acting in one).
pub fn parse_combat_chat(said: &str, in_battle: bool) -> Option<CombatIntent> {
    let norm = clean_words(said);
    if norm.is_empty() {
        return None;
    }
    let padded = format!(" {} ", norm);
    let has = |phrases: &[&str]| phrases.iter().any(|p| padded.contains(&format!(" {} ", p)));

    // Guard against obvious negative sentences
    if has(&["dont fight", "do not fight", "no fight", "never fight", "dont attack", "do not attack"]) {
        return None;
    }

    if !in_battle {
        if let Some(target) = extract_opponent_name(said) {
            return Some(CombatIntent::StartBattle(target));
        }
        return None;
    }

    // In-battle: parse ability / flee / recharge intent with strict priority.
    match_ability_intent(said, &unarmed_abilities())
}

/// Matches a player phrase or MCP ability argument against a fighter's 4 secret core abilities.
/// Priority guarantees `"big ultimate"` maps to `Ultimate` (NOT `Heavy`), and `"big slash"`
/// maps to `Heavy` (NOT `Light`).
pub fn match_ability_intent(phrase: &str, abilities: &[WeaponAbility; 4]) -> Option<CombatIntent> {
    let norm = clean_words(phrase);
    if norm.is_empty() {
        return None;
    }
    let padded = format!(" {} ", norm);
    let has = |phrases: &[&str]| phrases.iter().any(|p| padded.contains(&format!(" {} ", p)));

    // 1. Flee / forfeit
    if has(&[
        "flee",
        "run away",
        "escape",
        "forfeit",
        "surrender",
        "give up",
        "stop fighting",
        "quit battle",
        "leave battle",
        "end battle",
    ]) {
        return Some(CombatIntent::Flee);
    }

    // 2. Recharge / rest for stamina
    if has(&[
        "recharge",
        "rest",
        "recover",
        "catch breath",
        "catch your breath",
        "stamina",
        "energy",
        "mana",
        "charge",
        "tired",
        "heal up",
        "pass turn",
        "skip turn",
        "wait a turn",
        "breathe",
    ]) {
        return Some(CombatIntent::Recharge);
    }

    // 3. Direct match against one of the weapon's exact secret ability names
    for ab in abilities {
        let ab_norm = clean_words(&ab.name);
        if !ab_norm.is_empty() && padded.contains(&format!(" {} ", ab_norm)) {
            return Some(CombatIntent::UseAbility(ab.slot));
        }
    }

    // 4. Ultimate (checked BEFORE Heavy so "big ultimate" picks Ultimate)
    if has(&[
        "ultimate",
        "ult",
        "finisher",
        "super",
        "super attack",
        "super move",
        "special move",
        "final blow",
        "final attack",
        "finish him",
        "finish them",
        "finish her",
        "finish",
        "mega",
        "nuke",
        "destroy",
        "obliterate",
        "boom",
        "cataclysm",
        "max power",
        "max",
        "all out",
        "full power",
        "strongest",
        "best move",
        "big boom",
        "slot 4",
        "ability 4",
        "move 4",
    ]) {
        return Some(CombatIntent::UseAbility(AbilitySlot::Ultimate));
    }

    // 5. Tactical / Status / Shield / Heal
    if has(&[
        "stun",
        "freeze",
        "paralyze",
        "burn",
        "ignite",
        "scorch",
        "bleed",
        "poison",
        "toxic",
        "venom",
        "shield",
        "guard",
        "block",
        "defend",
        "parry",
        "protect",
        "dodge",
        "buff",
        "effect",
        "status",
        "fireball",
        "zap",
        "shock",
        "ice",
        "fire",
        "heal",
        "drain",
        "lifesteal",
        "siphon",
        "weaken",
        "debuff",
        "tactical",
        "control",
        "skill",
        "magic",
        "spell",
        "trick",
        "special",
        "slot 3",
        "ability 3",
        "move 3",
    ]) {
        return Some(CombatIntent::UseAbility(AbilitySlot::Tactical));
    }

    // 6. Heavy (checked BEFORE Light so "big slash" picks Heavy, not Light)
    if has(&[
        "big slash",
        "big hit",
        "big strike",
        "big attack",
        "big blow",
        "big swing",
        "big",
        "huge",
        "giant",
        "heavy",
        "power strike",
        "power attack",
        "power slash",
        "strong",
        "hard hit",
        "hit hard",
        "smack hard",
        "hard",
        "wham",
        "crit",
        "critical",
        "cleave",
        "smash",
        "slam",
        "crush",
        "charged",
        "mighty",
        "brutal",
        "huge slash",
        "giant slash",
        "slot 2",
        "ability 2",
        "move 2",
    ]) {
        return Some(CombatIntent::UseAbility(AbilitySlot::Heavy));
    }

    // 7. Light / basic attack
    if has(&[
        "light",
        "light attack",
        "light slash",
        "quick",
        "fast",
        "jab",
        "poke",
        "tap",
        "basic",
        "normal",
        "small",
        "little",
        "slash",
        "strike",
        "hit",
        "attack",
        "swing",
        "punch",
        "stab",
        "cut",
        "go",
        "do it",
        "fight",
        "bonk",
        "smack",
        "whack",
        "kick",
        "bop",
        "chop",
        "shoot",
        "slap",
        "slot 1",
        "ability 1",
        "move 1",
    ]) {
        return Some(CombatIntent::UseAbility(AbilitySlot::Light));
    }

    None
}

/// Parses an MCP `USE_ABILITY` argument (`"light"|"heavy"|"tactical"|"ultimate"|"1".."4"` or natural phrase).
pub fn parse_ability_arg(arg: &str, abilities: &[WeaponAbility; 4]) -> Option<AbilitySlot> {
    if let Some(slot) = AbilitySlot::from_str(arg) {
        return Some(slot);
    }
    match match_ability_intent(arg, abilities) {
        Some(CombatIntent::UseAbility(slot)) => Some(slot),
        _ => None,
    }
}

/// Builds a crisp 8x8 pixel-art combat VFX math expression (guaranteed valid for `validate_vfx_art`).
pub fn combat_vfx_art(slot: AbilitySlot, color_hex: &str) -> String {
    let c = if color_hex.starts_with('#') && color_hex.len() == 7 {
        color_hex
    } else {
        "#ffe830"
    };
    match slot {
        AbilitySlot::Light => format!(
            "8x8|{c},#ffffff|\
0*6 2 0/0*5 2 1 0/0*4 1 2 0*2/0*3 1 2 0*3/\
0*2 1 2 0*4/0 1 2 0*5/0 1 0*6/0*8"
        ),
        AbilitySlot::Heavy => format!(
            "8x8|{c},#ffffff,#1a1c24|\
0*5 1*2 0/0*4 1 2 1 0/0*2 1*2 2 1 0*2/0 1 2 2 1 0*3/\
1 2 2 1 0*4/1 2 1 0*5/0 1*2 0*5/0*8"
        ),
        AbilitySlot::Tactical => format!(
            "8x8|{c},#ffffff|\
0*2 1*4 0*2/0 1 2*2 1*2 1 0/1 2 0*2 1 2 0 1/1 2 0*4 1 1/\
1 1 0*4 2 1/1 0 2 1 0*2 2 1/0 1*2 2*2 1*2 0/0*2 1*4 0*2"
        ),
        AbilitySlot::Ultimate => format!(
            "8x8|{c},#ffffff,#ff6622|\
0*3 2*2 0*3/0*2 1 2*2 1 0*2/0 1 3 2*2 3 1 0/2 2 2 2*2 2 2 2/\
2 2 2 2*2 2 2 2/0 1 3 2*2 3 1 0/0*2 1 2*2 1 0*2/0*3 2*2 0*3"
        ),
    }
}

fn find_arena_venue(world: &World, a_idx: usize, b_idx: usize) -> Option<((usize, usize), String)> {
    let preferred = world.units[b_idx].inside_home.or(world.units[a_idx].inside_home);
    if let Some((hx, hy)) = preferred {
        if world.interior_plane(hx, hy).is_some() {
            let name = world
                .custom_structures
                .iter()
                .find(|cs| cs.x == hx && cs.y == hy)
                .map(|cs| cs.name.clone())
                .unwrap_or_else(|| "Town Hall".to_string());
            return Some(((hx, hy), name));
        }
    }

    let ax = world.units[a_idx].x;
    let ay = world.units[a_idx].y;
    if let Some(cs) = world
        .custom_structures
        .iter()
        .filter(|cs| world.interior_plane(cs.x, cs.y).is_some())
        .min_by(|u, v| {
            let du = (u.x as f32 - ax).powi(2) + (u.y as f32 - ay).powi(2);
            let dv = (v.x as f32 - ax).powi(2) + (v.y as f32 - ay).powi(2);
            du.partial_cmp(&dv).unwrap_or(std::cmp::Ordering::Equal)
        })
    {
        return Some(((cs.x, cs.y), cs.name.clone()));
    }

    for y in 0..WORLD_H {
        for x in 0..WORLD_W {
            if world.buildings[y * WORLD_W + x].is_enterable() {
                return Some(((x, y), "Village Arena".to_string()));
            }
        }
    }
    None
}

/// Stages two live units indoors inside the same building on walkable `Ground` spots facing each other.
fn stage_fighters_in_venue(
    world: &mut World,
    a_idx: usize,
    b_idx: usize,
    venue: Option<(usize, usize)>,
) {
    if let Some((hx, hy)) = venue {
        let (ax_n, ay_n, bx_n, by_n) = if let Some(plane) = world.interior_plane(hx, hy) {
            let (lx, ly) = plane.nearest_ground_norm(0.38, 0.54);
            let (rx, ry) = plane.nearest_ground_norm(0.62, 0.54);
            (lx, ly, rx, ry)
        } else {
            (0.38, 0.54, 0.62, 0.54)
        };
        world.units[a_idx].inside_home = Some((hx, hy));
        world.units[a_idx].home_room_x = ax_n;
        world.units[a_idx].home_room_y = ay_n;
        world.units[a_idx].home_target_x = ax_n;
        world.units[a_idx].home_target_y = ay_n;
        world.units[a_idx].x = hx as f32 + 0.5;
        world.units[a_idx].y = hy as f32 + 0.5;
        world.units[a_idx].target_x = hx as f32 + 0.5;
        world.units[a_idx].target_y = hy as f32 + 0.5;

        world.units[b_idx].inside_home = Some((hx, hy));
        world.units[b_idx].home_room_x = bx_n;
        world.units[b_idx].home_room_y = by_n;
        world.units[b_idx].home_target_x = bx_n;
        world.units[b_idx].home_target_y = by_n;
        world.units[b_idx].x = hx as f32 + 0.5;
        world.units[b_idx].y = hy as f32 + 0.5;
        world.units[b_idx].target_x = hx as f32 + 0.5;
        world.units[b_idx].target_y = hy as f32 + 0.5;

        world.units[a_idx].emotion = "determined".to_string();
        world.units[b_idx].emotion = "determined".to_string();
    }
}

pub fn active_battle_for_unit(world: &World, unit_id: u32) -> Option<&BattleState> {
    world
        .battles
        .iter()
        .find(|b| !b.finished && (b.fighters[0].unit_id == unit_id || b.fighters[1].unit_id == unit_id))
}

pub fn latest_battle_for_unit(world: &World, unit_id: u32) -> Option<&BattleState> {
    world
        .battles
        .iter()
        .rev()
        .find(|b| b.fighters[0].unit_id == unit_id || b.fighters[1].unit_id == unit_id)
}

fn push_log(battle: &mut BattleState, entry: BattleLogEntry) {
    battle.log.push(entry);
    if battle.log.len() > MAX_BATTLE_LOG {
        let excess = battle.log.len() - MAX_BATTLE_LOG;
        battle.log.drain(0..excess);
    }
}

fn build_fighter(u: &Unit, is_npc: bool) -> FighterState {
    let (weapon_name, weapon_rarity, abilities) = unit_weapon_kit(u);
    let max_hp = u.max_hp.max(100.0);
    FighterState {
        unit_id: u.id,
        name: u.name.clone(),
        race: u.race.name().to_string(),
        hp: max_hp,
        max_hp,
        stamina: MAX_STAMINA,
        max_stamina: MAX_STAMINA,
        weapon_name,
        weapon_rarity,
        abilities,
        cooldowns: [0; 4],
        statuses: Vec::new(),
        is_npc,
        total_damage_dealt: 0.0,
    }
}

/// Starts a Monster Legends-style 1v1 battle between two distinct live units.
pub fn start_battle(
    world: &mut World,
    a_id: u32,
    b_id: u32,
    a_is_npc: bool,
    b_is_npc: bool,
    now: i64,
) -> Result<u32, String> {
    if a_id == b_id {
        return Err("A character cannot fight themselves.".to_string());
    }
    let a_idx = world
        .units
        .iter()
        .position(|u| u.id == a_id && u.hp > 0.0)
        .ok_or_else(|| "First fighter not found in this world.".to_string())?;
    let b_idx = world
        .units
        .iter()
        .position(|u| u.id == b_id && u.hp > 0.0)
        .ok_or_else(|| "Second fighter not found in this world.".to_string())?;

    if active_battle_for_unit(world, a_id).is_some() {
        return Err(format!("{} is already in a battle!", world.units[a_idx].name));
    }
    if active_battle_for_unit(world, b_id).is_some() {
        return Err(format!("{} is already in a battle!", world.units[b_idx].name));
    }

    // Keep finished battle history bounded
    while world.battles.len() >= MAX_BATTLES_SAVED {
        if let Some(pos) = world.battles.iter().position(|b| b.finished) {
            world.battles.remove(pos);
        } else {
            world.battles.remove(0);
        }
    }

    let venue = find_arena_venue(world, a_idx, b_idx);
    let venue_name = venue
        .as_ref()
        .map(|(_, n)| n.clone())
        .unwrap_or_else(|| "Arena".to_string());
    let venue_home = venue.as_ref().map(|(xy, _)| *xy);
    stage_fighters_in_venue(world, a_idx, b_idx, venue_home);

    let fa = build_fighter(&world.units[a_idx], a_is_npc);
    let fb = build_fighter(&world.units[b_idx], b_is_npc);

    let id = world.next_battle_id.max(1);
    world.next_battle_id = id.saturating_add(1);

    let opener = format!(
        "{} vs {} begins inside {}! {} strikes first.",
        fa.name, fb.name, venue_name, fa.name
    );
    let mut battle = BattleState {
        id,
        fighters: [fa, fb],
        turn_idx: 0,
        turn_number: 1,
        finished: false,
        winner_idx: None,
        venue_home,
        venue_name: venue_name.clone(),
        log: Vec::new(),
        started_at: now,
        updated_at: now,
    };
    push_log(
        &mut battle,
        BattleLogEntry {
            turn: 1,
            actor: "Arena".to_string(),
            summary: opener.clone(),
            damage: 0.0,
            healed: 0.0,
            status_applied: None,
            kind: "system".to_string(),
        },
    );
    world.battles.push(battle);

    // Trigger face-off sparring animation + announce in World Chat
    if let Ok(Some(mut anim)) =
        UnitAnim::from_params("spar", Some("Ready"), Some(6), Some(3), Some(14), Some(10), Some(3), false)
    {
        anim.lunge_x = 4;
        anim.target_unit_id = Some(b_id);
        world.units[a_idx].active_anim = Some(anim);
    }
    if let Ok(Some(mut anim)) =
        UnitAnim::from_params("spar", Some("Ready"), Some(6), Some(3), Some(14), Some(10), Some(3), false)
    {
        anim.lunge_x = 4;
        anim.target_unit_id = Some(a_id);
        world.units[b_idx].active_anim = Some(anim);
    }
    let _ = world.push_chat_message(a_idx, Some(&world.units[b_idx].name.clone()), &opener);
    Ok(id)
}

fn finish_battle(world: &mut World, battle_id: u32, winner_idx: usize, now: i64, reason: String) {
    let (a_id, b_id, turn_num, winner_name) = {
        let Some(b) = world.battles.iter_mut().find(|b| b.id == battle_id) else {
            return;
        };
        b.finished = true;
        b.winner_idx = Some(winner_idx);
        b.updated_at = now;
        let wname = b.fighters[winner_idx].name.clone();
        push_log(
            b,
            BattleLogEntry {
                turn: b.turn_number,
                actor: wname.clone(),
                summary: reason.clone(),
                damage: 0.0,
                healed: 0.0,
                status_applied: None,
                kind: "system".to_string(),
            },
        );
        (b.fighters[0].unit_id, b.fighters[1].unit_id, b.turn_number, wname)
    };
    let _ = turn_num;
    let winner_unit_id = if winner_idx == 0 { a_id } else { b_id };
    let loser_unit_id = if winner_idx == 0 { b_id } else { a_id };

    if let Some(wi) = world.units.iter().position(|u| u.id == winner_unit_id) {
        world.units[wi].kills = world.units[wi].kills.saturating_add(1);
        world.units[wi].hp = world.units[wi].max_hp;
        world.units[wi].emotion = "excited".to_string();
        if let Ok(Some(anim)) =
            UnitAnim::from_params("cheer", Some("Victory"), Some(8), Some(7), Some(14), Some(18), Some(4), false)
        {
            world.units[wi].active_anim = Some(anim);
        }
        let _ = world.push_chat_message(wi, None, &format!("{} ({} wins!)", reason, winner_name));
    }
    if let Some(li) = world.units.iter().position(|u| u.id == loser_unit_id) {
        // Restore HP so fighters aren't permanently deleted from the town after a duel.
        world.units[li].hp = world.units[li].max_hp;
        world.units[li].emotion = "sad".to_string();
        if let Ok(Some(anim)) =
            UnitAnim::from_params("bow", Some("Defeated"), Some(3), Some(0), Some(22), Some(8), Some(3), false)
        {
            world.units[li].active_anim = Some(anim);
        }
    }
}

fn apply_status(target: &mut FighterState, kind: StatusKind, turns: u8, value: f32) {
    if let Some(existing) = target.statuses.iter_mut().find(|s| s.kind == kind) {
        existing.turns = existing.turns.max(turns);
        existing.value = existing.value.max(value);
    } else {
        target.statuses.push(ActiveStatus { kind, turns, value });
    }
}

fn tick_cooldowns(fighter: &mut FighterState, skip_slot: Option<usize>) {
    for (i, cd) in fighter.cooldowns.iter_mut().enumerate() {
        if skip_slot == Some(i) {
            continue;
        }
        if *cd > 0 {
            *cd -= 1;
        }
    }
}

fn tick_non_dot_statuses(fighter: &mut FighterState) {
    fighter.statuses.retain_mut(|s| match s.kind {
        StatusKind::Burn | StatusKind::Bleed => true,
        StatusKind::Stun => false,
        StatusKind::Shield | StatusKind::Weaken => {
            if s.turns > 1 {
                s.turns -= 1;
                true
            } else {
                false
            }
        }
    });
}

/// Executes one turn in an active 1v1 battle.
pub fn execute_turn(
    world: &mut World,
    battle_id: u32,
    actor_unit_id: u32,
    intent: CombatIntent,
    now: i64,
) -> Result<TurnOutcome, String> {
    let b_pos = world
        .battles
        .iter()
        .position(|b| b.id == battle_id)
        .ok_or_else(|| "Battle not found.".to_string())?;
    if world.battles[b_pos].finished {
        return Err("This battle has already ended.".to_string());
    }
    let atk_idx = world.battles[b_pos].turn_idx.min(1);
    let def_idx = 1 - atk_idx;
    if world.battles[b_pos].fighters[atk_idx].unit_id != actor_unit_id {
        let waiting_for = world.battles[b_pos].fighters[atk_idx].name.clone();
        return Err(format!("It's {}'s turn right now.", waiting_for));
    }

    let actor_name = world.battles[b_pos].fighters[atk_idx].name.clone();
    let def_name = world.battles[b_pos].fighters[def_idx].name.clone();
    let def_unit_id = world.battles[b_pos].fighters[def_idx].unit_id;
    let turn_num = world.battles[b_pos].turn_number;

    // 1. Handle Flee immediately
    if matches!(intent, CombatIntent::Flee) {
        let reason = format!("{} forfeited the duel!", actor_name);
        finish_battle(world, battle_id, def_idx, now, reason.clone());
        return Ok(TurnOutcome {
            summary: reason,
            actor_name,
            damage: 0.0,
            healed: 0.0,
            slot_used: None,
            battle_finished: true,
            winner_name: Some(def_name),
        });
    }

    // 2. Apply start-of-turn DoTs (Burn, Bleed)
    let mut dot_dmg = 0.0f32;
    let mut dot_notes = Vec::new();
    {
        let actor = &mut world.battles[b_pos].fighters[atk_idx];
        actor.statuses.retain_mut(|s| {
            let tick_d = match s.kind {
                StatusKind::Burn => BURN_DAMAGE,
                StatusKind::Bleed => BLEED_DAMAGE,
                _ => return true,
            };
            dot_dmg += tick_d;
            dot_notes.push(format!("{} ({:.0})", s.kind.label(), tick_d));
            if s.turns > 1 {
                s.turns -= 1;
                true
            } else {
                false
            }
        });
        if dot_dmg > 0.0 {
            actor.hp = (actor.hp - dot_dmg).max(0.0);
        }
    }
    if dot_dmg > 0.0 {
        let dot_msg = format!("{} takes {} damage!", actor_name, dot_notes.join(" + "));
        push_log(
            &mut world.battles[b_pos],
            BattleLogEntry {
                turn: turn_num,
                actor: actor_name.clone(),
                summary: dot_msg.clone(),
                damage: dot_dmg,
                healed: 0.0,
                status_applied: None,
                kind: "status".to_string(),
            },
        );
        if world.battles[b_pos].fighters[atk_idx].hp <= 0.0 {
            let reason = format!("{} fell to {}!", actor_name, dot_notes.join(" & "));
            finish_battle(world, battle_id, def_idx, now, reason.clone());
            return Ok(TurnOutcome {
                summary: reason,
                actor_name,
                damage: dot_dmg,
                healed: 0.0,
                slot_used: None,
                battle_finished: true,
                winner_name: Some(def_name),
            });
        }
    }

    // 3. Check Stun on active fighter
    let stunned = world.battles[b_pos].fighters[atk_idx]
        .statuses
        .iter()
        .any(|s| s.kind == StatusKind::Stun);
    if stunned {
        let msg = format!("{} is stunned and loses their turn!", actor_name);
        {
            let b = &mut world.battles[b_pos];
            let f = &mut b.fighters[atk_idx];
            tick_non_dot_statuses(f);
            tick_cooldowns(f, None);
            b.turn_idx = def_idx;
            b.turn_number += 1;
            b.updated_at = now;
            push_log(
                b,
                BattleLogEntry {
                    turn: turn_num,
                    actor: actor_name.clone(),
                    summary: msg.clone(),
                    damage: 0.0,
                    healed: 0.0,
                    status_applied: None,
                    kind: "status".to_string(),
                },
            );
        }
        return Ok(TurnOutcome {
            summary: msg,
            actor_name,
            damage: dot_dmg,
            healed: 0.0,
            slot_used: None,
            battle_finished: false,
            winner_name: None,
        });
    }

    // 4. Recharge turn (+40 stamina, tick cooldowns)
    if matches!(intent, CombatIntent::Recharge) {
        let gained;
        {
            let b = &mut world.battles[b_pos];
            let f = &mut b.fighters[atk_idx];
            let before = f.stamina;
            f.stamina = f.stamina.saturating_add(RECHARGE_STAMINA_RESTORE).min(f.max_stamina);
            gained = f.stamina - before;
            tick_non_dot_statuses(f);
            tick_cooldowns(f, None);
            let msg = format!("{} recharges (+{} stamina) and prepares for the next clash!", actor_name, gained);
            push_log(
                b,
                BattleLogEntry {
                    turn: turn_num,
                    actor: actor_name.clone(),
                    summary: msg.clone(),
                    damage: 0.0,
                    healed: 0.0,
                    status_applied: None,
                    kind: "recharge".to_string(),
                },
            );
            b.turn_idx = def_idx;
            b.turn_number += 1;
            b.updated_at = now;
            if let Some(ai) = world.units.iter().position(|u| u.id == actor_unit_id) {
                if let Ok(Some(anim)) =
                    UnitAnim::from_params("yoga", Some("Recharge"), Some(3), Some(3), Some(8), Some(8), Some(2), false)
                {
                    world.units[ai].active_anim = Some(anim);
                }
                let _ = world.push_chat_message(ai, Some(&def_name), &msg);
            }
            return Ok(TurnOutcome {
                summary: msg,
                actor_name,
                damage: 0.0,
                healed: 0.0,
                slot_used: None,
                battle_finished: false,
                winner_name: None,
            });
        }
    }

    // 5. Execute one of the 4 secret weapon abilities
    let slot = match intent {
        CombatIntent::UseAbility(s) => s,
        CombatIntent::StartBattle(_) => return Err("Already in battle — pick a move!".to_string()),
        _ => unreachable!(),
    };

    let (ability, cd_left, stamina_now) = {
        let f = &world.battles[b_pos].fighters[atk_idx];
        (f.abilities[slot.index()].clone(), f.cooldowns[slot.index()], f.stamina)
    };
    if cd_left > 0 {
        return Err(format!(
            "That move is still recovering ({} turn{} left) — try Light attack (free + restores energy!) or Recharge.",
            cd_left,
            if cd_left == 1 { "" } else { "s" }
        ));
    }
    if stamina_now < ability.stamina_cost {
        return Err(format!(
            "Low stamina ({}/{}) — tap Light attack (+{} stamina) or Recharge (+{} stamina)!",
            stamina_now, ability.stamina_cost, LIGHT_STAMINA_RESTORE, RECHARGE_STAMINA_RESTORE
        ));
    }

    // Deterministic damage jitter in [0.92, 1.08]
    let jitter = 0.92 + (world.rng.next_f32() * 0.16);
    let weakened = world.battles[b_pos].fighters[atk_idx]
        .statuses
        .iter()
        .any(|s| s.kind == StatusKind::Weaken);
    let mut raw_dmg = ability.base_damage * jitter * if weakened { WEAKEN_MULT } else { 1.0 };

    // Defender Shield absorbs incoming damage first
    let mut absorbed = 0.0f32;
    {
        let def = &mut world.battles[b_pos].fighters[def_idx];
        if let Some(sh) = def.statuses.iter_mut().find(|s| s.kind == StatusKind::Shield) {
            absorbed = sh.value.min(raw_dmg);
            sh.value -= absorbed;
            raw_dmg -= absorbed;
        }
        def.statuses.retain(|s| s.kind != StatusKind::Shield || s.value > 0.5);
    }
    let final_dmg = raw_dmg.max(1.0).round();

    let mut healed = 0.0f32;
    let mut status_note: Option<String> = None;
    let atk_rarity_mul = rarity_multiplier(world.battles[b_pos].fighters[atk_idx].weapon_rarity);

    let defender_ko = {
        let b = &mut world.battles[b_pos];
        let f = &mut b.fighters[atk_idx];
        if ability.stamina_cost == 0 {
            f.stamina = f.stamina.saturating_add(LIGHT_STAMINA_RESTORE).min(f.max_stamina);
        } else {
            f.stamina = f.stamina.saturating_sub(ability.stamina_cost);
        }
        if ability.heal_amount > 0.0 {
            let before = f.hp;
            f.hp = (f.hp + ability.heal_amount).min(f.max_hp);
            healed = f.hp - before;
        }
        if let Some((sk, turns)) = ability.status {
            if sk == StatusKind::Shield {
                apply_status(f, sk, turns, (22.0 * atk_rarity_mul).round());
                status_note = Some("Shield".to_string());
            }
        }
        f.total_damage_dealt += final_dmg;
        f.cooldowns[slot.index()] = ability.cooldown_turns;
        tick_non_dot_statuses(f);
        tick_cooldowns(f, Some(slot.index()));

        let def = &mut b.fighters[def_idx];
        def.hp = (def.hp - final_dmg).max(0.0);
        if let Some((sk, turns)) = ability.status {
            if sk != StatusKind::Shield {
                apply_status(def, sk, turns, 0.0);
                status_note = Some(sk.label().to_string());
            }
        }
        def.hp <= 0.0
    };

    let mut summary = format!(
        "{} unleashes {} for {:.0} damage",
        actor_name, ability.name, final_dmg
    );
    if absorbed >= 1.0 {
        summary.push_str(&format!(" ({:.0} blocked)", absorbed));
    }
    if healed >= 1.0 {
        summary.push_str(&format!(" and heals {:.0} HP", healed));
    }
    if let Some(ref sn) = status_note {
        summary.push_str(&format!(" [{}]", sn));
    }
    summary.push('!');

    push_log(
        &mut world.battles[b_pos],
        BattleLogEntry {
            turn: turn_num,
            actor: actor_name.clone(),
            summary: summary.clone(),
            damage: final_dmg,
            healed,
            status_applied: status_note,
            kind: slot.as_str().to_string(),
        },
    );
    world.battles[b_pos].updated_at = now;

    // Live 60 FPS animation + pixel-art combat VFX
    let ai_opt = world.units.iter().position(|u| u.id == actor_unit_id);
    let di_opt = world.units.iter().position(|u| u.id == def_unit_id);
    if let Some(ai) = ai_opt {
        let (spd, amp, tilt, lunge) = match slot {
            AbilitySlot::Light => (8u8, 3u8, 16u8, 6u8),
            AbilitySlot::Heavy => (9, 5, 28, 10),
            AbilitySlot::Tactical => (7, 6, 20, 7),
            AbilitySlot::Ultimate => (10, 9, 36, 12),
        };
        if let Ok(Some(mut anim)) =
            UnitAnim::from_params("spar", Some(&ability.name), Some(spd), Some(amp), Some(tilt), Some(18), Some(2), false)
        {
            anim.lunge_x = lunge;
            anim.target_unit_id = Some(def_unit_id);
            world.units[ai].active_anim = Some(anim);
        }
        world.units[ai].emotion = if slot == AbilitySlot::Ultimate {
            "excited".to_string()
        } else {
            "determined".to_string()
        };
        let vfx_art = combat_vfx_art(slot, &ability.vfx_color);
        let (placement, motion, secs) = match slot {
            AbilitySlot::Light => ("between", "burst", 1),
            AbilitySlot::Heavy => ("on_target", "burst", 2),
            AbilitySlot::Tactical => ("on_target", "float_up", 2),
            AbilitySlot::Ultimate => ("throw_to_target", "spin", 2),
        };
        let _ = world.spawn_world_fx(ai, di_opt, placement, motion, &vfx_art, &[], 0, Some(secs));
        let _ = world.push_chat_message(ai, Some(&def_name), &summary);
    }
    if let Some(di) = di_opt {
        world.units[di].emotion = "surprised".to_string();
        if let Ok(Some(mut recoil)) =
            UnitAnim::from_params("jump", Some("Hit"), Some(8), Some(4), Some(18), Some(16), Some(1), false)
        {
            recoil.lunge_x = 0;
            world.units[di].active_anim = Some(recoil);
        }
    }

    if defender_ko {
        let reason = format!("{} knocked out {} with {}!", actor_name, def_name, ability.name);
        finish_battle(world, battle_id, atk_idx, now, reason.clone());
        return Ok(TurnOutcome {
            summary: format!("{} {}", summary, reason),
            actor_name: actor_name.clone(),
            damage: final_dmg,
            healed,
            slot_used: Some(slot),
            battle_finished: true,
            winner_name: Some(actor_name),
        });
    }

    // Advance turn
    world.battles[b_pos].turn_idx = def_idx;
    world.battles[b_pos].turn_number += 1;

    Ok(TurnOutcome {
        summary,
        actor_name,
        damage: final_dmg,
        healed,
        slot_used: Some(slot),
        battle_finished: false,
        winner_name: None,
    })
}

/// Smart Monster Legends-style AI turn selector for NPC opponents and spectator Auto-Step.
pub fn choose_auto_intent(fighter: &FighterState, opponent: &FighterState) -> CombatIntent {
    let can_use = |s: AbilitySlot| {
        fighter.cooldowns[s.index()] == 0 && fighter.stamina >= fighter.abilities[s.index()].stamina_cost
    };
    if can_use(AbilitySlot::Ultimate) {
        return CombatIntent::UseAbility(AbilitySlot::Ultimate);
    }
    if can_use(AbilitySlot::Tactical) {
        let ab = &fighter.abilities[AbilitySlot::Tactical.index()];
        let helpful = match ab.status {
            Some((StatusKind::Shield, _)) => !fighter.statuses.iter().any(|s| s.kind == StatusKind::Shield),
            Some((sk, _)) => !opponent.statuses.iter().any(|s| s.kind == sk),
            None => true,
        };
        if helpful || fighter.hp < fighter.max_hp * 0.65 {
            return CombatIntent::UseAbility(AbilitySlot::Tactical);
        }
    }
    if can_use(AbilitySlot::Heavy) {
        return CombatIntent::UseAbility(AbilitySlot::Heavy);
    }
    if fighter.stamina < 20 && fighter.cooldowns[AbilitySlot::Heavy.index()] == 0 {
        return CombatIntent::Recharge;
    }
    CombatIntent::UseAbility(AbilitySlot::Light)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel_art::validate_vfx_art;
    use crate::world::{Race, Traits};

    #[test]
    fn weapon_gets_four_distinct_abilities_scaled_by_rarity() {
        let common = assign_weapon_abilities("Solar Blade", "weapon", "sword", ItemRarity::Common, 1);
        let legend = assign_weapon_abilities("Solar Blade", "weapon", "sword", ItemRarity::Legendary, 1);
        assert_eq!(common.len(), 4);
        assert_eq!(legend.len(), 4);
        assert_eq!(common[0].slot, AbilitySlot::Light);
        assert_eq!(common[1].slot, AbilitySlot::Heavy);
        assert_eq!(common[2].slot, AbilitySlot::Tactical);
        assert_eq!(common[3].slot, AbilitySlot::Ultimate);
        assert_eq!(common[0].stamina_cost, 0);
        assert!(legend[3].base_damage > common[3].base_damage * 1.4);
        assert_eq!(common[2].status, Some((StatusKind::Burn, 2)));
        assert!(assign_weapon_abilities("Coffee Mug", "food", "mascot", ItemRarity::Epic, 1).is_empty());
    }

    #[test]
    fn natural_language_intent_maps_to_four_core_slots() {
        let ab = build_four_abilities("Frost Katana", ItemRarity::Epic, 7);
        assert_eq!(
            match_ability_intent("Hey, please do big slash", &ab),
            Some(CombatIntent::UseAbility(AbilitySlot::Heavy))
        );
        assert_eq!(
            match_ability_intent("Big ultimate", &ab),
            Some(CombatIntent::UseAbility(AbilitySlot::Ultimate))
        );
        assert_eq!(
            match_ability_intent("Hey, do a light attack", &ab),
            Some(CombatIntent::UseAbility(AbilitySlot::Light))
        );
        assert_eq!(
            match_ability_intent("stun them!", &ab),
            Some(CombatIntent::UseAbility(AbilitySlot::Tactical))
        );
        assert_eq!(
            match_ability_intent("put up a shield", &ab),
            Some(CombatIntent::UseAbility(AbilitySlot::Tactical))
        );
        assert_eq!(match_ability_intent("recharge", &ab), Some(CombatIntent::Recharge));
        assert_eq!(match_ability_intent("flee", &ab), Some(CombatIntent::Flee));
        assert_eq!(
            parse_combat_chat("fight Larry please", false),
            Some(CombatIntent::StartBattle("Larry".to_string()))
        );
    }

    #[test]
    fn full_turn_based_battle_with_cooldowns_stamina_and_victory() {
        let mut world = World::generate_for_world_id("classic-village", 7);
        let a_id = world.spawn_unit(Race::Human, 120.0, 75.0, Traits::default()).unwrap();
        let b_id = world.spawn_unit(Race::Orc, 122.0, 75.0, Traits::default()).unwrap();
        let a_idx = world.units.iter().position(|u| u.id == a_id).unwrap();
        let b_idx = world.units.iter().position(|u| u.id == b_id).unwrap();
        world.units[a_idx].name = "Aria".into();
        world.units[b_idx].name = "Bruno".into();

        let sword_art = "16x16|#1a1c24,#ffdd55,#ff6622,#8b4513|\
0*13 1*2 0/0*12 1 2 1 0/0*11 1 2 2 1/0*10 1 2 2 1 0/0*9 1 2 2 1 0*2/0*8 1 2 2 1 0*3/\
0*7 1 2 2 1 0*4/0*6 1 2 2 1 0*5/0*5 1 2 2 1 0*6/0*3 1*2 1 2 1 0*7/0*3 1 4 4 1 1 0*7/\
0*3 1 1 4 4 1 0*7/0*2 1 3 1 1*2 0*8/0 1 3 1 0*11/0 1 4 1 0*11/0 1*2 0*12";
        world
            .give_custom_item_with_rarity(
                a_idx,
                "Solar Blade".into(),
                "weapon".into(),
                "Blazing blade".into(),
                1,
                sword_art.into(),
                "sword".into(),
                true,
                Vec::new(),
                0,
                "none".into(),
                Some(ItemRarity::Legendary),
            )
            .unwrap();

        let bid = start_battle(&mut world, a_id, b_id, false, true, 1000).unwrap();
        let b0 = &world.battles[0];
        assert!(b0.venue_home.is_some());
        assert_eq!(world.units[a_idx].inside_home, world.units[b_idx].inside_home);

        // Turn 1: Aria uses Ultimate
        let o1 = execute_turn(&mut world, bid, a_id, CombatIntent::UseAbility(AbilitySlot::Ultimate), 1001).unwrap();
        assert!(o1.damage > 40.0);
        assert_eq!(world.battles[0].fighters[0].cooldowns[AbilitySlot::Ultimate.index()], 3);
        assert_eq!(world.battles[0].fighters[0].stamina, 55);

        // Turn 2: Bruno attacks back (Light)
        let _ = execute_turn(&mut world, bid, b_id, CombatIntent::UseAbility(AbilitySlot::Light), 1002).unwrap();

        // Ultimate is still on cooldown
        let err = execute_turn(&mut world, bid, a_id, CombatIntent::UseAbility(AbilitySlot::Ultimate), 1003).unwrap_err();
        assert!(err.contains("recovering"));

        // Finish the fight with Heavy / Light cycles
        let mut t = 1004;
        for _ in 0..20 {
            let b = &world.battles[0];
            if b.finished {
                break;
            }
            let turn_idx = b.turn_idx;
            let actor = b.fighters[turn_idx].unit_id;
            let intent = choose_auto_intent(&b.fighters[turn_idx], &b.fighters[1 - turn_idx]);
            let _ = execute_turn(&mut world, bid, actor, intent, t).unwrap();
            t += 1;
        }
        assert!(world.battles[0].finished);
        assert!(world.battles[0].winner_name().is_some());
        // Fighters must not be permanently deleted on KO
        assert!(world.units[a_idx].hp > 0.0);
        assert!(world.units[b_idx].hp > 0.0);
    }

    #[test]
    fn vfx_art_expressions_pass_validator() {
        for slot in AbilitySlot::ALL {
            let art = combat_vfx_art(slot, "#ba55ff");
            assert!(
                validate_vfx_art(&art, &[], 0).is_ok(),
                "VFX art invalid for {:?}: {}",
                slot,
                art
            );
        }
    }

    #[test]
    fn beginner_casual_phrases_map_smoothly() {
        let ab = build_four_abilities("Solar Blade", ItemRarity::Common, 1);
        assert_eq!(match_ability_intent("bonk", &ab), Some(CombatIntent::UseAbility(AbilitySlot::Light)));
        assert_eq!(match_ability_intent("go", &ab), Some(CombatIntent::UseAbility(AbilitySlot::Light)));
        assert_eq!(match_ability_intent("super attack", &ab), Some(CombatIntent::UseAbility(AbilitySlot::Ultimate)));
        assert_eq!(match_ability_intent("zap them", &ab), Some(CombatIntent::UseAbility(AbilitySlot::Tactical)));
        assert_eq!(match_ability_intent("hit hard", &ab), Some(CombatIntent::UseAbility(AbilitySlot::Heavy)));
        assert_eq!(match_ability_intent("i'm tired, need energy", &ab), Some(CombatIntent::Recharge));
    }
}
