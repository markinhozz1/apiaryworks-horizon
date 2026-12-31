//! Autonomous general entities for ApiaryWorks: free-flying bees (`configurable_bee` +
//! all 23 fixed bees) and the thrown `bee_bomb` projectile.
//!
//! # SDK Note (pin `32847fd831fbc510add5a2596e3350a8df2d0790`)
//! `Registrar::entity_part` / `EntitiesRegistrar::attach_entity_part` and
//! `EntityPartState` are gated behind `#[cfg(not(target_arch = "wasm32"))]` in
//! `horizon-mod-vocab/src/parts/entities.rs` (the `GoalRegistrar` surface does not
//! cross the WASM boundary).
//!
//! For the WASM target (`cargo-horizon-mod build --wasm`), autonomous ticking is
//! driven through `Hooks::entity_tick_listened` + `Hooks::entity_tick_post` calling
//! [`tick_entity`]. All `declare_general_entity` calls live exclusively in
//! [`register`] so Horizon never reports duplicate declarations.

use crate::data;
use mod_api::{
    BlockUpdateFlags, EntitySpawn, GeneralEntityCategory, GeneralSavePolicy, LevelRef, Registrar,
    ServerHost, SpawnBody,
};
use productivebees_core::{
    ALL_FIXED_BEES, BeeDef, MOD_ID, MiniRng, NUMBER_OF_BEES_PER_BOMB, find_bee,
    find_block_conversion, find_item_conversion, matches_flower,
};
use std::collections::BTreeMap;
use std::sync::Mutex;

const BEE_WIDTH: f64 = 0.7;
const BEE_HEIGHT: f64 = 0.6;
const BOMB_WIDTH: f64 = 0.3;
const BOMB_HEIGHT: f64 = 0.3;

const POLLINATE_INTERVAL_TICKS: u32 = 40;
const HIVE_SCAN_INTERVAL_TICKS: u32 = 80;
const CONVERSION_INTERVAL_TICKS: u32 = 60;
const MAX_BOMB_TICKS: u32 = 200;
const MAX_TRACKED_ENTITIES: usize = 2048;

#[derive(Clone, Debug)]
struct BeeState {
    age: u32,
    species: String,
    home_hive: Option<[i32; 3]>,
    has_pollen: bool,
    pollinate_cooldown: u32,
    dir_yaw: f32,
    hover_phase: f32,
}

impl BeeState {
    fn new(species: String, seed: u32) -> Self {
        Self {
            age: 0,
            species,
            home_hive: None,
            has_pollen: false,
            pollinate_cooldown: seed % POLLINATE_INTERVAL_TICKS,
            dir_yaw: ((seed % 360) as f32).to_radians(),
            hover_phase: (seed % 628) as f32 * 0.01,
        }
    }
}

#[derive(Clone, Debug)]
struct BombState {
    age: u32,
    species: String,
    last_pos: Option<[f64; 3]>,
}

impl BombState {
    fn new(species: String) -> Self {
        Self {
            age: 0,
            species,
            last_pos: None,
        }
    }
}

#[derive(Default)]
struct EntityRuntime {
    bees: BTreeMap<u32, BeeState>,
    bombs: BTreeMap<u32, BombState>,
    rng: Option<MiniRng>,
}

impl EntityRuntime {
    fn rng(&mut self) -> &mut MiniRng {
        self.rng
            .get_or_insert_with(|| MiniRng::new(0xBEE5_A91A_0000_0042))
    }

    fn trim_if_needed(&mut self) {
        if self.bees.len() > MAX_TRACKED_ENTITIES {
            let remove_count = self.bees.len() - MAX_TRACKED_ENTITIES / 2;
            let keys: Vec<u32> = self.bees.keys().take(remove_count).copied().collect();
            for k in keys {
                self.bees.remove(&k);
            }
        }
        if self.bombs.len() > MAX_TRACKED_ENTITIES / 4 {
            self.bombs.clear();
        }
    }
}

