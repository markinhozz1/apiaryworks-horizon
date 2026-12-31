//! Horizon WASM implementation of ApiaryWorks (`apiaryworks`).
//!
//! Full-scope port derived from `productivebees-1.21.1-13.13.0.jar` and embedded
//! `productivelib-1.21.1-0.2.0.jar`:
//! - 88 blocks (11 vanilla wood advanced beehives, 11 expansion boxes, 26 solitary/special nests,
//!   12 machines, 28 utility/decorative blocks including 16 dyed petrified honey variants).
//! - 49 core items + 17 upgrades (`upgrade_base` + all 16 upgrades, self-contained under `apiaryworks:`).
//! - 432 configurable bee definitions (59 active by default: vanilla + workspace mods) + 23 fixed bees.
//! - 430 hive produce recipes, 306 centrifuge recipes, 107 breeding recipes, 131 bee conversions,
//!   26 block conversions, 8 item conversions, 7 bottler recipes, 35 spawning recipes, 5 fishing entries.
//! - Custom 104-slot Gene Indexer GUI + in-game Bee Catalog Guide via `host.mod_screen_open`.
//! - Full genetics (`attribute;value;purity`), upgrades, FE power distribution, honey fluid tanks,
//!   and persistent save state via `host.world_data_files()`.

mod data;
mod entities;
mod gui;
mod machines;
mod worldgen;

use data::{
    make_filled_cage, make_gene_item, make_stack, read_bee_genes, read_bee_type, read_gene_group,
};
use gui::{CustomScreen, draw_custom_screen, draw_machine_overlay, gene_indexer_layout};
use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    ClientHost, ClientTickPostEvent, Command, CommandArgumentValue, ConfigPath, EntitySpawn,
    EntityTickListenedEvent, EntityTickPostEvent, Flow, Hooks, Host, HostSide, InteractionResult,
    ItemStack, MenuContainer, MenuPart, MenuSlotRulesEvent, ModContainer,
    PlayerDestroyedBlockEvent, RegisterCommandsEvent, Registrar, RegistrationContext,
    RunModCommandEvent, Screen, ScreenDrawEvent, ScreenEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent, ServerHost, ServerStoppingEvent,
    ServerTickEvent, ServerTickPhase, SpawnBody, Text, UseItemOnBlockEvent, UseWithoutItemEvent,
    WorldLifecycleEvent, WorldPhase,
};
use productivebees_core::{
    ALL_FIXED_BEES, BOTTLER_FLUID_CAPACITY, BOTTLER_INV_SLOTS, BREEDING_CHAMBER_INV_SLOTS,
    BREEDING_CHAMBER_UPG_SLOTS, BeeGenes, CATCHER_INV_SLOTS, CATCHER_UPG_SLOTS,
    CENTRIFUGE_FLUID_CAPACITY, CENTRIFUGE_INV_SLOTS, CENTRIFUGE_UPG_SLOTS, CONFIGURABLE_BEES,
    CRYO_STASIS_SLOTS, EnergyFluidState, FEEDER_SLOTS, GENE_INDEXER_SLOTS, GeneAttribute,
    GeneGroup, HONEY_BLOCK_MB, HONEY_GENERATOR_ENERGY_CAPACITY, HONEY_GENERATOR_FLUID_CAPACITY,
    HONEY_GENERATOR_INV_SLOTS, HONEY_GENERATOR_UPG_SLOTS, HIVE_INV_SLOTS, HIVE_UPG_SLOTS,
    INCUBATOR_INV_SLOTS, INCUBATOR_UPG_SLOTS, JAR_SLOTS, MOD_ID, MOD_VERSION, MiniRng,
    NEST_BLOCKS, NEST_LOCATOR_DISTANCE, NEST_SPAWN_COOLDOWN, PersistedState, SolitaryNestState,
    StoredBee, UPGRADE_ITEMS, VANILLA_WOODS, find_bee, find_hive_produce, find_spawning_recipe,
    gene_indexer_step, is_upgrade_item,
};
use std::collections::{BTreeMap, VecDeque};
use std::sync::Mutex;

const STATE_FILE: &str = "apiaryworks_state.tsv";

#[derive(Default)]
struct Runtime {
    loaded: bool,
    dirty: bool,
    state: PersistedState,
    rng: Option<MiniRng>,
    tick_count: u64,
    hive_ui: BTreeMap<[i32; 3], (i32, usize, usize, bool)>, // pct, bees, max, expanded
    machine_ui: BTreeMap<[i32; 3], (i32, i32, i32)>,        // progress%, honey%, energy%
    gene_merged: BTreeMap<[i32; 3], u32>,
}

impl Runtime {
    fn rng(&mut self) -> &mut MiniRng {
        self.rng.get_or_insert_with(|| MiniRng::new(0xBEE5_1313_0000_0001))
    }
}

static RUNTIME: Mutex<Option<Runtime>> = Mutex::new(None);

#[derive(Default)]
struct UiState {
    open_screen: Option<CustomScreen>,
    open_requested: bool,
    close_requested: bool,
    screen_active: bool,
    last_gui_size: [f32; 2],
    pending_extract: VecDeque<(u128, [i32; 3], usize)>,
}

static UI: Mutex<Option<UiState>> = Mutex::new(None);

fn with_rt<R>(f: impl FnOnce(&mut Runtime) -> R) -> R {
    let mut guard = RUNTIME.lock().unwrap_or_else(|e| e.into_inner());
    let rt = guard.get_or_insert_with(Runtime::default);
    f(rt)
}

fn with_ui<R>(f: impl FnOnce(&mut UiState) -> R) -> R {
    let mut guard = UI.lock().unwrap_or_else(|e| e.into_inner());
    let ui = guard.get_or_insert_with(UiState::default);
    f(ui)
}

fn ensure_loaded(host: &mut dyn ServerHost) {
    if with_rt(|rt| rt.loaded) {
        return;
    }
    let decoded = ConfigPath::new(STATE_FILE)
        .ok()
        .and_then(|p| host.world_data_files().read(&p).ok())
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .map(|s| PersistedState::decode(&s))
        .unwrap_or_default();
    with_rt(|rt| {
        rt.state = decoded;
        rt.loaded = true;
    });
}

fn flush_state(host: &mut dyn ServerHost) {
    let payload = with_rt(|rt| {
        if !rt.loaded || !rt.dirty {
            return None;
        }
        rt.dirty = false;
        Some(rt.state.encode())
    });
    if let Some(raw) = payload {
        if let Ok(path) = ConfigPath::new(STATE_FILE) {
            let _ = host.world_data_files().write(&path, raw.as_bytes());
        }
    }
}

