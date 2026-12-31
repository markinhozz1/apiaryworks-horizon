#!/usr/bin/env python3
"""Generate ApiaryWorks Rust catalog, Horizon data declarations, MC 26.3 recipes, assets, and icon.

Reads from both extracted JARs (override via PB_EXTRACTED / PL_EXTRACTED env vars):
  - $PB_EXTRACTED (default: ../re/extracted/productivebees)
  - $PL_EXTRACTED (default: ../re/extracted/productivelib)
"""

import json
import os
import re
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PB_SRC = Path(os.environ.get("PB_EXTRACTED", str(ROOT.parent / "re" / "extracted" / "productivebees")))
PL_SRC = Path(os.environ.get("PL_EXTRACTED", str(ROOT.parent / "re" / "extracted" / "productivelib")))
MOD = ROOT / "mod"
CORE_SRC = ROOT / "crates" / "productivebees-core" / "src"

MOD_ID = "apiaryworks"
SRC_MOD_ID = "productivebees"

VANILLA_WOODS = [
    "oak", "spruce", "birch", "jungle", "acacia", "dark_oak",
    "mangrove", "cherry", "bamboo", "crimson", "warped",
]
NEST_BLOCKS = [
    "oak_wood_nest", "spruce_wood_nest", "birch_wood_nest", "jungle_wood_nest",
    "acacia_wood_nest", "dark_oak_wood_nest", "mangrove_wood_nest", "cherry_wood_nest",
    "stone_nest", "coarse_dirt_nest", "sand_nest", "snow_nest", "gravel_nest",
    "sugar_cane_nest", "slimy_nest", "glowstone_nest", "soul_sand_nest",
    "nether_quartz_nest", "nether_gold_nest", "nether_brick_nest", "end_stone_nest",
    "obsidian_nest", "bumble_bee_nest", "sugarbag_nest", "warped_bee_nest", "crimson_bee_nest",
]
MACHINE_BLOCKS = [
    ("centrifuge", "minecraft:iron_block", 3.0, "minecraft:iron_block"),
    ("powered_centrifuge", "minecraft:iron_block", 3.5, "minecraft:iron_block"),
    ("heated_centrifuge", "minecraft:iron_block", 4.0, "minecraft:iron_block"),
    ("bottler", "minecraft:iron_block", 3.0, "minecraft:iron_block"),
    ("breeding_chamber", "minecraft:iron_block", 3.0, "minecraft:iron_block"),
    ("incubator", "minecraft:iron_block", 3.0, "minecraft:iron_block"),
    ("gene_indexer", "minecraft:iron_block", 3.0, "minecraft:iron_block"),
    ("catcher", "minecraft:iron_block", 3.0, "minecraft:iron_block"),
    ("honey_generator", "minecraft:iron_block", 3.5, "minecraft:iron_block"),
    ("feeder", "minecraft:oak_planks", 2.0, "minecraft:oak_planks"),
    ("cryo_stasis", "minecraft:iron_block", 3.5, "minecraft:glass"),
    ("jar_oak", "minecraft:glass", 0.6, "minecraft:glass"),
]
DYE_COLORS = [
    "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
]
UTILITY_BLOCKS = [
    ("wax_block", "minecraft:honeycomb_block", 0.8, "minecraft:honeycomb_block"),
    ("amber", "minecraft:glass", 1.5, "minecraft:glass"),
    ("comb_ghostly", "minecraft:honeycomb_block", 0.6, "minecraft:honeycomb_block"),
    ("comb_milky", "minecraft:honeycomb_block", 0.6, "minecraft:honeycomb_block"),
    ("comb_powdery", "minecraft:honeycomb_block", 0.6, "minecraft:honeycomb_block"),
    ("configurable_comb", "minecraft:honeycomb_block", 0.6, "minecraft:honeycomb_block"),
    ("petrified_honey", "minecraft:stone", 2.5, "minecraft:stone"),
    ("quartz_netherrack", "minecraft:netherrack", 1.2, "minecraft:netherrack"),
    ("inactive_dragon_egg", "minecraft:obsidian", 3.0, "minecraft:stone"),
    ("invisible_redstone_block", "minecraft:redstone_block", 0.2, "minecraft:stone"),
    ("bamboo_hive", "minecraft:oak_planks", 1.5, "minecraft:oak_planks"),
    ("dragon_egg_hive", "minecraft:obsidian", 3.0, "minecraft:stone"),
] + [
    (f"{c}_petrified_honey", "minecraft:stone", 2.5, "minecraft:stone") for c in DYE_COLORS
]

FIXED_HIVE_BEES = [
    "dye_bee", "lumber_bee", "quarry_bee", "rancher_bee",
    "collector_bee", "hoarder_bee", "farmer_bee", "creeper_bee", "cupid_bee",
]
FIXED_SOLITARY_BEES = [
    "ashy_mining_bee", "blue_banded_bee", "green_carpenter_bee",
    "yellow_black_carpenter_bee", "chocolate_mining_bee", "digger_bee",
    "leafcutter_bee", "mason_bee", "neon_cuckoo_bee", "nomad_bee",
    "reed_bee", "resin_bee", "sweat_bee",
]
ALL_FIXED_BEES = FIXED_HIVE_BEES + FIXED_SOLITARY_BEES + ["bumble_bee"]

UPGRADE_ITEMS = [
    ("upgrade_base", "Base"),
    ("upgrade_productivity", "Productivity Alpha"),
    ("upgrade_productivity_2", "Productivity Beta"),
    ("upgrade_productivity_3", "Productivity Gamma"),
    ("upgrade_productivity_4", "Productivity Omega"),
    ("upgrade_time", "Time"),
    ("upgrade_time_2", "Time II"),
    ("upgrade_simulator", "Simulation"),
    ("upgrade_block", "Block"),
    ("upgrade_anti_teleport", "Anti-Teleportation"),
    ("upgrade_child", "BaBee"),
    ("upgrade_adult", "AdultBee"),
    ("upgrade_entity_filter", "Filter"),
    ("upgrade_gene_sampler", "Gene Sampler"),
    ("upgrade_range", "Range"),
    ("upgrade_stability", "Stability"),
    ("upgrade_pollen_sieve", "Pollen Sieve"),
]