static ENTITY_RUNTIME: Mutex<Option<EntityRuntime>> = Mutex::new(None);

fn with_entities<R>(f: impl FnOnce(&mut EntityRuntime) -> R) -> R {
    let mut guard = ENTITY_RUNTIME.lock().unwrap_or_else(|e| e.into_inner());
    let rt = guard.get_or_insert_with(EntityRuntime::default);
    f(rt)
}

/// Register all general entity types for ApiaryWorks (`configurable_bee`, all 23
/// fixed bees, and `bee_bomb`).
///
/// Call this once from `Hooks::register` in `mod/src/lib.rs`, and remove any
/// duplicate `declare_general_entity` calls there.
pub fn register(registrar: &mut dyn Registrar) {
    let _ = registrar.declare_general_entity(
        "configurable_bee",
        GeneralEntityCategory::Creature,
        BEE_WIDTH,
        BEE_HEIGHT,
        GeneralSavePolicy::Save,
        false,
        8,
        3,
        1,
        &[],
    );
    for bee in ALL_FIXED_BEES {
        let _ = registrar.declare_general_entity(
            bee,
            GeneralEntityCategory::Creature,
            BEE_WIDTH,
            BEE_HEIGHT,
            GeneralSavePolicy::Save,
            false,
            8,
            3,
            1,
            &[],
        );
    }
    let _ = registrar.declare_general_entity(
        "bee_bomb",
        GeneralEntityCategory::Misc,
        BOMB_WIDTH,
        BOMB_HEIGHT,
        GeneralSavePolicy::NoSave,
        false,
        4,
        10,
        1,
        &[],
    );
}

/// Check whether `kind` (e.g. `"apiaryworks:configurable_bee"` or `"apiaryworks:iron_bee"`)
/// is one of our autonomous bee general entities.
pub fn is_bee_entity(kind: &str) -> bool {
    let Some((ns, path)) = kind.split_once(':') else {
        return false;
    };
    ns == MOD_ID && (path == "configurable_bee" || ALL_FIXED_BEES.contains(&path))
}

/// Check whether `kind` is the thrown `bee_bomb` projectile.
pub fn is_bee_bomb(kind: &str) -> bool {
    kind.split_once(':')
        .is_some_and(|(ns, path)| ns == MOD_ID && path == "bee_bomb")
}

/// Extract the short bee species name from a full entity type ID.
pub fn short_bee_species(kind: &str) -> Option<&str> {
    let (ns, path) = kind.split_once(':')?;
    if ns != MOD_ID {
        return None;
    }
    if path == "configurable_bee" || ALL_FIXED_BEES.contains(&path) {
        Some(path)
    } else {
        None
    }
}

/// Associate an explicit species (e.g. for a newly spawned `configurable_bee`)
/// with a tracked entity ID.
pub fn set_entity_species(entity_id: u32, species: &str) {
    let short = species.rsplit(':').next().unwrap_or(species);
    with_entities(|rt| {
        if let Some(bee) = rt.bees.get_mut(&entity_id) {
            bee.species = short.to_string();
        } else {
            rt.bees
                .insert(entity_id, BeeState::new(short.to_string(), entity_id));
        }
    });
}

/// Associate an explicit bee species to spawn when a tracked `bee_bomb` impacts.
pub fn set_bomb_species(entity_id: u32, species: &str) {
    let short = species.rsplit(':').next().unwrap_or(species);
    with_entities(|rt| {
        if let Some(bomb) = rt.bombs.get_mut(&entity_id) {
            bomb.species = short.to_string();
        } else {
            rt.bombs
                .insert(entity_id, BombState::new(short.to_string()));
        }
    });
}

/// Main server-side tick entry point for ApiaryWorks general entities.
///
/// Invoke from `Hooks::entity_tick_post` in `mod/src/lib.rs` (with
/// `Hooks::entity_tick_listened` setting `*listened = true`).
pub fn tick_entity(host: &mut dyn ServerHost, dimension: &str, kind: &str, entity_id: u32) {
    if is_bee_entity(kind) {
        tick_bee(host, dimension, kind, entity_id);
    } else if is_bee_bomb(kind) {
        tick_bee_bomb(host, dimension, entity_id);
    }
}

