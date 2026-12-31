//! `ItemStack` & `minecraft:custom_data` helpers for ApiaryWorks.

use mod_api::{Compound, Host, Identifier, ItemStack, Tag};
use productivebees_core::{BeeGenes, GeneGroup, MOD_ID};

pub const CUSTOM_DATA_KEY: &str = "minecraft:custom_data";
pub const KEY_BEE_TYPE: &str = "apiaryworks:bee_type";
pub const KEY_BEE_NAME: &str = "apiaryworks:bee_name";
pub const KEY_BEE_GENES: &str = "apiaryworks:genes";
pub const KEY_GENE_GROUP: &str = "apiaryworks:gene_group";

pub fn make_stack(host: &dyn Host, item_id: &str, count: u32) -> Option<ItemStack> {
    let full = if item_id.contains(':') {
        item_id.to_string()
    } else {
        format!("{MOD_ID}:{item_id}")
    };
    let ident = Identifier::parse(&full).ok()?;
    let key = host.item_key(&ident)?;
    let mut stack = ItemStack::of(key);
    let _ = stack.set_count(count.max(1));
    Some(stack)
}

fn read_custom_data(stack: &ItemStack) -> Option<Compound> {
    let patch = stack.components()?.as_nbt();
    match patch.get(&CUSTOM_DATA_KEY.into()) {
        Some(Tag::Compound(cd)) => Some(cd.clone()),
        _ => None,
    }
}

fn write_custom_str(stack: &mut ItemStack, key: &str, val: &str) {
    let mut cd = read_custom_data(stack).unwrap_or_default();
    cd.insert(key.into(), Tag::String(val.into()));
    let mut patch = Compound::new();
    patch.insert(CUSTOM_DATA_KEY.into(), Tag::Compound(cd));
    let _ = stack.apply_components(&patch);
}

fn read_custom_str(stack: &ItemStack, key: &str) -> Option<String> {
    let cd = read_custom_data(stack)?;
    match cd.get(&key.into()) {
        Some(Tag::String(s)) => s.to_string().ok(),
        _ => None,
    }
}

pub fn read_bee_type(stack: &ItemStack) -> Option<String> {
    read_custom_str(stack, KEY_BEE_TYPE)
}

pub fn write_bee_type(stack: &mut ItemStack, species: &str) {
    let short = species.rsplit(':').next().unwrap_or(species);
    write_custom_str(stack, KEY_BEE_TYPE, short);
}

pub fn read_bee_genes(stack: &ItemStack) -> BeeGenes {
    read_custom_str(stack, KEY_BEE_GENES)
        .map(|s| BeeGenes::decode(&s))
        .unwrap_or_default()
}

pub fn write_bee_genes(stack: &mut ItemStack, genes: &BeeGenes) {
    write_custom_str(stack, KEY_BEE_GENES, &genes.encode());
}

pub fn read_gene_group(stack: &ItemStack) -> Option<GeneGroup> {
    read_custom_str(stack, KEY_GENE_GROUP).and_then(|s| GeneGroup::decode(&s))
}

pub fn write_gene_group(stack: &mut ItemStack, group: &GeneGroup) {
    write_custom_str(stack, KEY_GENE_GROUP, &group.encode());
}

pub fn make_configurable_comb(host: &dyn Host, bee_type: &str, count: u32) -> Option<ItemStack> {
    let mut s = make_stack(host, "apiaryworks:configurable_honeycomb", count)?;
    if !bee_type.is_empty() {
        write_bee_type(&mut s, bee_type);
    }
    Some(s)
}

pub fn make_filled_cage(
    host: &dyn Host,
    sturdy: bool,
    species: &str,
    genes: &BeeGenes,
) -> Option<ItemStack> {
    let id = if sturdy {
        "apiaryworks:sturdy_bee_cage"
    } else {
        "apiaryworks:bee_cage"
    };
    let mut s = make_stack(host, id, 1)?;
    write_bee_type(&mut s, species);
    write_bee_genes(&mut s, genes);
    write_custom_str(&mut s, KEY_BEE_NAME, species);
    Some(s)
}

pub fn make_gene_item(host: &dyn Host, group: &GeneGroup, count: u32) -> Option<ItemStack> {
    let mut s = make_stack(host, "apiaryworks:gene", count)?;
    write_gene_group(&mut s, group);
    Some(s)
}

pub fn make_gene_bottle(host: &dyn Host, species: &str, genes: &BeeGenes) -> Option<ItemStack> {
    let mut s = make_stack(host, "apiaryworks:gene_bottle", 1)?;
    write_bee_type(&mut s, species);
    write_bee_genes(&mut s, genes);
    Some(s)
}

/// Insert `item_id` (+ optional `bee_type`) into `slots[start..end]`, returning accepted count.
pub fn insert_into_range(
    host: &dyn Host,
    slots: &mut [Option<ItemStack>],
    start: usize,
    end: usize,
    item_id: &str,
    bee_type: &str,
    amount: u32,
) -> u32 {
    if amount == 0 || start >= end || start >= slots.len() {
        return 0;
    }
    let end = end.min(slots.len());
    let mut rem = amount;
    // Pass 1: stack onto matching existing stacks
    for slot in &mut slots[start..end] {
        if rem == 0 {
            break;
        }
        let Some(existing) = slot.as_mut() else {
            continue;
        };
        if existing.item().id(host) != item_id {
            continue;
        }
        let cur_bt = read_bee_type(existing).unwrap_or_default();
        if cur_bt != bee_type {
            continue;
        }
        let max_s = 64u32;
        let cur = existing.count();
        if cur < max_s {
            let add = (max_s - cur).min(rem);
            let _ = existing.set_count(cur + add);
            rem -= add;
        }
    }
    // Pass 2: fill empty slots
    for slot in &mut slots[start..end] {
        if rem == 0 {
            break;
        }
        if slot.is_some() {
            continue;
        }
        let add = rem.min(64);
        let built = if item_id == "apiaryworks:configurable_honeycomb" && !bee_type.is_empty() {
            make_configurable_comb(host, bee_type, add)
        } else {
            let mut st = match make_stack(host, item_id, add) {
                Some(s) => s,
                None => return amount - rem,
            };
            if !bee_type.is_empty() {
                write_bee_type(&mut st, bee_type);
            }
            Some(st)
        };
        if let Some(st) = built {
            *slot = Some(st);
            rem -= add;
        } else {
            break;
        }
    }
    amount - rem
}

/// Decrement a stack in `slots[idx]` by `count`.
pub fn shrink_slot(slots: &mut [Option<ItemStack>], idx: usize, count: u32) {
    if let Some(Some(existing)) = slots.get_mut(idx) {
        let cur = existing.count();
        if cur <= count {
            slots[idx] = None;
        } else {
            let _ = existing.set_count(cur - count);
        }
    }
}
