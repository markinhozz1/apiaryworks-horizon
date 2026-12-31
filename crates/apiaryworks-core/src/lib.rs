//! Pure-Rust core domain engine for ApiaryWorks (Horizon Engine port).
//!
//! Zero external dependencies — compiles identically on host (`cargo test`) and `wasm32-unknown-unknown`.

pub mod catalog;
pub mod config;
pub mod genetics;
pub mod machines;
pub mod persist;
pub mod types;

pub use catalog::*;
pub use config::*;
pub use genetics::*;
pub use machines::*;
pub use persist::*;
pub use types::*;

/// Look up a configurable bee definition by short ID (e.g. `"iron"`, `"diamond"`, `"ender"`).
pub fn find_bee(id: &str) -> Option<&'static BeeDef> {
    let short = id.rsplit(':').next().unwrap_or(id);
    let short = short.strip_suffix("_bee").unwrap_or(short);
    CONFIGURABLE_BEES.iter().find(|b| b.id == short)
}

/// Look up hive produce recipe for any bee species (configurable or fixed).
pub fn find_hive_produce(bee_id: &str) -> Option<&'static HiveProduceRecipe> {
    let short = bee_id.rsplit(':').next().unwrap_or(bee_id);
    HIVE_PRODUCE_RECIPES
        .iter()
        .find(|r| r.bee == short || r.bee == short.strip_suffix("_bee").unwrap_or(short))
}

/// Look up centrifuge recipe for an input item ID and optional `bee_type`.
pub fn find_centrifuge_recipe(item_id: &str, bee_type: &str) -> Option<&'static CentrifugeRecipe> {
    let short_bt = bee_type.rsplit(':').next().unwrap_or(bee_type);
    if !short_bt.is_empty() {
        if let Some(r) = CENTRIFUGE_RECIPES
            .iter()
            .find(|r| r.item == item_id && r.bee_type == short_bt)
        {
            return Some(r);
        }
    }
    CENTRIFUGE_RECIPES
        .iter()
        .find(|r| r.item == item_id && r.bee_type.is_empty())
}

/// Look up breeding recipe (order-independent) for two parent bees.
pub fn find_breeding_recipe(parent_a: &str, parent_b: &str) -> Option<&'static BreedingRecipe> {
    let a = parent_a.rsplit(':').next().unwrap_or(parent_a);
    let b = parent_b.rsplit(':').next().unwrap_or(parent_b);
    BREEDING_RECIPES.iter().find(|r| {
        (r.parent1 == a && r.parent2 == b) || (r.parent1 == b && r.parent2 == a)
    })
}

/// Look up bee conversion recipe (`source_bee` + `item` -> `result_bee`).
pub fn find_conversion_recipe(source_bee: &str, item_id: &str) -> Option<&'static BeeConversionRecipe> {
    let s = source_bee.rsplit(':').next().unwrap_or(source_bee);
    CONVERSION_RECIPES
        .iter()
        .find(|r| r.source == s && r.item == item_id)
}

/// Look up block conversion recipe for a bee + block.
pub fn find_block_conversion(bee_id: &str, block_id: &str) -> Option<&'static BlockConversionRecipe> {
    let b = bee_id.rsplit(':').next().unwrap_or(bee_id);
    BLOCK_CONVERSION_RECIPES
        .iter()
        .find(|r| r.bee == b && r.from_block == block_id)
}

/// Look up item conversion recipe for a bee + item.
pub fn find_item_conversion(bee_id: &str, item_id: &str) -> Option<&'static ItemConversionRecipe> {
    let b = bee_id.rsplit(':').next().unwrap_or(bee_id);
    ITEM_CONVERSION_RECIPES
        .iter()
        .find(|r| r.bee == b && r.from_item == item_id)
}

/// Look up bottler recipe for an input item.
pub fn find_bottler_recipe(input_item: &str) -> Option<&'static BottlerRecipe> {
    BOTTLER_RECIPES.iter().find(|r| r.input == input_item)
}

/// Look up solitary nest spawning candidates for a nest block ID.
pub fn find_spawning_recipe(nest_id: &str) -> Option<&'static BeeSpawningRecipe> {
    SPAWNING_RECIPES.iter().find(|r| r.nest == nest_id)
}

