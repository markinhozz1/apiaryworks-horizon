//! Pure deterministic machine state & upgrade math for all Productive Bees machines.

use crate::config::*;
use crate::genetics::BeeGenes;

/// Compact summary of the 4 upgrade slots inside any Productive Bees machine/hive.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpgradeSummary {
    pub productivity_1: u32,
    pub productivity_2: u32,
    pub productivity_3: u32,
    pub productivity_4: u32,
    pub time_1: u32,
    pub time_2: u32,
    pub simulator: bool,
    pub block: bool,
    pub anti_teleport: bool,
    pub child: bool,
    pub adult: bool,
    pub filter: bool,
    pub gene_sampler: u32,
    pub range: u32,
    pub stability: u32,
    pub pollen_sieve: bool,
}

impl UpgradeSummary {
    pub fn from_ids<'a>(ids: impl IntoIterator<Item = &'a str>) -> Self {
        let mut s = Self::default();
        for id in ids {
            let short = id.rsplit(':').next().unwrap_or(id);
            match short {
                "upgrade_productivity" => s.productivity_1 += 1,
                "upgrade_productivity_2" => s.productivity_2 += 1,
                "upgrade_productivity_3" => {
                    s.productivity_3 += 1;
                    s.simulator = true; // T3 includes simulator
                }
                "upgrade_productivity_4" => {
                    s.productivity_4 += 1;
                    s.simulator = true; // T4 includes simulator + block
                    s.block = true;
                }
                "upgrade_time" => s.time_1 += 1,
                "upgrade_time_2" => s.time_2 += 1,
                "upgrade_simulator" => s.simulator = true,
                "upgrade_block" => s.block = true,
                "upgrade_anti_teleport" => s.anti_teleport = true,
                "upgrade_child" => s.child = true,
                "upgrade_adult" => s.adult = true,
                "upgrade_entity_filter" => s.filter = true,
                "upgrade_gene_sampler" => s.gene_sampler += 1,
                "upgrade_range" => s.range += 1,
                "upgrade_stability" => s.stability += 1,
                "upgrade_pollen_sieve" => s.pollen_sieve = true,
                _ => {}
            }
        }
        s
    }

    /// Total productivity multiplier matching `ProductiveBeesConfig.Upgrades`.
    pub fn productivity_multiplier(&self) -> f32 {
        let mut m = 1.0_f32;
        m *= UPGRADE_PRODUCTIVITY_1.powi(self.productivity_1 as i32);
        m *= UPGRADE_PRODUCTIVITY_2.powi(self.productivity_2 as i32);
        m *= UPGRADE_PRODUCTIVITY_3.powi(self.productivity_3 as i32);
        m *= UPGRADE_PRODUCTIVITY_4.powi(self.productivity_4 as i32);
        m
    }

    /// Effective processing duration in ticks after Time I (-15%) and Time II (-30%) upgrades.
    pub fn apply_time_bonus(&self, base_ticks: u32) -> u32 {
        let reduction = (self.time_1 as f32) * UPGRADE_TIME_BONUS
            + (self.time_2 as f32) * (UPGRADE_TIME_BONUS * 2.0);
        let factor = (1.0 - reduction.min(0.95)).max(0.05);
        ((base_ticks as f32) * factor).round().max(1.0) as u32
    }

    pub fn catcher_range(&self) -> i32 {
        2 + self.range as i32
    }

    pub fn sampler_chance(&self) -> f32 {
        (self.gene_sampler as f32 * UPGRADE_SAMPLER_CHANCE).min(1.0)
    }

    pub fn breeding_chance(&self) -> f32 {
        if self.child {
            (UPGRADE_BREEDING_CHANCE + self.stability as f32 * UPGRADE_STABILITY_CHANCE_INCREASE)
                .min(1.0)
        } else {
            0.0
        }
    }
}

/// An inhabitant stored inside an Advanced Beehive, Solitary Nest, or Cryo Stasis block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredBee {
    pub species: String,
    pub name: String,
    pub genes: BeeGenes,
    pub ticks_in_hive: u32,
    pub baby: bool,
}

