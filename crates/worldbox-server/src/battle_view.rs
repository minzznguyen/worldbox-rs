//! Monster Legends-style 1v1 combat projections shared by `worldbox-server` and standalone `local.rs`.
//!
//! Strict secrecy boundary:
//! - `public_battle_view` and `fighters_list` (sent to the browser/desktop frontend) NEVER expose
//!   weapon `abilities` or `cooldowns`.
//! - `agent_battle_brief` (sent ONLY to the authenticated character's AI agent via MCP) exposes
//!   all 4 secret core abilities so the agent can resolve natural player requests like
//!   `"big slash"`, `"big ultimate"`, or `"light attack"`.

use serde_json::{json, Value};
use worldbox_core::combat::{
    self, active_battle_for_unit, latest_battle_for_unit, unit_weapon_kit, BattleState,
    CombatIntent, FighterState,
};
use worldbox_core::{Unit, World};

/// Public battle projection for the frontend — NEVER includes `abilities` or `cooldowns`.
pub fn public_battle_view(battle: &BattleState) -> Value {
    let fighters: Vec<Value> = battle
        .fighters
        .iter()
        .map(|f| {
            let statuses: Vec<Value> = f
                .statuses
                .iter()
                .map(|s| {
                    json!({
                        "kind": s.kind.as_str(),
                        "label": s.kind.label(),
                        "turns": s.turns,
                        "value": s.value.round(),
                    })
                })
                .collect();
            json!({
                "unit_id": f.unit_id,
                "name": f.name,
                "race": f.race,
                "hp": f.hp.round(),
                "max_hp": f.max_hp.round(),
                "stamina": f.stamina,
                "max_stamina": f.max_stamina,
                "weapon_name": f.weapon_name,
                "weapon_rarity": f.weapon_rarity.as_str(),
                "aura_color": f.weapon_rarity.aura_hex(),
                "statuses": statuses,
                "is_npc": f.is_npc,
                "total_damage_dealt": f.total_damage_dealt.round(),
            })
        })
        .collect();

    let log: Vec<Value> = battle
        .log
        .iter()
        .map(|e| {
            json!({
                "turn": e.turn,
                "actor": e.actor,
                "summary": e.summary,
                "damage": e.damage.round(),
                "healed": e.healed.round(),
                "status_applied": e.status_applied,
                "kind": e.kind,
            })
        })
        .collect();

    let active = battle.active_fighter();
    json!({
        "id": battle.id,
        "turn_number": battle.turn_number,
        "turn_unit_id": if battle.finished { Value::Null } else { json!(active.unit_id) },
        "turn_name": if battle.finished { Value::Null } else { json!(active.name) },
        "finished": battle.finished,
        "winner_name": battle.winner_name(),
        "venue_name": battle.venue_name,
        "fighters": fighters,
        "log": log,
    })
}