fn is_hive_block(id: &str) -> bool {
    let s = id.rsplit(':').next().unwrap_or(id);
    (s.starts_with("advanced_") && s.ends_with("_beehive"))
        || s == "dragon_egg_hive"
        || s == "bamboo_hive"
}

fn is_expansion_box(id: &str) -> bool {
    id.rsplit(':').next().unwrap_or(id).starts_with("expansion_box_")
}

fn is_nest_block(id: &str) -> bool {
    let s = id.rsplit(':').next().unwrap_or(id);
    NEST_BLOCKS.contains(&s)
}

fn is_centrifuge_block(id: &str) -> bool {
    matches!(
        id.rsplit(':').next().unwrap_or(id),
        "centrifuge" | "powered_centrifuge" | "heated_centrifuge"
    )
}

fn block_ids_hives() -> Vec<String> {
    let mut out: Vec<String> = VANILLA_WOODS
        .iter()
        .map(|w| format!("advanced_{w}_beehive"))
        .collect();
    out.push("dragon_egg_hive".into());
    out.push("bamboo_hive".into());
    out
}

fn make_std_container(inv_slots: usize, upg_slots: usize, menu_id: &str) -> ModContainer {
    let io: Vec<usize> = (0..inv_slots).collect();
    ModContainer {
        slots: inv_slots + upg_slots,
        faces: std::array::from_fn(|_| io.clone()),
        inputs: io.clone(),
        outputs: io,
        menu: Some(menu_id.to_string()),
    }
}