/// Remove cached runtime state when an entity leaves or is discarded.
pub fn remove_entity(entity_id: u32) {
    with_entities(|rt| {
        rt.bees.remove(&entity_id);
        rt.bombs.remove(&entity_id);
    });
}

/// Spawn a bee entity (fixed or `configurable_bee`) at `pos` in `level`.
pub fn spawn_bee(
    host: &mut dyn ServerHost,
    level: LevelRef,
    species: &str,
    pos: [f64; 3],
) -> Option<u32> {
    let short = species.rsplit(':').next().unwrap_or(species);
    let eid = if ALL_FIXED_BEES.contains(&short) {
        format!("{MOD_ID}:{short}")
    } else {
        format!("{MOD_ID}:configurable_bee")
    };
    let entity = level.spawn_entity(host, &eid, pos, &EntitySpawn::new(SpawnBody::General))?;
    let id = entity.id();
    set_entity_species(id, short);
    Some(id)
}

/// Spawn a `bee_bomb` projectile entity at `pos` carrying `species`.
pub fn spawn_bee_bomb(
    host: &mut dyn ServerHost,
    level: LevelRef,
    species: &str,
    pos: [f64; 3],
) -> Option<u32> {
    let eid = format!("{MOD_ID}:bee_bomb");
    let entity = level.spawn_entity(host, &eid, pos, &EntitySpawn::new(SpawnBody::General))?;
    let id = entity.id();
    set_bomb_species(id, species);
    Some(id)
}

fn is_hive_block_id(id: &str) -> bool {
    let s = id.rsplit(':').next().unwrap_or(id);
    (s.starts_with("advanced_") && s.ends_with("_beehive"))
        || s == "dragon_egg_hive"
        || s == "bamboo_hive"
}

fn is_generic_flower_id(id: &str) -> bool {
    matches!(
        id,
        "minecraft:dandelion"
            | "minecraft:poppy"
            | "minecraft:blue_orchid"
            | "minecraft:allium"
            | "minecraft:azure_bluet"
            | "minecraft:red_tulip"
            | "minecraft:orange_tulip"
            | "minecraft:white_tulip"
            | "minecraft:pink_tulip"
            | "minecraft:oxeye_daisy"
            | "minecraft:cornflower"
            | "minecraft:lily_of_the_valley"
            | "minecraft:wither_rose"
            | "minecraft:sunflower"
            | "minecraft:lilac"
            | "minecraft:rose_bush"
            | "minecraft:peony"
            | "minecraft:torchflower"
            | "minecraft:pitcher_plant"
            | "minecraft:pink_petals"
            | "minecraft:spore_blossom"
            | "minecraft:flowering_azalea"
            | "minecraft:flowering_azalea_leaves"
    )
}

