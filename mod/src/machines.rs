//! Machine tick logic & upgrade helpers for all ApiaryWorks block entities.

use crate::data::{insert_into_range, read_bee_genes, read_bee_type, read_gene_group, shrink_slot};
use mod_api::{Host, ItemStack};
use productivebees_core::{
    BREEDING_CHAMBER_ENERGY_CAPACITY, BREEDING_CHAMBER_INV_SLOTS, BREEDING_CHAMBER_POWER_USE,
    BREEDING_CHAMBER_PROCESSING_TIME, BeeGenes, BeehiveState, CENTRIFUGE_FLUID_CAPACITY,
    CENTRIFUGE_INV_SLOTS, CENTRIFUGE_POWERED_PROCESSING_TIME, CENTRIFUGE_POWER_USE,
    CENTRIFUGE_PROCESSING_TIME, EnergyFluidState, HONEY_BLOCK_MB, HONEY_BOTTLE_MB,
    HONEY_GENERATOR_ENERGY_CAPACITY, HONEY_GENERATOR_FLUID_CAPACITY, HONEY_GENERATOR_INV_SLOTS,
    INCUBATOR_ENERGY_CAPACITY, INCUBATOR_INV_SLOTS, INCUBATOR_POWER_USE,
    INCUBATOR_PROCESSING_TIME, INCUBATOR_TREAT_USE, MiniRng, POWERED_CENTRIFUGE_ENERGY_CAPACITY,
    StoredBee, UpgradeSummary, find_bee, find_bottler_recipe, find_breeding_recipe,
    find_centrifuge_recipe, find_hive_produce, matches_flower, roll_outputs,
};

pub fn read_upgrades(host: &dyn Host, items: &[Option<ItemStack>], start: usize) -> UpgradeSummary {
    let mut ids: Vec<String> = Vec::new();
    for s in items.iter().skip(start).flatten() {
        ids.push(s.item().id(host));
    }
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    UpgradeSummary::from_ids(refs)
}

/// Step an Advanced Beehive (handles simulation, flower checking, honey filling, and comb/comb-block production).
pub fn tick_beehive(
    host: &dyn Host,
    items: &mut [Option<ItemStack>],
    hive: &mut BeehiveState,
    feeder_items: &[String],
    rng: &mut MiniRng,
    delta_ticks: u32,
) -> bool {
    let upg = read_upgrades(host, items, 12);
    let produced = hive.step(delta_ticks, &upg);
    let mut changed = !produced.is_empty();

    let mult = upg.productivity_multiplier();
    for idx in produced {
        let Some(bee) = hive.bees.get(idx) else {
            continue;
        };
        let species = bee.species.clone();
        let gene_bonus = bee.genes.productivity_bonus() as f32 * 0.25;

        // If simulation upgrade is active and feeder has items, verify flower match when applicable
        if upg.simulator && !feeder_items.is_empty() {
            if let Some(def) = find_bee(&species) {
                let ok = feeder_items.iter().any(|fi| matches_flower(def, fi));
                if !ok {
                    continue;
                }
            }
        }

        if let Some(recipe) = find_hive_produce(&species) {
            let outs = roll_outputs(recipe.outputs, mult + gene_bonus, rng);
            for (item_id, btype, qty) in outs {
                if upg.block && item_id == "apiaryworks:configurable_honeycomb" {
                    // Block upgrade upgrades honeycomb drops into comb blocks
                    let _ = insert_into_range(
                        host,
                        items,
                        0,
                        10,
                        "apiaryworks:configurable_comb",
                        btype,
                        (qty / 4).max(1),
                    );
                } else {
                    let _ = insert_into_range(host, items, 0, 10, item_id, btype, qty);
                }
            }
        } else {
            let _ = insert_into_range(host, items, 0, 10, "minecraft:honeycomb", "", 1);
        }

        // Bottle filling slot (index 10)
        if hive.honey_mb >= HONEY_BOTTLE_MB {
            if let Some(Some(b)) = items.get(10) {
                if b.item().id(host) == "minecraft:glass_bottle" {
                    let added = insert_into_range(host, items, 0, 10, "minecraft:honey_bottle", "", 1);
                    if added > 0 {
                        shrink_slot(items, 10, 1);
                        hive.honey_mb -= HONEY_BOTTLE_MB;
                        changed = true;
                    }
                }
            }
        }

        // Gene sampler upgrade chance
        if upg.gene_sampler > 0 && rng.next_f32() < upg.sampler_chance() {
            let gg = productivebees_core::BeeGenes::sample_type_gene(&species);
            if let Some(gs) = crate::data::make_gene_item(host, &gg, 1) {
                for slot in items.iter_mut().take(10) {
                    if slot.is_none() {
                        *slot = Some(gs);
                        break;
                    }
                }
            }
        }

        // BaBee upgrade chance (spawn baby bee if space available)
        if upg.child && hive.can_add_bee() && rng.next_f32() < upg.breeding_chance() {
            let mut baby = StoredBee::new(&species, bee.genes.clone());
            baby.baby = true;
            hive.add_bee(baby);
            changed = true;
        }
    }

    changed
}