#[derive(Default)]
struct Mod;
struct HiveBe;
struct CentrifugeBe;
struct PoweredCentrifugeBe;
struct HeatedCentrifugeBe;
struct BottlerBe;
struct BreedingChamberBe;
struct IncubatorBe;
struct CatcherBe;
struct HoneyGeneratorBe;
struct FeederBe;
struct CryoStasisBe;
struct JarBe;
struct PbMenu;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let hive_ids = block_ids_hives();
        let hive_refs: Vec<&str> = hive_ids.iter().map(String::as_str).collect();
        let hk = registrar
            .block_entity_type("advanced_beehive")
            .blocks(&hive_refs)
            .build();
        let _ = registrar.block_entity_part(&hk, HiveBe);
        for h in &hive_ids {
            let full = format!("{MOD_ID}:{h}");
            let bk = registrar.block_key(&full);
            registrar.block_container(
                &bk,
                make_std_container(HIVE_INV_SLOTS, HIVE_UPG_SLOTS, &format!("{MOD_ID}:advanced_beehive")),
            );
        }
        registrar.menu_part(&format!("{MOD_ID}:advanced_beehive"), PbMenu);

        // Register all machine BlockEntities (never call block_part alongside block_entity_part!)
        let machines: &[(&str, usize, usize)] = &[
            ("centrifuge", CENTRIFUGE_INV_SLOTS, CENTRIFUGE_UPG_SLOTS),
            ("powered_centrifuge", CENTRIFUGE_INV_SLOTS, CENTRIFUGE_UPG_SLOTS),
            ("heated_centrifuge", CENTRIFUGE_INV_SLOTS, CENTRIFUGE_UPG_SLOTS),
            ("bottler", BOTTLER_INV_SLOTS, 0),
            ("breeding_chamber", BREEDING_CHAMBER_INV_SLOTS, BREEDING_CHAMBER_UPG_SLOTS),
            ("incubator", INCUBATOR_INV_SLOTS, INCUBATOR_UPG_SLOTS),
            ("catcher", CATCHER_INV_SLOTS, CATCHER_UPG_SLOTS),
            ("honey_generator", HONEY_GENERATOR_INV_SLOTS, HONEY_GENERATOR_UPG_SLOTS),
            ("feeder", FEEDER_SLOTS, 0),
            ("cryo_stasis", CRYO_STASIS_SLOTS, 0),
            ("jar_oak", JAR_SLOTS, 0),
        ];

        for &(name, inv, upg) in machines {
            let full = format!("{MOD_ID}:{name}");
            let kind = registrar.block_entity_type(name).blocks(&[name]).build();
            match name {
                "centrifuge" => {
                    let _ = registrar.block_entity_part(&kind, CentrifugeBe);
                }
                "powered_centrifuge" => {
                    let _ = registrar.block_entity_part(&kind, PoweredCentrifugeBe);
                }
                "heated_centrifuge" => {
                    let _ = registrar.block_entity_part(&kind, HeatedCentrifugeBe);
                }
                "bottler" => {
                    let _ = registrar.block_entity_part(&kind, BottlerBe);
                }
                "breeding_chamber" => {
                    let _ = registrar.block_entity_part(&kind, BreedingChamberBe);
                }
                "incubator" => {
                    let _ = registrar.block_entity_part(&kind, IncubatorBe);
                }
                "catcher" => {
                    let _ = registrar.block_entity_part(&kind, CatcherBe);
                }
                "honey_generator" => {
                    let _ = registrar.block_entity_part(&kind, HoneyGeneratorBe);
                }
                "feeder" => {
                    let _ = registrar.block_entity_part(&kind, FeederBe);
                }
                "cryo_stasis" => {
                    let _ = registrar.block_entity_part(&kind, CryoStasisBe);
                }
                "jar_oak" => {
                    let _ = registrar.block_entity_part(&kind, JarBe);
                }
                _ => {}
            }
            let bk = registrar.block_key(&full);
            registrar.block_container(&bk, make_std_container(inv, upg, &full));
            registrar.menu_part(&full, PbMenu);
        }

        // Declare GeneralEntity types for bees & bee bomb projectile and worldgen nest features
        entities::register(registrar);
        worldgen::register(registrar);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(
            event.phase,
            ServerTickPhase::ServerTickEnd {
                world_running: true
            }
        ) {
            return;
        }
        ensure_loaded(host);

        // Process deferred Gene Indexer extraction clicks from custom fullscreen screen
        let extracts: Vec<(u128, [i32; 3], usize)> = with_ui(|ui| ui.pending_extract.drain(..).collect());
        for (player_id, pos, slot) in extracts {
            let extracted = with_rt(|rt| {
                let bank = rt.state.gene_indexers.get_mut(&pos)?;
                let item = bank.get_mut(slot)?.take()?;
                rt.dirty = true;
                Some(item)
            });
            if let Some(gg) = extracted {
                if let (Some(player), Some(stack)) = (host.player(player_id), make_gene_item(host, &gg, 1)) {
                    let _ = player.give_stack(host, stack);
                }
            }
        }

        // Periodic Gene Indexer auto-combining + FE distribution + Solitary nest cooldown ticks + flush
        let tick = with_rt(|rt| {
            rt.tick_count = rt.tick_count.wrapping_add(1);
            rt.tick_count
        });

        if tick % 20 == 0 {
            with_rt(|rt| {
                // Auto-merge compatible genes in every Gene Indexer
                let gi_keys: Vec<[i32; 3]> = rt.state.gene_indexers.keys().copied().collect();
                for pos in gi_keys {
                    if let Some(slots) = rt.state.gene_indexers.get_mut(&pos) {
                        if let Some((dst, src, merged)) = gene_indexer_step(slots) {
                            slots[dst] = Some(merged);
                            slots[src] = None;
                            *rt.gene_merged.entry(pos).or_insert(0) += 1;
                            rt.dirty = true;
                        }
                    }
                }
                // Tick solitary nest cooldowns
                for nest in rt.state.nests.values_mut() {
                    if nest.step(20) {
                        rt.dirty = true;
                    }
                }
                // Distribute FE from machines with excess > 10000 max (Honey Generators) to neighbors
                let sources: Vec<([i32; 3], u32)> = rt
                    .state
                    .machines
                    .iter()
                    .filter(|(_, m)| m.max_energy == HONEY_GENERATOR_ENERGY_CAPACITY && m.energy > 0)
                    .map(|(p, m)| (*p, m.energy.min(400)))
                    .collect();
                for (src_pos, avail) in sources {
                    let mut moved = 0u32;
                    for d in [
                        [1, 0, 0],
                        [-1, 0, 0],
                        [0, 1, 0],
                        [0, -1, 0],
                        [0, 0, 1],
                        [0, 0, -1],
                    ] {
                        if moved >= avail {
                            break;
                        }
                        let nb = [src_pos[0] + d[0], src_pos[1] + d[1], src_pos[2] + d[2]];
                        if let Some(target) = rt.state.machines.get_mut(&nb) {
                            if target.max_energy > 0 && target.max_energy < HONEY_GENERATOR_ENERGY_CAPACITY {
                                let acc = target.receive_energy(avail - moved);
                                moved += acc;
                            }
                        }
                    }
                    if moved > 0 {
                        if let Some(gen_m) = rt.state.machines.get_mut(&src_pos) {
                            gen_m.extract_energy(moved);
                            rt.dirty = true;
                        }
                    }
                }
            });
            // Keep open Gene Indexer GUI live-synced
            let gi_sync = with_ui(|ui| match &ui.open_screen {
                Some(CustomScreen::GeneIndexer { pos, .. }) => Some(*pos),
                _ => None,
            });
            if let Some(pos) = gi_sync {
                let (slots, merged) = with_rt(|rt| {
                    let s = rt
                        .state
                        .gene_indexers
                        .get(&pos)
                        .cloned()
                        .unwrap_or_else(|| vec![None; GENE_INDEXER_SLOTS]);
                    let m = *rt.gene_merged.get(&pos).unwrap_or(&0);
                    (s, m)
                });
                with_ui(|ui| {
                    ui.open_screen = Some(CustomScreen::GeneIndexer {
                        pos,
                        slots,
                        merged_count: merged,
                    });
                });
            }
        }

        if tick % 200 == 0 {
            flush_state(host);
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let (want_open, want_close, was_active) =
            with_ui(|ui| (ui.open_requested, ui.close_requested, ui.screen_active));

        if want_close {
            if host.mod_screen() == Some(MOD_ID) {
                let _ = host.mod_screen_close(MOD_ID);
            }
            with_ui(|ui| {
                ui.close_requested = false;
                ui.screen_active = false;
                ui.open_screen = None;
            });
            return;
        }
        if want_open {
            if host.mod_screen() == Some(MOD_ID) || host.mod_screen_open(MOD_ID) {
                with_ui(|ui| {
                    ui.open_requested = false;
                    ui.screen_active = true;
                });
            }
            return;
        }
        if was_active && host.mod_screen() != Some(MOD_ID) {
            with_ui(|ui| {
                ui.screen_active = false;
                ui.open_screen = None;
            });
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) {
            return;
        }
        let gui_size = event.draw.size();
        let screen = with_ui(|ui| {
            ui.last_gui_size = gui_size;
            ui.open_screen.clone()
        });
        if let Some(ref scr) = screen {
            draw_custom_screen(host, event.draw, event.screen.mouse, scr);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        let mouse = event.screen.mouse;
        let player_id = host.local_player().map(|p| p.uuid()).unwrap_or(0);
        with_ui(|ui| {
            let Some(ref scr) = ui.open_screen else {
                return Flow::Cancel;
            };
            match scr {
                CustomScreen::GeneIndexer { pos, slots, .. } => {
                    let (ox, oy, _, _) = gene_indexer_layout(ui.last_gui_size);
                    let gx = ox + 10.0;
                    let gy = oy + 24.0;
                    for i in 0..GENE_INDEXER_SLOTS {
                        let col = i % 13;
                        let row = i / 13;
                        let sx = gx + col as f32 * 18.0;
                        let sy = gy + row as f32 * 18.0;
                        if mouse[0] >= sx
                            && mouse[0] < sx + 16.0
                            && mouse[1] >= sy
                            && mouse[1] < sy + 16.0
                        {
                            if slots.get(i).and_then(|s| s.as_ref()).is_some() {
                                ui.pending_extract.push_back((player_id, *pos, i));
                            }
                            break;
                        }
                    }
                }
                CustomScreen::Guide { .. } => {
                    // Clicking selects a species in the visible list
                    let w = 320.0_f32;
                    let h = 210.0_f32;
                    let ox = ((ui.last_gui_size[0] - w) * 0.5).max(8.0);
                    let oy = ((ui.last_gui_size[1] - h) * 0.5).max(8.0);
                    if mouse[0] >= ox + 8.0 && mouse[0] < ox + 126.0 && mouse[1] >= oy + 26.0 {
                        let row = ((mouse[1] - (oy + 28.0)) / 12.0) as usize;
                        let active: Vec<_> =
                            CONFIGURABLE_BEES.iter().filter(|b| b.active_default).collect();
                        if let Some(CustomScreen::Guide { selected, scroll }) = &mut ui.open_screen {
                            if let Some(bee) = active.get(*scroll + row) {
                                *selected = bee.id.to_string();
                            }
                        }
                    }
                }
            }
            Flow::Cancel
        })
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        if matches!(event.key, "key.keyboard.escape" | "key.keyboard.e") {
            with_ui(|ui| ui.close_requested = true);
            return Flow::Cancel;
        }
        if matches!(event.key, "key.keyboard.down" | "key.keyboard.s") {
            with_ui(|ui| {
                if let Some(CustomScreen::Guide { scroll, .. }) = &mut ui.open_screen {
                    *scroll = scroll.saturating_add(3).min(45);
                }
            });
            return Flow::Cancel;
        }
        if matches!(event.key, "key.keyboard.up" | "key.keyboard.w") {
            with_ui(|ui| {
                if let Some(CustomScreen::Guide { scroll, .. }) = &mut ui.open_screen {
                    *scroll = scroll.saturating_sub(3);
                }
            });
            return Flow::Cancel;
        }
        Flow::Cancel
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        flush_state(host);
    }

    fn world_lifecycle(&self, host: &mut dyn ServerHost, event: &mut WorldLifecycleEvent<'_>) {
        if matches!(
            event.phase,
            WorldPhase::WorldCloseFinal | WorldPhase::WorldCloseFailed
        ) {
            flush_state(host);
            let mut rg = RUNTIME.lock().unwrap_or_else(|e| e.into_inner());
            *rg = None;
            let mut ug = UI.lock().unwrap_or_else(|e| e.into_inner());
            *ug = None;
        }
    }

    fn player_destroyed_block(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerDestroyedBlockEvent,
    ) {
        with_rt(|rt| {
            let removed = rt.state.hives.remove(&event.pos).is_some()
                || rt.state.machines.remove(&event.pos).is_some()
                || rt.state.nests.remove(&event.pos).is_some()
                || rt.state.gene_indexers.remove(&event.pos).is_some()
                || rt.state.cryo_bees.remove(&event.pos).is_some();
            if removed {
                rt.dirty = true;
            }
        });
    }

    fn use_item_on_block(
        &self,
        side: HostSide<'_>,
        event: &mut UseItemOnBlockEvent<'_>,
    ) -> Flow {
        let HostSide::Server(host) = side else {
            return Flow::Continue;
        };
        ensure_loaded(host);

        let pos = event.click.pos;
        let player_id = event.click.player;
        let Some(level) = host.levels().list_levels().into_iter().next() else {
            return Flow::Continue;
        };
        let Some(block_key) = level.block(host, pos) else {
            return Flow::Continue;
        };
        let block_id = block_key.id(host);
        let short_block = block_id.rsplit(':').next().unwrap_or(&block_id);
        let Some(player) = host.player(player_id) else {
            return Flow::Continue;
        };
        let Some(sel) = player.selected_slot(host) else {
            return Flow::Continue;
        };
        let held_opt = player
            .inventory_slots(host)
            .and_then(|inv| inv.into_iter().find(|(s, _)| *s == sel as u32).map(|(_, st)| st));
        let held_id = held_opt
            .as_ref()
            .map(|s| s.item().id(host))
            .unwrap_or_default();

        // 1. Gene Indexer: deposit gene or open custom 104-slot fullscreen GUI
        if short_block == "gene_indexer" {
            if held_id == "apiaryworks:gene" {
                if let Some(ref st) = held_opt {
                    if let Some(gg) = read_gene_group(st) {
                        let stored = with_rt(|rt| {
                            let bank = rt
                                .state
                                .gene_indexers
                                .entry(pos)
                                .or_insert_with(|| vec![None; GENE_INDEXER_SLOTS]);
                            if let Some(empty) = bank.iter_mut().find(|s| s.is_none()) {
                                *empty = Some(gg.clone());
                                rt.dirty = true;
                                true
                            } else {
                                false
                            }
                        });
                        if stored {
                            if player.has_infinite_materials(host) != Some(true) {
                                let _ = player.set_inventory_slot(host, sel as u32, st.clone().shrink(1));
                            }
                            let _ = player.tell(
                                host,
                                Text::literal(format!(
                                    "Stored gene {}:{} ({}%) in Gene Indexer.",
                                    gg.attribute.as_str(),
                                    gg.value,
                                    gg.purity
                                )),
                            );
                            return Flow::Cancel;
                        }
                    }
                }
            }
            let (slots, merged) = with_rt(|rt| {
                let s = rt
                    .state
                    .gene_indexers
                    .entry(pos)
                    .or_insert_with(|| vec![None; GENE_INDEXER_SLOTS])
                    .clone();
                let m = *rt.gene_merged.get(&pos).unwrap_or(&0);
                (s, m)
            });
            with_ui(|ui| {
                ui.open_screen = Some(CustomScreen::GeneIndexer {
                    pos,
                    slots,
                    merged_count: merged,
                });
                ui.open_requested = true;
            });
            return Flow::Cancel;
        }

        // 2. Nest Locator: scan within NEST_LOCATOR_DISTANCE (100) for nearest nest block
        if held_id == "apiaryworks:nest_locator" {
            let mut found: Option<([i32; 3], String, i32)> = None;
            let step = 4i32;
            let r = NEST_LOCATOR_DISTANCE.min(64);
            'scan: for dx in (-r..=r).step_by(step as usize) {
                for dz in (-r..=r).step_by(step as usize) {
                    for dy in -16..=16 {
                        let p = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                        if let Some(bk) = level.block(host, p) {
                            let bid = bk.id(host);
                            if is_nest_block(&bid) {
                                let dist = (dx * dx + dy * dy + dz * dz).isqrt();
                                found = Some((p, bid, dist));
                                break 'scan;
                            }
                        }
                    }
                }
            }
            match found {
                Some((p, bid, dist)) => {
                    let _ = player.tell(
                        host,
                        Text::literal(format!(
                            "Nest Locator found {bid} at [{}, {}, {}] ({dist}m away).",
                            p[0], p[1], p[2]
                        )),
                    );
                }
                None => {
                    let _ = player.tell(host, Text::literal("Nest Locator: no nests detected nearby."));
                }
            }
            return Flow::Cancel;
        }

        // 3. Honey Bucket / Bottle direct tank fill/drain on fluid machines
        if matches!(
            short_block,
            "centrifuge" | "powered_centrifuge" | "heated_centrifuge" | "bottler" | "honey_generator"
        ) {
            if held_id == "apiaryworks:honey_bucket" {
                let added = with_rt(|rt| {
                    let max_f = match short_block {
                        "honey_generator" => HONEY_GENERATOR_FLUID_CAPACITY,
                        "bottler" => BOTTLER_FLUID_CAPACITY,
                        _ => CENTRIFUGE_FLUID_CAPACITY,
                    };
                    let m = rt
                        .state
                        .machines
                        .entry(pos)
                        .or_insert_with(|| EnergyFluidState::new(0, max_f, 0));
                    m.max_fluid_mb = max_f;
                    let a = m.receive_fluid(HONEY_BLOCK_MB);
                    if a > 0 {
                        rt.dirty = true;
                    }
                    a
                });
                if added > 0 {
                    if player.has_infinite_materials(host) != Some(true) {
                        if let Some(bucket) = make_stack(host, "minecraft:bucket", 1) {
                            let _ = player.set_inventory_slot(host, sel as u32, Some(bucket));
                        }
                    }
                    let _ = player.tell(host, Text::literal(format!("Added {added} mB Honey.")));
                    return Flow::Cancel;
                }
            }
        }

        // 4. Advanced Beehive: insert bee via filled Bee Cage or Spawn Egg
        if is_hive_block(&block_id) {
            let is_cage = held_id == "apiaryworks:bee_cage" || held_id == "apiaryworks:sturdy_bee_cage";
            let is_egg = held_id.starts_with("apiaryworks:spawn_egg_");
            if is_cage || is_egg {
                let Some(ref st) = held_opt else {
                    return Flow::Continue;
                };
                let species = if is_cage {
                    read_bee_type(st)
                } else {
                    let s = held_id.trim_start_matches("apiaryworks:spawn_egg_");
                    Some(if s == "configurable" {
                        read_bee_type(st).unwrap_or_else(|| "iron".to_string())
                    } else {
                        s.to_string()
                    })
                };
                if let Some(sp) = species {
                    let genes = if is_cage {
                        read_bee_genes(st)
                    } else {
                        BeeGenes::default()
                    };
                    let added = with_rt(|rt| {
                        let hive = rt.state.hives.entry(pos).or_default();
                        let ok = hive.add_bee(StoredBee::new(&sp, genes));
                        if ok {
                            rt.dirty = true;
                        }
                        (ok, hive.bees.len(), hive.max_bees())
                    });
                    if added.0 {
                        if is_cage && player.has_infinite_materials(host) != Some(true) {
                            let sturdy = held_id.ends_with("sturdy_bee_cage");
                            let back = if sturdy {
                                make_stack(host, "apiaryworks:sturdy_bee_cage", 1)
                            } else {
                                None
                            };
                            let _ = player.set_inventory_slot(host, sel as u32, back);
                        } else if is_egg && player.has_infinite_materials(host) != Some(true) {
                            let _ = player.set_inventory_slot(host, sel as u32, st.clone().shrink(1));
                        }
                        let _ = player.tell(
                            host,
                            Text::literal(format!(
                                "Added {sp} bee to hive ({}/{}).",
                                added.1, added.2
                            )),
                        );
                        return Flow::Cancel;
                    }
                    let _ = player.tell(host, Text::literal("Hive is full! Add an Expansion Box on top."));
                    return Flow::Cancel;
                }
            }
            // Empty Bee Cage extracts a bee from the hive
            if is_cage_empty(held_opt.as_ref(), &held_id) {
                let extracted = with_rt(|rt| {
                    let hive = rt.state.hives.get_mut(&pos)?;
                    let bee = hive.bees.pop()?;
                    rt.dirty = true;
                    Some(bee)
                });
                if let Some(bee) = extracted {
                    let sturdy = held_id.ends_with("sturdy_bee_cage");
                    if let Some(filled) = make_filled_cage(host, sturdy, &bee.species, &bee.genes) {
                        let _ = player.set_inventory_slot(host, sel as u32, Some(filled));
                    }
                    let _ = player.tell(
                        host,
                        Text::literal(format!("Captured {} bee from hive.", bee.species)),
                    );
                    return Flow::Cancel;
                }
            }
        }

        // 5. Solitary Nest: Honey Treat triggers/boosts repopulation
        if is_nest_block(&block_id) && held_id == "apiaryworks:honey_treat" {
            let (ready, cd) = with_rt(|rt| {
                let nest = rt.state.nests.entry(pos).or_insert_with(|| SolitaryNestState {
                    bees: Vec::new(),
                    cooldown_ticks: NEST_SPAWN_COOLDOWN,
                    spawn_count: 0,
                });
                nest.boost_with_treat();
                rt.dirty = true;
                (nest.cooldown_ticks == 0, nest.cooldown_ticks)
            });
            if player.has_infinite_materials(host) != Some(true) {
                if let Some(ref st) = held_opt {
                    let _ = player.set_inventory_slot(host, sel as u32, st.clone().shrink(1));
                }
            }
            if ready {
                let candidate = find_spawning_recipe(short_block)
                    .and_then(|r| r.bees.first().copied())
                    .unwrap_or("mason_bee");
                if let Some(cage) = make_filled_cage(host, false, candidate, &BeeGenes::default()) {
                    let _ = player.give_stack(host, cage);
                }
                let _ = player.tell(
                    host,
                    Text::literal(format!("Honey Treat lured a {candidate} from the nest!")),
                );
            } else {
                let _ = player.tell(
                    host,
                    Text::literal(format!("Applied Honey Treat! Nest cooldown: {cd} ticks.")),
                );
            }
            return Flow::Cancel;
        }

        // 6. Cryo Stasis: quick insert/extract filled cages
        if short_block == "cryo_stasis" {
            if (held_id == "apiaryworks:bee_cage" || held_id == "apiaryworks:sturdy_bee_cage")
                && held_opt.as_ref().and_then(read_bee_type).is_some()
            {
                let st = held_opt.as_ref().unwrap();
                let sp = read_bee_type(st).unwrap();
                let genes = read_bee_genes(st);
                let count = with_rt(|rt| {
                    let list = rt.state.cryo_bees.entry(pos).or_default();
                    list.push(StoredBee::new(&sp, genes));
                    rt.dirty = true;
                    list.len()
                });
                let _ = player.tell(host, Text::literal(format!("Stored {sp} in Cryo Stasis ({count} bees).")));
                return Flow::Cancel;
            }
        }

        // 7. Honey Treat with spawned bees (outside blocks): release filled bee cage or spawn entity
        if (held_id == "apiaryworks:bee_cage" || held_id == "apiaryworks:sturdy_bee_cage")
            && held_opt.as_ref().and_then(read_bee_type).is_some()
            && !is_hive_block(&block_id)
            && !is_centrifuge_block(&block_id)
        {
            if let Some(sp) = held_opt.as_ref().and_then(read_bee_type) {
                let eid = if ALL_FIXED_BEES.contains(&sp.as_str()) {
                    format!("{MOD_ID}:{sp}")
                } else {
                    format!("{MOD_ID}:configurable_bee")
                };
                let _ = level.spawn_entity(
                    host,
                    &eid,
                    [pos[0] as f64 + 0.5, pos[1] as f64 + 1.2, pos[2] as f64 + 0.5],
                    &EntitySpawn::new(SpawnBody::General),
                );
                let _ = player.tell(host, Text::literal(format!("Released {sp} bee!")));
                return Flow::Cancel;
            }
        }

        Flow::Continue
    }

    fn entity_tick_listened(
        &self,
        _: &mut dyn ServerHost,
        event: &mut EntityTickListenedEvent,
    ) {
        event.listened = true;
    }

    fn entity_tick_post(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPostEvent<'_>,
    ) {
        entities::tick_entity(host, &event.dimension, &event.kind, event.entity);
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("aw info"));
        event.commands.push(Command::new("aw list"));
        event.commands.push(Command::new("aw upgrades"));
        event.commands.push(Command::new("aw nests"));
        event.commands.push(Command::new("aw bee <species:word>"));
        event.commands.push(Command::new("aw give_cage <species:word>"));
        event.commands.push(Command::new("aw give_gene <attr:word> <value:word> <purity:int>"));
        event.commands.push(Command::new("aw guide"));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.command.literals.first().map(String::as_str) != Some("aw") {
            return Flow::Continue;
        }
        ensure_loaded(host);
        let sub = event.command.literals.get(1).map(String::as_str).unwrap_or("info");
        match sub {
            "list" => {
                let active = CONFIGURABLE_BEES.iter().filter(|b| b.active_default).count();
                let _ = host.commands().feedback(Text::literal(format!(
                    "ApiaryWorks {MOD_VERSION}: {} configurable bees ({active} active), {} fixed bees, {} upgrades, {} hives.",
                    CONFIGURABLE_BEES.len(),
                    ALL_FIXED_BEES.len(),
                    UPGRADE_ITEMS.len(),
                    VANILLA_WOODS.len() + 2,
                )));
            }
            "upgrades" => {
                let names: Vec<&str> = UPGRADE_ITEMS.iter().map(|u| u.label).collect();
                let _ = host.commands().feedback(Text::literal(format!(
                    "Upgrades ({}): {}",
                    names.len(),
                    names.join(", ")
                )));
            }
            "nests" => {
                let _ = host.commands().feedback(Text::literal(format!(
                    "Nests ({}): {}",
                    NEST_BLOCKS.len(),
                    NEST_BLOCKS.join(", ")
                )));
            }
            "bee" => {
                let sp = match event.command.argument("species") {
                    Some(CommandArgumentValue::String(s)) => s.clone(),
                    _ => "iron".to_string(),
                };
                if let Some(b) = find_bee(&sp) {
                    let prod = find_hive_produce(b.id)
                        .and_then(|r| r.outputs.first())
                        .map(|o| format!("{} ({})", o.item, o.bee_type))
                        .unwrap_or_else(|| "minecraft:honeycomb".into());
                    let _ = host.commands().feedback(Text::literal(format!(
                        "{} [{}] flower={} renderer={} active={} output={prod}",
                        b.display, b.category, b.flower, b.renderer, b.active_default
                    )));
                } else {
                    let _ = host.commands().feedback(Text::literal(format!("Unknown bee: {sp}")));
                }
            }
            "give_cage" => {
                let sp = match event.command.argument("species") {
                    Some(CommandArgumentValue::String(s)) => s.clone(),
                    _ => "iron".to_string(),
                };
                if let Some(player) = host.players().acting_player() {
                    if let Some(cage) = make_filled_cage(host, true, &sp, &BeeGenes::default()) {
                        let _ = player.give_stack(host, cage);
                        let _ = host.commands().feedback(Text::literal(format!("Gave sturdy bee cage: {sp}")));
                    }
                }
            }
            "give_gene" => {
                let attr_s = match event.command.argument("attr") {
                    Some(CommandArgumentValue::String(s)) => s.clone(),
                    _ => "productivity".to_string(),
                };
                let val_s = match event.command.argument("value") {
                    Some(CommandArgumentValue::String(s)) => s.clone(),
                    _ => "productivity.very_high".to_string(),
                };
                let purity = match event.command.argument("purity") {
                    Some(CommandArgumentValue::Integer(n)) => (*n).clamp(1, 100) as u8,
                    _ => 100,
                };
                if let (Some(attr), Some(player)) = (GeneAttribute::parse(&attr_s), host.players().acting_player()) {
                    let gg = GeneGroup::new(attr, val_s, purity);
                    if let Some(stack) = make_gene_item(host, &gg, 1) {
                        let _ = player.give_stack(host, stack);
                        let _ = host.commands().feedback(Text::literal(format!("Gave gene: {}", gg.encode())));
                    }
                }
            }
            "guide" => {
                with_ui(|ui| {
                    ui.open_screen = Some(CustomScreen::Guide {
                        selected: "iron".to_string(),
                        scroll: 0,
                    });
                    ui.open_requested = true;
                });
                let _ = host.commands().feedback(Text::literal("Opening ApiaryWorks Almanac..."));
            }
            _ => {
                let (hives, machines, nests, gis) = with_rt(|rt| {
                    (
                        rt.state.hives.len(),
                        rt.state.machines.len(),
                        rt.state.nests.len(),
                        rt.state.gene_indexers.len(),
                    )
                });
                let _ = host.commands().feedback(Text::literal(format!(
                    "ApiaryWorks {MOD_VERSION} (Horizon WASM): tracked {hives} hives, {machines} machines, {nests} nests, {gis} gene indexers."
                )));
            }
        }
        Flow::Cancel
    }
}

