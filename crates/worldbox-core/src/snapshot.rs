//! Compact RLE binary world snapshots + closed-form O(1) Routine math catch-up
//! + real simulation computation ONLY when timed Ad-hoc events fired while offline.

use crate::agent::{
    decode_create_item_spec, decode_create_structure_spec, find_walkable_tile,
    resolve_action_target, ActionTarget, AgentAction, AgentActionKind, RoutineBlock,
};
use crate::rng::Rng;
use crate::village::auction::{Due, House, Lot, Plan, Sale, Unclaimed};
use crate::village::storage::{Locker, Storage};
use crate::village::land::{Holding, Home, Land};
use crate::village::music::Playing;
use crate::village::walls::Hung;
use crate::world::{
    BlastEffect, BuildingKind, ChatMessage, CustomItem, CustomStructure, Dragon, DragonScale,
    DragonState, InteractionEvent, Inventory, ItemKind, ItemRarity, Kingdom, Race, TileKind,
    Traits, Unit, UnitAnim, VictoryInfo, World, WorldEvent, WorldFx, WorldItem, TICKS_PER_YEAR,
    WORLD_H, WORLD_W,
};

const SNAPSHOT_MAGIC: &[u8; 4] = b"WBS1";
const SNAPSHOT_LZ_MAGIC: &[u8; 4] = b"WBSZ";
const SNAPSHOT_VERSION: u8 = 30;
const MAX_EVENTS_SAVED: usize = 32;
/// Base tick rate used to map real elapsed seconds into game ticks (20 ticks/sec = 1x).
const TICKS_PER_REAL_SEC: u64 = 20;
/// Cap offline analytical catch-up at 7 real days to prevent overflow on stale worlds.
const MAX_OFFLINE_SECS: u64 = 7 * 86_400;
/// Number of real physics ticks executed around each due Ad-hoc event.
const REAL_TICKS_PER_ADHOC_EVENT: usize = 12;

/// Declarative summary of an AI agent residing in this world for analytical catch-up.
#[derive(Debug, Clone)]
pub struct OfflineAgentSpec {
    pub name: String,
    pub race: Race,
    pub home_x: usize,
    pub home_y: usize,
    pub routine: Vec<RoutineBlock>,
}

/// Due one-time Ad-hoc event that occurred while offline and requires real computation.
#[derive(Debug, Clone)]
pub struct OfflineAdhocSpec {
    pub character_name: String,
    pub action: AgentAction,
}

/// Result summary returned after applying offline catch-up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineCatchupReport {
    pub elapsed_secs: u64,
    pub effective_elapsed_secs: u64,
    pub sim_speed: u32,
    pub analytical_work_minutes: u64,
    pub agents_synced: usize,
    pub adhoc_executed: usize,
    pub real_ticks_computed: usize,
}

impl World {
    /// Encode the complete World state into a compact RLE binary buffer (~6-18 KB) with default 1x speed.
    pub fn to_snapshot_bytes(&self) -> Vec<u8> {
        self.to_snapshot_bytes_with_speed(1)
    }

    /// Encode the complete World state + user's simulation pace (`0` = paused, `1`, `3`, `8`).
    pub fn to_snapshot_bytes_with_speed(&self, sim_speed: u32) -> Vec<u8> {
        let mut w = BinWriter::new();
        w.bytes(SNAPSHOT_MAGIC);
        w.u8(SNAPSHOT_VERSION);
        w.u8(sim_speed.min(255) as u8);
        w.u16(self.width as u16);
        w.u16(self.height as u16);
        w.u64(self.seed);
        w.u64(self.tick_count);
        w.u32(self.next_unit_id);
        w.u32(self.next_dragon_id);
        w.u32(self.next_kingdom_id);
        w.u64(self.rng.state());

        // RLE-encoded 16,000-element map arrays (Minecraft-style compact array compression)
        let tiles_u8: Vec<u8> = self.tiles.iter().map(|t| *t as u8).collect();
        let bld_u8: Vec<u8> = self.buildings.iter().map(|b| *b as u8).collect();
        w.rle_u8(&tiles_u8);
        w.rle_u8(&bld_u8);
        w.rle_u8(&self.building_hp);
        w.rle_u8(&self.resource_hp);
        w.rle_u32(&self.owner);
        w.rle_u8(&self.fire);

        // Kingdoms
        w.u16(self.kingdoms.len().min(u16::MAX as usize) as u16);
        for k in &self.kingdoms {
            w.u32(k.id);
            w.str(&k.name);
            w.u8(race_to_u8(k.race));
            w.u8(k.color[0]);
            w.u8(k.color[1]);
            w.u8(k.color[2]);
            w.u16(k.capital.0 as u16);
            w.u16(k.capital.1 as u16);
            w.f32(k.food);
            w.f32(k.wood);
            w.f32(k.stone);
            w.f32(k.gold);
            w.f32(k.coal);
            w.f32(k.iron);
            w.f32(k.diamond);
            w.f32(k.redstone);
            w.f32(k.obsidian);
            w.f32(k.clay);
            w.f32(k.glowstone);
            w.u32(k.items_crafted);
            w.u32(k.tech_level);
            w.f32(k.tech_xp);
            w.u16(k.at_war_with.len().min(u16::MAX as usize) as u16);
            for &enemy_id in &k.at_war_with {
                w.u32(enemy_id);
            }
            w.u8(k.planned_building.map(|b| b as u8).unwrap_or(0));
            w.str(&k.build_plan_reason);
            w.u16(k.build_decision_age);
            w.f32(k.expansion_budget);
            w.u8(if k.alive { 1 } else { 0 });
        }

        // Units
        w.u16(self.units.len().min(u16::MAX as usize) as u16);
        for u in &self.units {
            w.u32(u.id);
            w.str(&u.name);
            w.u8(race_to_u8(u.race));
            w.u32(u.kingdom_id.unwrap_or(0));
            w.f32(u.x);
            w.f32(u.y);
            w.f32(u.target_x);
            w.f32(u.target_y);
            w.f32(u.hp);
            w.f32(u.max_hp);
            w.u32(u.age_ticks);
            w.u32(u.kills);
            w.u16(u.traits.0);
            w.u8(opt_item_to_u8(u.inventory.weapon));
            w.u8(opt_item_to_u8(u.inventory.tool));
            w.u8(opt_item_to_u8(u.inventory.armor));
            w.u8(opt_item_to_u8(u.inventory.offhand));
            w.u8(opt_item_to_u8(u.inventory.utility));
            w.u8(opt_item_to_u8(u.inventory.consumable));
            match u.inside_home {
                Some((hx, hy)) => {
                    w.u8(1);
                    w.u16(hx as u16);
                    w.u16(hy as u16);
                }
                None => w.u8(0),
            }
            w.u8(u.wood);
            w.u8(if u.has_boat { 1 } else { 0 });
            let ctrl_flags = (if u.agent_controlled { 1 } else { 0 })
                | (if u.chill_mode { 2 } else { 0 });
            w.u8(ctrl_flags);
            w.u8(u.stone);
            let ci_len = u.custom_items.len().min(u8::MAX as usize) as u8;
            w.u8(ci_len);
            for item in u.custom_items.iter().take(ci_len as usize) {
                w.u32(item.id);
                w.str(&item.name);
                w.str(&item.category);
                w.str(&item.description);
                w.u16(item.qty);
                w.str(&item.art);
                w.str(&item.hold_style);
                let af_len = item.anim_frames.len().min(u8::MAX as usize) as u8;
                w.u8(af_len);
                for f in item.anim_frames.iter().take(af_len as usize) {
                    w.str(f);
                }
                w.u8(item.anim_fps);
                w.str(&item.anim_motion);
                w.u8(item.rarity.to_u8());
            }
            w.u32(u.held_item_id.unwrap_or(0));
            match &u.active_anim {
                Some(a) => {
                    w.u8(1);
                    w.str(&a.name);
                    w.str(&a.style);
                    w.u8(a.speed);
                    w.u8(a.amp_y);
                    w.u8(a.tilt_deg);
                    w.u8(a.squash);
                    w.u8(a.lunge_x);
                    w.u32(a.target_unit_id.unwrap_or(0));
                    w.u16(a.remaining_ticks);
                }
                None => w.u8(0),
            }
            w.str(&u.emotion);
            // v13: AI-ported custom character avatar
            w.str(u.avatar_art.as_deref().unwrap_or(""));
            let av_len = u.avatar_frames.len().min(u8::MAX as usize) as u8;
            w.u8(av_len);
            for f in u.avatar_frames.iter().take(av_len as usize) {
                w.str(f);
            }
            w.u8(u.avatar_fps);
            // v16: the bar
            w.u16(u.seat.unwrap_or(u16::MAX));
            w.u8(u.drinks);
            w.u8(u.last_drink);
            w.u64(u.drink_at as u64);
            w.u64(u.out_until as u64);
            // v17: where they are in the room
            for v in [u.home_room_x, u.home_room_y, u.home_target_x, u.home_target_y] {
                w.f32(v);
            }
            // v18: what they have on
            for id in u.worn {
                w.u32(id);
            }
            // v19: their cars, and the one they have out
            w.u16(u.cars);
            w.u8(u.driving);
            // v20: whether they're somebody's own
            w.u8(u.own_mind as u8);
            // v22: and whose
            w.str(&u.who);
            // v26: their pets, and the one that's with them
            w.u8(u.pets.len() as u8);
            for p in &u.pets {
                w.u8(p.breed);
                w.str(&p.name);
            }
            w.u8(u.pet_out);
            // v27: what they're smoking
            w.u64(u.smoke_until as u64);
            // v29: who they've met
            w.u8(u.journal.len() as u8);
            for k in &u.journal {
                w.u8(k.who);
                w.u8(k.notes);
            }
            // v30: what they're playing
            w.u8(u.playing.is_some() as u8);
            if let Some(p) = &u.playing {
                w.u8(p.voice);
                for t in [&p.on, &p.title, &p.notes] {
                    w.str(t);
                }
                w.u64(p.since as u64);
                w.u64(p.until as u64);
            }
        }

        // Dragons
        w.u16(self.dragons.len().min(u16::MAX as usize) as u16);
        for d in &self.dragons {
            w.u32(d.id);
            w.str(&d.name);
            w.u8(dragon_scale_to_u8(d.scale));
            w.f32(d.x);
            w.f32(d.y);
            w.f32(d.vx);
            w.f32(d.vy);
            w.f32(d.altitude);
            w.f32(d.target_x);
            w.f32(d.target_y);
            w.f32(d.hp);
            w.f32(d.max_hp);
            w.u32(d.kills);
            w.u32(d.age_ticks);
            w.u8(dragon_state_to_u8(d.state));
            w.u16(d.state_timer);
            w.u16(d.breath_cooldown);
        }

        // Victory info
        match &self.victory {
            Some(v) => {
                w.u8(1);
                w.u32(v.kingdom_id);
                w.str(&v.kingdom_name);
                w.u8(race_to_u8(v.race));
                w.u64(v.year);
                w.f32(v.map_percent);
                w.u32(v.population as u32);
            }
            None => w.u8(0),
        }

        // Recent World Events (tail up to MAX_EVENTS_SAVED)
        let ev_start = self.events.len().saturating_sub(MAX_EVENTS_SAVED);
        let ev_slice = &self.events[ev_start..];
        w.u16(ev_slice.len() as u16);
        for ev in ev_slice {
            w.u64(ev.year);
            w.str(&ev.text);
        }

        // Custom AI-created structures / statues / mascots (v6+v8)
        w.u32(self.next_custom_id);
        let cs_len = self.custom_structures.len().min(u16::MAX as usize) as u16;
        w.u16(cs_len);
        for cs in self.custom_structures.iter().take(cs_len as usize) {
            w.u32(cs.id);
            w.str(&cs.name);
            w.str(&cs.creator);
            w.u16(cs.x as u16);
            w.u16(cs.y as u16);
            w.u8(cs.footprint);
            w.str(&cs.art);
            let af_len = cs.anim_frames.len().min(u8::MAX as usize) as u8;
            w.u8(af_len);
            for f in cs.anim_frames.iter().take(af_len as usize) {
                w.str(f);
            }
            w.u8(cs.anim_fps);
            w.str(&cs.anim_motion);
            w.str(&cs.interior_art);
        }

        // Placed / dropped world items (outdoors or inside houses) (v10)
        let wi_len = self.world_items.len().min(u16::MAX as usize) as u16;
        w.u16(wi_len);
        for wi in self.world_items.iter().take(wi_len as usize) {
            w.u32(wi.id);
            w.f32(wi.x);
            w.f32(wi.y);
            match wi.inside_home {
                Some((hx, hy, rx, ry)) => {
                    w.u8(1);
                    w.u16(hx as u16);
                    w.u16(hy as u16);
                    w.f32(rx);
                    w.f32(ry);
                }
                None => w.u8(0),
            }
            w.u32(wi.item.id);
            w.str(&wi.item.name);
            w.str(&wi.item.category);
            w.str(&wi.item.description);
            w.u16(wi.item.qty);
            w.str(&wi.item.art);
            w.str(&wi.item.hold_style);
            let af_len = wi.item.anim_frames.len().min(u8::MAX as usize) as u8;
            w.u8(af_len);
            for f in wi.item.anim_frames.iter().take(af_len as usize) {
                w.str(f);
            }
            w.u8(wi.item.anim_fps);
            w.str(&wi.item.anim_motion);
            w.u8(wi.item.rarity.to_u8());
        }

        // Authoritative AI-agent world chat messages (v12)
        let cm_len = self.chat_messages.len().min(u8::MAX as usize) as u8;
        w.u8(cm_len);
        for cm in self.chat_messages.iter().take(cm_len as usize) {
            w.u32(cm.id);
            w.u32(cm.speaker_id);
            w.str(&cm.speaker_name);
            w.str(&cm.target_name);
            w.str(&cm.text);
            w.str(&cm.clock_hhmm);
            w.u64(cm.created_tick);
        }

        // Ephemeral on-the-spot interaction VFX animations (v14)
        let fx_len = self.world_fx.len().min(u8::MAX as usize) as u8;
        w.u8(fx_len);
        for fx in self.world_fx.iter().take(fx_len as usize) {
            w.u32(fx.id);
            w.u32(fx.actor_id);
            w.u32(fx.target_id.unwrap_or(0));
            w.f32(fx.x);
            w.f32(fx.y);
            w.f32(fx.to_x);
            w.f32(fx.to_y);
            match fx.inside_home {
                Some((hx, hy)) => {
                    w.u8(1);
                    w.u16(hx as u16);
                    w.u16(hy as u16);
                }
                None => w.u8(0),
            }
            w.str(&fx.placement);
            w.str(&fx.motion);
            w.str(&fx.art);
            let af_len = fx.anim_frames.len().min(u8::MAX as usize) as u8;
            w.u8(af_len);
            for f in fx.anim_frames.iter().take(af_len as usize) {
                w.str(f);
            }
            w.u8(fx.anim_fps);
            w.u16(fx.total_ticks);
            w.u16(fx.remaining_ticks);
        }

        // Persisted multi-agent social interaction log (v14)
        let ix_len = self.interactions.len().min(u8::MAX as usize) as u8;
        w.u8(ix_len);
        for ix in self.interactions.iter().take(ix_len as usize) {
            w.u32(ix.id);
            w.u64(ix.created_tick);
            w.str(&ix.from_name);
            w.str(&ix.to_name);
            w.str(&ix.action);
            w.str(&ix.text);
            w.str(&ix.gave_item);
        }

        // v20: the Auction House
        write_house(&mut w, &self.auction);
        w.u8(self.land.here);
        write_land(&mut w, &self.land);
        write_storage(&mut w, &self.storage, &self.auction);

        let raw = w.into_bytes();
        let compressed = lzss_compress(&raw);
        if compressed.len() < raw.len() {
            compressed
        } else {
            raw
        }
    }