/// Step Centrifuge / Powered Centrifuge / Heated Centrifuge.
pub fn tick_centrifuge(
    host: &dyn Host,
    items: &mut [Option<ItemStack>],
    st: &mut EnergyFluidState,
    rng: &mut MiniRng,
    powered: bool,
    heated: bool,
    delta_ticks: u32,
) -> bool {
    let upg = read_upgrades(host, items, CENTRIFUGE_INV_SLOTS);
    st.max_fluid_mb = CENTRIFUGE_FLUID_CAPACITY;
    if powered || heated {
        st.max_energy = POWERED_CENTRIFUGE_ENERGY_CAPACITY;
    }

    // Slot 0 = input comb/comb block, 1..9 = outputs, 9 = empty bottle, 10 = bucket
    let Some((in_id, in_bt, is_block)) = items.get(0).and_then(|s| s.as_ref()).map(|s| {
        let id = s.item().id(host);
        let bt = read_bee_type(s).unwrap_or_default();
        let blk = id == "apiaryworks:configurable_comb" || id.ends_with("_comb");
        (id, bt, blk)
    }) else {
        st.progress = 0;
        st.running = false;
        return false;
    };

    let lookup_id = if heated && is_block {
        "apiaryworks:configurable_honeycomb"
    } else {
        &in_id
    };
    let Some(recipe) = find_centrifuge_recipe(lookup_id, &in_bt) else {
        st.progress = 0;
        st.running = false;
        return false;
    };

    let base_dur = if recipe.processing_time > 0 {
        recipe.processing_time
    } else if powered || heated {
        CENTRIFUGE_POWERED_PROCESSING_TIME
    } else {
        CENTRIFUGE_PROCESSING_TIME
    };
    let fe_t = if heated {
        CENTRIFUGE_POWER_USE * 2
    } else if powered {
        CENTRIFUGE_POWER_USE
    } else {
        0
    };

    if st.step_processor(delta_ticks, base_dur, fe_t, &upg) {
        let yield_mult = if heated && is_block { 9.0 } else { 1.0 };
        let outs = roll_outputs(recipe.outputs, yield_mult, rng);
        for (oid, obt, qty) in outs {
            let _ = insert_into_range(host, items, 1, 9, oid, obt, qty);
        }
        let fmb = ((recipe.fluid_mb as f32) * yield_mult) as u32;
        if fmb > 0 {
            st.receive_fluid(fmb);
        } else {
            st.receive_fluid((50.0 * yield_mult) as u32);
        }
        shrink_slot(items, 0, 1);
    }

    // Auto-fill glass bottle in slot 9 or bucket in slot 10
    if st.fluid_mb >= HONEY_BOTTLE_MB {
        if let Some(Some(b)) = items.get(9) {
            if b.item().id(host) == "minecraft:glass_bottle" {
                if insert_into_range(host, items, 1, 9, "minecraft:honey_bottle", "", 1) > 0 {
                    shrink_slot(items, 9, 1);
                    st.extract_fluid(HONEY_BOTTLE_MB);
                }
            }
        }
    }
    if st.fluid_mb >= HONEY_BLOCK_MB {
        if let Some(Some(b)) = items.get(10) {
            if b.item().id(host) == "minecraft:bucket" {
                if insert_into_range(host, items, 1, 9, "apiaryworks:honey_bucket", "", 1) > 0 {
                    shrink_slot(items, 10, 1);
                    st.extract_fluid(HONEY_BLOCK_MB);
                }
            }
        }
    }

    true
}

