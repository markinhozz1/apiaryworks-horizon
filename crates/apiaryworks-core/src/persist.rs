//! Deterministic TSV persistence for `<save>/horizon-mod-data/apiaryworks/`.

use crate::genetics::{BeeGenes, GeneGroup};
use crate::machines::{BeehiveState, EnergyFluidState, SolitaryNestState, StoredBee};
use std::collections::BTreeMap;

pub type Pos = [i32; 3];

#[derive(Debug, Clone, Default)]
pub struct PersistedState {
    pub hives: BTreeMap<Pos, BeehiveState>,
    pub machines: BTreeMap<Pos, EnergyFluidState>,
    pub nests: BTreeMap<Pos, SolitaryNestState>,
    pub gene_indexers: BTreeMap<Pos, Vec<Option<GeneGroup>>>,
    pub cryo_bees: BTreeMap<Pos, Vec<StoredBee>>,
}

fn fmt_pos(p: Pos) -> String {
    format!("{},{},{}", p[0], p[1], p[2])
}

fn parse_pos(s: &str) -> Option<Pos> {
    let mut it = s.split(',');
    Some([
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
    ])
}

fn esc(s: &str) -> String {
    s.replace(['\t', '\n', '\r', '^', '~'], "_")
}

impl PersistedState {
    pub fn encode(&self) -> String {
        let mut out = String::new();
        for (pos, h) in &self.hives {
            let bees = h
                .bees
                .iter()
                .map(|b| {
                    format!(
                        "{}~{}~{}~{}~{}",
                        esc(&b.species),
                        esc(&b.name),
                        esc(&b.genes.encode()),
                        b.ticks_in_hive,
                        u8::from(b.baby)
                    )
                })
                .collect::<Vec<_>>()
                .join("^");
            out.push_str(&format!(
                "H\t{}\t{}\t{}\t{}\t{}\t{}\n",
                fmt_pos(*pos),
                h.honey_mb,
                u8::from(h.expanded),
                h.progress_ticks,
                h.total_cycles,
                bees
            ));
        }
        for (pos, m) in &self.machines {
            out.push_str(&format!(
                "M\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                fmt_pos(*pos),
                m.progress,
                m.max_progress,
                m.energy,
                m.max_energy,
                m.fluid_mb,
                m.max_fluid_mb,
                u8::from(m.running)
            ));
        }
        for (pos, n) in &self.nests {
            out.push_str(&format!(
                "N\t{}\t{}\t{}\n",
                fmt_pos(*pos),
                n.cooldown_ticks,
                n.spawn_count
            ));
        }
        for (pos, slots) in &self.gene_indexers {
            let encoded = slots
                .iter()
                .enumerate()
                .filter_map(|(i, g)| g.as_ref().map(|gg| format!("{}:{}", i, gg.encode())))
                .collect::<Vec<_>>()
                .join("^");
            if !encoded.is_empty() {
                out.push_str(&format!("G\t{}\t{}\n", fmt_pos(*pos), encoded));
            }
        }
        for (pos, bees) in &self.cryo_bees {
            let encoded = bees
                .iter()
                .map(|b| {
                    format!(
                        "{}~{}~{}~{}~{}",
                        esc(&b.species),
                        esc(&b.name),
                        esc(&b.genes.encode()),
                        b.ticks_in_hive,
                        u8::from(b.baby)
                    )
                })
                .collect::<Vec<_>>()
                .join("^");
            if !encoded.is_empty() {
                out.push_str(&format!("C\t{}\t{}\n", fmt_pos(*pos), encoded));
            }
        }
        out
    }

    pub fn decode(raw: &str) -> Self {
        let mut st = Self::default();
        for line in raw.lines() {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 2 {
                continue;
            }
            let Some(pos) = parse_pos(cols[1]) else {
                continue;
            };
            match cols[0] {
                "H" if cols.len() >= 7 => {
                    let mut bees = Vec::new();
                    if !cols[6].is_empty() {
                        for chunk in cols[6].split('^') {
                            let f: Vec<&str> = chunk.split('~').collect();
                            if f.len() == 5 {
                                bees.push(StoredBee {
                                    species: f[0].to_string(),
                                    name: f[1].to_string(),
                                    genes: BeeGenes::decode(f[2]),
                                    ticks_in_hive: f[3].parse().unwrap_or(0),
                                    baby: f[4] == "1",
                                });
                            }
                        }
                    }
                    st.hives.insert(
                        pos,
                        BeehiveState {
                            bees,
                            honey_mb: cols[2].parse().unwrap_or(0),
                            expanded: cols[3] == "1",
                            progress_ticks: cols[4].parse().unwrap_or(0),
                            total_cycles: cols[5].parse().unwrap_or(0),
                        },
                    );
                }
                "M" if cols.len() >= 9 => {
                    st.machines.insert(
                        pos,
                        EnergyFluidState {
                            progress: cols[2].parse().unwrap_or(0),
                            max_progress: cols[3].parse().unwrap_or(0),
                            energy: cols[4].parse().unwrap_or(0),
                            max_energy: cols[5].parse().unwrap_or(0),
                            fluid_mb: cols[6].parse().unwrap_or(0),
                            max_fluid_mb: cols[7].parse().unwrap_or(0),
                            running: cols[8] == "1",
                        },
                    );
                }
                "N" if cols.len() >= 4 => {
                    st.nests.insert(
                        pos,
                        SolitaryNestState {
                            bees: Vec::new(),
                            cooldown_ticks: cols[2].parse().unwrap_or(0),
                            spawn_count: cols[3].parse().unwrap_or(0),
                        },
                    );
                }
                "G" if cols.len() >= 3 => {
                    let mut slots = vec![None; crate::config::GENE_INDEXER_SLOTS];
                    for chunk in cols[2].split('^') {
                        if let Some((idx_s, g_s)) = chunk.split_once(':') {
                            if let (Ok(idx), Some(gg)) = (idx_s.parse::<usize>(), GeneGroup::decode(g_s)) {
                                if idx < slots.len() {
                                    slots[idx] = Some(gg);
                                }
                            }
                        }
                    }
                    st.gene_indexers.insert(pos, slots);
                }
                "C" if cols.len() >= 3 => {
                    let mut bees = Vec::new();
                    for chunk in cols[2].split('^') {
                        let f: Vec<&str> = chunk.split('~').collect();
                        if f.len() == 5 {
                            bees.push(StoredBee {
                                species: f[0].to_string(),
                                name: f[1].to_string(),
                                genes: BeeGenes::decode(f[2]),
                                ticks_in_hive: f[3].parse().unwrap_or(0),
                                baby: f[4] == "1",
                            });
                        }
                    }
                    st.cryo_bees.insert(pos, bees);
                }
                _ => {}
            }
        }
        st
    }
}
