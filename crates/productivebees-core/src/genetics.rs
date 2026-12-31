//! Genetics system matching `GeneAttribute`, `GeneValue`, `GeneGroup` and `GeneIndexer`.

use crate::config::TYPE_GENE_PURITY;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GeneAttribute {
    Type,
    Productivity,
    Endurance,
    Temper,
    Behavior,
    WeatherTolerance,
}

impl GeneAttribute {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Type => "type",
            Self::Productivity => "productivity",
            Self::Endurance => "endurance",
            Self::Temper => "temper",
            Self::Behavior => "behavior",
            Self::WeatherTolerance => "weather_tolerance",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "type" => Some(Self::Type),
            "productivity" => Some(Self::Productivity),
            "endurance" => Some(Self::Endurance),
            "temper" => Some(Self::Temper),
            "behavior" => Some(Self::Behavior),
            "weather_tolerance" => Some(Self::WeatherTolerance),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GeneGroup {
    pub attribute: GeneAttribute,
    pub value: String,
    pub purity: u8,
}

impl GeneGroup {
    pub fn new(attribute: GeneAttribute, value: impl Into<String>, purity: u8) -> Self {
        Self {
            attribute,
            value: value.into(),
            purity: purity.min(100),
        }
    }

    /// Canonical wire format matching Java `GeneGroup`: `"attribute;value;purity"`.
    pub fn encode(&self) -> String {
        format!("{};{};{}", self.attribute.as_str(), self.value, self.purity)
    }

    pub fn decode(s: &str) -> Option<Self> {
        let mut parts = s.splitn(3, ';');
        let attr = GeneAttribute::parse(parts.next()?)?;
        let val = parts.next()?.to_string();
        let purity = parts.next()?.parse::<u8>().ok()?.min(100);
        Some(Self {
            attribute: attr,
            value: val,
            purity,
        })
    }

    /// Combine two compatible genes; returns `Some(merged)` if attribute and value match
    /// and neither is already 100%, capping purity at 100%.
    pub fn combine(&self, other: &GeneGroup) -> Option<GeneGroup> {
        if self.attribute != other.attribute || self.value != other.value {
            return None;
        }
        if self.purity >= 100 || other.purity >= 100 {
            return None;
        }
        let merged = self.purity.saturating_add(other.purity).min(100);
        Some(GeneGroup {
            attribute: self.attribute,
            value: self.value.clone(),
            purity: merged,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeeGenes {
    pub productivity: String,
    pub endurance: String,
    pub temper: String,
    pub behavior: String,
    pub weather_tolerance: String,
}

impl Default for BeeGenes {
    fn default() -> Self {
        Self {
            productivity: "productivity.normal".to_string(),
            endurance: "endurance.normal".to_string(),
            temper: "temper.normal".to_string(),
            behavior: "behavior.diurnal".to_string(),
            weather_tolerance: "weather_tolerance.none".to_string(),
        }
    }
}

impl BeeGenes {
    pub fn productivity_bonus(&self) -> u32 {
        match self.productivity.as_str() {
            "productivity.very_high" => 3,
            "productivity.high" => 2,
            "productivity.medium" => 1,
            _ => 0,
        }
    }

    pub fn max_health(&self) -> f32 {
        match self.endurance.as_str() {
            "endurance.weak" => 6.0,
            "endurance.medium" => 20.0,
            "endurance.strong" => 30.0,
            _ => 10.0,
        }
    }

    pub fn works_at_night(&self) -> bool {
        matches!(
            self.behavior.as_str(),
            "behavior.nocturnal" | "behavior.metaturnal"
        )
    }

    pub fn works_in_rain(&self) -> bool {
        matches!(
            self.weather_tolerance.as_str(),
            "weather_tolerance.rain" | "weather_tolerance.any"
        )
    }

    pub fn apply_gene(&mut self, gene: &GeneGroup) -> bool {
        if gene.purity < 100 {
            return false;
        }
        match gene.attribute {
            GeneAttribute::Productivity => self.productivity = gene.value.clone(),
            GeneAttribute::Endurance => self.endurance = gene.value.clone(),
            GeneAttribute::Temper => self.temper = gene.value.clone(),
            GeneAttribute::Behavior => self.behavior = gene.value.clone(),
            GeneAttribute::WeatherTolerance => self.weather_tolerance = gene.value.clone(),
            GeneAttribute::Type => return false,
        }
        true
    }

    /// Average/inherit genes from two parents deterministically with an LCG roll.
    pub fn inherit(a: &BeeGenes, b: &BeeGenes, seed: &mut u64) -> BeeGenes {
        let mut pick = |x: &str, y: &str| -> String {
            *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            if (*seed >> 33) & 1 == 0 {
                x.to_string()
            } else {
                y.to_string()
            }
        };
        BeeGenes {
            productivity: pick(&a.productivity, &b.productivity),
            endurance: pick(&a.endurance, &b.endurance),
            temper: pick(&a.temper, &b.temper),
            behavior: pick(&a.behavior, &b.behavior),
            weather_tolerance: pick(&a.weather_tolerance, &b.weather_tolerance),
        }
    }

    pub fn encode(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}",
            self.productivity, self.endurance, self.temper, self.behavior, self.weather_tolerance
        )
    }

    pub fn decode(s: &str) -> Self {
        let parts: Vec<&str> = s.split('|').collect();
        if parts.len() != 5 {
            return Self::default();
        }
        Self {
            productivity: parts[0].to_string(),
            endurance: parts[1].to_string(),
            temper: parts[2].to_string(),
            behavior: parts[3].to_string(),
            weather_tolerance: parts[4].to_string(),
        }
    }

    /// Extract a random attribute gene (or type gene) from a bee.
    pub fn sample_type_gene(species: &str) -> GeneGroup {
        GeneGroup::new(GeneAttribute::Type, species, TYPE_GENE_PURITY)
    }
}

/// Pure combiner step for a 104-slot `GeneIndexer`: finds the first pair of incomplete
/// matching genes and merges them into one higher-purity gene.
/// Returns `Some((dst_slot, src_slot, merged))`.
pub fn gene_indexer_step(slots: &[Option<GeneGroup>]) -> Option<(usize, usize, GeneGroup)> {
    for i in 0..slots.len() {
        let Some(ref a) = slots[i] else { continue };
        if a.purity >= 100 {
            continue;
        }
        for j in (i + 1)..slots.len() {
            let Some(ref b) = slots[j] else { continue };
            if let Some(merged) = a.combine(b) {
                return Some((i, j, merged));
            }
        }
    }
    None
}