impl StoredBee {
    pub fn new(species: impl Into<String>, genes: BeeGenes) -> Self {
        let sp = species.into();
        let name = sp.clone();
        Self {
            species: sp,
            name,
            genes,
            ticks_in_hive: 0,
            baby: false,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct BeehiveState {
    pub bees: Vec<StoredBee>,
    pub honey_mb: u32,
    pub expanded: bool,
    pub progress_ticks: u32,
    pub total_cycles: u64,
}

impl BeehiveState {
    pub fn max_bees(&self) -> usize {
        if self.expanded {
            HIVE_EXPANDED_MAX_BEES
        } else {
            HIVE_BASE_MAX_BEES
        }
    }

    pub fn can_add_bee(&self) -> bool {
        self.bees.len() < self.max_bees()
    }

    pub fn add_bee(&mut self, bee: StoredBee) -> bool {
        if !self.can_add_bee() {
            return false;
        }
        self.bees.push(bee);
        true
    }

    /// Advance one tick batch (`delta_ticks`). Returns indices of bees that completed a production cycle.
    pub fn step(&mut self, delta_ticks: u32, upgrades: &UpgradeSummary) -> Vec<usize> {
        let mut produced = Vec::new();
        let required = upgrades.apply_time_bonus(TIME_IN_HIVE);
        for (idx, bee) in self.bees.iter_mut().enumerate() {
            if bee.baby {
                bee.ticks_in_hive = bee.ticks_in_hive.saturating_add(delta_ticks);
                if bee.ticks_in_hive >= 1200 {
                    bee.baby = false;
                    bee.ticks_in_hive = 0;
                }
                continue;
            }
            bee.ticks_in_hive = bee.ticks_in_hive.saturating_add(delta_ticks);
            if bee.ticks_in_hive >= required {
                bee.ticks_in_hive = 0;
                self.honey_mb = self.honey_mb.saturating_add(HONEY_COMB_MB).min(HONEY_BLOCK_MB);
                self.total_cycles += 1;
                produced.push(idx);
            }
        }
        if let Some(first) = self.bees.first() {
            self.progress_ticks = first.ticks_in_hive.min(required);
        } else {
            self.progress_ticks = 0;
        }
        produced
    }
}

#[derive(Debug, Clone, Default)]
pub struct EnergyFluidState {
    pub progress: u32,
    pub max_progress: u32,
    pub energy: u32,
    pub max_energy: u32,
    pub fluid_mb: u32,
    pub max_fluid_mb: u32,
    pub running: bool,
}

impl EnergyFluidState {
    pub fn new(max_energy: u32, max_fluid_mb: u32, max_progress: u32) -> Self {
        Self {
            progress: 0,
            max_progress,
            energy: 0,
            max_energy,
            fluid_mb: 0,
            max_fluid_mb,
            running: false,
        }
    }

    pub fn progress_pct(&self) -> i32 {
        if self.max_progress == 0 {
            0
        } else {
            ((self.progress.min(self.max_progress) as u64 * 100) / self.max_progress as u64) as i32
        }
    }

    pub fn energy_pct(&self) -> i32 {
        if self.max_energy == 0 {
            0
        } else {
            ((self.energy.min(self.max_energy) as u64 * 100) / self.max_energy as u64) as i32
        }
    }

    pub fn fluid_pct(&self) -> i32 {
        if self.max_fluid_mb == 0 {
            0
        } else {
            ((self.fluid_mb.min(self.max_fluid_mb) as u64 * 100) / self.max_fluid_mb as u64) as i32
        }
    }

    /// Receive up to `amount` FE into buffer; returns accepted FE.
    pub fn receive_energy(&mut self, amount: u32) -> u32 {
        let space = self.max_energy.saturating_sub(self.energy);
        let accepted = space.min(amount);
        self.energy += accepted;
        accepted
    }

    /// Extract up to `amount` FE from buffer; returns extracted FE.
    pub fn extract_energy(&mut self, amount: u32) -> u32 {
        let taken = self.energy.min(amount);
        self.energy -= taken;
        taken
    }

    /// Receive honey mB into fluid tank; returns accepted mB.
    pub fn receive_fluid(&mut self, amount: u32) -> u32 {
        let space = self.max_fluid_mb.saturating_sub(self.fluid_mb);
        let accepted = space.min(amount);
        self.fluid_mb += accepted;
        accepted
    }

    /// Extract honey mB from fluid tank; returns extracted mB.
    pub fn extract_fluid(&mut self, amount: u32) -> u32 {
        let taken = self.fluid_mb.min(amount);
        self.fluid_mb -= taken;
        taken
    }

    /// Step Honey Generator: consumes `GENERATOR_HONEY_USE` mB/t and produces `GENERATOR_POWER_GEN` FE/t.
    pub fn step_generator(&mut self, delta_ticks: u32, upgrades: &UpgradeSummary) -> bool {
        let mult = 1 + upgrades.time_1 + upgrades.time_2 * 2;
        let honey_cost = GENERATOR_HONEY_USE * delta_ticks * mult;
        let fe_gain = GENERATOR_POWER_GEN * delta_ticks * mult;
        if self.fluid_mb >= honey_cost && self.energy < self.max_energy {
            self.fluid_mb -= honey_cost;
            self.receive_energy(fe_gain);
            self.running = true;
            true
        } else {
            self.running = false;
            false
        }
    }

    /// Step a processing machine (centrifuge, powered centrifuge, heated centrifuge, breeding chamber, incubator).
    /// Returns `true` when the cycle completes.
    pub fn step_processor(
        &mut self,
        delta_ticks: u32,
        base_duration: u32,
        fe_per_tick: u32,
        upgrades: &UpgradeSummary,
    ) -> bool {
        self.max_progress = upgrades.apply_time_bonus(base_duration);
        let fe_cost = fe_per_tick * delta_ticks;
        if fe_per_tick > 0 && self.energy < fe_cost {
            self.running = false;
            return false;
        }
        if fe_per_tick > 0 {
            self.energy -= fe_cost;
        }
        self.running = true;
        self.progress = self.progress.saturating_add(delta_ticks);
        if self.progress >= self.max_progress {
            self.progress = 0;
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SolitaryNestState {
    pub bees: Vec<StoredBee>,
    pub cooldown_ticks: u32,
    pub spawn_count: u32,
}

impl SolitaryNestState {
    pub fn boost_with_treat(&mut self) {
        self.cooldown_ticks = self.cooldown_ticks.saturating_sub(NEST_SPAWN_COOLDOWN / 2);
    }

    pub fn step(&mut self, delta_ticks: u32) -> bool {
        if self.cooldown_ticks == 0 {
            return false;
        }
        self.cooldown_ticks = self.cooldown_ticks.saturating_sub(delta_ticks);
        if self.cooldown_ticks == 0 {
            self.spawn_count += 1;
            true
        } else {
            false
        }
    }
}

/// Deterministic xorshift/LCG PRNG (zero external deps, WASM-safe).
#[derive(Debug, Clone)]
pub struct MiniRng {
    state: u64,
}

impl MiniRng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: seed.max(0x9E37_79B9_7F4A_7C15),
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.state
    }

    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }

    pub fn range_u32(&mut self, min: u32, max: u32) -> u32 {
        if max <= min {
            return min;
        }
        min + (self.next_u64() as u32 % (max - min + 1))
    }

    pub fn seed(&self) -> u64 {
        self.state
    }
}