/// Check if an item/block satisfies a bee's flower requirement (supports exact IDs and `#apiaryworks:flowers/*` tags).
pub fn matches_flower(bee: &BeeDef, candidate_id: &str) -> bool {
    if bee.flower == candidate_id {
        return true;
    }
    let tag_key = bee.flower.strip_prefix('#').unwrap_or(bee.flower);
    if let Some(def) = FLOWER_TAGS.iter().find(|t| t.tag == tag_key) {
        return def.entries.iter().any(|e| {
            *e == candidate_id
                || (*e == "#minecraft:flowers" && candidate_id.starts_with("minecraft:"))
        });
    }
    // Fallback for generic vanilla flowers tag
    if tag_key == "minecraft:flowers" {
        return matches!(
            candidate_id,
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
                | "minecraft:sunflower"
                | "minecraft:lilac"
                | "minecraft:rose_bush"
                | "minecraft:peony"
                | "minecraft:wither_rose"
                | "minecraft:torchflower"
                | "minecraft:flowering_azalea"
        );
    }
    false
}

/// Check if an item ID is one of the 17 ApiaryWorks upgrades.
pub fn is_upgrade_item(item_id: &str) -> bool {
    let short = item_id.rsplit(':').next().unwrap_or(item_id);
    short != "upgrade_base" && UPGRADE_ITEMS.iter().any(|u| u.id == short)
}