/// Step Bottler (slot 0 = input container/cage, slots 1..11 = outputs, slot 11 = honey bucket/bottle input).
pub fn tick_bottler(
    host: &dyn Host,
    items: &mut [Option<ItemStack>],
    st: &mut EnergyFluidState,
) -> bool {
    st.max_fluid_mb = productivebees_core::BOTTLER_FLUID_CAPACITY;
    // Drain honey bucket/bottle from slot 11 into internal tank
    if let Some(in_id) = items.get(11).and_then(|s| s.as_ref()).map(|s| s.item().id(host)) {
        if in_id == "apiaryworks:honey_bucket" && st.max_fluid_mb - st.fluid_mb >= HONEY_BLOCK_MB {
            st.receive_fluid(HONEY_BLOCK_MB);
            shrink_slot(items, 11, 1);
            let _ = insert_into_range(host, items, 1, 11, "minecraft:bucket", "", 1);
        } else if in_id == "minecraft:honey_bottle"
            && st.max_fluid_mb - st.fluid_mb >= HONEY_BOTTLE_MB
        {
            st.receive_fluid(HONEY_BOTTLE_MB);
            shrink_slot(items, 11, 1);
            let _ = insert_into_range(host, items, 1, 11, "minecraft:glass_bottle", "", 1);
        }
    }

    // Slot 0 = bottler recipe input (e.g. glass bottle -> honey bottle, or filled bee cage -> gene_bottle)
    let Some(in_stack) = items.get(0).and_then(|s| s.as_ref()).cloned() else {
        st.running = false;
        return false;
    };
    let in_id = in_stack.item().id(host);

    if in_id == "apiaryworks:bee_cage" || in_id == "apiaryworks:sturdy_bee_cage" {
        if let Some(sp) = read_bee_type(&in_stack) {
            let genes = read_bee_genes(&in_stack);
            if let Some(gb) = crate::data::make_gene_bottle(host, &sp, &genes) {
                if let Some(empty) = items.iter_mut().take(11).skip(1).find(|s| s.is_none()) {
                    *empty = Some(gb);
                    shrink_slot(items, 0, 1);
                    let _ = insert_into_range(host, items, 1, 11, "minecraft:glass_bottle", "", 0);
                    return true;
                }
            }
        }
    }

    if let Some(recipe) = find_bottler_recipe(&in_id) {
        if st.fluid_mb >= recipe.fluid_mb {
            if insert_into_range(host, items, 1, 11, recipe.output, "", 1) > 0 {
                st.extract_fluid(recipe.fluid_mb);
                shrink_slot(items, 0, 1);
                return true;
            }
        }
    }
    false
}

/// Step Breeding Chamber (slots: 0=cage, 1=bee1, 2=bee2, 3=breed1, 4=breed2, 5=output; 6..10=upgrades).
pub fn tick_breeding_chamber(
    host: &dyn Host,
    items: &mut [Option<ItemStack>],
    st: &mut EnergyFluidState,
    rng: &mut MiniRng,
    delta_ticks: u32,
) -> bool {
    let upg = read_upgrades(host, items, BREEDING_CHAMBER_INV_SLOTS);
    st.max_energy = BREEDING_CHAMBER_ENERGY_CAPACITY;

    let (Some(cage), Some(b1), Some(b2)) = (
        items.get(0).and_then(|s| s.as_ref()).cloned(),
        items.get(1).and_then(|s| s.as_ref()).cloned(),
        items.get(2).and_then(|s| s.as_ref()).cloned(),
    ) else {
        st.running = false;
        return false;
    };
    let cid = cage.item().id(host);
    if cid != "apiaryworks:bee_cage" && cid != "apiaryworks:sturdy_bee_cage" {
        return false;
    }
    if items.get(5).and_then(|s| s.as_ref()).is_some() {
        return false;
    }
    let (Some(sp1), Some(sp2)) = (read_bee_type(&b1), read_bee_type(&b2)) else {
        return false;
    };
    let Some(recipe) = find_breeding_recipe(&sp1, &sp2) else {
        st.running = false;
        return false;
    };

    if st.step_processor(
        delta_ticks,
        BREEDING_CHAMBER_PROCESSING_TIME,
        BREEDING_CHAMBER_POWER_USE,
        &upg,
    ) {
        let mut seed = rng.next_u64();
        let child_genes = BeeGenes::inherit(&read_bee_genes(&b1), &read_bee_genes(&b2), &mut seed);
        if let Some(out) = crate::data::make_filled_cage(host, cid.ends_with("sturdy_bee_cage"), recipe.offspring, &child_genes) {
            items[5] = Some(out);
            shrink_slot(items, 0, 1);
            shrink_slot(items, 3, 1);
            shrink_slot(items, 4, 1);
        }
    }
    true
}

