//! Exact default configuration constants extracted from `ProductiveBeesConfig` bytecode.

pub const MOD_ID: &str = "apiaryworks";
pub const MOD_VERSION: &str = "13.13.0";

// General
pub const HIVE_TICK_RATE: u32 = 1500;
pub const TIME_IN_HIVE: u32 = 4800;
pub const CENTRIFUGE_PROCESSING_TIME: u32 = 300;
pub const CENTRIFUGE_POWERED_PROCESSING_TIME: u32 = 100;
pub const CENTRIFUGE_POWER_USE: u32 = 10;
pub const INCUBATOR_PROCESSING_TIME: u32 = 3600;
pub const INCUBATOR_POWER_USE: u32 = 10;
pub const INCUBATOR_TREAT_USE: u32 = 20;
pub const BREEDING_CHAMBER_PROCESSING_TIME: u32 = 6000;
pub const BREEDING_CHAMBER_POWER_USE: u32 = 50;
pub const GENERATOR_POWER_GEN: u32 = 60;
pub const GENERATOR_HONEY_USE: u32 = 2; // Actual bytecode default (config comment says 5)
pub const NUMBER_OF_BEES_PER_BOMB: usize = 10;
pub const NEST_LOCATOR_DISTANCE: i32 = 100;
pub const NEST_SPAWN_COOLDOWN: u32 = 24000;
pub const CENTRIFUGE_HOPPER_MODE: bool = true;
pub const CENTRIFUGE_FLUID_SHARING: bool = true;

// Bees & Attributes
pub const ALLOW_BEE_SIMULATION: bool = true;
pub const ALLOW_BEE_BREEDING: bool = true;
pub const SPAWN_UNDEAD_BEES_CHANCE: f32 = 0.05;
pub const DEAD_BEE_CONVERT_CHANCE: f32 = 0.03;
pub const SUGARBAG_BEE_CHANCE: f32 = 0.02;
pub const CUPID_BEE_ANIMALS_PER_POLLINATION: usize = 5;
pub const CUPID_BEE_ANIMAL_DENSITY: usize = 20;
pub const CUCKOO_SPAWN_COUNT: usize = 2;
pub const KAMIKAZ_BEE_CHANCE: f32 = 0.3;
pub const LEASHED_TICKS: u32 = 1337;
pub const EFFECT_TICKS: u32 = 2337;
pub const DAMAGE_CHANCE: f32 = 0.1;
pub const TOLERANCE_CHANCE: f32 = 0.1;
pub const BEHAVIOR_CHANCE: f32 = 0.1;
pub const GENE_EXTRACT_CHANCE: f32 = 1.0;
pub const TYPE_GENE_PURITY: u8 = 33;

// Hive Upgrades
pub const UPGRADE_TIME_BONUS: f32 = 0.15;
pub const UPGRADE_PRODUCTIVITY_1: f32 = 1.2;
pub const UPGRADE_PRODUCTIVITY_2: f32 = 1.5;
pub const UPGRADE_PRODUCTIVITY_3: f32 = 2.0;
pub const UPGRADE_PRODUCTIVITY_4: f32 = 2.6;
pub const UPGRADE_BREEDING_CHANCE: f32 = 0.05;
pub const UPGRADE_BREEDING_MAX_NEARBY: usize = 10;
pub const UPGRADE_SAMPLER_CHANCE: f32 = 0.05;
pub const UPGRADE_STABILITY_CHANCE_INCREASE: f32 = 0.15;

// Worldgen
pub const TREE_GROW_NEST_CHANCE: f32 = 0.02;

// Capacities (from BlockEntity constructors)
pub const HIVE_INV_SLOTS: usize = 12;
pub const HIVE_UPG_SLOTS: usize = 4;
pub const HIVE_BASE_MAX_BEES: usize = 3;
pub const HIVE_EXPANDED_MAX_BEES: usize = 5;
pub const CENTRIFUGE_INV_SLOTS: usize = 11;
pub const CENTRIFUGE_UPG_SLOTS: usize = 4;
pub const CENTRIFUGE_FLUID_CAPACITY: u32 = 10_000;
pub const POWERED_CENTRIFUGE_ENERGY_CAPACITY: u32 = 10_000;
pub const BOTTLER_INV_SLOTS: usize = 12;
pub const BOTTLER_FLUID_CAPACITY: u32 = 10_000;
pub const BREEDING_CHAMBER_INV_SLOTS: usize = 6;
pub const BREEDING_CHAMBER_UPG_SLOTS: usize = 4;
pub const BREEDING_CHAMBER_ENERGY_CAPACITY: u32 = 10_000;
pub const INCUBATOR_INV_SLOTS: usize = 3;
pub const INCUBATOR_UPG_SLOTS: usize = 4;
pub const INCUBATOR_ENERGY_CAPACITY: u32 = 10_000;
pub const GENE_INDEXER_SLOTS: usize = 104;
pub const CATCHER_INV_SLOTS: usize = 11;
pub const CATCHER_UPG_SLOTS: usize = 4;
pub const HONEY_GENERATOR_INV_SLOTS: usize = 2;
pub const HONEY_GENERATOR_UPG_SLOTS: usize = 4;
pub const HONEY_GENERATOR_FLUID_CAPACITY: u32 = 10_000;
pub const HONEY_GENERATOR_ENERGY_CAPACITY: u32 = 100_000;
pub const FEEDER_SLOTS: usize = 3;
pub const CRYO_STASIS_SLOTS: usize = 3;
pub const JAR_SLOTS: usize = 1;
pub const HONEY_BOTTLE_MB: u32 = 250;
pub const HONEY_BLOCK_MB: u32 = 1000;
pub const HONEY_COMB_MB: u32 = 50;