    /// Encode the complete World state as a compact base64 string (1x default).
    pub fn to_snapshot_b64(&self) -> String {
        self.to_snapshot_b64_with_speed(1)
    }

    /// Encode the complete World state + user's simulation speed as compact base64.
    pub fn to_snapshot_b64_with_speed(&self, sim_speed: u32) -> String {
        b64_encode(&self.to_snapshot_bytes_with_speed(sim_speed))
    }

    /// Restore a World from a base64 snapshot string.
    pub fn from_snapshot_b64(b64: &str) -> Result<Self, String> {
        Self::from_snapshot_b64_with_speed(b64).map(|(w, _)| w)
    }

    /// Restore a World and its saved `sim_speed` from a base64 snapshot string.
    pub fn from_snapshot_b64_with_speed(b64: &str) -> Result<(Self, u32), String> {
        let bytes = b64_decode(b64)?;
        Self::from_snapshot_bytes_with_speed(&bytes)
    }

    /// Restore a World from a compact RLE binary buffer.
    pub fn from_snapshot_bytes(bytes: &[u8]) -> Result<Self, String> {
        Self::from_snapshot_bytes_with_speed(bytes).map(|(w, _)| w)
    }

    /// Restore a World and its saved `sim_speed` from a compact RLE/LZSS binary buffer.
    pub fn from_snapshot_bytes_with_speed(bytes: &[u8]) -> Result<(Self, u32), String> {
        let owned: Vec<u8>;
        let payload: &[u8] = if bytes.len() >= 8 && &bytes[0..4] == SNAPSHOT_LZ_MAGIC {
            owned = lzss_decompress(bytes)?;
            &owned
        } else {
            bytes
        };
        let mut r = BinReader::new(payload);
        let magic = r.take(4)?;
        if magic != SNAPSHOT_MAGIC {
            return Err("Invalid WorldBox snapshot magic".to_string());
        }
        let ver = r.u8()?;
        let sim_speed: u32 = match ver {
            1 => 1,
            2..=SNAPSHOT_VERSION => r.u8()? as u32,
            other => return Err(format!("Unsupported snapshot version {}", other)),
        };
        let width = r.u16()? as usize;
        let height = r.u16()? as usize;
        if width != WORLD_W || height != WORLD_H {
            return Err(format!(
                "World dimensions mismatch: got {}x{}, expected {}x{}",
                width, height, WORLD_W, WORLD_H
            ));
        }
        let len = width * height;
        let seed = r.u64()?;
        let tick_count = r.u64()?;
        let next_unit_id = r.u32()?;
        let next_dragon_id = r.u32()?;
        let next_kingdom_id = r.u32()?;
        let rng_state = r.u64()?;

        let tiles_u8 = r.rle_u8(len)?;
        let bld_u8 = r.rle_u8(len)?;
        let building_hp = r.rle_u8(len)?;
        let resource_hp = r.rle_u8(len)?;
        let owner = r.rle_u32(len)?;
        let fire = r.rle_u8(len)?;

        let tiles: Vec<TileKind> = tiles_u8.into_iter().map(tile_from_u8).collect();
        let buildings: Vec<BuildingKind> = bld_u8.into_iter().map(building_from_u8).collect();

        // Kingdoms
        let k_count = r.u16()? as usize;
        let mut kingdoms = Vec::with_capacity(k_count);
        for _ in 0..k_count {
            let id = r.u32()?;
            let name = r.str()?;
            let race = race_from_u8(r.u8()?);
            let color = [r.u8()?, r.u8()?, r.u8()?];
            let cap_x = (r.u16()? as usize).min(WORLD_W - 1);
            let cap_y = (r.u16()? as usize).min(WORLD_H - 1);
            let food = r.f32()?;
            let wood = r.f32()?;
            let stone = r.f32()?;
            let gold = r.f32()?;
            let coal = r.f32()?;
            let iron = r.f32()?;
            let diamond = r.f32()?;
            let redstone = r.f32()?;
            let obsidian = r.f32()?;
            let clay = r.f32()?;
            let glowstone = r.f32()?;
            let items_crafted = r.u32()?;
            let tech_level = r.u32()?;
            let tech_xp = r.f32()?;
            let war_len = r.u16()? as usize;
            let mut at_war_with = Vec::with_capacity(war_len);
            for _ in 0..war_len {
                at_war_with.push(r.u32()?);
            }
            let pb = r.u8()?;
            let planned_building = if pb == 0 {
                None
            } else {
                Some(building_from_u8(pb))
            };
            let build_plan_reason = r.str()?;
            let build_decision_age = r.u16()?;
            let expansion_budget = r.f32()?;
            let alive = r.u8()? != 0;

            kingdoms.push(Kingdom {
                id,
                name,
                race,
                color,
                capital: (cap_x, cap_y),
                food,
                wood,
                stone,
                gold,
                coal,
                iron,
                diamond,
                redstone,
                obsidian,
                clay,
                glowstone,
                items_crafted,
                tech_level,
                tech_xp,
                at_war_with,
                planned_building,
                build_plan_reason,
                build_decision_age,
                expansion_budget,
                alive,
            });
        }

        // Units
        let u_count = r.u16()? as usize;
        let mut units = Vec::with_capacity(u_count);
        for _ in 0..u_count {
            let id = r.u32()?;
            let name = r.str()?;
            let race = race_from_u8(r.u8()?);
            let kid_raw = r.u32()?;
            let kingdom_id = if kid_raw == 0 { None } else { Some(kid_raw) };
            let x = r.f32()?.clamp(1.0, (WORLD_W - 2) as f32);
            let y = r.f32()?.clamp(1.0, (WORLD_H - 2) as f32);
            let target_x = r.f32()?.clamp(1.0, (WORLD_W - 2) as f32);
            let target_y = r.f32()?.clamp(1.0, (WORLD_H - 2) as f32);
            let hp = r.f32()?;
            let max_hp = r.f32()?.max(1.0);
            let age_ticks = r.u32()?;
            let kills = r.u32()?;
            let traits = Traits(r.u16()?);
            let inventory = Inventory {
                weapon: opt_item_from_u8(r.u8()?),
                tool: opt_item_from_u8(r.u8()?),
                armor: opt_item_from_u8(r.u8()?),
                offhand: opt_item_from_u8(r.u8()?),
                utility: opt_item_from_u8(r.u8()?),
                consumable: opt_item_from_u8(r.u8()?),
            };
            let inside_home = if r.u8()? != 0 {
                let hx = (r.u16()? as usize).min(WORLD_W - 1);
                let hy = (r.u16()? as usize).min(WORLD_H - 1);
                Some((hx, hy))
            } else {
                None
            };
            let (wood, has_boat) = if ver >= 3 {
                (r.u8()?, r.u8()? != 0)
            } else {
                (0, false)
            };
            let (agent_controlled, chill_mode) = if ver >= 4 {
                let f = r.u8()?;
                ((f & 1) != 0, (f & 2) != 0)
            } else {
                (false, false)
            };
            let stone = if ver >= 5 { r.u8()? } else { 0 };
            let custom_items = if ver >= 6 {
                let ci_count = r.u8()? as usize;
                let mut items = Vec::with_capacity(ci_count);
                for _ in 0..ci_count {
                    let id = r.u32()?;
                    let name = r.str()?;
                    let category = r.str()?;
                    let description = r.str()?;
                    let qty = r.u16()?;
                    let art = r.str()?;
                    let hold_style = if ver >= 7 {
                        r.str()?
                    } else {
                        "mascot".to_string()
                    };
                    let (anim_frames, anim_fps, anim_motion) = if ver >= 8 {
                        let af_count = r.u8()? as usize;
                        let mut frames = Vec::with_capacity(af_count);
                        for _ in 0..af_count {
                            frames.push(r.str()?);
                        }
                        let fps = r.u8()?;
                        let motion = r.str()?;
                        (frames, fps, motion)
                    } else {
                        (Vec::new(), 0, "none".to_string())
                    };
                    let rarity = if ver >= 15 {
                        ItemRarity::from_u8(r.u8()?)
                    } else {
                        ItemRarity::Common
                    };
                    let abilities = crate::combat::assign_weapon_abilities(
                        &name,
                        &category,
                        &hold_style,
                        rarity,
                        id as u64,
                    );
                    items.push(CustomItem {
                        id,
                        name,
                        category,
                        description,
                        qty,
                        art,
                        hold_style,
                        anim_frames,
                        anim_fps,
                        anim_motion,
                        rarity,
                        abilities,
                    });
                }
                items
            } else {
                Vec::new()
            };
            let held_item_id = if ver >= 7 {
                let raw = r.u32()?;
                if raw == 0 { None } else { Some(raw) }
            } else {
                None
            };
            let active_anim = if ver >= 8 && r.u8()? != 0 {
                let name = r.str()?;
                let style = r.str()?;
                let speed = r.u8()?;
                let amp_y = r.u8()?;
                let tilt_deg = r.u8()?;
                let squash = r.u8()?;
                let (lunge_x, target_unit_id) = if ver >= 14 {
                    let lx = r.u8()?;
                    let tid = r.u32()?;
                    (lx, if tid == 0 { None } else { Some(tid) })
                } else {
                    (0, None)
                };
                let remaining_ticks = r.u16()?;
                Some(UnitAnim {
                    name,
                    style,
                    speed,
                    amp_y,
                    tilt_deg,
                    squash,
                    lunge_x,
                    target_unit_id,
                    remaining_ticks,
                })
            } else {
                None
            };

            let emotion = if ver >= 11 {
                let raw = r.str()?;
                if raw.is_empty() { "happy".to_string() } else { raw }
            } else {
                "happy".to_string()
            };
            let (avatar_art, avatar_frames, avatar_fps) = if ver >= 13 {
                let raw = r.str()?;
                let fcount = r.u8()? as usize;
                let mut frames = Vec::with_capacity(fcount);
                for _ in 0..fcount {
                    frames.push(r.str()?);
                }
                let fps = r.u8()?;
                let art_opt = if raw.is_empty() { None } else { Some(raw) };
                (art_opt, frames, fps)
            } else {
                (None, Vec::new(), 0)
            };
            let (seat, drinks, last_drink, drink_at, out_until) = if ver >= 16 {
                // (From v19 on there's more than the bar's six stools to sit on.)
                let seat = if ver >= 19 { r.u16()? } else { Some(r.u8()?).filter(|s| *s != u8::MAX).map_or(u16::MAX, u16::from) };
                let (drinks, last) = (r.u8()?, r.u8()?);
                ((seat != u16::MAX).then_some(seat), drinks, last, r.u64()? as i64, r.u64()? as i64)
            } else {
                (None, 0, 0, 0, 0)
            };
            let mut room = [0.5f32; 4];
            if ver >= 17 {
                for v in &mut room {
                    let at = r.f32()?;
                    *v = if at.is_finite() { at.clamp(0.0, 1.0) } else { 0.5 };
                }
            }
            let mut worn = [0u32; 3];
            if ver >= 18 {
                for id in &mut worn {
                    *id = r.u32()?;
                }
            }
            let (cars, driving) = if ver >= 19 { (r.u16()?, r.u8()?) } else { (0, 0) };
            let own_mind = ver >= 20 && r.u8()? != 0;
            let who = if ver >= 22 { r.str()? } else { String::new() };
            let mut pets = Vec::new();
            if ver >= 26 {
                for _ in 0..r.u8()? {
                    pets.push(crate::village::pets::Pet { breed: r.u8()?, name: r.str()? });
                }
            }
            let pet_out = if ver >= 26 { r.u8()? } else { 0 };
            let smoke_until = if ver >= 27 { r.u64()? as i64 } else { 0 };
            let mut journal = Vec::new();
            if ver >= 29 {
                for _ in 0..r.u8()? {
                    journal.push(crate::village::journal::Known { who: r.u8()?, notes: r.u8()? });
                }
            }
            let playing = if ver >= 30 && r.u8()? != 0 { Some(Playing { voice: r.u8()?, on: r.str()?, title: r.str()?, notes: r.str()?, since: r.u64()? as i64, until: r.u64()? as i64 }) } else { None };

            units.push(Unit {
                id,
                name,
                race,
                kingdom_id,
                x,
                y,
                target_x,
                target_y,
                hp,
                max_hp,
                age_ticks,
                kills,
                traits,
                inventory,
                action_cooldown: 0,
                attack_flash: 0,
                stuck_ticks: 0,
                detour_ticks: 0,
                chop_ticks: 0,
                inside_home,
                home_room_x: room[0],
                home_room_y: room[1],
                home_target_x: room[2],
                home_target_y: room[3],
                home_timer: 30,
                home_activity: "Resting at home",
                wood,
                stone,
                has_boat,
                hold_ticks: 0,
                chill_mode,
                agent_controlled,
                own_mind,
                who,
                custom_items,
                held_item_id,
                worn,
                cars,
                driving,
                pets,
                pet_out,
                active_anim,
                emotion,
                avatar_art,
                avatar_frames,
                avatar_fps,
                seat,
                drinks,
                drink_at,
                out_until,
                last_drink,
                smoke_until,
                playing,
                journal,
                stroll: Default::default(),
            });
        }

        // Dragons
        let d_count = r.u16()? as usize;
        let mut dragons = Vec::with_capacity(d_count);
        for _ in 0..d_count {
            let id = r.u32()?;
            let name = r.str()?;
            let scale = dragon_scale_from_u8(r.u8()?);
            let x = r.f32()?;
            let y = r.f32()?;
            let vx = r.f32()?;
            let vy = r.f32()?;
            let altitude = r.f32()?;
            let target_x = r.f32()?;
            let target_y = r.f32()?;
            let hp = r.f32()?;
            let max_hp = r.f32()?.max(1.0);
            let kills = r.u32()?;
            let age_ticks = r.u32()?;
            let state = dragon_state_from_u8(r.u8()?);
            let state_timer = r.u16()?;
            let breath_cooldown = r.u16()?;

            dragons.push(Dragon {
                id,
                name,
                scale,
                x,
                y,
                vx,
                vy,
                altitude,
                target_x,
                target_y,
                hp,
                max_hp,
                kills,
                age_ticks,
                state,
                state_timer,
                breath_cooldown,
                hurt_flash: 0,
            });
        }

        // Victory
        let victory = if r.u8()? != 0 {
            Some(VictoryInfo {
                kingdom_id: r.u32()?,
                kingdom_name: r.str()?,
                race: race_from_u8(r.u8()?),
                year: r.u64()?,
                map_percent: r.f32()?,
                population: r.u32()? as usize,
            })
        } else {
            None
        };

        // Events
        let ev_count = r.u16()? as usize;
        let mut events = Vec::with_capacity(ev_count);
        for _ in 0..ev_count {
            let year = r.u64()?;
            let text = r.str()?;
            events.push(WorldEvent { year, text });
        }

        // Custom structures (v6+v8)
        let (next_custom_id, custom_structures) = if ver >= 6 {
            let ncid = r.u32()?;
            let cs_count = r.u16()? as usize;
            let mut structs = Vec::with_capacity(cs_count);
            for _ in 0..cs_count {
                let id = r.u32()?;
                let name = r.str()?;
                let creator = r.str()?;
                let x = (r.u16()? as usize).min(WORLD_W - 1);
                let y = (r.u16()? as usize).min(WORLD_H - 1);
                let footprint = r.u8()?.clamp(1, 4);
                let art = r.str()?;
                let (anim_frames, anim_fps, anim_motion) = if ver >= 8 {
                    let af_count = r.u8()? as usize;
                    let mut frames = Vec::with_capacity(af_count);
                    for _ in 0..af_count {
                        frames.push(r.str()?);
                    }
                    let fps = r.u8()?;
                    let motion = r.str()?;
                    (frames, fps, motion)
                } else {
                    (Vec::new(), 0, "none".to_string())
                };
                let interior_art = if ver >= 9 { r.str()? } else { String::new() };
                structs.push(CustomStructure {
                    id,
                    name,
                    creator,
                    x,
                    y,
                    footprint,
                    art,
                    anim_frames,
                    anim_fps,
                    anim_motion,
                    interior_art,
                });
            }
            (ncid.max(1), structs)
        } else {
            (1, Vec::new())
        };

        // Placed / dropped world items (v10)
        let world_items = if ver >= 10 {
            let wi_count = r.u16()? as usize;
            let mut items = Vec::with_capacity(wi_count);
            for _ in 0..wi_count {
                let id = r.u32()?;
                let x = r.f32()?;
                let y = r.f32()?;
                let inside_home = if r.u8()? != 0 {
                    let hx = (r.u16()? as usize).min(WORLD_W - 1);
                    let hy = (r.u16()? as usize).min(WORLD_H - 1);
                    let rx = r.f32()?.clamp(0.15, 0.85);
                    let ry = r.f32()?.clamp(0.15, 0.85);
                    Some((hx, hy, rx, ry))
                } else {
                    None
                };
                let item_id = r.u32()?;
                let name = r.str()?;
                let category = r.str()?;
                let description = r.str()?;
                let qty = r.u16()?;
                let art = r.str()?;
                let hold_style = r.str()?;
                let af_count = r.u8()? as usize;
                let mut anim_frames = Vec::with_capacity(af_count);
                for _ in 0..af_count {
                    anim_frames.push(r.str()?);
                }
                let anim_fps = r.u8()?;
                let anim_motion = r.str()?;
                let rarity = if ver >= 15 {
                    ItemRarity::from_u8(r.u8()?)
                } else {
                    ItemRarity::Common
                };
                let abilities = crate::combat::assign_weapon_abilities(
                    &name,
                    &category,
                    &hold_style,
                    rarity,
                    item_id as u64,
                );
                items.push(WorldItem {
                    id,
                    item: CustomItem {
                        id: item_id,
                        name,
                        category,
                        description,
                        qty,
                        art,
                        hold_style,
                        anim_frames,
                        anim_fps,
                        anim_motion,
                        rarity,
                        abilities,
                    },
                    x,
                    y,
                    inside_home,
                });
            }
            items
        } else {
            Vec::new()
        };

        // Authoritative AI-agent world chat messages (v12)
        let chat_messages = if ver >= 12 {
            let cm_count = r.u8()? as usize;
            let mut msgs = Vec::with_capacity(cm_count);
            for _ in 0..cm_count {
                msgs.push(ChatMessage {
                    id: r.u32()?,
                    speaker_id: r.u32()?,
                    speaker_name: r.str()?,
                    target_name: r.str()?,
                    text: r.str()?,
                    clock_hhmm: r.str()?,
                    created_tick: r.u64()?,
                });
            }
            msgs
        } else {
            Vec::new()
        };

        // Ephemeral on-the-spot interaction VFX animations (v14)
        let world_fx = if ver >= 14 {
            let fx_count = r.u8()? as usize;
            let mut fxs = Vec::with_capacity(fx_count);
            for _ in 0..fx_count {
                let id = r.u32()?;
                let actor_id = r.u32()?;
                let raw_tid = r.u32()?;
                let target_id = if raw_tid == 0 { None } else { Some(raw_tid) };
                let x = r.f32()?;
                let y = r.f32()?;
                let to_x = r.f32()?;
                let to_y = r.f32()?;
                let inside_home = if r.u8()? != 0 {
                    Some((r.u16()? as usize, r.u16()? as usize))
                } else {
                    None
                };
                let placement = r.str()?;
                let motion = r.str()?;
                let art = r.str()?;
                let fcount = r.u8()? as usize;
                let mut anim_frames = Vec::with_capacity(fcount);
                for _ in 0..fcount {
                    anim_frames.push(r.str()?);
                }
                let anim_fps = r.u8()?;
                let total_ticks = r.u16()?;
                let remaining_ticks = r.u16()?;
                fxs.push(WorldFx {
                    id,
                    actor_id,
                    target_id,
                    x,
                    y,
                    to_x,
                    to_y,
                    inside_home,
                    placement,
                    motion,
                    art,
                    anim_frames,
                    anim_fps,
                    total_ticks,
                    remaining_ticks,
                });
            }
            fxs
        } else {
            Vec::new()
        };

        // Persisted multi-agent social interaction log (v14)
        let interactions = if ver >= 14 {
            let ix_count = r.u8()? as usize;
            let mut list = Vec::with_capacity(ix_count);
            for _ in 0..ix_count {
                list.push(InteractionEvent {
                    id: r.u32()?,
                    created_tick: r.u64()?,
                    from_name: r.str()?,
                    to_name: r.str()?,
                    action: r.str()?,
                    text: r.str()?,
                    gave_item: r.str()?,
                });
            }
            list
        } else {
            Vec::new()
        };

        let mut auction = if ver >= 20 { read_house(&mut r, ver >= 21)? } else { Default::default() };
        let land = if ver >= 21 {
            let here = r.u8()?;
            let mut l = read_land(&mut r)?;
            l.here = here;
            l
        } else {
            Default::default()
        };

        let storage = if ver >= 24 { read_storage(&mut r, &mut auction)? } else { Default::default() };

        let mut world = Self {
            solid: Default::default(),
            width,
            height,
            seed,
            tiles,
            buildings,
            building_hp,
            building_lock: vec![0; len],
            resource_hp,
            owner,
            fire,
            units,
            dragons,
            kingdoms,
            blasts: Vec::new(),
            attack_anims: Vec::new(),
            events,
            custom_structures,
            world_items,
            chat_messages,
            world_fx,
            interactions,
            battles: Vec::new(),
            victory,
            tick_count,
            town_minute: None,
            next_unit_id,
            next_dragon_id,
            next_kingdom_id,
            next_custom_id,
            next_battle_id: 1,
            auction,
            land,
            storage,
            rng: Rng::from_state(rng_state),
        };
        world.sanitize_overlapping_buildings();
        if ver < 20 {
            crate::village::add_auction_house(&mut world);
        }
        if ver < 21 {
            crate::village::add_construction_company(&mut world);
        }
        if ver < 23 {
            crate::village::streets::lay_out_afresh(&mut world);
        }
        if ver < 24 {
            crate::village::add_storage(&mut world);
        }
        if ver < 25 {
            crate::village::hang_new_doors(&mut world);
        }
        if ver < 26 {
            crate::village::add_pet_shop(&mut world);
        }
        if ver < 28 {
            crate::village::add_hospital(&mut world);
        }
        Ok((world, sim_speed))
    }