/// Step Incubator (slots: 0=input cage/egg, 1=catalyst honey_treat/gene, 2=output; 3..7=upgrades).
pub fn tick_incubator(
    host: &dyn Host,
    items: &mut [Option<ItemStack>],
    st: &mut EnergyFluidState,
    delta_ticks: u32,
) -> bool {
    let upg = read_upgrades(host, items, INCUBATOR_INV_SLOTS);
    st.max_energy = INCUBATOR_ENERGY_CAPACITY;

    let (Some(inp), Some(cat)) = (
        items.get(0).and_then(|s| s.as_ref()).cloned(),
        items.get(1).and_then(|s| s.as_ref()).cloned(),
    ) else {
        st.running = false;
        return false;
    };
    if items.get(2).and_then(|s| s.as_ref()).is_some() {
        return false;
    }

    let in_id = inp.item().id(host);
    let cat_id = cat.item().id(host);
    let enough_treat = cat_id == "apiaryworks:honey_treat" && cat.count() >= INCUBATOR_TREAT_USE;
    let is_gene = cat_id == "apiaryworks:gene" && read_gene_group(&cat).is_some_and(|g| g.purity >= 100);
    if !enough_treat && !is_gene {
        st.running = false;
        return false;
    }

    if st.step_processor(delta_ticks, INCUBATOR_PROCESSING_TIME, INCUBATOR_POWER_USE, &upg) {
        let mut out = inp.clone();
        let _ = out.set_count(1);
        if is_gene {
            if let Some(gg) = read_gene_group(&cat) {
                let mut g = read_bee_genes(&out);
                g.apply_gene(&gg);
                crate::data::write_bee_genes(&mut out, &g);
                shrink_slot(items, 1, 1);
            }
        } else if in_id == "apiaryworks:bee_cage" || in_id == "apiaryworks:sturdy_bee_cage" {
            // Incubation complete — upgrade/stamp egg or mature cage
            shrink_slot(items, 1, INCUBATOR_TREAT_USE);
        } else {
            shrink_slot(items, 1, INCUBATOR_TREAT_USE);
        }
        items[2] = Some(out);
        shrink_slot(items, 0, 1);
    }
    true
}

/// Step Honey Generator (slot 0 = honey bucket/bottle input, slot 1 = empty container output; 2..6=upgrades).
pub fn tick_honey_generator(
    host: &dyn Host,
    items: &mut [Option<ItemStack>],
    st: &mut EnergyFluidState,
    delta_ticks: u32,
) -> bool {
    let upg = read_upgrades(host, items, HONEY_GENERATOR_INV_SLOTS);
    st.max_energy = HONEY_GENERATOR_ENERGY_CAPACITY;
    st.max_fluid_mb = HONEY_GENERATOR_FLUID_CAPACITY;

    if let Some(in_id) = items.get(0).and_then(|s| s.as_ref()).map(|s| s.item().id(host)) {
        if in_id == "apiaryworks:honey_bucket" && st.max_fluid_mb - st.fluid_mb >= HONEY_BLOCK_MB {
            st.receive_fluid(HONEY_BLOCK_MB);
            shrink_slot(items, 0, 1);
            let _ = insert_into_range(host, items, 1, 2, "minecraft:bucket", "", 1);
        } else if in_id == "minecraft:honey_bottle" && st.max_fluid_mb - st.fluid_mb >= HONEY_BOTTLE_MB {
            st.receive_fluid(HONEY_BOTTLE_MB);
            shrink_slot(items, 0, 1);
            let _ = insert_into_range(host, items, 1, 2, "minecraft:glass_bottle", "", 1);
        }
    }

    st.step_generator(delta_ticks, &upg)
}