CORE_ITEMS = [
    ("bee_cage", "minecraft:paper", 16),
    ("sturdy_bee_cage", "minecraft:iron_ingot", 16),
    ("honey_treat", "minecraft:honeycomb", 64),
    ("gene", "minecraft:paper", 64),
    ("gene_bottle", "minecraft:glass_bottle", 16),
    ("honey_bucket", "minecraft:milk_bucket", 1),
    ("milk_bottle", "minecraft:honey_bottle", 16),
    ("bee_bomb", "minecraft:snowball", 16),
    ("bee_bomb_angry", "minecraft:snowball", 16),
    ("nest_locator", "minecraft:compass", 1),
    ("sugarbag", "minecraft:honey_bottle", 16),
    ("sugarbag_honeycomb", "minecraft:honeycomb", 64),
    ("treat_on_a_stick", "minecraft:carrot_on_a_stick", 1),
    ("wax", "minecraft:honeycomb", 64),
    ("bee_nest_diamond_helmet", "minecraft:diamond_helmet", 1),
    ("configurable_honeycomb", "minecraft:honeycomb", 64),
    ("honeycomb_ghostly", "minecraft:honeycomb", 64),
    ("honeycomb_milky", "minecraft:honeycomb", 64),
    ("honeycomb_powdery", "minecraft:honeycomb", 64),
    ("draconic_dust", "minecraft:redstone", 64),
    ("draconic_chunk", "minecraft:amethyst_shard", 64),
    ("wither_skull_chip", "minecraft:bone_meal", 64),
    ("obsidian_shard", "minecraft:flint", 64),
    ("stone_chip", "minecraft:flint", 64),
    ("wood_chip", "minecraft:stick", 64),
    ("spawn_egg_configurable", "minecraft:egg", 64),
] + [
    (f"spawn_egg_{b}", "minecraft:egg", 64) for b in ALL_FIXED_BEES
]

# Common c: tags -> vanilla / productivebees MC 26.3 items
C_TAG_MAP = {
    "c:ingots/iron": "minecraft:iron_ingot",
    "c:ingots/gold": "minecraft:gold_ingot",
    "c:ingots/copper": "minecraft:copper_ingot",
    "c:nuggets/iron": "minecraft:iron_nugget",
    "c:nuggets/gold": "minecraft:gold_nugget",
    "c:gems/diamond": "minecraft:diamond",
    "c:gems/emerald": "minecraft:emerald",
    "c:gems/amethyst": "minecraft:amethyst_shard",
    "c:gems/lapis": "minecraft:lapis_lazuli",
    "c:gems/quartz": "minecraft:quartz",
    "c:gems/prismarine": "minecraft:prismarine_shard",
    "c:dusts/redstone": "minecraft:redstone",
    "c:dusts/glowstone": "minecraft:glowstone_dust",
    "c:dusts/draconic": "productivebees:draconic_dust",
    "c:fragments/draconic": "productivebees:draconic_dust",
    "c:rods/wooden": "minecraft:stick",
    "c:rods/blaze": "minecraft:blaze_rod",
    "c:ender_pearls": "minecraft:ender_pearl",
    "c:nether_stars": "minecraft:nether_star",
    "c:glass_blocks": "minecraft:glass",
    "c:glass_panes": "minecraft:glass_pane",
    "c:chests": "minecraft:chest",
    "c:chests/wooden": "minecraft:chest",
    "c:workbenches": "minecraft:crafting_table",
    "c:storage_blocks/iron": "minecraft:iron_block",
    "c:storage_blocks/gold": "minecraft:gold_block",
    "c:storage_blocks/copper": "minecraft:copper_block",
    "c:storage_blocks/diamond": "minecraft:diamond_block",
    "c:storage_blocks/emerald": "minecraft:emerald_block",
    "c:storage_blocks/coal": "minecraft:coal_block",
    "c:storage_blocks/lapis": "minecraft:lapis_block",
    "c:storage_blocks/redstone": "minecraft:redstone_block",
    "c:storage_blocks/quartz": "minecraft:quartz_block",
    "c:storage_blocks/honeycombs": "minecraft:honeycomb_block",
    "c:storage_blocks/wax": "productivebees:wax_block",
    "c:wax": "productivebees:wax",
    "c:honeycombs": "minecraft:honeycomb",
    "c:buckets/honey": "productivebees:honey_bucket",
    "c:buckets/milk": "minecraft:milk_bucket",
    "c:bottles/honey": "minecraft:honey_bottle",
    "c:bottles/milk": "productivebees:milk_bottle",
    "c:strings": "minecraft:string",
    "c:feathers": "minecraft:feather",
    "c:leather": "minecraft:leather",
    "c:slime_balls": "minecraft:slime_ball",
    "c:bones": "minecraft:bone",
    "c:gunpowders": "minecraft:gunpowder",
    "c:stones": "minecraft:stone",
    "c:cobblestones": "minecraft:cobblestone",
    "c:sands": "minecraft:sand",
    "c:gravels": "minecraft:gravel",
    "c:obsidians": "minecraft:obsidian",
    "c:end_stones": "minecraft:end_stone",
    "c:netherracks": "minecraft:netherrack",
    "c:mushrooms": "minecraft:red_mushroom",
    "c:crops/wheat": "minecraft:wheat",
    "c:foods/honey": "minecraft:honey_bottle",
    "c:pollens": "minecraft:dandelion",
    "c:player_workstations/crafting_tables": "minecraft:crafting_table",
    "c:player_workstations/furnaces": "minecraft:furnace",
    "c:bricks/nether": "minecraft:nether_brick",
    "c:raw_materials/iron": "minecraft:raw_iron",
    "c:raw_materials/gold": "minecraft:raw_gold",
    "c:raw_materials/copper": "minecraft:raw_copper",
}

WORKSPACE_MODS = {
    "mysticalagriculture", "ae2", "extendedae", "create",
    "create_enchantment_industry", "farmersdelight", "apotheosis", "cobblemon",
}