fn is_cage_empty(st: Option<&ItemStack>, id: &str) -> bool {
    (id == "apiaryworks:bee_cage" || id == "apiaryworks:sturdy_bee_cage")
        && st.and_then(read_bee_type).is_none()
}

fn build_standard_screen(inv_slots: usize, upg_slots: usize) -> Screen {
    let mut slots = Vec::with_capacity(inv_slots + upg_slots);
    if inv_slots == 12 {
        slots.push(Some([26.0, 18.0]));
        for i in 0..9 {
            slots.push(Some([62.0 + (i % 3) as f32 * 18.0, 18.0 + (i / 3) as f32 * 18.0]));
        }
        slots.push(Some([26.0, 54.0]));
        slots.push(Some([44.0, 54.0]));
    } else if inv_slots == 11 {
        slots.push(Some([26.0, 35.0]));
        for i in 0..8 {
            slots.push(Some([62.0 + (i % 4) as f32 * 18.0, 18.0 + (i / 4) as f32 * 18.0]));
        }
        slots.push(Some([26.0, 54.0]));
        slots.push(Some([44.0, 54.0]));
    } else if inv_slots == 6 {
        for i in 0..6 {
            slots.push(Some([26.0 + (i % 3) as f32 * 22.0, 22.0 + (i / 3) as f32 * 22.0]));
        }
    } else {
        for i in 0..inv_slots {
            slots.push(Some([26.0 + i as f32 * 22.0, 35.0]));
        }
    }
    // Upgrade column right side
    for i in 0..upg_slots {
        slots.push(Some([126.0, 12.0 + i as f32 * 18.0]));
    }
    Screen {
        width: 176.0,
        height: 166.0,
        slots,
        inventory_x: 8.0,
        inventory_y: 84.0,
        own_labels: false,
        own_background: false,
        recipe_book: None,
        recipe_book_toggle: None,
    }
}