fn tick_bee(host: &mut dyn ServerHost, dimension: &str, kind: &str, entity_id: u32) {
    let Some(entity) = host.entity(entity_id) else {
        remove_entity(entity_id);
        return;
    };
    let Some(pos) = entity.position(host) else {
        return;
    };
    let Some(level) = host.level(dimension) else {
        return;
    };
    let block_pos = [
        pos[0].floor() as i32,
        pos[1].floor() as i32,
        pos[2].floor() as i32,
    ];

    // Ensure bees hover freely without gravity pulling them down.
    if entity.no_gravity(host) == Some(false) {
        let _ = entity.set_no_gravity(host, true);
    }

    let default_species = short_bee_species(kind).unwrap_or("configurable_bee");
    let (age, species, home_hive, has_pollen, should_pollinate, should_scan_hive, should_convert, dir_yaw, hover_phase, rand_val) =
        with_entities(|rt| {
            rt.trim_if_needed();
            let rng = rt.rng().next_u64();
            let state = rt
                .bees
                .entry(entity_id)
                .or_insert_with(|| BeeState::new(default_species.to_string(), entity_id));
            state.age = state.age.wrapping_add(1);
            state.hover_phase += 0.14;
            if state.hover_phase > std::f32::consts::TAU {
                state.hover_phase -= std::f32::consts::TAU;
            }
            if state.pollinate_cooldown > 0 {
                state.pollinate_cooldown -= 1;
            }
            // Gentle random heading adjustment every ~20 ticks
            if state.age % 20 == 0 {
                let delta_deg = ((rng % 91) as f32) - 45.0;
                state.dir_yaw += delta_deg.to_radians();
            }
            (
                state.age,
                state.species.clone(),
                state.home_hive,
                state.has_pollen,
                state.pollinate_cooldown == 0 && !state.has_pollen,
                state.home_hive.is_none() || state.age % HIVE_SCAN_INTERVAL_TICKS == 0,
                state.age % CONVERSION_INTERVAL_TICKS == 0,
                state.dir_yaw,
                state.hover_phase,
                rng,
            )
        });

    let bee_def = find_bee(&species);

    // Special trait: fireproof bees extinguish themselves immediately.
    if bee_def.is_some_and(|d| d.has_flag(BeeDef::FLAG_FIREPROOF)) {
        if entity.fire_ticks(host).is_some_and(|t| t > 0) {
            let _ = entity.extinguish_fire(host);
        }
    }

    // Special trait: waterproof bees buoy upward out of water; others avoid staying submerged.
    let in_fluid = level
        .fluid_height(host, block_pos)
        .is_some_and(|h| h > 0.0);
    let fluid_lift = if in_fluid {
        if bee_def.is_some_and(|d| d.has_flag(BeeDef::FLAG_WATERPROOF)) {
            0.03
        } else {
            0.06
        }
    } else {
        0.0
    };

    // Special trait: teleporting bees occasionally blink a short distance to keep exploring.
    if bee_def.is_some_and(|d| d.has_flag(BeeDef::FLAG_TELEPORTING))
        && age % 200 == 0
        && (rand_val & 0x3) == 0
    {
        let tx = (((rand_val >> 8) % 9) as f64) - 4.0;
        let ty = (((rand_val >> 16) % 3) as f64) - 1.0;
        let tz = (((rand_val >> 24) % 9) as f64) - 4.0;
        let target = [pos[0] + tx, pos[1] + ty, pos[2] + tz];
        let tbp = [
            target[0].floor() as i32,
            target[1].floor() as i32,
            target[2].floor() as i32,
        ];
        if level
            .block(host, tbp)
            .is_some_and(|bk| bk.id(host) == "minecraft:air")
        {
            let _ = entity.teleport_to(host, target, None);
        }
    }

    // Periodic hive scan: locate nearest `advanced_*_beehive`, `dragon_egg_hive`, or `bamboo_hive`.
    let mut active_home = home_hive;
    if should_scan_hive {
        active_home = scan_nearby_hive(host, level, block_pos);
        with_entities(|rt| {
            if let Some(st) = rt.bees.get_mut(&entity_id) {
                st.home_hive = active_home;
            }
        });
    }

    // Periodic flower pollination check.
    if should_pollinate {
        if let Some(_flower_pos) = scan_nearby_flower(host, level, block_pos, bee_def) {
            with_entities(|rt| {
                if let Some(st) = rt.bees.get_mut(&entity_id) {
                    st.has_pollen = true;
                    st.pollinate_cooldown = POLLINATE_INTERVAL_TICKS * 3;
                }
            });
        } else {
            with_entities(|rt| {
                if let Some(st) = rt.bees.get_mut(&entity_id) {
                    st.pollinate_cooldown = POLLINATE_INTERVAL_TICKS;
                }
            });
        }
    }

    // Periodic block & item conversion checks via `productivebees_core`.
    if should_convert {
        try_block_conversion(host, level, block_pos, &species, rand_val);
        try_item_conversion(host, level, pos, &species, rand_val);
    }

    // Compute lightweight flight steering: home toward hive when carrying pollen, else wander.
    let speed = if bee_def.is_some_and(|d| d.has_flag(BeeDef::FLAG_DRACONIC)) {
        0.055
    } else if bee_def.is_some_and(|d| d.has_flag(BeeDef::FLAG_WITHERED)) {
        0.035
    } else {
        0.045
    };

    let (mut dx, mut dy, mut dz) = if has_pollen {
        if let Some(hive) = active_home {
            let hx = hive[0] as f64 + 0.5 - pos[0];
            let hy = hive[1] as f64 + 0.6 - pos[1];
            let hz = hive[2] as f64 + 0.5 - pos[2];
            let dist_sq = hx * hx + hy * hy + hz * hz;
            if dist_sq <= 2.25 {
                // Reached home hive — deposit pollen cycle resets.
                with_entities(|rt| {
                    if let Some(st) = rt.bees.get_mut(&entity_id) {
                        st.has_pollen = false;
                        st.pollinate_cooldown = POLLINATE_INTERVAL_TICKS * 2;
                    }
                });
                (0.0, 0.0, 0.0)
            } else {
                let inv = speed / dist_sq.sqrt();
                (hx * inv, hy * inv, hz * inv)
            }
        } else {
            (
                (dir_yaw.cos() as f64) * speed,
                0.0,
                (dir_yaw.sin() as f64) * speed,
            )
        }
    } else {
        (
            (dir_yaw.cos() as f64) * speed,
            0.0,
            (dir_yaw.sin() as f64) * speed,
        )
    };

    // Sinusoidal hover bobbing + gentle draconic lift / fluid buoyancy.
    dy += (hover_phase.sin() as f64) * 0.018 + fluid_lift;
    if bee_def.is_some_and(|d| d.has_flag(BeeDef::FLAG_DRACONIC)) && !has_pollen {
        dy += 0.004;
    }

    // Simple obstacle avoidance: bounce horizontally if the block immediately ahead is solid.
    let ahead = [
        (pos[0] + dx * 8.0).floor() as i32,
        block_pos[1],
        (pos[2] + dz * 8.0).floor() as i32,
    ];
    if ahead != block_pos {
        if let Some(bk) = level.block(host, ahead) {
            if bk.id(host) != "minecraft:air" {
                dx = -dx;
                dz = -dz;
                with_entities(|rt| {
                    if let Some(st) = rt.bees.get_mut(&entity_id) {
                        st.dir_yaw += std::f32::consts::PI;
                    }
                });
            }
        }
    }

    let _ = entity.move_self(host, [dx, dy, dz]);
    let yaw_deg = (-dx.atan2(dz)).to_degrees() as f32;
    let pitch_deg = (-dy.clamp(-0.2, 0.2) * 40.0) as f32;
    let _ = entity.set_rotation(host, yaw_deg, pitch_deg);
}