    /// Hybrid offline time-flow model respecting the user's `sim_speed` pace (`0`, `1`, `3`, `8`):
    /// 1. Closed-form O(1) math advances world clock, kingdom economies, and places each AI agent
    ///    at their current Routine POI with ZERO physics ticks, scaled by `sim_speed`!
    ///    (If `sim_speed == 0` / paused, offline time stays frozen; if `8x`, time flows 8x faster!)
    /// 2. Real array/physics ticks (`self.tick()`) are executed ONLY when timed Ad-hoc events
    ///    actually fired while the world was closed!
    pub fn fast_forward_offline(
        &mut self,
        elapsed_secs: u64,
        sim_speed: u32,
        now_minute_of_day: u16,
        agents: &[OfflineAgentSpec],
        due_adhoc: &[OfflineAdhocSpec],
    ) -> OfflineCatchupReport {
        let clamped_secs = elapsed_secs.min(MAX_OFFLINE_SECS);
        let speed = sim_speed.min(16);
        let effective_secs = clamped_secs.saturating_mul(speed as u64);
        let elapsed_mins = effective_secs / 60;
        let now_min = now_minute_of_day % 1440;

        // 1. O(1) closed-form clock & economy progression scaled by user's sim_speed (no physics loop)
        if effective_secs > 0 && self.victory.is_none() {
            let delta_ticks = effective_secs.saturating_mul(TICKS_PER_REAL_SEC);
            self.tick_count = self.tick_count.saturating_add(delta_ticks);

            // Age units softly (capped so offline time doesn't insta-wipe an entire village of old age)
            let age_delta = delta_ticks.min(TICKS_PER_YEAR * 4) as u32;
            for u in &mut self.units {
                u.age_ticks = u.age_ticks.saturating_add(age_delta);
                if u.is_down() {
                    continue;
                }
                u.hp = (u.hp + (elapsed_mins as f32) * 0.5).min(u.max_hp);
            }
            for d in &mut self.dragons {
                d.age_ticks = d.age_ticks.saturating_add(age_delta);
            }

            // Closed-form kingdom economy & tech progression
            let mins_f = elapsed_mins as f32;
            if mins_f > 0.0 {
                for k in &mut self.kingdoms {
                    if !k.alive {
                        continue;
                    }
                    k.food += mins_f * 0.50;
                    k.wood += mins_f * 0.35;
                    k.stone += mins_f * 0.20;
                    k.gold += mins_f * 0.40;
                    k.tech_xp += mins_f * 0.45;
                    while k.tech_xp >= (k.tech_level as f32 + 1.0) * 60.0 && k.tech_level < 10 {
                        k.tech_xp -= (k.tech_level as f32 + 1.0) * 60.0;
                        k.tech_level += 1;
                    }
                }
            }
        }

        // 2. O(1) Routine math for every personal AI agent in this world
        let mut total_work_mins: u64 = 0;
        let mut agents_synced: usize = 0;

        for (idx, spec) in agents.iter().enumerate() {
            let work_mins = count_routine_work_minutes(&spec.routine, now_min, elapsed_mins);
            total_work_mins = total_work_mins.saturating_add(work_mins);

            let raw_home = if (spec.home_x, spec.home_y) == (WORLD_W / 2, WORLD_H / 2)
                && !self.custom_structures.is_empty()
            {
                self.village_square_tile()
            } else {
                (spec.home_x, spec.home_y)
            };
            let home = find_walkable_tile(self, raw_home)
                .unwrap_or_else(|| self.village_square_tile());

            // Determine where this agent should be right now from their 24h Routine
            let active_block = spec
                .routine
                .iter()
                .find(|b| now_min >= b.start_minute && now_min < b.end_minute);
            let target_tile = match active_block {
                Some(b) => resolve_action_target(self, &b.action.target, home),
                None => home,
            };

            // Deterministic small radial offset so multiple agents at the same POI stand side-by-side,
            // while guaranteeing the final tile is strictly walkable (never dropped on a shoreline!)
            let offset_x = ((idx % 3) as f32 - 1.0) * 0.7;
            let offset_y = (((idx / 3) % 3) as f32 - 1.0) * 0.7;
            let cand_x = (target_tile.0 as f32 + 0.5 + offset_x).clamp(1.5, (WORLD_W - 2) as f32);
            let cand_y = (target_tile.1 as f32 + 0.5 + offset_y).clamp(1.5, (WORLD_H - 2) as f32);
            let (px, py) = if self.tiles[(cand_y as usize) * WORLD_W + (cand_x as usize)].is_walkable()
            {
                (cand_x, cand_y)
            } else {
                (target_tile.0 as f32 + 0.5, target_tile.1 as f32 + 0.5)
            };

            let existing_idx = self
                .units
                .iter()
                .position(|u| u.name.eq_ignore_ascii_case(&spec.name));

            let unit_kingdom = if let Some(ui) = existing_idx {
                let u = &mut self.units[ui];
                u.traits.add(Traits::IMMORTAL);
                if spec.routine.is_empty() && !u.chill_mode {
                    u.agent_controlled = true;
                }
                if clamped_secs > 0 && !spec.routine.is_empty() {
                    u.x = px;
                    u.y = py;
                    u.target_x = px;
                    u.target_y = py;
                    u.inside_home = None;
                }
                u.kingdom_id
            } else if let Some(new_id) =
                self.spawn_unit(spec.race, px, py, Traits(Traits::IMMORTAL))
            {
                let mut kid = None;
                if let Some(u) = self.units.iter_mut().find(|u| u.id == new_id) {
                    u.name = spec.name.clone();
                    u.target_x = u.x;
                    u.target_y = u.y;
                    u.agent_controlled = spec.routine.is_empty();
                    kid = u.kingdom_id;
                }
                self.events.push(WorldEvent {
                    year: self.tick_count,
                    text: format!(
                        "{} ({}) arrived in the world at ({}, {})!",
                        spec.name,
                        spec.race.name(),
                        px as usize,
                        py as usize
                    ),
                });
                if self.events.len() > 64 {
                    let excess = self.events.len() - 64;
                    self.events.drain(0..excess);
                }
                kid
            } else {
                None
            };

            // Credit kingdom economy analytically from this agent's elapsed WORK routine minutes
            if work_mins > 0 {
                if let Some(kid) = unit_kingdom {
                    if let Some(k) = self.kingdoms.iter_mut().find(|k| k.id == kid && k.alive) {
                        k.gold += (work_mins as f32) * 0.25;
                        k.tech_xp += (work_mins as f32) * 0.20;
                    }
                }
            }
            agents_synced += 1;
        }

        // 3. Real array/physics computation ONLY when due Ad-hoc events actually happened!
        let mut real_ticks_computed = 0usize;
        let mut adhoc_executed = 0usize;
        let current_year = self.tick_count;
        let is_live = clamped_secs == 0;

        for ev in due_adhoc {
            let home = agents
                .iter()
                .find(|a| a.name.eq_ignore_ascii_case(&ev.character_name))
                .and_then(|a| find_walkable_tile(self, (a.home_x, a.home_y)))
                .unwrap_or((WORLD_W / 2, WORLD_H / 2));

            let unit_idx = self
                .units
                .iter()
                .position(|u| u.name.eq_ignore_ascii_case(&ev.character_name));

            let mut custom_log: Option<String> = None;

            if unit_idx.is_some_and(|ui| self.units[ui].is_out()) {
                custom_log = Some(format!("{} is passed out and didn't stir.", ev.character_name));
            } else if let Some(ui) = unit_idx {
                let ux = (self.units[ui].x as usize).clamp(1, WORLD_W - 2);
                let uy = (self.units[ui].y as usize).clamp(1, WORLD_H - 2);

                // Only an explicit ChopWood command may fell trees; any other command clears chop_ticks.
                if ev.action.kind != AgentActionKind::ChopWood {
                    self.units[ui].chop_ticks = 0;
                }

                match ev.action.kind {
                    AgentActionKind::Stop => {
                        let u = &mut self.units[ui];
                        u.agent_controlled = true;
                        u.chill_mode = false;
                        u.hold_ticks = 1800;
                        u.detour_ticks = 0;
                        u.target_x = u.x;
                        u.target_y = u.y;
                        u.active_anim = None;
                        custom_log = Some(format!("{} stopped and is holding position.", ev.character_name));
                    }
                    AgentActionKind::Chill => {
                        let u = &mut self.units[ui];
                        u.agent_controlled = false;
                        u.chill_mode = true;
                        u.hold_ticks = 0;
                        u.detour_ticks = 0;
                        u.action_cooldown = 120;
                        u.target_x = u.x;
                        u.target_y = u.y;
                        custom_log = Some(format!("{} is chilling and taking it easy.", ev.character_name));
                    }
                    AgentActionKind::ChopWood => {
                        self.units[ui].hold_ticks = 0;
                        self.units[ui].inside_home = None;
                        if let Some((fx, fy)) = self.find_nearest_forest(ux, uy, 40) {
                            let u = &mut self.units[ui];
                            u.target_x = fx as f32 + 0.5;
                            u.target_y = fy as f32 + 0.5;
                            u.detour_ticks = 250;
                            u.chop_ticks = 250;
                            custom_log = Some(format!(
                                "{} headed to the forest ({},{}) to chop wood.",
                                ev.character_name, fx, fy
                            ));
                        } else {
                            custom_log = Some(format!("{} looked for trees to chop.", ev.character_name));
                        }
                    }
                    AgentActionKind::MineStone => {
                        self.units[ui].hold_ticks = 0;
                        self.units[ui].inside_home = None;
                        if let Some((sx, sy)) = self.find_nearest_stone(ux, uy, 40) {
                            let u = &mut self.units[ui];
                            u.target_x = sx as f32 + 0.5;
                            u.target_y = sy as f32 + 0.5;
                            u.detour_ticks = 140;
                            custom_log = Some(format!(
                                "{} headed to ({},{}) to mine stone.",
                                ev.character_name, sx, sy
                            ));
                        } else {
                            custom_log = Some(format!("{} looked for stone to mine.", ev.character_name));
                        }
                    }
                    AgentActionKind::BuildBoat => {
                        self.units[ui].hold_ticks = 0;
                        self.units[ui].inside_home = None;
                        if self.units[ui].has_boat {
                            custom_log = Some(format!("{} already has a Wooden Boat ready.", ev.character_name));
                        } else {
                            self.units[ui].has_boat = true;
                            let bx = self.units[ui].x;
                            let by = self.units[ui].y;
                            self.blasts.push(BlastEffect {
                                x: bx,
                                y: by,
                                max_radius: 2.0,
                                age: 0.0,
                                duration: 0.30,
                                color: [212, 162, 86],
                            });
                            custom_log = Some(format!("{} built a Wooden Boat!", ev.character_name));
                        }
                    }
                    AgentActionKind::BuildHome => {
                        self.units[ui].hold_ticks = 0;
                        self.units[ui].inside_home = None;
                        let bkind = match &ev.action.target {
                            Some(ActionTarget::Poi(p)) => {
                                BuildingKind::from_llm_key(p).unwrap_or(BuildingKind::House)
                            }
                            _ => BuildingKind::House,
                        };
                        let mut placed = None;
                        'search_site: for r in 0..=10isize {
                            for dy in -r..=r {
                                for dx in -r..=r {
                                    if dx.abs() != r && dy.abs() != r {
                                        continue;
                                    }
                                    let nx = ux as isize + dx;
                                    let ny = uy as isize + dy;
                                    if nx >= 2
                                        && ny >= 2
                                        && (nx as usize) < WORLD_W - 2
                                        && (ny as usize) < WORLD_H - 2
                                    {
                                        let bx = nx as usize;
                                        let by = ny as usize;
                                        let bidx = by * WORLD_W + bx;
                                        if self.tiles[bidx].is_buildable()
                                            && self.can_place_building(bx, by, bkind)
                                        {
                                            if self.try_place_building(bidx, bkind) {
                                                placed = Some((bx, by));
                                                break 'search_site;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if let Some((bx, by)) = placed {
                            self.blasts.push(BlastEffect {
                                x: bx as f32 + 0.5,
                                y: by as f32 + 0.5,
                                max_radius: 2.0,
                                age: 0.0,
                                duration: 0.30,
                                color: [255, 224, 96],
                            });
                            self.units[ui].target_x = bx as f32 + 0.5;
                            self.units[ui].target_y = (by as f32 + 1.5).min((WORLD_H - 2) as f32);
                            self.units[ui].detour_ticks = 60;
                            custom_log = Some(format!(
                                "{} built a {} at ({},{})!",
                                ev.character_name,
                                bkind.name(),
                                bx,
                                by
                            ));
                        } else {
                            custom_log = Some(format!(
                                "{} could not find open land to build a {} nearby.",
                                ev.character_name,
                                bkind.name()
                            ));
                        }
                    }
                    AgentActionKind::BuildWall => {
                        self.units[ui].hold_ticks = 0;
                        self.units[ui].inside_home = None;
                        let mut placed = None;
                        'search_wall: for r in 0..=6isize {
                            for dy in -r..=r {
                                for dx in -r..=r {
                                    if dx.abs() != r && dy.abs() != r {
                                        continue;
                                    }
                                    let nx = ux as isize + dx;
                                    let ny = uy as isize + dy;
                                    if nx >= 1
                                        && ny >= 1
                                        && (nx as usize) < WORLD_W - 1
                                        && (ny as usize) < WORLD_H - 1
                                    {
                                        let bx = nx as usize;
                                        let by = ny as usize;
                                        let bidx = by * WORLD_W + bx;
                                        if self.tiles[bidx].is_land_walkable()
                                            && self.can_place_building(bx, by, BuildingKind::Wall)
                                        {
                                            if self.try_place_building(bidx, BuildingKind::Wall) {
                                                placed = Some((bx, by));
                                                break 'search_wall;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if let Some((bx, by)) = placed {
                            self.blasts.push(BlastEffect {
                                x: bx as f32 + 0.5,
                                y: by as f32 + 0.5,
                                max_radius: 1.4,
                                age: 0.0,
                                duration: 0.22,
                                color: [200, 204, 212],
                            });
                            custom_log = Some(format!(
                                "{} built a Stone Wall at ({},{})!",
                                ev.character_name, bx, by
                            ));
                        }
                    }
                    AgentActionKind::CreateItem => {
                        if let Some((name, category, description, qty, art, hold_style, equip)) =
                            ev.action
                                .topic
                                .as_deref()
                                .and_then(decode_create_item_spec)
                        {
                            match self.give_custom_item(
                                ui,
                                name.clone(),
                                category,
                                description,
                                qty,
                                art,
                                hold_style,
                                equip,
                                Vec::new(),
                                0,
                                "none".to_string(),
                            ) {
                                Ok(item_id) => {
                                    let (display_name, blast_color) = self.units[ui]
                                        .custom_items
                                        .iter()
                                        .find(|it| it.id == item_id)
                                        .map(|it| (it.name.clone(), it.rarity.aura_rgb()))
                                        .unwrap_or_else(|| (name.clone(), [255, 224, 102]));
                                    self.blasts.push(BlastEffect {
                                        x: self.units[ui].x,
                                        y: self.units[ui].y,
                                        max_radius: 1.8,
                                        age: 0.0,
                                        duration: 0.3,
                                        color: blast_color,
                                    });
                                    custom_log = Some(format!(
                                        "{} crafted {} x{}!",
                                        ev.character_name, display_name, qty
                                    ));
                                }
                                Err(err) => {
                                    custom_log = Some(format!(
                                        "{} failed to craft {}: {}",
                                        ev.character_name, name, err
                                    ));
                                }
                            }
                        }
                    }
                    AgentActionKind::EquipItem => {
                        let item_name = ev
                            .action
                            .topic
                            .as_deref()
                            .or(ev.action.message.as_deref());
                        match self.equip_custom_item(ui, item_name) {
                            Ok(Some(_)) => {
                                custom_log = Some(format!(
                                    "{} equipped {} in hand!",
                                    ev.character_name,
                                    item_name.unwrap_or("item")
                                ));
                            }
                            Ok(None) => {
                                custom_log = Some(format!(
                                    "{} put away their held item.",
                                    ev.character_name
                                ));
                            }
                            Err(err) => {
                                custom_log = Some(format!(
                                    "{} could not equip item: {}",
                                    ev.character_name, err
                                ));
                            }
                        }
                    }
                    AgentActionKind::CreateStructure => {
                        if let Some((name, footprint, art)) = ev
                            .action
                            .topic
                            .as_deref()
                            .and_then(decode_create_structure_spec)
                        {
                            let (tx, ty) = match &ev.action.target {
                                Some(ActionTarget::Coords(x, y)) => (*x, *y),
                                _ => (
                                    (ux + 2).min(WORLD_W - 3),
                                    uy.clamp(2, WORLD_H - 3),
                                ),
                            };
                            match self.place_custom_structure(
                                ev.character_name.clone(),
                                name.clone(),
                                tx,
                                ty,
                                footprint,
                                art,
                                Vec::new(),
                                0,
                                "none".to_string(),
                                None,
                            ) {
                                Ok(_) => {
                                    self.blasts.push(BlastEffect {
                                        x: tx as f32 + 0.5,
                                        y: ty as f32 + 0.5,
                                        max_radius: 2.6,
                                        age: 0.0,
                                        duration: 0.35,
                                        color: [255, 190, 80],
                                    });
                                    custom_log = Some(format!(
                                        "{} built custom structure '{}' at ({},{})!",
                                        ev.character_name, name, tx, ty
                                    ));
                                }
                                Err(err) => {
                                    custom_log = Some(format!(
                                        "{} failed to build '{}': {}",
                                        ev.character_name, name, err
                                    ));
                                }
                            }
                        }
                    }
                    AgentActionKind::Follow => {
                        self.units[ui].hold_ticks = 0;
                        self.units[ui].inside_home = None;
                        let target_name = match &ev.action.target {
                            Some(ActionTarget::Poi(name)) => Some(name.as_str()),
                            _ => None,
                        };
                        let found_pos = target_name.and_then(|tn| {
                            self.units
                                .iter()
                                .find(|other| {
                                    other.name.eq_ignore_ascii_case(tn)
                                        && !other.name.eq_ignore_ascii_case(&ev.character_name)
                                })
                                .map(|other| (other.name.clone(), other.x, other.y))
                        });
                        if let Some((other_name, ox, oy)) = found_pos {
                            let u = &mut self.units[ui];
                            u.target_x = ox;
                            u.target_y = oy;
                            u.detour_ticks = 140;
                            custom_log = Some(format!(
                                "{} is heading over to meet {}.",
                                ev.character_name, other_name
                            ));
                        } else {
                            let target_tile = resolve_action_target(self, &ev.action.target, home);
                            let u = &mut self.units[ui];
                            u.target_x = target_tile.0 as f32 + 0.5;
                            u.target_y = target_tile.1 as f32 + 0.5;
                            u.detour_ticks = 100;
                        }
                    }
                    AgentActionKind::Explore => {
                        let resolved = ev
                            .action
                            .target
                            .as_ref()
                            .map(|t| resolve_action_target(self, &Some(t.clone()), home));
                        let u = &mut self.units[ui];
                        u.agent_controlled = false;
                        u.hold_ticks = 0;
                        u.chill_mode = false;
                        u.inside_home = None;
                        if let Some(target_tile) = resolved {
                            u.target_x = target_tile.0 as f32 + 0.5;
                            u.target_y = target_tile.1 as f32 + 0.5;
                            u.detour_ticks = 120;
                        } else {
                            u.detour_ticks = 0;
                            u.action_cooldown = 0;
                        }
                    }
                    AgentActionKind::Rest => {
                        let target_tile = resolve_action_target(self, &ev.action.target, home);
                        let u = &mut self.units[ui];
                        u.hold_ticks = 0;
                        u.home_timer = 0;
                        u.target_x = (target_tile.0 as f32 + 0.5).clamp(1.5, (WORLD_W - 2) as f32);
                        u.target_y = (target_tile.1 as f32 + 0.5).clamp(1.5, (WORLD_H - 2) as f32);
                        u.detour_ticks = 100;
                    }
                    AgentActionKind::Say => {
                        let to = crate::agent::spoken_to(self, &ev.action, &ev.character_name);
                        if let Some(ref msg) = ev.action.message {
                            let _ = self.push_chat_message(ui, to.as_deref(), msg);
                        }
                        if matches!(ev.action.target, Some(ActionTarget::Coords(_, _))) {
                            let target_tile = resolve_action_target(self, &ev.action.target, home);
                            let u = &mut self.units[ui];
                            u.hold_ticks = 0;
                            u.inside_home = None;
                            if !is_live {
                                u.x = (target_tile.0 as f32 + 0.5).clamp(1.5, (WORLD_W - 2) as f32);
                                u.y = (target_tile.1 as f32 + 0.5).clamp(1.5, (WORLD_H - 2) as f32);
                            }
                            u.target_x = (target_tile.0 as f32 + 0.5).clamp(1.5, (WORLD_W - 2) as f32);
                            u.target_y = (target_tile.1 as f32 + 0.5).clamp(1.5, (WORLD_H - 2) as f32);
                            u.detour_ticks = 120;
                        }
                    }
                    AgentActionKind::MoveTo | AgentActionKind::Work | AgentActionKind::Socialize => {
                        let target_tile = match &ev.action.target {
                            Some(ActionTarget::Coords(cx, cy)) => (
                                (*cx).clamp(1, WORLD_W - 2),
                                (*cy).clamp(1, WORLD_H - 2),
                            ),
                            _ => resolve_action_target(self, &ev.action.target, home),
                        };
                        let uid = self.units[ui].id;
                        let went_in = crate::agent::go_inside(self, uid, target_tile);
                        let u = &mut self.units[ui];
                        u.hold_ticks = 0;
                        if !went_in {
                            u.inside_home = None;
                        }
                        if !went_in && !is_live && u.can_traverse(self.tiles[target_tile.1 * WORLD_W + target_tile.0]) {
                            u.x = (target_tile.0 as f32 + 0.5).clamp(1.5, (WORLD_W - 2) as f32);
                            u.y = (target_tile.1 as f32 + 0.5).clamp(1.5, (WORLD_H - 2) as f32);
                        }
                        u.target_x = (target_tile.0 as f32 + 0.5).clamp(1.5, (WORLD_W - 2) as f32);
                        u.target_y = (target_tile.1 as f32 + 0.5).clamp(1.5, (WORLD_H - 2) as f32);
                        u.detour_ticks = 180;
                    }
                }
            }

            // Compute real simulation array updates for this Ad-hoc event
            let ticks_to_run = if is_live { 2 } else { REAL_TICKS_PER_ADHOC_EVENT };
            for _ in 0..ticks_to_run {
                self.tick();
                real_ticks_computed += 1;
            }

            let log_text = custom_log.unwrap_or_else(|| match ev.action.kind {
                AgentActionKind::Say => format!(
                    "{}: \"{}\"",
                    ev.character_name,
                    ev.action.message.as_deref().unwrap_or("")
                ),
                _ => format!("{} executed {}", ev.character_name, ev.action.summary()),
            });
            self.events.push(WorldEvent {
                year: current_year,
                text: log_text,
            });
            if self.events.len() > 64 {
                let excess = self.events.len() - 64;
                self.events.drain(0..excess);
            }

            adhoc_executed += 1;
        }

        OfflineCatchupReport {
            elapsed_secs: clamped_secs,
            effective_elapsed_secs: effective_secs,
            sim_speed: speed,
            analytical_work_minutes: total_work_mins,
            agents_synced,
            adhoc_executed,
            real_ticks_computed,
        }
    }

    /// Respawns a persistent AI character at their home tile if they died during live play.
    /// Returns `true` if a respawn occurred.
    pub fn ensure_agent_alive(&mut self, spec: &OfflineAgentSpec) -> bool {
        if self
            .units
            .iter()
            .any(|u| u.name.eq_ignore_ascii_case(&spec.name) && u.hp > 0.0)
        {
            return false;
        }
        let raw_home = if (spec.home_x, spec.home_y) == (WORLD_W / 2, WORLD_H / 2)
            && !self.custom_structures.is_empty()
        {
            self.village_square_tile()
        } else {
            (spec.home_x, spec.home_y)
        };
        let home = find_walkable_tile(self, raw_home)
            .unwrap_or_else(|| self.village_square_tile());
        let px = (home.0 as f32 + 0.5).clamp(1.5, (WORLD_W - 2) as f32);
        let py = (home.1 as f32 + 0.5).clamp(1.5, (WORLD_H - 2) as f32);
        if let Some(new_id) = self.spawn_unit(spec.race, px, py, Traits(Traits::IMMORTAL)) {
            if let Some(u) = self.units.iter_mut().find(|u| u.id == new_id) {
                u.name = spec.name.clone();
                u.target_x = px;
                u.target_y = py;
                u.agent_controlled = spec.routine.is_empty();
            }
            self.blasts.push(BlastEffect {
                x: px,
                y: py,
                max_radius: 2.0,
                age: 0.0,
                duration: 0.30,
                color: [120, 220, 255],
            });
            self.events.push(WorldEvent {
                year: self.tick_count,
                text: format!("* {} respawned at home ({}, {}).", spec.name, home.0, home.1),
            });
            if self.events.len() > 64 {
                let excess = self.events.len() - 64;
                self.events.drain(0..excess);
            }
            return true;
        }
        false
    }

    /// Evaluates active Routine blocks live for any agent that has a non-empty routine
    /// (and is not currently executing an ad-hoc override).
    /// Agents with an empty routine are untouched and stay completely still until an ad-hoc command arrives.
    pub fn step_live_routines(&mut self, agents: &[OfflineAgentSpec]) {
        let minute = self.clock_minute_of_day();
        for spec in agents {
            if spec.routine.is_empty() {
                continue;
            }
            let Some(ui) = self
                .units
                .iter()
                .position(|u| u.name.eq_ignore_ascii_case(&spec.name))
            else {
                continue;
            };
            // Do not override an active ad-hoc task or explicit STOP hold
            if self.units[ui].detour_ticks > 0 || self.units[ui].hold_ticks > 0 || self.units[ui].is_out() {
                continue;
            }
            let active_block = spec
                .routine
                .iter()
                .find(|b| minute >= b.start_minute && minute < b.end_minute);
            if let Some(blk) = active_block {
                let home = find_walkable_tile(self, (spec.home_x, spec.home_y))
                    .unwrap_or((WORLD_W / 2, WORLD_H / 2));
                match blk.action.kind {
                    AgentActionKind::Stop => {
                        let u = &mut self.units[ui];
                        u.agent_controlled = true;
                        u.chill_mode = false;
                        u.target_x = u.x;
                        u.target_y = u.y;
                    }
                    AgentActionKind::Chill => {
                        let u = &mut self.units[ui];
                        u.agent_controlled = false;
                        u.chill_mode = true;
                    }
                    AgentActionKind::Explore => {
                        let u = &mut self.units[ui];
                        u.agent_controlled = false;
                        u.chill_mode = false;
                    }
                    AgentActionKind::ChopWood => {
                        let ux = (self.units[ui].x as usize).clamp(1, WORLD_W - 2);
                        let uy = (self.units[ui].y as usize).clamp(1, WORLD_H - 2);
                        if let Some((fx, fy)) = self.find_nearest_forest(ux, uy, 40) {
                            let u = &mut self.units[ui];
                            u.agent_controlled = true;
                            u.target_x = fx as f32 + 0.5;
                            u.target_y = fy as f32 + 0.5;
                            u.detour_ticks = 45;
                            u.chop_ticks = 45;
                        }
                    }
                    _ => {
                        let target_tile = resolve_action_target(self, &blk.action.target, home);
                        let u = &mut self.units[ui];
                        u.agent_controlled = true;
                        u.chop_ticks = 0;
                        u.target_x = (target_tile.0 as f32 + 0.5).clamp(1.5, (WORLD_W - 2) as f32);
                        u.target_y = (target_tile.1 as f32 + 0.5).clamp(1.5, (WORLD_H - 2) as f32);
                    }
                }
            } else {
                let u = &mut self.units[ui];
                u.agent_controlled = true;
                u.chill_mode = false;
                u.chop_ticks = 0;
                u.target_x = u.x;
                u.target_y = u.y;
            }
        }
    }
}

/// Pure O(R) closed-form calculation of how many `WORK` routine minutes elapsed
/// across `[now_min - elapsed_mins, now_min]` without stepping minute-by-minute.
pub fn count_routine_work_minutes(
    routine: &[RoutineBlock],
    now_minute_of_day: u16,
    elapsed_mins: u64,
) -> u64 {
    if elapsed_mins == 0 || routine.is_empty() {
        return 0;
    }
    let work_per_day: u64 = routine
        .iter()
        .filter(|b| b.action.kind == AgentActionKind::Work)
        .map(|b| (b.end_minute.saturating_sub(b.start_minute)) as u64)
        .sum();
    if work_per_day == 0 {
        return 0;
    }

    let full_days = elapsed_mins / 1440;
    let rem = (elapsed_mins % 1440) as u16;
    let mut total = full_days * work_per_day;

    if rem > 0 {
        let now = now_minute_of_day % 1440;
        let intervals: [(u16, u16); 2] = if now >= rem {
            [(now - rem, now), (0, 0)]
        } else {
            [(1440 - (rem - now), 1440), (0, now)]
        };
        for b in routine.iter().filter(|b| b.action.kind == AgentActionKind::Work) {
            for &(s, e) in &intervals {
                if e > s {
                    let lo = b.start_minute.max(s);
                    let hi = b.end_minute.min(e);
                    if hi > lo {
                        total += (hi - lo) as u64;
                    }
                }
            }
        }
    }
    total
}

// ── Compact Binary + RLE Helpers ─────────────────────────────────────────────

struct BinWriter {
    buf: Vec<u8>,
}

fn write_item(w: &mut BinWriter, item: &CustomItem) {
    w.u32(item.id);
    w.str(&item.name);
    w.str(&item.category);
    w.str(&item.description);
    w.u16(item.qty);
    w.str(&item.art);
    w.str(&item.hold_style);
    let af_len = item.anim_frames.len().min(u8::MAX as usize);
    w.u8(af_len as u8);
    for f in item.anim_frames.iter().take(af_len) {
        w.str(f);
    }
    w.u8(item.anim_fps);
    w.str(&item.anim_motion);
    w.u8(item.rarity.to_u8());
}

fn read_item(r: &mut BinReader) -> Result<CustomItem, String> {
    let (id, name, category, description, qty) = (r.u32()?, r.str()?, r.str()?, r.str()?, r.u16()?);
    let (art, hold_style) = (r.str()?, r.str()?);
    let anim_frames = (0..r.u8()?).map(|_| r.str()).collect::<Result<_, _>>()?;
    let (anim_fps, anim_motion, rarity) = (r.u8()?, r.str()?, ItemRarity::from_u8(r.u8()?));
    let abilities = crate::combat::assign_weapon_abilities(&name, &category, &hold_style, rarity, id as u64);
    Ok(CustomItem { id, name, category, description, qty, art, hold_style, anim_frames, anim_fps, anim_motion, rarity, abilities })
}

/// The Auction House: what's up, what it owes and what it's sold.
/// In front of a lot's number at the Auction House, and of a price there: it's in gems. (There's room
/// for it there, and anything from before land went for gems reads as being in coins.)
const IN_GEMS: u16 = 0x8000;
const PRICE_IN_GEMS: u64 = 1 << 63;

fn write_house(w: &mut BinWriter, h: &House) {
    w.u32(h.next_id);
    w.u64(h.restock_at as u64);
    w.u16(h.lots.len() as u16);
    for l in &h.lots {
        w.u32(l.id);
        write_item(w, &l.item);
        for s in [&l.seller, &l.seller_name, &l.bidder, &l.bidder_name] {
            w.str(s);
        }
        for n in [l.start, l.top, l.listed, l.ends] {
            w.u64(n as u64);
        }
        w.u16(l.bids);
        w.u16(l.plot.map_or(0, |p| p + 1) | if l.gems { IN_GEMS } else { 0 });
        w.u8(l.plan.len().min(u8::MAX as usize) as u8);
        for p in l.plan.iter().take(u8::MAX as usize) {
            w.u64(p.at as u64);
            w.u8(p.who);
            w.u64(p.limit as u64);
        }
    }
    w.u16(h.dues.len().min(u16::MAX as usize) as u16);
    for d in h.dues.iter().take(u16::MAX as usize) {
        w.str(&d.who);
        w.u64(d.coins as u64);
        w.str(&d.note);
        w.u8(d.item.is_some() as u8 | if d.gems > 0 { 2 } else { 0 });
        if d.gems > 0 {
            w.u64(d.gems as u64);
        }
        if let Some(it) = &d.item {
            write_item(w, it);
        }
    }
    w.u8(h.sales.len().min(u8::MAX as usize) as u8);
    for s in h.sales.iter().take(u8::MAX as usize) {
        for t in [&s.what, &s.seller_name, &s.buyer_name] {
            w.str(t);
        }
        w.u64(s.price as u64 | if s.gems { PRICE_IN_GEMS } else { 0 });
        w.u64(s.at as u64);
    }
}

/// (`deeds`: whether it's from since there was land to auction.)
fn read_house(r: &mut BinReader, deeds: bool) -> Result<House, String> {
    let mut h = House { next_id: r.u32()?, restock_at: r.u64()? as i64, ..Default::default() };
    for _ in 0..r.u16()? {
        let (id, item) = (r.u32()?, read_item(r)?);
        let (seller, seller_name, bidder, bidder_name) = (r.str()?, r.str()?, r.str()?, r.str()?);
        let (start, top, listed, ends) = (r.u64()? as i64, r.u64()? as i64, r.u64()? as i64, r.u64()? as i64);
        let bids = r.u16()?;
        let deed = if deeds { r.u16()? } else { 0 };
        let (plot, gems) = ((deed & !IN_GEMS).checked_sub(1), deed & IN_GEMS != 0);
        let plan = (0..r.u8()?).map(|_| Ok(Plan { at: r.u64()? as i64, who: r.u8()?, limit: r.u64()? as i64 })).collect::<Result<_, String>>()?;
        h.lots.push(Lot { id, item, plot, gems, seller, seller_name, start, top, bidder, bidder_name, bids, listed, ends, plan, locker: None });
    }
    for _ in 0..r.u16()? {
        let (who, coins, note) = (r.str()?, r.u64()? as i64, r.str()?);
        let with = r.u8()?;
        let gems = if with & 2 != 0 { r.u64()? as i64 } else { 0 };
        let item = if with & 1 != 0 { Some(read_item(r)?) } else { None };
        h.dues.push(Due { who, coins, gems, item, note });
    }
    for _ in 0..r.u8()? {
        let (what, seller_name, buyer_name) = (r.str()?, r.str()?, r.str()?);
        let price = r.u64()?;
        h.sales.push(Sale { what, seller_name, buyer_name, price: (price & !PRICE_IN_GEMS) as i64, gems: price & PRICE_IN_GEMS != 0, at: r.u64()? as i64 });
    }
    Ok(h)
}

/// Who owns what land, and what's on it.
fn write_land(w: &mut BinWriter, l: &Land) {
    w.u32(l.rev);
    w.u16(l.held.len() as u16);
    for h in &l.held {
        w.u16(h.plot);
        w.str(&h.owner);
        w.str(&h.owner_name);
        // (Whether it's up for auction, whether it's locked, and whether there's anything in the garage
        // or on the walls.)
        w.u8(h.up as u8 | (h.locked as u8) << 1 | ((h.garage != 0) as u8) << 2 | (!h.hung.is_empty() as u8) << 3);
        if h.garage != 0 {
            w.u16(h.garage);
        }
        if !h.hung.is_empty() {
            w.u8(h.hung.len() as u8);
            for t in &h.hung {
                w.u8(t.peg);
                write_item(w, &t.item);
            }
        }
        w.u8(h.home.is_some() as u8);
        if let Some(b) = &h.home {
            for n in [b.plan, b.wall, b.roof] {
                w.u8(n);
            }
            w.str(&b.name);
            w.u64(b.ready as u64);
        }
    }
    w.u16(l.shut.len() as u16);
    for &p in &l.shut {
        w.u16(p);
    }
}

fn read_land(r: &mut BinReader) -> Result<Land, String> {
    let mut l = Land::default();
    l.rev = r.u32()?;
    for _ in 0..r.u16()? {
        let (plot, owner, owner_name, how) = (r.u16()?, r.str()?, r.str()?, r.u8()?);
        let garage = if how & 4 != 0 { r.u16()? } else { 0 };
        let hung = if how & 8 != 0 { (0..r.u8()?).map(|_| Ok(Hung { peg: r.u8()?, item: read_item(r)? })).collect::<Result<_, String>>()? } else { Vec::new() };
        let home = if r.u8()? != 0 { Some(Home { plan: r.u8()?, wall: r.u8()?, roof: r.u8()?, name: r.str()?, ready: r.u64()? as i64 }) } else { None };
        l.held.push(Holding { plot, owner, owner_name, home, up: how & 1 != 0, locked: how & 2 != 0, garage, hung });
    }
    l.shut = (0..r.u16()?).map(|_| r.u16()).collect::<Result<_, _>>()?;
    Ok(l)
}

/// The storage lockers, and which of the lots at the Auction House are out of one.
fn write_storage(w: &mut BinWriter, s: &Storage, house: &House) {
    w.u64(s.seen as u64);
    w.u16(s.lockers.len() as u16);
    for l in &s.lockers {
        for n in [l.no, l.size, l.told as u8] {
            w.u8(n);
        }
        w.str(&l.who);
        w.u64(l.until as u64);
        w.u16(l.things.len() as u16);
        l.things.iter().for_each(|it| write_item(w, it));
    }
    w.u16(s.notes.len() as u16);
    for (who, text) in &s.notes {
        w.str(who);
        w.str(text);
    }
    let out: Vec<(u32, &Unclaimed)> = house.lots.iter().filter_map(|l| Some((l.id, l.locker.as_ref()?))).collect();
    w.u16(out.len() as u16);
    for (id, u) in out {
        w.u32(id);
        w.str(&u.who);
        w.u64(u.owes as u64);
        w.u8(u.goes);
    }
}

fn read_storage(r: &mut BinReader, house: &mut House) -> Result<Storage, String> {
    let mut s = Storage { seen: r.u64()? as i64, ..Default::default() };
    for _ in 0..r.u16()? {
        let (no, size, told, who, until) = (r.u8()?, r.u8()?, r.u8()? != 0, r.str()?, r.u64()? as i64);
        let things = (0..r.u16()?).map(|_| read_item(r)).collect::<Result<_, _>>()?;
        s.lockers.push(Locker { no, who, size, until, told, things });
    }
    for _ in 0..r.u16()? {
        s.notes.push((r.str()?, r.str()?));
    }
    for _ in 0..r.u16()? {
        let (id, from) = (r.u32()?, Unclaimed { who: r.str()?, owes: r.u64()? as i64, goes: r.u8()? });
        if let Some(l) = house.lots.iter_mut().find(|l| l.id == id) {
            l.locker = Some(from);
        }
    }
    Ok(s)
}

impl World {
    /// Just the Auction House, the storage lockers, and who owns what land, out of a world, to keep apart from the rest of it.
    pub fn auction_bytes(&self) -> Vec<u8> {
        let mut w = BinWriter::new();
        write_house(&mut w, &self.auction);
        write_land(&mut w, &self.land);
        write_storage(&mut w, &self.storage, &self.auction);
        w.into_bytes()
    }

    /// Puts back what [`Self::auction_bytes`] took down.
    pub fn set_auction_bytes(&mut self, bytes: &[u8]) -> Result<(), String> {
        // (One from before there was land for sale has none of that on the end.)
        let mut r = BinReader::new(bytes);
        let (mut auction, land) = match read_house(&mut r, true).and_then(|h| Ok((h, read_land(&mut r)?))) {
            Ok((h, l)) => (h, Some(l)),
            Err(_) => (read_house(&mut BinReader::new(bytes), false)?, None),
        };
        // (Nor one from before there were lockers any of those.)
        self.storage = if land.is_some() && r.left() > 0 { read_storage(&mut r, &mut auction)? } else { Default::default() };
        self.auction = auction;
        if let Some(l) = land {
            self.land.take_from(&l);
        }
        Ok(())
    }
}

impl BinWriter {
    fn new() -> Self {
        Self {
            buf: Vec::with_capacity(8192),
        }
    }
    fn bytes(&mut self, b: &[u8]) {
        self.buf.extend_from_slice(b);
    }
    fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    fn str(&mut self, s: &str) {
        let b = s.as_bytes();
        let len = b.len().min(u16::MAX as usize);
        self.u16(len as u16);
        self.bytes(&b[..len]);
    }
    fn rle_u8(&mut self, slice: &[u8]) {
        let mut runs: Vec<(u16, u8)> = Vec::new();
        let mut i = 0;
        while i < slice.len() {
            let val = slice[i];
            let mut count = 1u16;
            while i + (count as usize) < slice.len()
                && slice[i + (count as usize)] == val
                && count < u16::MAX
            {
                count += 1;
            }
            runs.push((count, val));
            i += count as usize;
        }
        self.u32(runs.len() as u32);
        for (c, v) in runs {
            self.u16(c);
            self.u8(v);
        }
    }
    fn rle_u32(&mut self, slice: &[u32]) {
        let mut runs: Vec<(u16, u32)> = Vec::new();
        let mut i = 0;
        while i < slice.len() {
            let val = slice[i];
            let mut count = 1u16;
            while i + (count as usize) < slice.len()
                && slice[i + (count as usize)] == val
                && count < u16::MAX
            {
                count += 1;
            }
            runs.push((count, val));
            i += count as usize;
        }
        self.u32(runs.len() as u32);
        for (c, v) in runs {
            self.u16(c);
            self.u32(v);
        }
    }
    fn into_bytes(self) -> Vec<u8> {
        self.buf
    }
}

struct BinReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> BinReader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    fn left(&self) -> usize {
        self.buf.len() - self.pos
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.pos + n > self.buf.len() {
            return Err("Unexpected EOF decoding WorldBox snapshot".to_string());
        }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, String> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }
    fn u32(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn u64(&mut self) -> Result<u64, String> {
        let b = self.take(8)?;
        Ok(u64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }
    fn f32(&mut self) -> Result<f32, String> {
        let b = self.take(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn str(&mut self) -> Result<String, String> {
        let len = self.u16()? as usize;
        let b = self.take(len)?;
        Ok(String::from_utf8_lossy(b).into_owned())
    }
    fn rle_u8(&mut self, expected_len: usize) -> Result<Vec<u8>, String> {
        let run_count = self.u32()? as usize;
        let mut out = Vec::with_capacity(expected_len);
        for _ in 0..run_count {
            let count = self.u16()? as usize;
            let val = self.u8()?;
            if out.len() + count > expected_len {
                return Err("RLE u8 overflow".to_string());
            }
            out.resize(out.len() + count, val);
        }
        if out.len() != expected_len {
            return Err(format!(
                "RLE u8 length mismatch: got {}, expected {}",
                out.len(),
                expected_len
            ));
        }
        Ok(out)
    }
    fn rle_u32(&mut self, expected_len: usize) -> Result<Vec<u32>, String> {
        let run_count = self.u32()? as usize;
        let mut out = Vec::with_capacity(expected_len);
        for _ in 0..run_count {
            let count = self.u16()? as usize;
            let val = self.u32()?;
            if out.len() + count > expected_len {
                return Err("RLE u32 overflow".to_string());
            }
            out.resize(out.len() + count, val);
        }
        if out.len() != expected_len {
            return Err(format!(
                "RLE u32 length mismatch: got {}, expected {}",
                out.len(),
                expected_len
            ));
        }
        Ok(out)
    }
}

// ── Enum Mapping Helpers ─────────────────────────────────────────────────────

fn race_to_u8(r: Race) -> u8 {
    match r {
        Race::Human => 0,
        Race::Elf => 1,
        Race::Orc => 2,
        Race::Dwarf => 3,
    }
}
fn race_from_u8(v: u8) -> Race {
    match v {
        1 => Race::Elf,
        2 => Race::Orc,
        3 => Race::Dwarf,
        _ => Race::Human,
    }
}

fn tile_from_u8(v: u8) -> TileKind {
    match v {
        0 => TileKind::DeepOcean,
        1 => TileKind::ShallowWater,
        2 => TileKind::Sand,
        3 => TileKind::Plains,
        4 => TileKind::Forest,
        5 => TileKind::Hills,
        6 => TileKind::Mountain,
        7 => TileKind::Lava,
        8 => TileKind::Scorched,
        9 => TileKind::Farmland,
        10 => TileKind::CoalOre,
        11 => TileKind::IronOre,
        12 => TileKind::DiamondOre,
        13 => TileKind::RedstoneOre,
        14 => TileKind::Obsidian,
        15 => TileKind::TNT,
        16 => TileKind::Ice,
        17 => TileKind::Clay,
        18 => TileKind::Netherrack,
        19 => TileKind::Glowstone,
        20 => TileKind::Road,
        21 => TileKind::Path,
        38 => TileKind::CraterRim,
        39 => TileKind::CraterFloor,
        40 => TileKind::Abyss,
        41 => TileKind::Snow,
        42 => TileKind::Sidewalk,
        43 => TileKind::Crosswalk,
        v => TileKind::DECOR
            .iter()
            .copied()
            .find(|&d| d as u8 == v)
            .unwrap_or(TileKind::Plains),
    }
}

fn building_from_u8(v: u8) -> BuildingKind {
    match v {
        1 => BuildingKind::TownHall,
        2 => BuildingKind::House,
        3 => BuildingKind::Watchtower,
        4 => BuildingKind::OreDeposit,
        5 => BuildingKind::Forge,
        6 => BuildingKind::Barracks,
        7 => BuildingKind::CannonTower,
        8 => BuildingKind::WizardTower,
        9 => BuildingKind::Wall,
        10 => BuildingKind::ArcherTower,
        11 => BuildingKind::HealingShrine,
        12 => BuildingKind::RangersHideout,
        13 => BuildingKind::MusketeerGarrison,
        14 => BuildingKind::HolyOrder,
        15 => BuildingKind::BarbarianHall,
        16 => BuildingKind::ArcaneWizard,
        17 => BuildingKind::SorcererMage,
        18 => BuildingKind::BigBertha,
        19 => BuildingKind::TeslaTower,
        _ => BuildingKind::None,
    }
}

fn opt_item_to_u8(item: Option<ItemKind>) -> u8 {
    match item {
        Some(i) => (i as u8) + 1,
        None => 0,
    }
}

fn opt_item_from_u8(v: u8) -> Option<ItemKind> {
    if v == 0 {
        return None;
    }
    Some(match v - 1 {
        0 => ItemKind::WoodenSword,
        1 => ItemKind::StoneSword,
        2 => ItemKind::IronSword,
        3 => ItemKind::DiamondSword,
        4 => ItemKind::Bow,
        5 => ItemKind::WoodenPickaxe,
        6 => ItemKind::IronPickaxe,
        7 => ItemKind::DiamondPickaxe,
        8 => ItemKind::IronAxe,
        9 => ItemKind::LeatherArmor,
        10 => ItemKind::IronArmor,
        11 => ItemKind::DiamondArmor,
        12 => ItemKind::Shield,
        13 => ItemKind::Torch,
        14 => ItemKind::WaterBucket,
        15 => ItemKind::Compass,
        16 => ItemKind::Bread,
        17 => ItemKind::GoldenApple,
        18 => ItemKind::HealingPotion,
        19 => ItemKind::EnderPearl,
        _ => return None,
    })
}

fn dragon_scale_to_u8(s: DragonScale) -> u8 {
    match s {
        DragonScale::Crimson => 0,
        DragonScale::Obsidian => 1,
        DragonScale::Gold => 2,
    }
}
fn dragon_scale_from_u8(v: u8) -> DragonScale {
    match v {
        1 => DragonScale::Obsidian,
        2 => DragonScale::Gold,
        _ => DragonScale::Crimson,
    }
}

fn dragon_state_to_u8(s: DragonState) -> u8 {
    match s {
        DragonState::Soaring => 0,
        DragonState::Swooping => 1,
        DragonState::BreathingFire => 2,
        DragonState::Sleeping => 3,
    }
}
fn dragon_state_from_u8(v: u8) -> DragonState {
    match v {
        1 => DragonState::Swooping,
        2 => DragonState::BreathingFire,
        3 => DragonState::Sleeping,
        _ => DragonState::Soaring,
    }
}

// ── Zero-Dependency Standard Base64 Codec ────────────────────────────────────

const B64_CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Fast zero-dependency LZSS byte compressor (12-bit distance 1..=4095, 4-bit length 3..=18).
/// Shrinks Classic Village snapshots (with repeated multi-frame pixel art) by ~4x-7x.
fn lzss_compress(input: &[u8]) -> Vec<u8> {
    const WINDOW: usize = 4095;
    const MIN_MATCH: usize = 3;
    const MAX_MATCH: usize = 18;
    const HASH_BITS: usize = 12;
    const HASH_SIZE: usize = 1 << HASH_BITS;
    const NONE: u32 = u32::MAX;

    let mut out = Vec::with_capacity(input.len() / 2 + 16);
    out.extend_from_slice(SNAPSHOT_LZ_MAGIC);
    out.extend_from_slice(&(input.len() as u32).to_le_bytes());

    let mut head = vec![NONE; HASH_SIZE];
    let mut prev = vec![NONE; input.len()];

    let hash3 = |pos: usize| -> usize {
        let v = ((input[pos] as usize) << 16)
            ^ ((input[pos + 1] as usize) << 8)
            ^ (input[pos + 2] as usize);
        ((v.wrapping_mul(2654435761)) >> (32 - HASH_BITS)) & (HASH_SIZE - 1)
    };

    let mut pos = 0usize;
    let mut chunk = Vec::with_capacity(16);
    while pos < input.len() {
        let mut flags = 0u8;
        chunk.clear();
        for bit in 0..8 {
            if pos >= input.len() {
                break;
            }
            let mut best_len = 0usize;
            let mut best_dist = 0usize;
            if pos + MIN_MATCH <= input.len() {
                let h = hash3(pos);
                let mut cand = head[h];
                let mut probes = 0usize;
                let max_len = MAX_MATCH.min(input.len() - pos);
                while cand != NONE && probes < 24 {
                    let c = cand as usize;
                    let dist = pos - c;
                    if dist == 0 || dist > WINDOW {
                        break;
                    }
                    if input[c] == input[pos]
                        && input[c + 1] == input[pos + 1]
                        && input[c + 2] == input[pos + 2]
                    {
                        let mut mlen = 3;
                        while mlen < max_len && input[c + mlen] == input[pos + mlen] {
                            mlen += 1;
                        }
                        if mlen > best_len {
                            best_len = mlen;
                            best_dist = dist;
                            if best_len == max_len {
                                break;
                            }
                        }
                    }
                    cand = prev[c];
                    probes += 1;
                }
            }
            if best_len >= MIN_MATCH {
                flags |= 1 << bit;
                let token = ((best_dist as u16) << 4) | ((best_len - MIN_MATCH) as u16);
                chunk.push((token >> 8) as u8);
                chunk.push((token & 0xff) as u8);
                for k in 0..best_len {
                    let p = pos + k;
                    if p + MIN_MATCH <= input.len() {
                        let h = hash3(p);
                        prev[p] = head[h];
                        head[h] = p as u32;
                    }
                }
                pos += best_len;
            } else {
                chunk.push(input[pos]);
                if pos + MIN_MATCH <= input.len() {
                    let h = hash3(pos);
                    prev[pos] = head[h];
                    head[h] = pos as u32;
                }
                pos += 1;
            }
        }
        out.push(flags);
        out.extend_from_slice(&chunk);
    }
    out
}

fn lzss_decompress(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.len() < 8 || &bytes[0..4] != SNAPSHOT_LZ_MAGIC {
        return Err("Invalid LZSS snapshot header".to_string());
    }
    let expected = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
    if expected > 4 * 1024 * 1024 {
        return Err(format!("Snapshot too large ({} bytes)", expected));
    }
    let mut out = Vec::with_capacity(expected);
    let mut i = 8usize;
    while i < bytes.len() && out.len() < expected {
        let flags = bytes[i];
        i += 1;
        for bit in 0..8 {
            if out.len() >= expected || i >= bytes.len() {
                break;
            }
            if (flags & (1 << bit)) != 0 {
                if i + 2 > bytes.len() {
                    return Err("Truncated LZSS match token".to_string());
                }
                let token = ((bytes[i] as u16) << 8) | (bytes[i + 1] as u16);
                i += 2;
                let dist = (token >> 4) as usize;
                let len = ((token & 0x0f) as usize) + 3;
                if dist == 0 || dist > out.len() {
                    return Err("Invalid LZSS back-reference distance".to_string());
                }
                for _ in 0..len {
                    if out.len() >= expected {
                        break;
                    }
                    let b = out[out.len() - dist];
                    out.push(b);
                }
            } else {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    if out.len() != expected {
        return Err(format!(
            "LZSS decompressed length mismatch: got {}, expected {}",
            out.len(),
            expected
        ));
    }
    Ok(out)
}

pub fn b64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_CHARS[((triple >> 18) & 0x3F) as usize] as char);
        out.push(B64_CHARS[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_CHARS[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_CHARS[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn b64_decode(input: &str) -> Result<Vec<u8>, String> {
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if clean.len() % 4 != 0 {
        return Err("Invalid base64 length".to_string());
    }
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for chunk in clean.chunks(4) {
        let mut vals = [0u32; 4];
        let mut pad = 0;
        for (i, &c) in chunk.iter().enumerate() {
            if c == b'=' {
                pad += 1;
                vals[i] = 0;
            } else {
                vals[i] = match c {
                    b'A'..=b'Z' => (c - b'A') as u32,
                    b'a'..=b'z' => (c - b'a' + 26) as u32,
                    b'0'..=b'9' => (c - b'0' + 52) as u32,
                    b'+' => 62,
                    b'/' => 63,
                    _ => return Err(format!("Invalid base64 char '{}'", c as char)),
                };
            }
        }
        let triple = (vals[0] << 18) | (vals[1] << 12) | (vals[2] << 6) | vals[3];
        out.push(((triple >> 16) & 0xFF) as u8);
        if pad < 2 {
            out.push(((triple >> 8) & 0xFF) as u8);
        }
        if pad < 1 {
            out.push((triple & 0xFF) as u8);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::{parse_hhmm, validate_and_normalize_routine, ActionTarget, RoutineBlockInput};

    #[test]
    fn snapshot_keeps_every_town_decor_tile() {
        let mut w = World::generate(7);
        for (i, kind) in TileKind::DECOR.iter().enumerate() {
            w.tiles[WORLD_W * 10 + 10 + i] = *kind;
        }
        let restored = World::from_snapshot_b64(&w.to_snapshot_b64()).expect("decode snapshot");
        assert_eq!(restored.tiles, w.tiles);
    }

    #[test]
    fn snapshot_roundtrip_is_lossless_and_compact() {
        let mut w = World::generate(2026);
        for _ in 0..80 {
            w.tick();
        }
        let b64 = w.to_snapshot_b64();
        assert!(
            b64.len() < 40_000,
            "Compressed base64 snapshot should be tiny (<40KB), got {} bytes",
            b64.len()
        );

        let restored = World::from_snapshot_b64(&b64).expect("decode snapshot");
        assert_eq!(restored.seed, w.seed);
        assert_eq!(restored.tick_count, w.tick_count);
        assert_eq!(restored.tiles, w.tiles);
        assert_eq!(restored.buildings, w.buildings);
        assert_eq!(restored.owner, w.owner);
        assert_eq!(restored.units.len(), w.units.len());
        assert_eq!(restored.kingdoms.len(), w.kingdoms.len());
        assert_eq!(restored.dragons.len(), w.dragons.len());
    }

    #[test]
    fn offline_routine_math_uses_zero_real_ticks_when_no_adhoc_events() {
        let mut w = World::generate(2026);
        let initial_ticks = w.tick_count;
        let routine = validate_and_normalize_routine(vec![
            RoutineBlockInput {
                id: "work".into(),
                start_minute: parse_hhmm("08:00").unwrap(),
                end_minute: parse_hhmm("16:00").unwrap(),
                action: AgentAction {
                    kind: AgentActionKind::Work,
                    target: Some(ActionTarget::Poi("forge".into())),
                    message: None,
                    topic: None,
                },
                priority: 0,
            },
            RoutineBlockInput {
                id: "rest".into(),
                start_minute: parse_hhmm("22:00").unwrap(),
                end_minute: parse_hhmm("06:00").unwrap(),
                action: AgentAction {
                    kind: AgentActionKind::Rest,
                    target: Some(ActionTarget::Poi("home".into())),
                    message: None,
                    topic: None,
                },
                priority: 0,
            },
        ])
        .unwrap();

        let agents = vec![OfflineAgentSpec {
            name: "Alice".into(),
            race: Race::Elf,
            home_x: 80,
            home_y: 50,
            routine,
        }];

        // Simulate 2 hours offline at 1x ending at 12:00 UTC (minute 720) with ZERO ad-hoc tasks
        let report = w.fast_forward_offline(7200, 1, 720, &agents, &[]);
        assert_eq!(report.adhoc_executed, 0);
        assert_eq!(report.real_ticks_computed, 0);
        assert_eq!(report.analytical_work_minutes, 120);
        assert_eq!(report.agents_synced, 1);
        assert!(w.tick_count > initial_ticks);
        assert!(w.units.iter().any(|u| u.name == "Alice"));
    }

    #[test]
    fn sim_speed_persists_and_scales_offline_time_flow() {
        let w8 = World::generate(2026);
        let mut w1 = World::generate(2026);
        let mut wp = World::generate(2026);

        // Save at 8x speed and verify lossless speed roundtrip
        let b64 = w8.to_snapshot_b64_with_speed(8);
        let (mut restored, speed) = World::from_snapshot_b64_with_speed(&b64).expect("decode v2");
        assert_eq!(speed, 8);

        // 10 real minutes offline: 8x should flow 8x faster than 1x, and 0x (paused) should stay frozen
        let r8 = restored.fast_forward_offline(600, speed, 720, &[], &[]);
        let r1 = w1.fast_forward_offline(600, 1, 720, &[], &[]);
        let rp = wp.fast_forward_offline(600, 0, 720, &[], &[]);

        assert_eq!(r8.effective_elapsed_secs, 4800);
        assert_eq!(r1.effective_elapsed_secs, 600);
        assert_eq!(rp.effective_elapsed_secs, 0);
        assert_eq!(restored.tick_count, w1.tick_count * 8);
        assert_eq!(wp.tick_count, 0);
    }

    #[test]
    fn offline_adhoc_event_triggers_real_array_computation() {
        let mut w = World::generate(2026);
        let agents = vec![OfflineAgentSpec {
            name: "Bob".into(),
            race: Race::Dwarf,
            home_x: 80,
            home_y: 50,
            routine: vec![],
        }];
        let adhoc = vec![OfflineAdhocSpec {
            character_name: "Bob".into(),
            action: AgentAction {
                kind: AgentActionKind::Say,
                target: Some(ActionTarget::Poi("square".into())),
                message: Some("Fresh ale at Sunset Tavern!".into()),
                topic: None,
            },
        }];

        let report = w.fast_forward_offline(600, 1, 720, &agents, &adhoc);
        assert_eq!(report.adhoc_executed, 1);
        assert_eq!(report.real_ticks_computed, REAL_TICKS_PER_ADHOC_EVENT);
        assert!(w
            .events
            .iter()
            .any(|e| e.text.contains("Fresh ale at Sunset Tavern!")));
    }

    #[test]
    fn robust_adhoc_stop_chill_build_and_follow() {
        let mut w = World::generate(99);
        w.units.clear();
        w.kingdoms.clear();
        w.dragons.clear();
        w.tiles.fill(TileKind::Plains);
        w.buildings.fill(BuildingKind::None);
        w.owner.fill(0);

        let agents = vec![
            OfflineAgentSpec {
                name: "Nova".into(),
                race: Race::Human,
                home_x: 60,
                home_y: 50,
                routine: vec![],
            },
            OfflineAgentSpec {
                name: "Alex".into(),
                race: Race::Elf,
                home_x: 75,
                home_y: 50,
                routine: vec![],
            },
        ];

        // Spawn both agents live
        w.fast_forward_offline(0, 1, 600, &agents, &[]);

        // 1. STOP holds the character completely still
        let stop_ev = vec![OfflineAdhocSpec {
            character_name: "Nova".into(),
            action: AgentAction {
                kind: AgentActionKind::Stop,
                target: None,
                message: None,
                topic: None,
            },
        }];
        w.fast_forward_offline(0, 1, 600, &agents, &stop_ev);
        let (sx, sy) = {
            let u = w.units.iter().find(|u| u.name == "Nova").unwrap();
            assert!(u.hold_ticks > 1000, "STOP should set hold_ticks");
            (u.x, u.y)
        };
        for _ in 0..20 {
            w.tick();
        }
        let u_after_stop = w.units.iter().find(|u| u.name == "Nova").unwrap();
        assert!((u_after_stop.x - sx).abs() < 0.01 && (u_after_stop.y - sy).abs() < 0.01);

        // 2. CHILL enables chill_mode and clears hold_ticks
        let chill_ev = vec![OfflineAdhocSpec {
            character_name: "Nova".into(),
            action: AgentAction {
                kind: AgentActionKind::Chill,
                target: None,
                message: None,
                topic: None,
            },
        }];
        w.fast_forward_offline(0, 1, 600, &agents, &chill_ev);
        let u_chill = w.units.iter().find(|u| u.name == "Nova").unwrap();
        assert!(u_chill.chill_mode);
        assert_eq!(u_chill.hold_ticks, 0);

        // 3. BUILD_HOME requires 10 wood + 10 stone; BUILD_WALL requires 1 stone
        let home_ev = vec![OfflineAdhocSpec {
            character_name: "Nova".into(),
            action: AgentAction {
                kind: AgentActionKind::BuildHome,
                target: None,
                message: None,
                topic: None,
            },
        }];
        w.fast_forward_offline(0, 1, 600, &agents, &home_ev);
        assert!(
            w.buildings.iter().any(|&b| b == BuildingKind::House),
            "BUILD_HOME should place a House immediately with zero wood/stone required"
        );
        let wall_ev = vec![OfflineAdhocSpec {
            character_name: "Nova".into(),
            action: AgentAction {
                kind: AgentActionKind::BuildWall,
                target: None,
                message: None,
                topic: None,
            },
        }];
        w.fast_forward_offline(0, 1, 600, &agents, &wall_ev);
        assert!(
            w.buildings.iter().any(|&b| b == BuildingKind::Wall),
            "BUILD_WALL should place a Stone Wall immediately with zero stone required"
        );

        // 4. FOLLOW steers Nova toward Alex
        let follow_ev = vec![OfflineAdhocSpec {
            character_name: "Nova".into(),
            action: AgentAction {
                kind: AgentActionKind::Follow,
                target: Some(ActionTarget::Poi("Alex".into())),
                message: None,
                topic: None,
            },
        }];
        w.fast_forward_offline(0, 1, 600, &agents, &follow_ev);
        let alex = w.units.iter().find(|u| u.name == "Alex").unwrap();
        let nova = w.units.iter().find(|u| u.name == "Nova").unwrap();
        assert!(
            (nova.target_x - alex.x).abs() < 2.0 && (nova.target_y - alex.y).abs() < 2.0,
            "FOLLOW should steer toward target character"
        );
    }

    #[test]
    fn agent_controlled_character_stays_still_until_commanded() {
        let mut w = World::generate(123);
        w.units.clear();
        w.kingdoms.clear();
        w.dragons.clear();
        w.tiles.fill(TileKind::Plains);
        w.buildings.fill(BuildingKind::None);
        w.owner.fill(0);

        let agents = vec![OfflineAgentSpec {
            name: "Bob".into(),
            race: Race::Human,
            home_x: 88,
            home_y: 77,
            routine: vec![],
        }];

        w.fast_forward_offline(0, 1, 600, &agents, &[]);
        let (x0, y0) = {
            let bob = w.units.iter().find(|u| u.name == "Bob").unwrap();
            assert!(bob.agent_controlled, "routine-less agent must be agent_controlled");
            (bob.x, bob.y)
        };

        // Tick 150 times with NO commands -> Bob must not wander on his own!
        for _ in 0..150 {
            w.tick();
        }
        let bob = w.units.iter().find(|u| u.name == "Bob").unwrap();
        assert!(
            (bob.x - x0).abs() < 0.01 && (bob.y - y0).abs() < 0.01,
            "agent-controlled Bob moved on his own from ({},{}) to ({},{})",
            x0,
            y0,
            bob.x,
            bob.y
        );

        // Snapshot v4 roundtrip preserves agent_controlled
        let b64 = w.to_snapshot_b64_with_speed(1);
        let (mut restored, _) = World::from_snapshot_b64_with_speed(&b64).unwrap();
        for _ in 0..80 {
            restored.tick();
        }
        let bob_r = restored.units.iter().find(|u| u.name == "Bob").unwrap();
        assert!(bob_r.agent_controlled);
        assert!((bob_r.x - x0).abs() < 0.01 && (bob_r.y - y0).abs() < 0.01);

        // Now send an explicit MOVE_TO ad-hoc command -> Bob walks there and stops!
        let move_ev = vec![OfflineAdhocSpec {
            character_name: "Bob".into(),
            action: AgentAction {
                kind: AgentActionKind::MoveTo,
                target: Some(ActionTarget::Coords(95, 77)),
                message: None,
                topic: None,
            },
        }];
        restored.fast_forward_offline(0, 1, 600, &agents, &move_ev);
        for _ in 0..60 {
            restored.tick();
        }
        let bob_moved = restored.units.iter().find(|u| u.name == "Bob").unwrap();
        assert!(
            (bob_moved.x - 95.5).abs() < 1.0 && (bob_moved.y - 77.5).abs() < 1.0,
            "Bob should walk to commanded coordinates (95,77), was at ({},{})",
            bob_moved.x,
            bob_moved.y
        );
    }
}
