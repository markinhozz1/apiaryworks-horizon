//! Shared pure-Rust catalog types for Productive Bees.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpgradeDef {
    pub id: &'static str,
    pub label: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct BeeDef {
    pub id: &'static str,
    pub display: &'static str,
    pub category: &'static str,
    pub active_default: bool,
    pub primary: u32,
    pub secondary: u32,
    pub particle: u32,
    pub flower: &'static str,
    pub flower_kind: &'static str,
    pub renderer: &'static str,
    pub size: f32,
    pub flags: u16,
    pub nesting: &'static str,
    pub breeding_item: &'static str,
    pub breeding_count: u32,
    pub productivity: &'static str,
    pub endurance: &'static str,
    pub temper: &'static str,
    pub behavior: &'static str,
    pub weather: &'static str,
    pub req_mods: &'static str,
}

impl BeeDef {
    pub const FLAG_FIREPROOF: u16 = 1 << 0;
    pub const FLAG_TRANSLUCENT: u16 = 1 << 1;
    pub const FLAG_WATERPROOF: u16 = 1 << 2;
    pub const FLAG_SELFHEAL: u16 = 1 << 3;
    pub const FLAG_DRACONIC: u16 = 1 << 4;
    pub const FLAG_BLINDING: u16 = 1 << 5;
    pub const FLAG_REDSTONED: u16 = 1 << 6;
    pub const FLAG_TELEPORTING: u16 = 1 << 7;
    pub const FLAG_SLIMY: u16 = 1 << 8;
    pub const FLAG_WITHERED: u16 = 1 << 9;
    pub const FLAG_COLD_RESISTANT: u16 = 1 << 10;
    pub const FLAG_IRRADIATED: u16 = 1 << 11;
    pub const FLAG_STRINGY: u16 = 1 << 12;
    pub const FLAG_STINGLESS: u16 = 1 << 13;
    pub const FLAG_MUNCHIES: u16 = 1 << 14;

    pub fn has_flag(&self, flag: u16) -> bool {
        (self.flags & flag) != 0
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FlowerTagDef {
    pub tag: &'static str,
    pub entries: &'static [&'static str],
}

#[derive(Debug, Clone, Copy)]
pub struct RecipeOutput {
    pub item: &'static str,
    pub bee_type: &'static str,
    pub min: u32,
    pub max: u32,
    pub chance: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct HiveProduceRecipe {
    pub bee: &'static str,
    pub outputs: &'static [RecipeOutput],
}

#[derive(Debug, Clone, Copy)]
pub struct CentrifugeRecipe {
    pub item: &'static str,
    pub bee_type: &'static str,
    pub outputs: &'static [RecipeOutput],
    pub fluid_id: &'static str,
    pub fluid_mb: u32,
    pub processing_time: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct BreedingRecipe {
    pub parent1: &'static str,
    pub parent2: &'static str,
    pub offspring: &'static str,
    pub chance: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct BeeConversionRecipe {
    pub source: &'static str,
    pub item: &'static str,
    pub result: &'static str,
    pub chance: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct BlockConversionRecipe {
    pub bee: &'static str,
    pub from_block: &'static str,
    pub to_block: &'static str,
    pub chance: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct ItemConversionRecipe {
    pub bee: &'static str,
    pub from_item: &'static str,
    pub to_item: &'static str,
    pub chance: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct BottlerRecipe {
    pub fluid_id: &'static str,
    pub fluid_mb: u32,
    pub input: &'static str,
    pub output: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct BeeSpawningRecipe {
    pub nest: &'static str,
    pub bees: &'static [&'static str],
}