fn scan_nearby_hive(host: &dyn ServerHost, level: LevelRef, origin: [i32; 3]) -> Option<[i32; 3]> {
    let radius = 6i32;
    let mut best: Option<([i32; 3], i32)> = None;
    for dy in -2..=2 {
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                // Sparse sample to keep per-tick scanning cheap
                if (dx.abs() + dz.abs()) > radius + 2 {
                    continue;
                }
                let p = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                if let Some(bk) = level.block(host, p) {
                    if is_hive_block_id(&bk.id(host)) {
                        let d2 = dx * dx + dy * dy + dz * dz;
                        if best.is_none_or(|(_, bd)| d2 < bd) {
                            best = Some((p, d2));
                        }
                    }
                }
            }
        }
    }
    best.map(|(p, _)| p)
}

fn scan_nearby_flower(
    host: &dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
    bee_def: Option<&'static BeeDef>,
) -> Option<[i32; 3]> {
    for dy in -2..=1 {
        for dx in -2..=2 {
            for dz in -2..=2 {
                let p = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                let Some(bk) = level.block(host, p) else {
                    continue;
                };
                let id = bk.id(host);
                if id == "minecraft:air" {
                    continue;
                }
                let matched = match bee_def {
                    Some(def) => matches_flower(def, &id),
                    None => is_generic_flower_id(&id),
                };
                if matched {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn try_block_conversion(
    host: &mut dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
    species: &str,
    rand_val: u64,
) {
    let roll = ((rand_val % 10_000) as f32) / 10_000.0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            for dz in -1..=1 {
                let p = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                let Some(bk) = level.block(host, p) else {
                    continue;
                };
                let id = bk.id(host);
                if id == "minecraft:air" {
                    continue;
                }
                if let Some(recipe) = find_block_conversion(species, &id) {
                    if roll <= recipe.chance {
                        if let Some(target_key) = host.block_key(recipe.to_block) {
                            if let Some(target_state) = host.block_state_default(target_key) {
                                let _ = level.set_block(
                                    host,
                                    p,
                                    target_state,
                                    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
                                );
                                return;
                            }
                        }
                    }
                }
            }
        }
    }
}

fn try_item_conversion(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [f64; 3],
    species: &str,
    rand_val: u64,
) {
    let min = [pos[0] - 2.0, pos[1] - 2.0, pos[2] - 2.0];
    let max = [pos[0] + 2.0, pos[1] + 2.0, pos[2] + 2.0];
    let Some(nearby) = level.entities_in(host, min, max) else {
        return;
    };
    let roll = (((rand_val >> 12) % 10_000) as f32) / 10_000.0;
    for e in nearby {
        let Some(item_ent) = host.item_entity(e) else {
            continue;
        };
        let Some(stack) = item_ent.stack(host) else {
            continue;
        };
        let item_id = stack.item().id(host);
        if let Some(recipe) = find_item_conversion(species, &item_id) {
            if roll <= recipe.chance {
                let count = stack.count().max(1);
                if let Some(converted) = data::make_stack(host, recipe.to_item, count) {
                    let _ = item_ent.set_stack(host, converted);
                    return;
                }
            }
        }
    }
}

fn tick_bee_bomb(host: &mut dyn ServerHost, dimension: &str, entity_id: u32) {
    let Some(entity) = host.entity(entity_id) else {
        remove_entity(entity_id);
        return;
    };
    let Some(pos) = entity.position(host) else {
        return;
    };
    let Some(level) = host.level(dimension) else {
        return;
    };

    let (age, species, stalled) = with_entities(|rt| {
        let st = rt
            .bombs
            .entry(entity_id)
            .or_insert_with(|| BombState::new("configurable_bee".to_string()));
        st.age = st.age.wrapping_add(1);
        let stalled = st.last_pos.is_some_and(|prev| {
            let dx = pos[0] - prev[0];
            let dy = pos[1] - prev[1];
            let dz = pos[2] - prev[2];
            dx * dx + dy * dy + dz * dz < 1e-6 && st.age > 2
        });
        st.last_pos = Some(pos);
        (st.age, st.species.clone(), stalled)
    });

    let on_ground = entity.on_ground(host).unwrap_or(false);
    let below = [
        pos[0].floor() as i32,
        (pos[1] - 0.2).floor() as i32,
        pos[2].floor() as i32,
    ];
    let hit_block = level
        .block(host, below)
        .is_some_and(|bk| bk.id(host) != "minecraft:air");

    if on_ground || hit_block || stalled || age >= MAX_BOMB_TICKS {
        let count = NUMBER_OF_BEES_PER_BOMB.max(1);
        for i in 0..count {
            let angle = (i as f64) * (std::f64::consts::TAU / count as f64);
            let spawn_pos = [
                pos[0] + angle.cos() * 0.4,
                pos[1] + 0.5,
                pos[2] + angle.sin() * 0.4,
            ];
            let _ = spawn_bee(host, level, &species, spawn_pos);
        }
        let _ = entity.discard(host);
        remove_entity(entity_id);
    }
}