/// Roll outputs from a slice of `RecipeOutput`s with an optional productivity multiplier.
pub fn roll_outputs(
    outputs: &[RecipeOutput],
    multiplier: f32,
    rng: &mut MiniRng,
) -> Vec<(&'static str, &'static str, u32)> {
    let mut rolled = Vec::new();
    for out in outputs {
        if out.chance >= 1.0 || rng.next_f32() < out.chance {
            let base = rng.range_u32(out.min.max(1), out.max.max(out.min).max(1));
            let qty = ((base as f32) * multiplier).round().max(1.0) as u32;
            rolled.push((out.item, out.bee_type, qty));
        }
    }
    rolled
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_integrity() {
        assert_eq!(CONFIGURABLE_BEES.len(), 48, "expected 48 original ApiaryWorks bees");
        assert!(CONFIGURABLE_BEES.iter().all(|b| b.active_default));
        assert_eq!(ALL_FIXED_BEES.len(), 23);
        assert_eq!(UPGRADE_ITEMS.len(), 17);
        assert_eq!(HIVE_PRODUCE_RECIPES.len(), 71);
        assert_eq!(CENTRIFUGE_RECIPES.len(), 49);
        assert_eq!(BREEDING_RECIPES.len(), 32);
        assert_eq!(CONVERSION_RECIPES.len(), 24);
        assert_eq!(BLOCK_CONVERSION_RECIPES.len(), 10);
        assert_eq!(ITEM_CONVERSION_RECIPES.len(), 6);
        assert_eq!(BOTTLER_RECIPES.len(), 5);
        assert_eq!(SPAWNING_RECIPES.len(), NEST_BLOCKS.len());
        assert_eq!(FISHING_BEES.len(), 5);

        let iron = find_bee("iron").expect("iron bee");
        assert!(iron.active_default);
        let royal = find_bee("apiaryworks:royal_teal").expect("royal_teal bee");
        assert!(royal.active_default);
        let ender = find_bee("ender").expect("ender bee");
        assert!(ender.has_flag(BeeDef::FLAG_TELEPORTING));
        let star = find_bee("starlight").expect("starlight bee");
        assert!(star.has_flag(BeeDef::FLAG_DRACONIC));
        assert!(find_centrifuge_recipe("apiaryworks:configurable_honeycomb", "iron").is_some());
        assert!(find_centrifuge_recipe("minecraft:honeycomb", "").is_some());
        assert!(find_breeding_recipe("copper", "brasswork").is_some());
        assert!(find_bottler_recipe("minecraft:glass_bottle").is_some());
    }

    #[test]
    fn config_defaults() {
        assert_eq!(HIVE_TICK_RATE, 1200);
        assert_eq!(TIME_IN_HIVE, 3600);
        assert_eq!(CENTRIFUGE_PROCESSING_TIME, 240);
        assert_eq!(CENTRIFUGE_POWERED_PROCESSING_TIME, 80);
        assert_eq!(CENTRIFUGE_POWER_USE, 10);
        assert_eq!(INCUBATOR_PROCESSING_TIME, 2400);
        assert_eq!(INCUBATOR_TREAT_USE, 20);
        assert_eq!(BREEDING_CHAMBER_PROCESSING_TIME, 4000);
        assert_eq!(BREEDING_CHAMBER_POWER_USE, 50);
        assert_eq!(GENERATOR_POWER_GEN, 80);
        assert_eq!(GENERATOR_HONEY_USE, 2);
        assert_eq!(LEASHED_TICKS, 1200);
        assert_eq!(EFFECT_TICKS, 2400);
        assert_eq!(TYPE_GENE_PURITY, 35);
        assert_eq!(GENE_INDEXER_SLOTS, 104);
    }

    #[test]
    fn genetics_combine_and_indexer() {
        let g1 = GeneGroup::new(GeneAttribute::Productivity, "productivity.very_high", 40);
        let g2 = GeneGroup::new(GeneAttribute::Productivity, "productivity.very_high", 70);
        let merged = g1.combine(&g2).expect("merge");
        assert_eq!(merged.purity, 100);
        assert!(merged.combine(&g1).is_none());

        let rt = GeneGroup::decode(&merged.encode()).expect("decode");
        assert_eq!(rt, merged);

        let mut slots = vec![None; GENE_INDEXER_SLOTS];
        slots[0] = Some(GeneGroup::new(GeneAttribute::Behavior, "behavior.metaturnal", 50));
        slots[15] = Some(GeneGroup::new(GeneAttribute::Behavior, "behavior.metaturnal", 50));
        let (dst, src, res) = gene_indexer_step(&slots).expect("indexer merge");
        assert_eq!((dst, src, res.purity), (0, 15, 100));

        let mut genes = BeeGenes::default();
        assert!(genes.apply_gene(&res));
        assert!(genes.works_at_night());
    }

    #[test]
    fn upgrades_and_beehive_cycle() {
        let upg = UpgradeSummary::from_ids([
            "apiaryworks:upgrade_productivity_4",
            "apiaryworks:upgrade_time",
            "apiaryworks:upgrade_time",
        ]);
        assert!(upg.simulator && upg.block);
        assert!((upg.productivity_multiplier() - 2.8).abs() < 0.001);
        assert_eq!(upg.apply_time_bonus(TIME_IN_HIVE), 2160);

        let mut hive = BeehiveState::default();
        assert!(hive.add_bee(StoredBee::new("iron", BeeGenes::default())));
        assert!(hive.add_bee(StoredBee::new("gold", BeeGenes::default())));
        assert!(hive.add_bee(StoredBee::new("diamond", BeeGenes::default())));
        assert!(!hive.add_bee(StoredBee::new("coal", BeeGenes::default())));
        hive.expanded = true;
        assert!(hive.add_bee(StoredBee::new("coal", BeeGenes::default())));

        let produced = hive.step(2160, &upg);
        assert_eq!(produced.len(), 4);
        assert_eq!(hive.honey_mb, 200);
        assert_eq!(hive.total_cycles, 4);
    }

    #[test]
    fn generator_and_processor_machines() {
        let upg = UpgradeSummary::default();
        let mut generator = EnergyFluidState::new(HONEY_GENERATOR_ENERGY_CAPACITY, HONEY_GENERATOR_FLUID_CAPACITY, 0);
        assert_eq!(generator.receive_fluid(1000), 1000);
        assert!(generator.step_generator(10, &upg));
        assert_eq!(generator.fluid_mb, 980);
        assert_eq!(generator.energy, 800);

        let mut cent = EnergyFluidState::new(POWERED_CENTRIFUGE_ENERGY_CAPACITY, CENTRIFUGE_FLUID_CAPACITY, CENTRIFUGE_POWERED_PROCESSING_TIME);
        assert_eq!(cent.receive_energy(generator.extract_energy(800)), 800);
        assert!(!cent.step_processor(40, CENTRIFUGE_POWERED_PROCESSING_TIME, CENTRIFUGE_POWER_USE, &upg));
        assert_eq!(cent.energy, 400);
        assert!(cent.receive_energy(1000) == 1000);
        assert!(cent.step_processor(40, CENTRIFUGE_POWERED_PROCESSING_TIME, CENTRIFUGE_POWER_USE, &upg));
        assert_eq!(cent.progress, 0);
    }

    #[test]
    fn persist_roundtrip() {
        let mut st = PersistedState::default();
        let mut hive = BeehiveState::default();
        hive.expanded = true;
        hive.honey_mb = 450;
        hive.add_bee(StoredBee::new("diamond", BeeGenes::default()));
        st.hives.insert([10, 64, -20], hive);
        st.machines.insert([11, 64, -20], EnergyFluidState::new(10000, 10000, 100));
        let raw = st.encode();
        let dec = PersistedState::decode(&raw);
        assert_eq!(dec.hives.get(&[10, 64, -20]).unwrap().honey_mb, 450);
        assert_eq!(dec.hives.get(&[10, 64, -20]).unwrap().bees[0].species, "diamond");
        assert!(dec.machines.contains_key(&[11, 64, -20]));
    }
}