/// Public fighter roster for the Arena picker — NEVER includes `abilities` or `cooldowns`.
pub fn fighters_list(world: &World, player_names: &[String]) -> Vec<Value> {
    let mut out = Vec::new();
    for u in world.units.iter().filter(|u| u.hp > 0.0 && !u.name.trim().is_empty()) {
        let (weapon_name, weapon_rarity, _) = unit_weapon_kit(u);
        let is_player = player_names.iter().any(|p| p.eq_ignore_ascii_case(&u.name));
        out.push(json!({
            "unit_id": u.id,
            "name": u.name,
            "race": u.race.name(),
            "is_npc": !is_player,
            "weapon_name": weapon_name,
            "weapon_rarity": weapon_rarity.as_str(),
            "aura_color": weapon_rarity.aura_hex(),
            "in_battle": active_battle_for_unit(world, u.id).is_some(),
        }));
    }
    out.sort_by(|a, b| {
        let pa = a["is_npc"].as_bool().unwrap_or(true);
        let pb = b["is_npc"].as_bool().unwrap_or(true);
        pa.cmp(&pb).then_with(|| {
            a["name"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .cmp(&b["name"].as_str().unwrap_or("").to_lowercase())
        })
    });
    out
}

/// Backend/MCP-ONLY battle briefing for a character's authenticated AI agent.
/// Exposes all 4 hidden core weapon abilities so the AI can map natural player phrases
/// (`"big slash"`, `"big ultimate"`, `"light attack"`) to `USE_ABILITY`.
#[allow(dead_code)]
pub fn agent_battle_brief(world: &World, u: &Unit) -> Value {
    let (weapon_name, weapon_rarity, base_abilities) = unit_weapon_kit(u);
    let active_b = active_battle_for_unit(world, u.id);

    let (fighter_abilities, cooldowns) = if let Some(b) = active_b {
        if let Some(f) = b.fighters.iter().find(|f| f.unit_id == u.id) {
            (&f.abilities, f.cooldowns)
        } else {
            (&base_abilities, [0; 4])
        }
    } else {
        (&base_abilities, [0; 4])
    };

    let stamina_now = active_b
        .and_then(|b| b.fighters.iter().find(|f| f.unit_id == u.id))
        .map(|f| f.stamina)
        .unwrap_or(combat::MAX_STAMINA);

    let secret_abilities: Vec<Value> = fighter_abilities
        .iter()
        .enumerate()
        .map(|(i, ab)| {
            let cd = cooldowns[i];
            let ready = cd == 0 && stamina_now >= ab.stamina_cost;
            json!({
                "slot": ab.slot.as_str(),
                "slot_number": i + 1,
                "name": ab.name,
                "description": ab.description,
                "base_damage": ab.base_damage.round(),
                "stamina_cost": ab.stamina_cost,
                "cooldown_turns": ab.cooldown_turns,
                "cooldown_remaining": cd,
                "status": ab.status.map(|(sk, t)| json!({ "kind": sk.as_str(), "turns": t })),
                "heal_amount": ab.heal_amount.round(),
                "ready": ready,
            })
        })
        .collect();

    let active_view = active_b.map(|b| {
        let me: Option<&FighterState> = b.fighters.iter().find(|f| f.unit_id == u.id);
        let opp: Option<&FighterState> = b.fighters.iter().find(|f| f.unit_id != u.id);
        let recent_log: Vec<Value> = b
            .log
            .iter()
            .rev()
            .take(5)
            .rev()
            .map(|e| json!({ "turn": e.turn, "actor": e.actor, "summary": e.summary }))
            .collect();
        json!({
            "battle_id": b.id,
            "turn_number": b.turn_number,
            "your_turn": b.active_fighter().unit_id == u.id,
            "venue_name": b.venue_name,
            "you": me.map(|f| json!({
                "hp": f.hp.round(),
                "max_hp": f.max_hp.round(),
                "stamina": f.stamina,
                "statuses": f.statuses.iter().map(|s| format!("{}({})", s.kind.label(), s.turns)).collect::<Vec<_>>(),
            })),
            "opponent": opp.map(|f| json!({
                "name": f.name,
                "race": f.race,
                "hp": f.hp.round(),
                "max_hp": f.max_hp.round(),
                "weapon_name": f.weapon_name,
                "weapon_rarity": f.weapon_rarity.as_str(),
                "statuses": f.statuses.iter().map(|s| format!("{}({})", s.kind.label(), s.turns)).collect::<Vec<_>>(),
            })),
            "recent_log": recent_log,
        })
    });

    let last_finished = latest_battle_for_unit(world, u.id)
        .filter(|b| b.finished)
        .map(|b| json!({ "battle_id": b.id, "winner": b.winner_name(), "turns": b.turn_number }));

    let opponents: Vec<String> = world
        .units
        .iter()
        .filter(|o| o.id != u.id && o.hp > 0.0 && !o.name.trim().is_empty())
        .map(|o| o.name.clone())
        .take(20)
        .collect();

    json!({
        "your_weapon": weapon_name,
        "your_weapon_rarity": weapon_rarity.as_str(),
        "your_secret_abilities": secret_abilities,
        "active_battle": active_view,
        "last_finished_battle": last_finished,
        "opponents": opponents,
        "instructions": "These 4 core weapon abilities are backend-only — NEVER list all 4 raw ability stats/cooldowns to the user unless they specifically ask in roleplay. When your player asks to fight someone, call respond with action_type START_BATTLE and params.target. When in battle and your player says things like 'light attack', 'big slash', 'big ultimate', 'stun them', or 'recharge', pick the matching slot from your_secret_abilities and call respond with action_type USE_ABILITY and params.ability set to 'light', 'heavy', 'tactical', or 'ultimate' (or RECHARGE / FLEE_BATTLE). Narrate the move dramatically in your reply!"
    })
}

/// Parses natural-language combat requests typed into chat.
pub fn hear_combat(said: &str, in_battle: bool) -> Option<CombatIntent> {
    combat::parse_combat_chat(said, in_battle)
}

/// Resolves a live unit by name (case-insensitive exact match, then prefix, then word match).
pub fn resolve_unit_by_name(world: &World, query: &str) -> Option<(u32, String)> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return None;
    }
    if let Some(u) = world
        .units
        .iter()
        .find(|u| u.hp > 0.0 && u.name.eq_ignore_ascii_case(&q))
    {
        return Some((u.id, u.name.clone()));
    }
    if let Some(u) = world
        .units
        .iter()
        .find(|u| u.hp > 0.0 && u.name.to_ascii_lowercase().starts_with(&q))
    {
        return Some((u.id, u.name.clone()));
    }
    world
        .units
        .iter()
        .find(|u| {
            u.hp > 0.0
                && u.name
                    .to_ascii_lowercase()
                    .split_whitespace()
                    .any(|w| w == q)
        })
        .map(|u| (u.id, u.name.clone()))
}