#[mod_api::horizon_part]
impl BlockPart for HiveBe {
    fn use_without_item(&self, _: &mut dyn ServerHost, _: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        None
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for HiveBe {
    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(build_standard_screen(HIVE_INV_SLOTS, HIVE_UPG_SLOTS))
    }

    fn screen_draw(&self, _: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let pct = event.data.first().copied().unwrap_or(0);
        let bees = event.data.get(1).copied().unwrap_or(0);
        let max_b = event.data.get(2).copied().unwrap_or(3);
        let exp = event.data.get(3).copied().unwrap_or(0) != 0;
        let badge = format!("{bees}/{max_b}{}", if exp { "+" } else { "" });
        draw_machine_overlay(event.draw, event.origin, "Hive", pct, None, None, Some(&badge));
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        ensure_loaded(host);
        let pos = event.pos;
        let level_opt = host.levels().list_levels().into_iter().next();
        let expanded = level_opt
            .and_then(|lv| lv.block(host, [pos[0], pos[1] + 1, pos[2]]))
            .is_some_and(|bk| is_expansion_box(&bk.id(host)));

        // Gather optional Feeding Slab (`apiaryworks:feeder`) items from adjacent/below/front-below blocks
        let mut feeder_items: Vec<String> = Vec::new();
        if let Some(lv) = level_opt {
            let offsets = [
                [0, -1, 0],
                [1, 0, 0],
                [-1, 0, 0],
                [0, 0, 1],
                [0, 0, -1],
                [1, -1, 0],
                [-1, -1, 0],
                [0, -1, 1],
                [0, -1, -1],
            ];
            for d in offsets {
                let np = [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]];
                if lv
                    .block(host, np)
                    .is_some_and(|bk| bk.id(host) == "apiaryworks:feeder")
                {
                    if let Some(be) = host.block_entity(lv, np) {
                        for s in 0..FEEDER_SLOTS as u32 {
                            if let Ok(Some(st)) = be.item_slot(host, s) {
                                feeder_items.push(st.item().id(host));
                            }
                        }
                    }
                }
            }
        }
        let (changed, pct, bees, max_b) = with_rt(|rt| {
            let mut rng = rt.rng().clone();
            let hive = rt.state.hives.entry(pos).or_default();
            hive.expanded = expanded;
            let ch = machines::tick_beehive(host, &mut event.entity.items, hive, &feeder_items, &mut rng, 1);
            rt.rng = Some(rng);
            if ch {
                rt.dirty = true;
            }
            let upg = machines::read_upgrades(host, &event.entity.items, 12);
            let req = upg.apply_time_bonus(productivebees_core::TIME_IN_HIVE).max(1);
            let pct = ((hive.progress_ticks as u64 * 100) / req as u64).min(100) as i32;
            (ch, pct, hive.bees.len(), hive.max_bees())
        });
        if event.entity.data.len() < 4 {
            event.entity.data.resize(4, 0);
        }
        let data_changed = event.entity.data[0] != pct
            || event.entity.data[1] != bees as i32
            || event.entity.data[2] != max_b as i32
            || event.entity.data[3] != i32::from(expanded);
        event.entity.data[0] = pct;
        event.entity.data[1] = bees as i32;
        event.entity.data[2] = max_b as i32;
        event.entity.data[3] = i32::from(expanded);
        with_rt(|rt| {
            rt.hive_ui.insert(pos, (pct, bees, max_b, expanded));
        });
        *event.reply = if changed || data_changed {
            BlockEntityTickReply::Changed
        } else {
            BlockEntityTickReply::Unchanged
        };
    }
}