def write_json(path: Path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_text(path: Path, text: str):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")


def rs(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def parse_hex_color(s, default=0xFFD700):
    if not s or not isinstance(s, str):
        return default
    s = s.strip().lstrip("#")
    if len(s) == 6:
        try:
            return int(s, 16)
        except ValueError:
            return default
    return default


def title_case_id(name: str) -> str:
    return " ".join(w.capitalize() for w in name.replace("_", " ").split())


def extract_item_id(obj):
    if isinstance(obj, list) and obj:
        return extract_item_id(obj[0])
    if isinstance(obj, str):
        return obj.replace("productivelib:", f"{MOD_ID}:")
    if isinstance(obj, dict):
        if "item" in obj and isinstance(obj["item"], str):
            return obj["item"].replace("productivelib:", f"{MOD_ID}:")
        if "items" in obj and isinstance(obj["items"], str):
            return obj["items"].replace("productivelib:", f"{MOD_ID}:")
        if "id" in obj and isinstance(obj["id"], str):
            return obj["id"].replace("productivelib:", f"{MOD_ID}:")
        if "tag" in obj and isinstance(obj["tag"], str):
            t = obj["tag"]
            if t in C_TAG_MAP:
                return C_TAG_MAP[t]
            if t.startswith("c:dyes/"):
                return f"minecraft:{t.split('/')[-1]}_dye"
            return "#" + t
        if "item" in obj and isinstance(obj["item"], dict):
            return extract_item_id(obj["item"])
    return ""


def extract_bee_type(obj):
    if isinstance(obj, dict):
        comps = obj.get("components")
        if isinstance(comps, dict) and "productivebees:bee_type" in comps:
            bt = comps["productivebees:bee_type"]
            return bt.split(":")[-1]
        if "item" in obj and isinstance(obj["item"], dict):
            return extract_bee_type(obj["item"])
    return ""


def load_lang():
    en = {}
    pt = {}
    pb_en = PB_SRC / "assets" / "productivebees" / "lang" / "en_us.json"
    if pb_en.is_file():
        en.update(json.loads(pb_en.read_text(encoding="utf-8")))
    for src, dst in [("en_us.json", en), ("pt_br.json", pt)]:
        p = PL_SRC / "assets" / "productivelib" / "lang" / src
        if p.is_file():
            data = json.loads(p.read_text(encoding="utf-8"))
            for k, v in data.items():
                dst[k.replace("productivelib", MOD_ID)] = v
    return en, pt


def load_flower_tags():
    tags = {}
    tdir = PB_SRC / "data" / "productivebees" / "tags" / "block" / "flowers"
    if tdir.is_dir():
        for p in sorted(tdir.rglob("*.json")):
            rel = p.relative_to(PB_SRC / "data" / "productivebees" / "tags" / "block").as_posix()[:-5]
            tag_id = f"productivebees:{rel}"
            obj = json.loads(p.read_text(encoding="utf-8"))
            vals = []
            for v in obj.get("values", []):
                vid = v if isinstance(v, str) else v.get("id", "")
                if vid:
                    vals.append(vid)
            tags[tag_id] = vals
    return tags


def load_bees(en_lang):
    bees = []
    bdir = PB_SRC / "data" / "productivebees" / "productivebees"
    for p in sorted(bdir.rglob("*.json")):
        rel = p.relative_to(bdir).as_posix()
        name = p.stem
        category = rel.split("/")[0] if "/" in rel else "core"
        obj = json.loads(p.read_text(encoding="utf-8"))
        conds = obj.get("neoforge:conditions") or obj.get("conditions") or []
        req_mods = set()
        for c in conds:
            if isinstance(c, dict):
                if c.get("modid"):
                    req_mods.add(c["modid"])
                for v in c.get("values", []):
                    if isinstance(v, dict) and v.get("modid"):
                        req_mods.add(v["modid"])
        active_default = (not conds) or bool(req_mods & WORKSPACE_MODS)
        display = en_lang.get(f"entity.productivebees.{name}_bee", title_case_id(name) + " Bee")
        flower = (
            obj.get("flowerBlock")
            or obj.get("flowerTag")
            or obj.get("flowerItem")
            or obj.get("flowerFluid")
            or "minecraft:flowers"
        )
        flower_kind = (
            "block" if "flowerBlock" in obj
            else "tag" if "flowerTag" in obj
            else "item" if "flowerItem" in obj
            else "fluid" if "flowerFluid" in obj
            else "tag"
        )
        attrs = obj.get("attributes", {}) if isinstance(obj.get("attributes"), dict) else {}
        flags = 0
        flag_bits = [
            "fireproof", "translucent", "waterproof", "selfheal", "draconic",
            "blinding", "redstoned", "teleporting", "slimy", "withered",
            "coldResistant", "irradiated", "stringy", "stingless", "munchies",
        ]
        for idx, fb in enumerate(flag_bits):
            if obj.get(fb) is True:
                flags |= (1 << idx)
        bees.append({
            "id": name,
            "display": display,
            "category": category,
            "active_default": active_default,
            "primary": parse_hex_color(obj.get("primaryColor"), 0xF0C040),
            "secondary": parse_hex_color(obj.get("secondaryColor"), 0x604020),
            "particle": parse_hex_color(obj.get("particleColor"), 0xFFD060),
            "flower": str(flower),
            "flower_kind": flower_kind,
            "renderer": str(obj.get("renderer", "default")),
            "size": float(obj.get("size", 1.0)),
            "flags": flags,
            "nesting": str(obj.get("nestingPreference", "")),
            "breeding_item": str(obj.get("breedingItem", "")),
            "breeding_count": int(obj.get("breedingItemCount", 1)),
            "productivity": str(attrs.get("productivity", "productivity.normal")),
            "endurance": str(attrs.get("endurance", "endurance.normal")),
            "temper": str(attrs.get("temper", "temper.normal")),
            "behavior": str(attrs.get("behavior", "behavior.diurnal")),
            "weather": str(attrs.get("weather_tolerance", "weather_tolerance.none")),
            "req_mods": ",".join(sorted(req_mods)),
        })
    # Deduplicate by id keeping first
    seen = set()
    out = []
    for b in bees:
        if b["id"] not in seen:
            seen.add(b["id"])
            out.append(b)
    return out


def load_pb_recipes():
    rdir = PB_SRC / "data" / "productivebees" / "recipe"
    hive_produce = []
    centrifuge = []
    breeding = []
    conversion = []
    block_conv = []
    item_conv = []
    bottler = []
    spawning = []
    fishing = []

    for p in sorted(rdir.rglob("*.json")):
        try:
            d = json.loads(p.read_text(encoding="utf-8"))
        except Exception:
            continue
        t = d.get("type", "")
        if t == "productivebees:advanced_beehive":
            bee = str(d.get("ingredient", "")).split(":")[-1]
            if not bee:
                continue
            outs = []
            for r in d.get("results", []):
                item_obj = r.get("item", {})
                iid = extract_item_id(item_obj)
                btype = extract_bee_type(item_obj)
                chance = float(r.get("chance", 1.0))
                mn = int(r.get("min", 1))
                mx = int(r.get("max", mn))
                if iid:
                    outs.append((iid, btype, mn, mx, chance))
            if outs:
                hive_produce.append((bee, outs))

        elif t == "productivebees:centrifuge":
            ing = d.get("ingredient", {})
            iid = extract_item_id(ing)
            btype = extract_bee_type(ing)
            if not iid:
                continue
            outs = []
            for r in d.get("outputs", []):
                item_obj = r.get("item", {})
                oid = extract_item_id(item_obj)
                obt = extract_bee_type(item_obj)
                chance = float(r.get("chance", 1.0))
                mn = int(r.get("min", r.get("count", 1)))
                mx = int(r.get("max", mn))
                if oid:
                    outs.append((oid, obt, mn, mx, chance))
            fluid = d.get("fluid", {}) if isinstance(d.get("fluid"), dict) else {}
            fluid_id = str(fluid.get("fluid", ""))
            fluid_mb = int(fluid.get("amount", 0))
            if fluid_id == "productivebees:honey" and fluid_mb == 0:
                fluid_mb = 50
            if outs or fluid_mb > 0:
                centrifuge.append((iid, btype, outs, fluid_id, fluid_mb, int(d.get("processingtime", 0))))

        elif t == "productivebees:bee_breeding":
            p1 = str(d.get("parent1", "")).split(":")[-1]
            p2 = str(d.get("parent2", "")).split(":")[-1]
            off = d.get("offspring", "")
            if isinstance(off, dict):
                off = off.get("name", "")
            off = str(off).split(":")[-1]
            if p1 and p2 and off:
                breeding.append((p1, p2, off, float(d.get("chance", 1.0))))

        elif t == "productivebees:bee_conversion":
            src_bee = str(d.get("source", "")).split(":")[-1]
            res_bee = str(d.get("result", "")).split(":")[-1]
            item_id = extract_item_id(d.get("item", {}))
            if src_bee and res_bee and item_id:
                conversion.append((src_bee, item_id, res_bee, float(d.get("chance", 1.0))))

        elif t == "productivebees:block_conversion":
            bees_list = d.get("bees", [])
            if isinstance(bees_list, str):
                bees_list = [bees_list]
            from_b = extract_item_id(d.get("from", {})) or str(d.get("from", {}).get("Name", "") if isinstance(d.get("from"), dict) else "")
            to_b = extract_item_id(d.get("to", {})) or str(d.get("to", {}).get("Name", "") if isinstance(d.get("to"), dict) else "")
            if bees_list and from_b and to_b:
                for b in bees_list:
                    block_conv.append((str(b).split(":")[-1], from_b, to_b, float(d.get("chance", 1.0))))

        elif t == "productivebees:item_conversion":
            bees_list = d.get("bees", [])
            if isinstance(bees_list, str):
                bees_list = [bees_list]
            from_i = extract_item_id(d.get("ingredients", d.get("from", {})))
            to_i = extract_item_id(d.get("result", d.get("to", {})))
            if bees_list and from_i and to_i:
                for b in bees_list:
                    item_conv.append((str(b).split(":")[-1], from_i, to_i, float(d.get("chance", 1.0))))

        elif t == "productivebees:bottler":
            fl = d.get("fluid", {}) if isinstance(d.get("fluid"), dict) else {}
            fluid_id = str(fl.get("fluid", ""))
            fluid_mb = int(fl.get("amount", 0))
            ing_id = extract_item_id(d.get("ingredient", d.get("item", {})))
            res_id = extract_item_id(d.get("result", {}))
            if ing_id and res_id:
                bottler.append((fluid_id, fluid_mb, ing_id, res_id))

        elif t == "productivebees:bee_spawning":
            nest = extract_item_id(d.get("ingredient", {}))
            outs = []
            for r in d.get("results", []):
                bid = (r if isinstance(r, str) else str(r.get("bee", ""))).split(":")[-1]
                if bid:
                    outs.append(bid)
            if nest and outs:
                spawning.append((nest, outs))

        elif t == "productivebees:bee_fishing":
            bid = str(d.get("bee", "")).split(":")[-1]
            chance = float(d.get("chance", 0.05))
            if bid:
                fishing.append((bid, chance))

    # Dedup hive_produce by bee
    hp_seen = set()
    hp_u = []
    for bee, outs in hive_produce:
        if bee not in hp_seen:
            hp_seen.add(bee)
            hp_u.append((bee, outs))

    # Dedup centrifuge by (item, bee_type)
    c_seen = set()
    c_u = []
    for row in centrifuge:
        k = (row[0], row[1])
        if k not in c_seen:
            c_seen.add(k)
            c_u.append(row)

    return {
        "hive_produce": hp_u,
        "centrifuge": c_u,
        "breeding": breeding,
        "conversion": conversion,
        "block_conv": block_conv,
        "item_conv": item_conv,
        "bottler": bottler,
        "spawning": spawning,
        "fishing": fishing,
    }


def generate_catalog_rs(bees, flower_tags, recipes):
    lines = [
        "// @generated by scripts/generate_assets_and_catalog.py — DO NOT EDIT MANUALLY.",
        "",
        "use crate::types::{",
        "    BeeConversionRecipe, BeeDef, BeeSpawningRecipe, BlockConversionRecipe,",
        "    BottlerRecipe, BreedingRecipe, CentrifugeRecipe, FlowerTagDef,",
        "    HiveProduceRecipe, ItemConversionRecipe, RecipeOutput, UpgradeDef,",
        "};",
        "",
        "pub const VANILLA_WOODS: &[&str] = &[",
        "    " + ", ".join(rs(w) for w in VANILLA_WOODS),
        "];",
        "",
        "pub const NEST_BLOCKS: &[&str] = &[",
    ]
    for n in NEST_BLOCKS:
        lines.append(f"    {rs(n)},")
    lines += [
        "];",
        "",
        "pub const FIXED_HIVE_BEES: &[&str] = &[",
    ]
    for b in FIXED_HIVE_BEES:
        lines.append(f"    {rs(b)},")
    lines += [
        "];",
        "",
        "pub const FIXED_SOLITARY_BEES: &[&str] = &[",
    ]
    for b in FIXED_SOLITARY_BEES:
        lines.append(f"    {rs(b)},")
    lines += [
        "];",
        "",
        "pub const ALL_FIXED_BEES: &[&str] = &[",
    ]
    for b in ALL_FIXED_BEES:
        lines.append(f"    {rs(b)},")
    lines += [
        "];",
        "",
        "pub const UPGRADE_ITEMS: &[UpgradeDef] = &[",
    ]
    for uid, label in UPGRADE_ITEMS:
        lines.append(f"    UpgradeDef {{ id: {rs(uid)}, label: {rs(label)} }},")
    lines += [
        "];",
        "",
        "pub const CONFIGURABLE_BEES: &[BeeDef] = &[",
    ]
    for b in bees:
        lines.append(
            f"    BeeDef {{ id: {rs(b['id'])}, display: {rs(b['display'])}, category: {rs(b['category'])}, "
            f"active_default: {'true' if b['active_default'] else 'false'}, "
            f"primary: 0x{b['primary']:06X}, secondary: 0x{b['secondary']:06X}, particle: 0x{b['particle']:06X}, "
            f"flower: {rs(b['flower'])}, flower_kind: {rs(b['flower_kind'])}, "
            f"renderer: {rs(b['renderer'])}, size: {b['size']:.2f}, flags: 0x{b['flags']:04X}, "
            f"nesting: {rs(b['nesting'])}, breeding_item: {rs(b['breeding_item'])}, breeding_count: {b['breeding_count']}, "
            f"productivity: {rs(b['productivity'])}, endurance: {rs(b['endurance'])}, "
            f"temper: {rs(b['temper'])}, behavior: {rs(b['behavior'])}, weather: {rs(b['weather'])}, "
            f"req_mods: {rs(b['req_mods'])} }},"
        )
    lines += [
        "];",
        "",
        "pub const FLOWER_TAGS: &[FlowerTagDef] = &[",
    ]
    for tid, vals in sorted(flower_tags.items()):
        vstr = ", ".join(rs(v) for v in vals)
        lines.append(f"    FlowerTagDef {{ tag: {rs(tid)}, entries: &[{vstr}] }},")
    lines += [
        "];",
        "",
        "pub const HIVE_PRODUCE_RECIPES: &[HiveProduceRecipe] = &[",
    ]
    for bee, outs in recipes["hive_produce"]:
        ostr = ", ".join(
            f"RecipeOutput {{ item: {rs(i)}, bee_type: {rs(bt)}, min: {mn}, max: {mx}, chance: {ch:.4f} }}"
            for i, bt, mn, mx, ch in outs
        )
        lines.append(f"    HiveProduceRecipe {{ bee: {rs(bee)}, outputs: &[{ostr}] }},")
    lines += [
        "];",
        "",
        "pub const CENTRIFUGE_RECIPES: &[CentrifugeRecipe] = &[",
    ]
    for iid, bt, outs, fid, fmb, pt in recipes["centrifuge"]:
        ostr = ", ".join(
            f"RecipeOutput {{ item: {rs(i)}, bee_type: {rs(obt)}, min: {mn}, max: {mx}, chance: {ch:.4f} }}"
            for i, obt, mn, mx, ch in outs
        )
        lines.append(
            f"    CentrifugeRecipe {{ item: {rs(iid)}, bee_type: {rs(bt)}, outputs: &[{ostr}], "
            f"fluid_id: {rs(fid)}, fluid_mb: {fmb}, processing_time: {pt} }},"
        )
    lines += [
        "];",
        "",
        "pub const BREEDING_RECIPES: &[BeeBreedingRecipe] = &[".replace("BeeBreedingRecipe", "BreedingRecipe"),
    ]
    for p1, p2, off, ch in recipes["breeding"]:
        lines.append(f"    BreedingRecipe {{ parent1: {rs(p1)}, parent2: {rs(p2)}, offspring: {rs(off)}, chance: {ch:.4f} }},")
    lines += [
        "];",
        "",
        "pub const CONVERSION_RECIPES: &[BeeConversionRecipe] = &[",
    ]
    for sb, iid, rb, ch in recipes["conversion"]:
        lines.append(f"    BeeConversionRecipe {{ source: {rs(sb)}, item: {rs(iid)}, result: {rs(rb)}, chance: {ch:.4f} }},")
    lines += [
        "];",
        "",
        "pub const BLOCK_CONVERSION_RECIPES: &[BlockConversionRecipe] = &[",
    ]
    for b, fb, tb, ch in recipes["block_conv"]:
        lines.append(f"    BlockConversionRecipe {{ bee: {rs(b)}, from_block: {rs(fb)}, to_block: {rs(tb)}, chance: {ch:.4f} }},")
    lines += [
        "];",
        "",
        "pub const ITEM_CONVERSION_RECIPES: &[ItemConversionRecipe] = &[",
    ]
    for b, fi, ti, ch in recipes["item_conv"]:
        lines.append(f"    ItemConversionRecipe {{ bee: {rs(b)}, from_item: {rs(fi)}, to_item: {rs(ti)}, chance: {ch:.4f} }},")
    lines += [
        "];",
        "",
        "pub const BOTTLER_RECIPES: &[BottlerRecipe] = &[",
    ]
    for fid, fmb, ing, res in recipes["bottler"]:
        lines.append(f"    BottlerRecipe {{ fluid_id: {rs(fid)}, fluid_mb: {fmb}, input: {rs(ing)}, output: {rs(res)} }},")
    lines += [
        "];",
        "",
        "pub const SPAWNING_RECIPES: &[BeeSpawningRecipe] = &[",
    ]
    for nest, outs in recipes["spawning"]:
        ostr = ", ".join(rs(o) for o in outs)
        lines.append(f"    BeeSpawningRecipe {{ nest: {rs(nest)}, bees: &[{ostr}] }},")
    lines += [
        "];",
        "",
        "pub const FISHING_BEES: &[(&str, f32)] = &[",
    ]
    for bid, ch in recipes["fishing"]:
        lines.append(f"    ({rs(bid)}, {ch:.4f}),")
    lines += ["];", ""]

    write_text(CORE_SRC / "catalog.rs", "\n".join(lines))


def convert_ingredient_26_3(v):
    """Convert MC 1.21.1 ingredient object/string to MC 26.3 string format."""
    if isinstance(v, str):
        v = v.replace("productivelib:", f"{MOD_ID}:")
        if v.startswith("#"):
            tag = v[1:]
            if tag in C_TAG_MAP:
                return C_TAG_MAP[tag]
            if tag.startswith("c:dyes/"):
                return f"minecraft:{tag.split('/')[-1]}_dye"
        return v
    if isinstance(v, dict):
        if "item" in v and isinstance(v["item"], str):
            return v["item"].replace("productivelib:", f"{MOD_ID}:")
        if "tag" in v and isinstance(v["tag"], str):
            t = v["tag"]
            if t in C_TAG_MAP:
                return C_TAG_MAP[t]
            if t.startswith("c:dyes/"):
                return f"minecraft:{t.split('/')[-1]}_dye"
            return "#" + t
    if isinstance(v, list) and v:
        return convert_ingredient_26_3(v[0])
    return None


def all_registered_blocks():
    blocks = []
    for w in VANILLA_WOODS:
        blocks.append((f"advanced_{w}_beehive", "minecraft:beehive", 2.0, "minecraft:oak_planks", True))
        blocks.append((f"expansion_box_{w}", "minecraft:oak_planks", 2.0, "minecraft:oak_planks", False))
    for n in NEST_BLOCKS:
        tmpl = "minecraft:stone" if any(k in n for k in ("stone", "nether", "obsidian", "end")) else "minecraft:oak_log"
        blocks.append((n, tmpl, 2.0, tmpl, False))
    for bid, tmpl, hard, snd in MACHINE_BLOCKS:
        blocks.append((bid, tmpl, hard, snd, True))
    for bid, tmpl, hard, snd in UTILITY_BLOCKS:
        blocks.append((bid, tmpl, hard, snd, bid == "dragon_egg_hive"))
    return blocks


def copy_assets_and_generate_data(blocks, en_lang, pt_lang):
    dst_assets = MOD / "assets" / MOD_ID
    dst_data = MOD / "data" / MOD_ID
    dst_assets.mkdir(parents=True, exist_ok=True)
    dst_data.mkdir(parents=True, exist_ok=True)

    # 1. Copy block/item/gui/entity textures from productivebees + productivelib
    src_tex = PB_SRC / "assets" / SRC_MOD_ID / "textures"
    for sub in ("block", "item", "gui", "armor"):
        if (src_tex / sub).is_dir():
            shutil.copytree(src_tex / sub, dst_assets / "textures" / sub, dirs_exist_ok=True)
    # Copy core/fixed bee textures (all 23 fixed + default/base textures)
    ent_src = src_tex / "entity"
    if ent_src.is_dir():
        for p in ent_src.glob("*.png"):
            out = dst_assets / "textures" / "entity" / p.name
            out.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(p, out)
        # Copy bee subdirectories selectively? Actually keep total mod size lean yet 100% covered!
        # All entity/bee textures are only ~2-3 MB total? Let's copy them all cleanly!
        if (ent_src / "bee").is_dir():
            shutil.copytree(ent_src / "bee", dst_assets / "textures" / "entity" / "bee", dirs_exist_ok=True)

    pl_tex = PL_SRC / "assets" / "productivelib" / "textures" / "item"
    if pl_tex.is_dir():
        shutil.copytree(pl_tex, dst_assets / "textures" / "item", dirs_exist_ok=True)

    # 2. Copy blockstates & models from productivebees (only for blocks we register + shared parents)
    registered_block_ids = {b[0] for b in blocks}
    src_bs = PB_SRC / "assets" / SRC_MOD_ID / "blockstates"
    for bid in sorted(registered_block_ids):
        p = src_bs / f"{bid}.json"
        if p.is_file():
            raw = p.read_text(encoding="utf-8")
            # Horizon uses default variants where simple, keep exact blockstate JSON
            write_text(dst_assets / "blockstates" / f"{bid}.json", raw)
        else:
            write_json(dst_assets / "blockstates" / f"{bid}.json", {
                "variants": {"": {"model": f"{MOD_ID}:block/{bid}"}}
            })

    # Copy all block models (small JSONs, preserves all parent refs cleanly)
    src_mb = PB_SRC / "assets" / SRC_MOD_ID / "models" / "block"
    if src_mb.is_dir():
        shutil.copytree(src_mb, dst_assets / "models" / "block", dirs_exist_ok=True)
    # Copy item models from both JARs (rewriting productivelib: -> productivebees:)
    for src_mi in (PB_SRC / "assets" / SRC_MOD_ID / "models" / "item", PL_SRC / "assets" / "productivelib" / "models" / "item"):
        if not src_mi.is_dir():
            continue
        for p in src_mi.glob("*.json"):
            raw = p.read_text(encoding="utf-8").replace("productivelib:", f"{MOD_ID}:")
            write_text(dst_assets / "models" / "item" / p.name, raw)

    # 3. Pre-tint configurable_honeycomb icon with warm golden amber so it looks crisp in UI
    try:
        from PIL import Image
        base_comb = dst_assets / "textures" / "item" / "honeycombs" / "base.png"
        if base_comb.is_file():
            im = Image.open(base_comb).convert("RGBA")
            px = im.load()
            for y in range(im.height):
                for x in range(im.width):
                    r, g, b, a = px[x, y]
                    if a > 0:
                        px[x, y] = (min(255, int(r * 0.98)), min(255, int(g * 0.78)), min(255, int(b * 0.25)), a)
            im.save(dst_assets / "textures" / "item" / "honeycombs" / "base_gold.png")
            write_json(dst_assets / "models" / "item" / "configurable_honeycomb.json", {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{MOD_ID}:item/honeycombs/base_gold"},
            })
    except ImportError:
        pass

    # 4. Generate Horizon block definitions, loot tables, and MC 26.3 items/*.json
    for bid, tmpl, hard, snd, has_be in blocks:
        occludes = bid not in ("jar_oak", "amber", "feeder", "centrifuge", "powered_centrifuge", "heated_centrifuge", "bottler", "invisible_redstone_block")
        bdef = {
            "template": tmpl,
            "properties": {
                "hardness": hard,
                "sounds": snd,
                "occludes": occludes,
            },
        }
        if bid == "feeder":
            bdef["shapes"] = {"default": [[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]]}
            bdef["collision_shapes"] = {"default": [[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]]}
        elif bid == "jar_oak":
            bdef["shapes"] = {"default": [[0.1875, 0.0, 0.1875, 0.8125, 0.8125, 0.8125]]}
            bdef["collision_shapes"] = {"default": [[0.1875, 0.0, 0.1875, 0.8125, 0.8125, 0.8125]]}
        write_json(dst_data / "horizon" / "block" / f"{bid}.json", bdef)

        # Item model definition (items/<id>.json)
        if (dst_assets / "models" / "item" / f"{bid}.json").is_file():
            model_ref = f"{MOD_ID}:item/{bid}"
        elif (dst_assets / "models" / "block" / f"{bid}.json").is_file():
            model_ref = f"{MOD_ID}:block/{bid}"
        elif bid.startswith("advanced_") and bid.endswith("_beehive"):
            w = bid[len("advanced_"):-len("_beehive")]
            model_ref = f"{MOD_ID}:block/tinted_hive/{w}/none"
        elif bid.startswith("expansion_box_"):
            w = bid[len("expansion_box_"):]
            model_ref = f"{MOD_ID}:block/expansion_box/{w}"
        else:
            model_ref = f"{MOD_ID}:block/{bid}"
        write_json(dst_assets / "items" / f"{bid}.json", {
            "model": {"type": "minecraft:model", "model": model_ref}
        })

        # Loot table (self-drop)
        write_json(dst_data / "loot_table" / "blocks" / f"{bid}.json", {
            "type": "minecraft:block",
            "pools": [{
                "rolls": 1,
                "bonus_rolls": 0,
                "entries": [{"type": "minecraft:item", "name": f"{MOD_ID}:{bid}"}],
                "conditions": [{"condition": "minecraft:survives_explosion"}],
            }],
        })

    # 5. Generate Horizon item definitions & items/*.json for core items + upgrades
    all_item_ids = []
    for iid, tmpl, max_stack in CORE_ITEMS:
        all_item_ids.append(iid)
        write_json(dst_data / "horizon" / "item" / f"{iid}.json", {
            "template": tmpl,
            "max_stack_size": max_stack,
        })
        model_ref = f"{MOD_ID}:item/{iid}"
        if not (dst_assets / "models" / "item" / f"{iid}.json").is_file():
            if iid.startswith("spawn_egg_"):
                write_json(dst_assets / "models" / "item" / f"{iid}.json", {
                    "parent": "minecraft:item/template_spawn_egg"
                })
            else:
                model_ref = "minecraft:item/honeycomb"
        write_json(dst_assets / "items" / f"{iid}.json", {
            "model": {"type": "minecraft:model", "model": model_ref}
        })

    for uid, label in UPGRADE_ITEMS:
        all_item_ids.append(uid)
        write_json(dst_data / "horizon" / "item" / f"{uid}.json", {
            "template": "minecraft:paper",
            "max_stack_size": 16,
        })
        write_json(dst_assets / "items" / f"{uid}.json", {
            "model": {"type": "minecraft:model", "model": f"{MOD_ID}:item/{uid}"}
        })
        en_lang.setdefault(f"item.{MOD_ID}.{uid}", f"Upgrade: {label}" if uid != "upgrade_base" else "Upgrade Base")

    # 6. Generate menu JSONs (exact slot counts; gene_indexer uses custom 104-slot mod_screen_open)
    menus = {
        "advanced_beehive": 16,      # 12 I/O + 4 upgrades
        "centrifuge": 15,            # 11 I/O + 4 upgrades
        "powered_centrifuge": 15,    # 11 I/O + 4 upgrades
        "heated_centrifuge": 15,     # 11 I/O + 4 upgrades
        "bottler": 12,               # 12 I/O
        "breeding_chamber": 10,      # 6 I/O + 4 upgrades
        "incubator": 7,              # 3 I/O + 4 upgrades
        "catcher": 15,               # 11 I/O + 4 upgrades
        "honey_generator": 6,        # 2 I/O + 4 upgrades
        "feeder": 3,                 # 3 flower slots
        "cryo_stasis": 3,            # INPUT, CAGE, OUT
        "jar_oak": 1,                # 1 display slot
    }
    for mname, slots in menus.items():
        write_json(dst_data / "horizon" / "menu" / f"{mname}.json", {"slots": slots})

    # 7. Creative tab
    tab_items = (
        [f"{MOD_ID}:{bid}" for bid, *_ in MACHINE_BLOCKS]
        + [f"{MOD_ID}:advanced_{w}_beehive" for w in VANILLA_WOODS]
        + [f"{MOD_ID}:expansion_box_{w}" for w in VANILLA_WOODS]
        + [f"{MOD_ID}:{n}" for n in NEST_BLOCKS]
        + [f"{MOD_ID}:{uid}" for uid, _ in UPGRADE_ITEMS]
        + [f"{MOD_ID}:{iid}" for iid, *_ in CORE_ITEMS]
        + [f"{MOD_ID}:{bid}" for bid, *_ in UTILITY_BLOCKS]
    )
    write_json(dst_data / "horizon" / "creative_tab" / f"{MOD_ID}.json", {
        "title": "ApiaryWorks",
        "icon": f"{MOD_ID}:advanced_oak_beehive",
        "items": tab_items,
    })

    # 8. Convert MC 26.3 crafting & stonecutting recipes from BOTH JARs
    valid_ns_items = registered_block_ids | set(all_item_ids)
    recipe_count = 0

    def process_recipe_file(p: Path, out_name: str):
        nonlocal recipe_count
        try:
            d = json.loads(p.read_text(encoding="utf-8"))
        except Exception:
            return
        rtype = d.get("type", "")
        if rtype not in ("minecraft:crafting_shaped", "minecraft:crafting_shapeless", "minecraft:stonecutting"):
            return
        # Skip recipes requiring external mods to stay loaded
        conds = d.get("neoforge:conditions") or []
        skip = False
        for c in conds:
            if isinstance(c, dict):
                ctype = c.get("type", "")
                if ctype == "neoforge:mod_loaded" and c.get("modid") not in ("productivebees", "minecraft"):
                    skip = True
                if ctype == "neoforge:not" and isinstance(c.get("value"), dict):
                    nv = c["value"]
                    if nv.get("type") == "neoforge:mod_loaded" and nv.get("modid") == "productivebees":
                        skip = True
        if skip:
            return

        res = d.get("result", {})
        if isinstance(res, dict) and isinstance(res.get("id"), str):
            rid = res["id"].replace("productivelib:", f"{MOD_ID}:")
            if rid.startswith(f"{MOD_ID}:") and rid.split(":", 1)[1] not in valid_ns_items:
                return
            res["id"] = rid
            d["result"] = res
        elif isinstance(res, str):
            rid = res.replace("productivelib:", f"{MOD_ID}:")
            if rid.startswith(f"{MOD_ID}:") and rid.split(":", 1)[1] not in valid_ns_items:
                return
            d["result"] = rid

        d.pop("neoforge:conditions", None)
        if rtype == "minecraft:crafting_shaped":
            new_key = {}
            for k, v in d.get("key", {}).items():
                conv = convert_ingredient_26_3(v)
                if not conv:
                    return
                if conv.startswith(f"{MOD_ID}:") and conv.split(":", 1)[1] not in valid_ns_items:
                    return
                new_key[k] = conv
            d["key"] = new_key
        elif rtype == "minecraft:crafting_shapeless":
            new_ings = []
            for v in d.get("ingredients", []):
                conv = convert_ingredient_26_3(v)
                if not conv:
                    return
                if conv.startswith(f"{MOD_ID}:") and conv.split(":", 1)[1] not in valid_ns_items:
                    return
                new_ings.append(conv)
            d["ingredients"] = new_ings
        elif rtype == "minecraft:stonecutting":
            conv = convert_ingredient_26_3(d.get("ingredient"))
            if not conv:
                return
            d["ingredient"] = conv

        write_json(dst_data / "recipe" / out_name, d)
        recipe_count += 1

    pb_rdir = PB_SRC / "data" / SRC_MOD_ID / "recipe"
    for p in sorted(pb_rdir.rglob("*.json")):
        rel = p.relative_to(pb_rdir).as_posix().replace("/", "__")
        process_recipe_file(p, rel)

    pl_rdir = PL_SRC / "data" / "productivelib" / "recipe" / "upgrades"
    if pl_rdir.is_dir():
        for p in sorted(pl_rdir.glob("*.json")):
            if p.name in ("base.json", "time_2.json", "filter_clear.json"):
                continue  # skip non-PB fallback duplicates
            process_recipe_file(p, f"upgrade__{p.name}")

    # 9. Lang files (en_us.json + pt_br.json)
    write_json(dst_assets / "lang" / "en_us.json", en_lang)
    pt_merged = dict(en_lang)
    pt_merged.update(pt_lang)
    pt_merged.update({
        "itemGroup.apiaryworks": "ApiaryWorks",
        "block.productivebees.centrifuge": "Centrífuga",
        "block.productivebees.powered_centrifuge": "Centrífuga Elétrica",
        "block.productivebees.heated_centrifuge": "Centrífuga Aquecida",
        "block.productivebees.bottler": "Engarrafador",
        "block.productivebees.breeding_chamber": "Câmara de Reprodução",
        "block.productivebees.incubator": "Incubadora",
        "block.productivebees.gene_indexer": "Indexador de Genes",
        "block.productivebees.catcher": "Capturador de Abelhas",
        "block.productivebees.honey_generator": "Gerador de Mel",
        "block.productivebees.feeder": "Alimentador",
        "block.productivebees.cryo_stasis": "Câmara de Crioestase",
        "block.productivebees.jar_oak": "Pote de Abelha",
        "block.productivebees.wax_block": "Bloco de Cera",
        "item.productivebees.bee_cage": "Gaiola de Abelha",
        "item.productivebees.sturdy_bee_cage": "Gaiola Reforçada de Abelha",
        "item.productivebees.honey_treat": "Petisco de Mel",
        "item.productivebees.gene": "Gene de Abelha",
        "item.productivebees.gene_bottle": "Frasco de Material de Abelha",
        "item.productivebees.honey_bucket": "Balde de Mel",
        "item.productivebees.milk_bottle": "Garrafa de Leite",
        "item.productivebees.nest_locator": "Localizador de Ninhos",
        "item.productivebees.bee_bomb": "Bomba de Abelhas",
        "item.productivebees.bee_bomb_angry": "Bomba de Abelhas Furiosas",
        "item.productivebees.wax": "Cera de Abelha",
    })
    write_json(dst_assets / "lang" / "pt_br.json", pt_merged)

    return recipe_count


def generate_icon():
    try:
        from PIL import Image, ImageDraw
    except ImportError:
        print("WARN: Pillow not available; skipping icon.png")
        return
    size = 256
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    # Dark warm amber-slate rounded badge
    draw.rounded_rectangle([8, 8, size - 8, size - 8], radius=44, fill=(38, 28, 18, 255), outline=(245, 190, 55, 255), width=6)
    # Stylized golden honeycomb cells
    cx, cy = 128, 134
    hex_r = 36
    import math
    def draw_hex(ox, oy, r, fill, outline):
        pts = [(ox + r * math.cos(math.radians(60 * k + 30)), oy + r * math.sin(math.radians(60 * k + 30))) for k in range(6)]
        draw.polygon(pts, fill=fill, outline=outline)
    draw_hex(cx - 34, cy + 28, 30, (215, 145, 28, 255), (120, 74, 14, 255))
    draw_hex(cx + 34, cy + 28, 30, (235, 168, 36, 255), (120, 74, 14, 255))
    draw_hex(cx, cy - 10, 34, (250, 196, 54, 255), (132, 82, 16, 255))
    # Cute stylized bee sitting top-right
    bx, by = 148, 82
    draw.ellipse([bx - 30, by - 30, bx - 2, by - 2], fill=(235, 248, 255, 210))
    draw.ellipse([bx + 2, by - 30, bx + 30, by - 2], fill=(235, 248, 255, 210))
    draw.ellipse([bx - 34, by - 14, bx + 34, by + 26], fill=(252, 204, 42, 255), outline=(42, 28, 12, 255), width=4)
    draw.rectangle([bx - 10, by - 12, bx + 2, by + 24], fill=(42, 28, 12, 255))
    draw.rectangle([bx + 12, by - 8, bx + 24, by + 20], fill=(42, 28, 12, 255))
    draw.ellipse([bx - 24, by - 2, bx - 16, by + 6], fill=(28, 18, 10, 255))
    MOD.mkdir(parents=True, exist_ok=True)
    img.save(MOD / "icon.png", format="PNG")


def main():
    en_lang, pt_lang = load_lang()
    bees = load_bees(en_lang)
    flower_tags = load_flower_tags()
    recipes = load_pb_recipes()
    blocks = all_registered_blocks()

    generate_catalog_rs(bees, flower_tags, recipes)
    rc = copy_assets_and_generate_data(blocks, en_lang, pt_lang)
    generate_icon()

    active = sum(1 for b in bees if b["active_default"])
    print(
        f"Generated ApiaryWorks catalog & assets:\n"
        f"  Blocks: {len(blocks)}\n"
        f"  Items: {len(CORE_ITEMS)} core + {len(UPGRADE_ITEMS)} upgrades\n"
        f"  Bees: {len(bees)} configurable ({active} active by default) + {len(ALL_FIXED_BEES)} fixed\n"
        f"  Flower tags: {len(flower_tags)}\n"
        f"  Hive produce: {len(recipes['hive_produce'])}, Centrifuge: {len(recipes['centrifuge'])}\n"
        f"  Breeding: {len(recipes['breeding'])}, Conversion: {len(recipes['conversion'])}\n"
        f"  Block conv: {len(recipes['block_conv'])}, Item conv: {len(recipes['item_conv'])}\n"
        f"  Bottler: {len(recipes['bottler'])}, Spawning: {len(recipes['spawning'])}, Fishing: {len(recipes['fishing'])}\n"
        f"  MC 26.3 crafting/stonecutting recipes written: {rc}"
    )


if __name__ == "__main__":
    main()