macro_rules! impl_processor_be {
    ($name:ident, $inv:expr, $upg:expr, $title:expr, $honey:expr, $energy:expr, $tick_fn:expr) => {
        #[mod_api::horizon_part]
        impl BlockPart for $name {}

        #[mod_api::horizon_part]
        impl BlockEntityPart for $name {
            fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
                Some(build_standard_screen($inv, $upg))
            }

            fn screen_draw(&self, _: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
                let p = event.data.first().copied().unwrap_or(0);
                let h = event.data.get(1).copied().unwrap_or(0);
                let e = event.data.get(2).copied().unwrap_or(0);
                draw_machine_overlay(
                    event.draw,
                    event.origin,
                    $title,
                    p,
                    if $honey { Some(h) } else { None },
                    if $energy { Some(e) } else { None },
                    None,
                );
            }

            fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
                event.ticks = true;
            }

            fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
                ensure_loaded(host);
                let pos = event.pos;
                let (changed, ui) = with_rt(|rt| {
                    let mut rng = rt.rng().clone();
                    let st = rt.state.machines.entry(pos).or_default();
                    let ch = ($tick_fn)(host, &mut event.entity.items, st, &mut rng);
                    rt.rng = Some(rng);
                    if ch {
                        rt.dirty = true;
                    }
                    (ch, (st.progress_pct(), st.fluid_pct(), st.energy_pct()))
                });
                if event.entity.data.len() < 3 {
                    event.entity.data.resize(3, 0);
                }
                let data_changed = event.entity.data[0] != ui.0
                    || event.entity.data[1] != ui.1
                    || event.entity.data[2] != ui.2;
                event.entity.data[0] = ui.0;
                event.entity.data[1] = ui.1;
                event.entity.data[2] = ui.2;
                with_rt(|rt| {
                    rt.machine_ui.insert(pos, ui);
                });
                *event.reply = if changed || data_changed {
                    BlockEntityTickReply::Changed
                } else {
                    BlockEntityTickReply::Unchanged
                };
            }
        }
    };
}

impl_processor_be!(
    CentrifugeBe,
    CENTRIFUGE_INV_SLOTS,
    CENTRIFUGE_UPG_SLOTS,
    "Centrifuge",
    true,
    false,
    |host, items, st, rng| machines::tick_centrifuge(host, items, st, rng, false, false, 1)
);
impl_processor_be!(
    PoweredCentrifugeBe,
    CENTRIFUGE_INV_SLOTS,
    CENTRIFUGE_UPG_SLOTS,
    "Powered Centrifuge",
    true,
    true,
    |host, items, st, rng| machines::tick_centrifuge(host, items, st, rng, true, false, 1)
);
impl_processor_be!(
    HeatedCentrifugeBe,
    CENTRIFUGE_INV_SLOTS,
    CENTRIFUGE_UPG_SLOTS,
    "Heated Centrifuge",
    true,
    true,
    |host, items, st, rng| machines::tick_centrifuge(host, items, st, rng, true, true, 1)
);
impl_processor_be!(
    BottlerBe,
    BOTTLER_INV_SLOTS,
    0,
    "Bottler",
    true,
    false,
    |host, items, st, _| machines::tick_bottler(host, items, st)
);
impl_processor_be!(
    BreedingChamberBe,
    BREEDING_CHAMBER_INV_SLOTS,
    BREEDING_CHAMBER_UPG_SLOTS,
    "Breeding Chamber",
    false,
    true,
    |host, items, st, rng| machines::tick_breeding_chamber(host, items, st, rng, 1)
);
impl_processor_be!(
    IncubatorBe,
    INCUBATOR_INV_SLOTS,
    INCUBATOR_UPG_SLOTS,
    "Incubator",
    false,
    true,
    |host, items, st, _| machines::tick_incubator(host, items, st, 1)
);
impl_processor_be!(
    HoneyGeneratorBe,
    HONEY_GENERATOR_INV_SLOTS,
    HONEY_GENERATOR_UPG_SLOTS,
    "Honey Generator",
    true,
    true,
    |host, items, st, _| machines::tick_honey_generator(host, items, st, 1)
);

macro_rules! impl_simple_be {
    ($name:ident, $inv:expr, $upg:expr) => {
        #[mod_api::horizon_part]
        impl BlockPart for $name {}

        #[mod_api::horizon_part]
        impl BlockEntityPart for $name {
            fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
                Some(build_standard_screen($inv, $upg))
            }
        }
    };
}

#[mod_api::horizon_part]
impl BlockPart for CatcherBe {}

#[mod_api::horizon_part]
impl BlockEntityPart for CatcherBe {
    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(build_standard_screen(CATCHER_INV_SLOTS, CATCHER_UPG_SLOTS))
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        ensure_loaded(host);
        if event.entity.data.is_empty() {
            event.entity.data.resize(1, 0);
        }
        event.entity.data[0] = event.entity.data[0].saturating_add(1);
        if event.entity.data[0] < 20 {
            *event.reply = BlockEntityTickReply::Changed;
            return;
        }
        event.entity.data[0] = 0;

        let Some(cage_id) = event
            .entity
            .items
            .first()
            .and_then(|s| s.as_ref())
            .filter(|s| is_cage_empty(Some(s), &s.item().id(host)))
            .map(|s| s.item().id(host))
        else {
            *event.reply = BlockEntityTickReply::Changed;
            return;
        };

        let Some(lv) = host.levels().list_levels().into_iter().next() else {
            *event.reply = BlockEntityTickReply::Changed;
            return;
        };
        let upg = machines::read_upgrades(host, &event.entity.items, CATCHER_INV_SLOTS);
        let r = upg.catcher_range() as f64;
        let min = [
            event.pos[0] as f64 - r,
            event.pos[1] as f64 - r,
            event.pos[2] as f64 - r,
        ];
        let max = [
            event.pos[0] as f64 + 1.0 + r,
            event.pos[1] as f64 + 1.0 + r,
            event.pos[2] as f64 + 1.0 + r,
        ];

        let mut captured = false;
        if let Some(ents) = lv.entities_in(host, min, max) {
            for ent in ents {
                let Some(ename) = ent.name(host) else {
                    continue;
                };
                let lower = ename.to_lowercase();
                let is_bee = ent.kind(host).is_some()
                    && (lower == "bee" || lower.ends_with(" bee") || lower.contains("_bee"));
                if is_bee {
                    let sp = if lower == "bee" {
                        "minecraft:bee".to_string()
                    } else {
                        lower.replace(' ', "_")
                    };
                    let sturdy = cage_id.ends_with("sturdy_bee_cage");
                    if let Some(filled) = make_filled_cage(host, sturdy, &sp, &BeeGenes::default()) {
                        if let Some(empty_out) =
                            event.entity.items.iter_mut().take(10).skip(1).find(|s| s.is_none())
                        {
                            *empty_out = Some(filled);
                            data::shrink_slot(&mut event.entity.items, 0, 1);
                            let _ = ent.discard(host);
                            captured = true;
                            break;
                        }
                    }
                }
            }
        }
        *event.reply = if captured {
            BlockEntityTickReply::Changed
        } else {
            BlockEntityTickReply::Unchanged
        };
    }
}

impl_simple_be!(FeederBe, FEEDER_SLOTS, 0);
impl_simple_be!(CryoStasisBe, CRYO_STASIS_SLOTS, 0);
impl_simple_be!(JarBe, JAR_SLOTS, 0);

#[mod_api::horizon_part]
impl MenuPart for PbMenu {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        let bare = event.menu.strip_prefix("apiaryworks:").unwrap_or(&event.menu);
        let upg_start = match bare {
            "advanced_beehive" => Some(HIVE_INV_SLOTS),
            "centrifuge" | "powered_centrifuge" | "heated_centrifuge" | "catcher" => {
                Some(CENTRIFUGE_INV_SLOTS)
            }
            "breeding_chamber" => Some(BREEDING_CHAMBER_INV_SLOTS),
            "incubator" => Some(INCUBATOR_INV_SLOTS),
            "honey_generator" => Some(HONEY_GENERATOR_INV_SLOTS),
            _ => None,
        };
        if let Some(start) = upg_start {
            if event.slot >= start {
                let item_id = event.stack.item().id(host);
                if is_upgrade_item(&item_id) {
                    event.max_stack = event.max_stack.min(1);
                } else {
                    event.may_place = false;
                }
            }
        }
    }
}
