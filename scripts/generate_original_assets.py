"""100% Clean-Room Procedural Asset Generator for ApiaryWorks (id: apiaryworks).

Draws EVERY block texture, item texture, model JSON, blockstate JSON, item-definition
JSON, and translation file completely from scratch using Pillow only — zero source files
read from any external mod or JAR.

Design system: Botanical Apiary — Royal Teal (#1B3A42 / #2D5A66) & Warm Copper (#D98C36).
Every generated texture and model filename is prefixed with `aw_` for clean identity.
"""

from __future__ import annotations

import json
import math
import random
import shutil
from pathlib import Path
from typing import Callable, Dict, List, Tuple

from PIL import Image, ImageDraw

REPO_ROOT = Path(__file__).resolve().parent.parent
MOD_ID = "apiaryworks"
DATA_ROOT = REPO_ROOT / "mod" / "data" / MOD_ID / "horizon"
ASSETS_ROOT = REPO_ROOT / "mod" / "assets" / MOD_ID

RGBA = Tuple[int, int, int, int]
RGB = Tuple[int, int, int]


def hx(c: str, a: int = 255) -> RGBA:
    c = c.lstrip("#")
    return (int(c[0:2], 16), int(c[2:4], 16), int(c[4:6], 16), a)


def tint(rgb: RGB, factor: float) -> RGB:
    return (
        max(0, min(255, int(rgb[0] * factor))),
        max(0, min(255, int(rgb[1] * factor))),
        max(0, min(255, int(rgb[2] * factor))),
    )


def mix(c1: RGB, c2: RGB, t: float) -> RGB:
    t = max(0.0, min(1.0, t))
    return (
        int(c1[0] + (c2[0] - c1[0]) * t),
        int(c1[1] + (c2[1] - c1[1]) * t),
        int(c1[2] + (c2[2] - c1[2]) * t),
    )


def rgba(c: RGB, a: int = 255) -> RGBA:
    return (c[0], c[1], c[2], a)


def seeded_rng(key: str) -> random.Random:
    return random.Random(f"apiaryworks-cleanroom-v1:{key}")


def write_json(path: Path, obj: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def save_png(path: Path, img: Image.Image) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    img.convert("RGBA").save(path, format="PNG", optimize=True)


# ---------------------------------------------------------------------------
# Brand Palette Constants
# ---------------------------------------------------------------------------
TEAL_DARK: RGB = (20, 44, 52)      # #142C34
TEAL_MID: RGB = (38, 76, 86)       # #264C56
TEAL_LIGHT: RGB = (64, 114, 126)   # #40727E
TEAL_GLOW: RGB = (104, 210, 206)   # #68D2CE
COPPER_DARK: RGB = (120, 68, 28)   # #78441C
COPPER_MID: RGB = (196, 124, 50)   # #C47C32
COPPER_BRIGHT: RGB = (232, 168, 74) # #E8A84A
GOLD_GLOW: RGB = (248, 214, 120)   # #F8D678
AMBER_DEEP: RGB = (146, 84, 18)    # #925412
AMBER_RICH: RGB = (218, 146, 36)   # #DA9224
AMBER_LIGHT: RGB = (248, 198, 92)  # #F8C65C
CREAM_WAX: RGB = (238, 224, 178)   # #EEE0B2
IRON_SLATE: RGB = (76, 98, 104)    # #4C6268

WOOD_PALETTES: Dict[str, Tuple[RGB, RGB, RGB]] = {
    "oak":      ((148, 110, 64), (112, 80, 44), (176, 138, 86)),
    "spruce":   ((96, 68, 42),   (66, 44, 26),  (124, 92, 58)),
    "birch":    ((202, 184, 142),(162, 144, 106),(224, 210, 176)),
    "jungle":   ((156, 106, 70), (118, 76, 46), (184, 132, 92)),
    "acacia":   ((168, 92, 50),  (128, 66, 34), (198, 118, 68)),
    "dark_oak": ((68, 46, 28),   (44, 28, 16),  (92, 64, 42)),
    "mangrove": ((118, 52, 44),  (84, 34, 28),  (148, 72, 60)),
    "cherry":   ((212, 152, 156),(172, 114, 118),(234, 182, 186)),
    "crimson":  ((124, 52, 74),  (86, 32, 50),  (158, 72, 98)),
    "warped":   ((44, 116, 112), (28, 82, 80),  (68, 152, 146)),
    "bamboo":   ((188, 164, 72), (144, 122, 46),(218, 196, 104)),
}

DYE_PALETTES: Dict[str, RGB] = {
    "white":      (232, 234, 230),
    "light_gray": (164, 170, 168),
    "gray":       (86, 98, 102),
    "black":      (34, 40, 44),
    "brown":      (126, 82, 48),
    "red":        (184, 58, 54),
    "orange":     (222, 124, 44),
    "yellow":     (232, 196, 58),
    "lime":       (122, 194, 58),
    "green":      (62, 128, 68),
    "cyan":       (48, 148, 154),
    "light_blue": (96, 176, 224),
    "blue":       (54, 88, 178),
    "purple":     (128, 64, 178),
    "magenta":    (194, 78, 166),
    "pink":       (228, 138, 168),
}


# ---------------------------------------------------------------------------
# Block Texture Generators (16x16 crisp pixel art)
# ---------------------------------------------------------------------------
def _draw_copper_border(px, size: int = 16, rivets: bool = True) -> None:
    for i in range(size):
        # Top & left beveled highlight
        px[i, 0] = rgba(COPPER_MID)
        px[0, i] = rgba(COPPER_MID)
        # Bottom & right deeper bronze
        px[i, size - 1] = rgba(COPPER_DARK)
        px[size - 1, i] = rgba(COPPER_DARK)
    # Inner dark groove
    for i in range(1, size - 1):
        px[i, 1] = rgba(TEAL_DARK)
        px[1, i] = rgba(TEAL_DARK)
        px[i, size - 2] = rgba(TEAL_DARK)
        px[size - 2, i] = rgba(TEAL_DARK)
    if rivets:
        for cx, cy in [(0, 0), (size - 1, 0), (0, size - 1), (size - 1, size - 1)]:
            px[cx, cy] = rgba(COPPER_BRIGHT)


def make_machine_chassis() -> Image.Image:
    rng = seeded_rng("machine_chassis")
    img = Image.new("RGBA", (16, 16), rgba(TEAL_MID))
    px = img.load()
    for y in range(16):
        for x in range(16):
            grain = rng.uniform(-0.08, 0.08)
            base = mix(TEAL_DARK, TEAL_LIGHT, 0.45 + grain + (0.12 if y < 6 else -0.06))
            px[x, y] = rgba(base)
    # Diagonal brushed seam
    for i in range(3, 13):
        px[i, i] = rgba(tint(TEAL_MID, 0.85))
    # Horizontal copper mounting bands
    for x in range(2, 14):
        px[x, 7] = rgba(tint(COPPER_DARK, 1.15))
        px[x, 8] = rgba(tint(TEAL_DARK, 1.05))
    _draw_copper_border(px, 16, rivets=True)
    return img


def make_machine_top() -> Image.Image:
    rng = seeded_rng("machine_top")
    img = Image.new("RGBA", (16, 16), rgba(TEAL_MID))
    px = img.load()
    for y in range(16):
        for x in range(16):
            d = math.hypot(x - 7.5, y - 7.5)
            base = mix(TEAL_LIGHT, TEAL_DARK, min(1.0, d / 9.5) + rng.uniform(-0.06, 0.06))
            px[x, y] = rgba(base)
    # Circular copper vent ring
    for y in range(3, 13):
        for x in range(3, 13):
            d = math.hypot(x - 7.5, y - 7.5)
            if 3.6 <= d <= 4.8:
                px[x, y] = rgba(COPPER_MID if y < 8 else COPPER_DARK)
            elif d < 3.6:
                px[x, y] = rgba(TEAL_DARK if (x + y) % 2 == 0 else tint(TEAL_MID, 0.9))
    # Center amber core dot
    for y in (7, 8):
        for x in (7, 8):
            px[x, y] = rgba(AMBER_RICH if x == 7 else GOLD_GLOW)
    _draw_copper_border(px, 16, rivets=True)
    return img


def make_machine_front(machine_id: str) -> Image.Image:
    img = make_machine_chassis()
    px = img.load()
    d = ImageDraw.Draw(img)

    # Octagonal recessed dark viewport with copper bezel
    d.rectangle([3, 3, 12, 12], fill=rgba(COPPER_DARK))
    d.rectangle([4, 4, 11, 11], fill=rgba(TEAL_DARK))
    # Top copper bevel
    d.line([(3, 3), (12, 3)], fill=rgba(COPPER_BRIGHT))
    d.line([(3, 3), (3, 12)], fill=rgba(COPPER_MID))

    if machine_id == "centrifuge":
        # Spinning copper rotor cross
        for i in range(5, 11):
            px[i, 7] = rgba(AMBER_RICH)
            px[7, i] = rgba(AMBER_RICH)
        px[8, 8] = rgba(GOLD_GLOW)
        px[7, 7] = rgba(GOLD_GLOW)
        px[6, 6] = rgba(TEAL_GLOW)
        px[9, 9] = rgba(TEAL_GLOW)
    elif machine_id == "powered_centrifuge":
        # Twin glowing teal coils + amber core
        d.rectangle([5, 5, 6, 10], fill=rgba(TEAL_GLOW))
        d.rectangle([9, 5, 10, 10], fill=rgba(TEAL_GLOW))
        d.rectangle([7, 6, 8, 9], fill=rgba(AMBER_LIGHT))
        px[7, 5] = rgba(COPPER_BRIGHT)
        px[8, 10] = rgba(COPPER_BRIGHT)
    elif machine_id == "heated_centrifuge":
        # Warm molten amber crucible + ember glow
        d.rectangle([5, 5, 10, 10], fill=rgba((186, 64, 24)))
        d.rectangle([6, 6, 9, 9], fill=rgba((238, 124, 34)))
        d.rectangle([7, 7, 8, 8], fill=rgba(GOLD_GLOW))
        px[5, 5] = rgba(COPPER_DARK)
        px[10, 5] = rgba(COPPER_DARK)
    elif machine_id == "bottler":
        # Bottle silhouette filling with golden honey
        d.rectangle([6, 5, 9, 6], fill=rgba(TEAL_GLOW))
        d.rectangle([5, 7, 10, 10], fill=rgba(AMBER_RICH))
        d.rectangle([6, 8, 9, 10], fill=rgba(AMBER_LIGHT))
        px[6, 7] = rgba((255, 245, 200))
    elif machine_id == "breeding_chamber":
        # Twin interlocking amber/teal cells
        d.rectangle([5, 5, 7, 8], fill=rgba((232, 118, 148)))
        d.rectangle([8, 7, 10, 10], fill=rgba(TEAL_GLOW))
        px[7, 7] = rgba(GOLD_GLOW)
        px[8, 8] = rgba(GOLD_GLOW)
    elif machine_id == "incubator":
        # Warm dome + speckled egg
        d.ellipse([5, 5, 10, 10], fill=rgba(AMBER_DEEP))
        d.ellipse([6, 6, 9, 9], fill=rgba(CREAM_WAX))
        px[7, 7] = rgba(AMBER_RICH)
        px[8, 8] = rgba(COPPER_MID)
    elif machine_id == "gene_indexer":
        # Crisp double-helix LED bars
        for y in range(5, 11):
            px[5, y] = rgba(TEAL_GLOW if y % 2 == 0 else COPPER_MID)
            px[10, y] = rgba(AMBER_LIGHT if y % 2 == 0 else TEAL_LIGHT)
            if y % 2 == 1:
                for x in range(6, 10):
                    px[x, y] = rgba(TEAL_GLOW if x < 8 else AMBER_RICH)
    elif machine_id == "catcher":
        # Radar net grid with bright center blip
        for x in range(5, 11, 2):
            for y in range(5, 11):
                px[x, y] = rgba(TEAL_LIGHT)
        for y in range(5, 11, 2):
            for x in range(5, 11):
                px[x, y] = rgba(TEAL_LIGHT)
        d.rectangle([7, 7, 8, 8], fill=rgba(GOLD_GLOW))
    elif machine_id == "honey_generator":
        # Vertical energy tank filled with glowing amber
        d.rectangle([5, 5, 10, 10], fill=rgba(AMBER_DEEP))
        d.rectangle([6, 5, 9, 10], fill=rgba(AMBER_RICH))
        d.line([(6, 6), (9, 6)], fill=rgba(GOLD_GLOW))
        d.line([(6, 8), (9, 8)], fill=rgba(AMBER_LIGHT))
    elif machine_id == "cryo_stasis":
        # Frosted diamond crystal suspended in deep teal
        d.polygon([(7, 4), (11, 7), (7, 11), (4, 7)], fill=rgba((142, 224, 240)))
        d.rectangle([7, 6, 8, 8], fill=rgba((230, 250, 255)))
    return img


def make_hive_planks(wood: str, key: str) -> Image.Image:
    rng = seeded_rng(f"planks:{wood}:{key}")
    mid, dark, light = WOOD_PALETTES[wood]
    img = Image.new("RGBA", (16, 16), rgba(mid))
    px = img.load()
    # VERTICAL tongue-and-groove botanical planks (distinct from vanilla horizontal planks)
    for x in range(16):
        plank_idx = x // 4
        seam = (x % 4 == 0)
        for y in range(16):
            jitter = rng.uniform(-0.08, 0.08)
            if seam:
                col = tint(dark, 0.88)
            elif (x % 4 == 1):
                col = mix(mid, light, 0.35 + jitter)
            else:
                col = mix(mid, dark, 0.15 + plank_idx * 0.03 + jitter)
            if y == 0 or y == 15:
                col = tint(col, 0.84)
            px[x, y] = rgba(col)
    # Subtle copper corner trim nails
    for cx, cy in [(1, 1), (14, 1), (1, 14), (14, 14)]:
        px[cx, cy] = rgba(COPPER_MID)
    return img


def make_hive_front(wood: str) -> Image.Image:
    img = make_hive_planks(wood, "front")
    px = img.load()
    d = ImageDraw.Draw(img)
    # Copper top awning bar + bottom plinth
    for x in range(16):
        px[x, 0] = rgba(COPPER_BRIGHT)
        px[x, 1] = rgba(COPPER_DARK)
        px[x, 14] = rgba(COPPER_MID)
        px[x, 15] = rgba(COPPER_DARK)
    # Arched bronze doorway with glowing amber interior
    d.rectangle([4, 5, 11, 12], fill=rgba(COPPER_DARK))
    d.rectangle([5, 4, 10, 12], fill=rgba(COPPER_MID))
    d.rectangle([6, 6, 9, 11], fill=rgba(TEAL_DARK))
    # Horizontal honey-glow slits inside arch
    for y in (7, 9):
        for x in (6, 9):
            px[x, y] = rgba(AMBER_RICH)
        px[7, y] = rgba(GOLD_GLOW)
        px[8, y] = rgba(AMBER_LIGHT)
    # Small diamond vent above arch
    px[7, 2] = rgba(TEAL_GLOW)
    px[8, 2] = rgba(TEAL_LIGHT)
    return img


def make_hive_top(wood: str) -> Image.Image:
    img = make_hive_planks(wood, "top")
    px = img.load()
    # Copper framed skylight/cap with recessed teal-amber center hex
    for i in range(16):
        px[i, 0] = rgba(COPPER_MID)
        px[0, i] = rgba(COPPER_MID)
        px[i, 15] = rgba(COPPER_DARK)
        px[15, i] = rgba(COPPER_DARK)
    d = ImageDraw.Draw(img)
    d.rectangle([5, 5, 10, 10], fill=rgba(COPPER_DARK))
    d.rectangle([6, 6, 9, 9], fill=rgba(AMBER_DEEP))
    px[7, 7] = rgba(GOLD_GLOW)
    px[8, 8] = rgba(AMBER_LIGHT)
    return img


def make_expansion_box(wood: str) -> Image.Image:
    img = make_hive_planks(wood, "exp")
    px = img.load()
    d = ImageDraw.Draw(img)
    # Crossed copper band + louvered amber vents
    for x in range(16):
        px[x, 0] = rgba(COPPER_MID)
        px[x, 15] = rgba(COPPER_DARK)
    for y in range(16):
        px[0, y] = rgba(COPPER_MID)
        px[15, y] = rgba(COPPER_DARK)
    d.rectangle([3, 4, 12, 11], fill=rgba(COPPER_DARK))
    for y in (5, 7, 9):
        d.line([(4, y), (11, y)], fill=rgba(AMBER_RICH if y == 7 else TEAL_DARK))
        d.line([(4, y + 1), (11, y + 1)], fill=rgba(GOLD_GLOW if y == 7 else TEAL_MID))
    return img


def make_comb_texture(name: str, c_outer: RGB, c_mid: RGB, c_inner: RGB) -> Image.Image:
    """Chunky beveled hexagonal honeycomb mosaic (original tile geometry)."""
    rng = seeded_rng(f"comb:{name}")
    img = Image.new("RGBA", (16, 16), rgba(c_outer))
    px = img.load()
    # Staggered 4x4 beveled diamond-hex cells
    for y in range(16):
        row = y // 4
        x_off = 2 if (row % 2 == 1) else 0
        for x in range(16):
            cx = (x + x_off) % 4
            cy = y % 4
            if cx == 0 and cy == 0:
                col = tint(c_outer, 0.78)
            elif cx == 0 or cy == 0:
                col = c_outer
            elif cx == 1 and cy == 1:
                col = tint(c_inner, 1.08 + rng.uniform(-0.04, 0.04))
            elif cx == 3 or cy == 3:
                col = tint(c_mid, 0.88)
            else:
                col = mix(c_mid, c_inner, 0.5 + rng.uniform(-0.08, 0.08))
            px[x, y] = rgba(col)
    return img


def make_petrified_texture(name: str, base_rgb: RGB) -> Image.Image:
    """Crystallized striated mineral honey block."""
    rng = seeded_rng(f"petrified:{name}")
    dark = tint(base_rgb, 0.62)
    light = mix(base_rgb, (250, 248, 236), 0.32)
    img = Image.new("RGBA", (16, 16), rgba(base_rgb))
    px = img.load()
    for y in range(16):
        for x in range(16):
            diag = (x + y) % 8
            if diag == 0:
                col = light
            elif diag in (1, 2):
                col = mix(base_rgb, light, 0.4 + rng.uniform(-0.06, 0.06))
            elif diag == 7:
                col = dark
            else:
                col = mix(base_rgb, dark, rng.uniform(0.0, 0.25))
            px[x, y] = rgba(col)
    # Crisp subtle beveled frame
    for i in range(16):
        px[i, 0] = rgba(tint(light, 0.96))
        px[0, i] = rgba(tint(light, 0.96))
        px[i, 15] = rgba(tint(dark, 0.85))
        px[15, i] = rgba(tint(dark, 0.85))
    return img


NEST_SUBSTRATES: Dict[str, Tuple[RGB, RGB, RGB]] = {
    "oak_wood_nest":      ((136, 98, 56),  (92, 64, 34),   AMBER_RICH),
    "spruce_wood_nest":   ((86, 58, 36),   (54, 34, 20),   AMBER_RICH),
    "birch_wood_nest":    ((208, 198, 174),(124, 118, 102),AMBER_RICH),
    "jungle_wood_nest":   ((142, 96, 62),  (94, 62, 38),   AMBER_RICH),
    "acacia_wood_nest":   ((156, 86, 48),  (108, 56, 28),  AMBER_LIGHT),
    "dark_oak_wood_nest": ((62, 42, 26),   (38, 24, 14),   AMBER_RICH),
    "mangrove_wood_nest": ((110, 48, 40),  (72, 28, 22),   AMBER_LIGHT),
    "cherry_wood_nest":   ((204, 144, 148),(148, 92, 98),  AMBER_LIGHT),
    "stone_nest":         ((118, 126, 128),(82, 90, 92),   COPPER_BRIGHT),
    "coarse_dirt_nest":   ((114, 78, 50),  (78, 50, 30),   AMBER_RICH),
    "sand_nest":          ((212, 194, 134),(172, 152, 96), AMBER_RICH),
    "snow_nest":          ((226, 240, 242),(174, 204, 212),TEAL_GLOW),
    "gravel_nest":        ((130, 128, 124),(88, 86, 84),   COPPER_MID),
    "sugar_cane_nest":    ((124, 168, 82), (82, 120, 48),  AMBER_LIGHT),
    "slimy_nest":         ((92, 176, 84),  (58, 122, 52),  (174, 242, 132)),
    "glowstone_nest":     ((208, 162, 68), (144, 102, 34), GOLD_GLOW),
    "soul_sand_nest":     ((78, 62, 52),   (48, 38, 32),   TEAL_GLOW),
    "nether_quartz_nest": ((132, 56, 56),  (86, 32, 32),   (238, 232, 220)),
    "nether_brick_nest":  ((68, 36, 44),   (42, 20, 26),   AMBER_RICH),
    "nether_gold_nest":   ((122, 52, 48),  (84, 34, 30),   GOLD_GLOW),
    "end_stone_nest":     ((218, 218, 164),(168, 168, 118),(186, 116, 224)),
    "obsidian_nest":      ((32, 24, 48),   (16, 12, 28),   (156, 84, 224)),
    "bumble_bee_nest":    ((136, 112, 56), (92, 72, 32),   GOLD_GLOW),
    "crimson_bee_nest":   ((122, 44, 68),  (78, 24, 42),   AMBER_LIGHT),
    "warped_bee_nest":    ((38, 112, 108), (22, 72, 70),   TEAL_GLOW),
    "sugarbag_nest":      ((186, 146, 92), (132, 98, 54),  GOLD_GLOW),
}


def make_nest_texture(nest_id: str) -> Image.Image:
    rng = seeded_rng(f"nest:{nest_id}")
    mid, dark, glow = NEST_SUBSTRATES[nest_id]
    img = Image.new("RGBA", (16, 16), rgba(mid))
    px = img.load()
    for y in range(16):
        for x in range(16):
            n = rng.uniform(-0.14, 0.14)
            px[x, y] = rgba(mix(mid, dark, 0.35 + n))
    d = ImageDraw.Draw(img)
    # Organic clustered carved bronze honeycomb cavities
    for cx, cy in [(5, 5), (10, 6), (7, 10), (11, 11)]:
        d.ellipse([cx - 2, cy - 2, cx + 2, cy + 2], fill=rgba(dark))
        d.ellipse([cx - 1, cy - 1, cx + 1, cy + 1], fill=rgba(COPPER_DARK))
        px[cx, cy] = rgba(glow)
    return img


def make_special_block_textures(tex_dir: Path) -> None:
    # Amber block — translucent faceted golden-copper crystal
    rng = seeded_rng("amber")
    img = Image.new("RGBA", (16, 16), rgba(AMBER_RICH))
    px = img.load()
    for y in range(16):
        for x in range(16):
            d = (x - y) % 6
            col = AMBER_LIGHT if d == 0 else (AMBER_DEEP if d == 5 else mix(AMBER_RICH, AMBER_LIGHT, rng.uniform(0.0, 0.45)))
            px[x, y] = rgba(col, 232)
    for i in range(16):
        px[i, 0] = rgba(GOLD_GLOW, 245)
        px[0, i] = rgba(GOLD_GLOW, 245)
        px[i, 15] = rgba(COPPER_DARK, 245)
        px[15, i] = rgba(COPPER_DARK, 245)
    save_png(tex_dir / "aw_amber_block.png", img)

    # Wax block — carved cream-gold hexagonal wax tiles
    save_png(tex_dir / "aw_wax_block.png", make_comb_texture("wax_block", (196, 174, 118), CREAM_WAX, (250, 242, 206)))

    # Inactive dragon egg — obsidian-teal speckled scales
    rng = seeded_rng("inactive_dragon_egg")
    egg = Image.new("RGBA", (16, 16), rgba((24, 22, 36)))
    epx = egg.load()
    for y in range(16):
        for x in range(16):
            v = rng.random()
            if v > 0.85:
                epx[x, y] = rgba((86, 52, 112))
            elif v > 0.72:
                epx[x, y] = rgba(TEAL_MID)
            else:
                epx[x, y] = rgba(tint((28, 24, 42), rng.uniform(0.82, 1.18)))
    save_png(tex_dir / "aw_inactive_egg.png", egg)

    # Dragon egg hive — glowing royal purple-amber portal veins
    dhive = egg.copy()
    dd = ImageDraw.Draw(dhive)
    dd.ellipse([5, 5, 10, 10], fill=rgba((142, 68, 194)))
    dd.ellipse([6, 6, 9, 9], fill=rgba(GOLD_GLOW))
    save_png(tex_dir / "aw_dragon_egg_hive.png", dhive)

    # Quartz netherrack
    rng = seeded_rng("quartz_netherrack")
    qn = Image.new("RGBA", (16, 16), rgba((112, 46, 48)))
    qpx = qn.load()
    for y in range(16):
        for x in range(16):
            r = rng.random()
            if r > 0.86:
                qpx[x, y] = rgba((238, 234, 224))
            elif r > 0.76:
                qpx[x, y] = rgba((196, 190, 178))
            else:
                qpx[x, y] = rgba(mix((112, 46, 48), (76, 26, 28), rng.random()))
    save_png(tex_dir / "aw_quartz_netherrack.png", qn)

    # Invisible redstone block — subtle translucent copper spark indicator
    sig = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    sd = ImageDraw.Draw(sig)
    sd.ellipse([7, 7, 8, 8], fill=rgba((224, 82, 64), 48))
    save_png(tex_dir / "aw_signal_core.png", sig)

    # Feeder slab textures
    fside = make_hive_planks("oak", "feeder_side")
    fpx = fside.load()
    for x in range(16):
        fpx[x, 0] = rgba(COPPER_BRIGHT)
        fpx[x, 1] = rgba(COPPER_DARK)
        fpx[x, 14] = rgba(COPPER_MID)
        fpx[x, 15] = rgba(COPPER_DARK)
    save_png(tex_dir / "aw_feeder_side.png", fside)

    ftop = Image.new("RGBA", (16, 16), rgba(TEAL_DARK))
    tpx = ftop.load()
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                tpx[x, y] = rgba(COPPER_MID)
            elif x in (1, 14) or y in (1, 14):
                tpx[x, y] = rgba(COPPER_DARK)
            else:
                tpx[x, y] = rgba(AMBER_RICH if (x + y) % 3 == 0 else mix(TEAL_MID, AMBER_DEEP, 0.45))
    save_png(tex_dir / "aw_feeder_top.png", ftop)

    # Jar textures
    jglass = Image.new("RGBA", (16, 16), rgba(TEAL_GLOW, 92))
    jd = ImageDraw.Draw(jglass)
    jd.rectangle([0, 0, 15, 15], outline=rgba(COPPER_BRIGHT, 210))
    jd.line([(2, 3), (2, 11)], fill=rgba((235, 252, 252), 185))
    save_png(tex_dir / "aw_jar_glass.png", jglass)

    jlid = make_hive_top("oak")
    save_png(tex_dir / "aw_jar_lid.png", jlid)


# ---------------------------------------------------------------------------
# Item Texture Generators (16x16 crisp original pixel-art icons)
# ---------------------------------------------------------------------------
def make_upgrade_icon(item_id: str) -> Image.Image:
    """Diamond-shield copper-gold upgrade card on deep royal-teal core."""
    tier_colors: Dict[str, RGB] = {
        "upgrade_base":           (164, 184, 188),
        "upgrade_adult":          (232, 182, 74),
        "upgrade_child":          (138, 214, 198),
        "upgrade_anti_teleport":  (168, 108, 224),
        "upgrade_block":          (148, 134, 112),
        "upgrade_entity_filter":  (98, 196, 132),
        "upgrade_gene_sampler":   (104, 218, 216),
        "upgrade_pollen_sieve":   (242, 196, 84),
        "upgrade_productivity":   (112, 198, 224),
        "upgrade_productivity_2": (86, 212, 164),
        "upgrade_productivity_3": (238, 174, 62),
        "upgrade_productivity_4": (228, 96, 174),
        "upgrade_range":          (124, 168, 232),
        "upgrade_simulator":      (108, 216, 196),
        "upgrade_stability":      (218, 146, 98),
        "upgrade_time":           (238, 196, 88),
        "upgrade_time_2":         (248, 132, 58),
    }
    accent = tier_colors.get(item_id, COPPER_BRIGHT)
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    # Original octagonal/shield card silhouette
    outer = [(4, 1), (11, 1), (14, 4), (14, 11), (11, 14), (4, 14), (1, 11), (1, 4)]
    inner = [(5, 3), (10, 3), (12, 5), (12, 10), (10, 12), (5, 12), (3, 10), (3, 5)]
    d.polygon(outer, fill=rgba(COPPER_DARK))
    d.line(outer[:5], fill=rgba(COPPER_BRIGHT))
    d.polygon(inner, fill=rgba(TEAL_DARK))

    # Crisp unique pixel glyph inside card
    if "productivity" in item_id:
        d.line([(5, 9), (7, 7), (9, 8), (11, 5)], fill=rgba(accent))
        d.point([(10, 5), (11, 6)], fill=rgba(GOLD_GLOW))
    elif "time" in item_id:
        d.ellipse([5, 5, 10, 10], outline=rgba(accent))
        d.line([(7, 7), (7, 5)], fill=rgba(GOLD_GLOW))
        d.line([(7, 7), (9, 7)], fill=rgba(GOLD_GLOW))
    elif "gene" in item_id:
        d.line([(5, 5), (10, 10)], fill=rgba(accent))
        d.line([(10, 5), (5, 10)], fill=rgba(GOLD_GLOW))
    elif "range" in item_id:
        d.ellipse([4, 4, 11, 11], outline=rgba(accent))
        d.rectangle([7, 7, 8, 8], fill=rgba(GOLD_GLOW))
    elif "simulator" in item_id:
        d.rectangle([5, 5, 10, 10], fill=rgba(accent))
        d.rectangle([6, 6, 9, 9], fill=rgba(TEAL_DARK))
        d.point([(7, 7), (8, 8)], fill=rgba(GOLD_GLOW))
    elif "filter" in item_id or "sieve" in item_id:
        d.polygon([(5, 5), (10, 5), (8, 8), (8, 11), (7, 11), (7, 8)], fill=rgba(accent))
    elif "teleport" in item_id:
        d.line([(5, 5), (10, 10)], fill=rgba((232, 86, 86)))
        d.line([(10, 5), (5, 10)], fill=rgba((232, 86, 86)))
        d.point([(7, 7), (8, 8)], fill=rgba(accent))
    else:
        d.polygon([(7, 4), (11, 7), (7, 11), (4, 7)], fill=rgba(accent))
        d.point([(7, 7)], fill=rgba(GOLD_GLOW))
    return img


EGG_COLORS: Dict[str, Tuple[RGB, RGB]] = {
    "spawn_egg_ashy_mining_bee":           ((136, 146, 148), (64, 74, 78)),
    "spawn_egg_blue_banded_bee":           ((48, 124, 198),  (228, 198, 92)),
    "spawn_egg_bumble_bee":                ((224, 178, 42),  (38, 34, 30)),
    "spawn_egg_chocolate_mining_bee":      ((122, 74, 42),   (186, 134, 82)),
    "spawn_egg_collector_bee":             ((68, 152, 138),  (238, 186, 64)),
    "spawn_egg_configurable":              ((198, 132, 48),  (64, 178, 174)),
    "spawn_egg_creeper_bee":               ((76, 174, 72),   (34, 62, 34)),
    "spawn_egg_cupid_bee":                 ((226, 108, 142), (248, 206, 218)),
    "spawn_egg_digger_bee":                ((148, 104, 64),  (92, 62, 36)),
    "spawn_egg_dye_bee":                   ((184, 72, 186),  (92, 208, 212)),
    "spawn_egg_farmer_bee":                ((158, 172, 62),  (112, 82, 42)),
    "spawn_egg_green_carpenter_bee":       ((52, 148, 86),   (142, 218, 128)),
    "spawn_egg_hoarder_bee":               ((178, 126, 48),  (78, 98, 108)),
    "spawn_egg_leafcutter_bee":            ((82, 162, 68),   (224, 182, 74)),
    "spawn_egg_lumber_bee":                ((138, 88, 52),   (198, 148, 84)),
    "spawn_egg_mason_bee":                 ((148, 138, 128), (196, 124, 54)),
    "spawn_egg_neon_cuckoo_bee":           ((54, 204, 218),  (32, 54, 88)),
    "spawn_egg_nomad_bee":                 ((186, 128, 68),  (228, 204, 138)),
    "spawn_egg_quarry_bee":                ((118, 122, 126), (176, 152, 118)),
    "spawn_egg_rancher_bee":               ((224, 218, 206), (62, 48, 42)),
    "spawn_egg_reed_bee":                  ((126, 164, 78),  (196, 186, 112)),
    "spawn_egg_resin_bee":                 ((198, 118, 36),  (124, 58, 24)),
    "spawn_egg_sweat_bee":                 ((62, 168, 142),  (212, 242, 198)),
    "spawn_egg_yellow_black_carpenter_bee":((228, 184, 38),  (28, 36, 42)),
}


def make_egg_icon(item_id: str) -> Image.Image:
    """Original lantern-oval spawn egg with crisp band + diagonal spots."""
    primary, secondary = EGG_COLORS.get(item_id, (AMBER_RICH, TEAL_MID))
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    # Teardrop-lantern shell with dark teal outline
    d.ellipse([3, 2, 12, 13], fill=rgba(TEAL_DARK))
    d.ellipse([4, 3, 11, 12], fill=rgba(primary))
    # Horizontal decorative sash + copper pips
    d.rectangle([4, 7, 11, 8], fill=rgba(secondary))
    d.point([(5, 4), (6, 4), (9, 10), (10, 10), (6, 11)], fill=rgba(secondary))
    d.point([(5, 5), (6, 5)], fill=rgba((255, 250, 232)))
    return img


def make_comb_icon(item_id: str, outer: RGB, mid: RGB, inner: RGB) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    # Cluster of 3 crisp hexagonal comb cells
    for cx, cy, col in [(6, 5, mid), (10, 7, outer), (6, 10, inner)]:
        pts = [(cx - 3, cy), (cx - 1, cy - 3), (cx + 1, cy - 3), (cx + 3, cy), (cx + 1, cy + 3), (cx - 1, cy + 3)]
        d.polygon(pts, fill=rgba(TEAL_DARK))
        inner_pts = [(cx - 2, cy), (cx - 1, cy - 2), (cx + 1, cy - 2), (cx + 2, cy), (cx + 1, cy + 2), (cx - 1, cy + 2)]
        d.polygon(inner_pts, fill=rgba(col))
        d.point([(cx, cy)], fill=rgba(GOLD_GLOW))
    return img


def make_generic_item_icon(item_id: str) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    if item_id in ("configurable_honeycomb",):
        return make_comb_icon(item_id, COPPER_MID, AMBER_RICH, AMBER_LIGHT)
    if item_id == "honeycomb_ghostly":
        return make_comb_icon(item_id, (92, 134, 146), (176, 224, 232), (230, 248, 250))
    if item_id == "honeycomb_milky":
        return make_comb_icon(item_id, (176, 172, 164), (228, 226, 218), (250, 250, 246))
    if item_id == "honeycomb_powdery":
        return make_comb_icon(item_id, (78, 86, 92), (126, 136, 142), (186, 194, 198))
    if item_id in ("sugarbag", "sugarbag_honeycomb"):
        return make_comb_icon(item_id, (148, 108, 62), (214, 172, 98), (248, 226, 168))

    if item_id in ("bee_cage", "sturdy_bee_cage"):
        rim = COPPER_BRIGHT if "sturdy" in item_id else COPPER_MID
        core = TEAL_GLOW if "sturdy" in item_id else (188, 224, 222)
        d.rounded_rectangle([3, 3, 12, 13], radius=2, fill=rgba(TEAL_DARK), outline=rgba(rim))
        d.rectangle([5, 5, 10, 11], fill=rgba(core, 190))
        d.line([(7, 5), (7, 11)], fill=rgba(rim))
        d.rectangle([6, 1, 9, 3], fill=rgba(rim))
    elif item_id in ("bee_bomb", "bee_bomb_angry"):
        glow = (232, 74, 58) if "angry" in item_id else AMBER_LIGHT
        d.ellipse([3, 4, 12, 13], fill=rgba(TEAL_DARK))
        d.ellipse([4, 5, 11, 12], fill=rgba(COPPER_MID if "angry" not in item_id else (142, 48, 38)))
        d.rectangle([6, 2, 9, 4], fill=rgba(COPPER_BRIGHT))
        d.ellipse([6, 7, 9, 10], fill=rgba(glow))
        d.point([(9, 1), (10, 1)], fill=rgba(GOLD_GLOW))
    elif item_id == "bee_nest_diamond_helmet":
        d.polygon([(3, 11), (3, 5), (5, 3), (10, 3), (12, 5), (12, 11), (10, 11), (10, 7), (5, 7), (5, 11)], fill=rgba(TEAL_GLOW), outline=rgba(TEAL_DARK))
        d.line([(5, 4), (10, 4)], fill=rgba(COPPER_BRIGHT))
        d.point([(7, 5), (8, 5)], fill=rgba(GOLD_GLOW))
    elif item_id in ("gene", "gene_bottle"):
        # Crystal vial gene sample
        d.rectangle([6, 2, 9, 4], fill=rgba(COPPER_BRIGHT))
        d.rounded_rectangle([4, 4, 11, 13], radius=2, fill=rgba(TEAL_DARK), outline=rgba(TEAL_LIGHT))
        d.rectangle([5, 6, 10, 12], fill=rgba(TEAL_GLOW if item_id == "gene" else AMBER_LIGHT))
        d.line([(6, 6), (6, 11)], fill=rgba((245, 255, 255)))
    elif item_id == "honey_bucket":
        d.polygon([(3, 5), (12, 5), (11, 13), (4, 13)], fill=rgba(IRON_SLATE), outline=rgba(TEAL_DARK))
        d.rectangle([4, 4, 11, 6], fill=rgba(AMBER_RICH))
        d.line([(5, 4), (10, 4)], fill=rgba(GOLD_GLOW))
        d.arc([4, 1, 11, 7], 180, 360, fill=rgba(COPPER_BRIGHT))
    elif item_id == "milk_bottle":
        d.rectangle([6, 2, 9, 4], fill=rgba(COPPER_MID))
        d.rounded_rectangle([4, 4, 11, 13], radius=2, fill=rgba((232, 238, 240)), outline=rgba(TEAL_MID))
        d.line([(6, 5), (6, 11)], fill=rgba((255, 255, 255)))
    elif item_id == "honey_treat":
        d.polygon([(3, 7), (7, 3), (12, 7), (7, 12)], fill=rgba(AMBER_RICH), outline=rgba(COPPER_DARK))
        d.polygon([(5, 7), (7, 5), (10, 7), (7, 10)], fill=rgba(GOLD_GLOW))
    elif item_id == "treat_on_a_stick":
        d.line([(3, 12), (10, 5)], fill=rgba((136, 92, 50)), width=2)
        d.ellipse([8, 2, 13, 7], fill=rgba(AMBER_RICH), outline=rgba(COPPER_DARK))
        d.point([(10, 4)], fill=rgba(GOLD_GLOW))
    elif item_id == "nest_locator":
        d.ellipse([2, 2, 13, 13], fill=rgba(COPPER_DARK))
        d.ellipse([3, 3, 12, 12], fill=rgba(TEAL_DARK), outline=rgba(COPPER_BRIGHT))
        d.polygon([(7, 4), (9, 8), (7, 11), (6, 8)], fill=rgba(AMBER_LIGHT))
        d.point([(7, 5)], fill=rgba((255, 245, 210)))
    elif item_id == "wax":
        d.polygon([(4, 11), (4, 6), (7, 3), (11, 5), (11, 10), (8, 12)], fill=rgba(CREAM_WAX), outline=rgba(COPPER_MID))
        d.point([(6, 5), (7, 5), (8, 6)], fill=rgba((255, 250, 232)))
    elif item_id == "draconic_chunk":
        d.polygon([(3, 9), (6, 3), (11, 4), (13, 9), (9, 13), (5, 12)], fill=rgba((118, 48, 168)), outline=rgba(TEAL_DARK))
        d.point([(7, 6), (9, 7)], fill=rgba((232, 174, 255)))
    elif item_id == "draconic_dust":
        for x, y, c in [(5, 9, (164, 82, 218)), (7, 6, (218, 146, 252)), (9, 10, (132, 54, 184)), (10, 7, GOLD_GLOW), (6, 11, (196, 118, 242))]:
            d.rectangle([x, y, x + 1, y + 1], fill=rgba(c))
    elif item_id in ("obsidian_shard", "stone_chip", "wither_skull_chip", "wood_chip"):
        col_map = {
            "obsidian_shard":    ((62, 42, 92), (142, 86, 206)),
            "stone_chip":        ((124, 134, 138), (188, 198, 200)),
            "wither_skull_chip": ((52, 48, 52), (124, 118, 122)),
            "wood_chip":         ((148, 104, 62), (198, 152, 98)),
        }
        c_main, c_hi = col_map[item_id]
        d.polygon([(4, 11), (5, 5), (9, 3), (12, 8), (9, 12)], fill=rgba(c_main), outline=rgba(TEAL_DARK))
        d.line([(6, 6), (9, 5)], fill=rgba(c_hi))
    else:
        d.ellipse([4, 4, 11, 11], fill=rgba(AMBER_RICH), outline=rgba(COPPER_DARK))
    return img


# ---------------------------------------------------------------------------
# Translation Helpers
# ---------------------------------------------------------------------------
def titleize_id(rid: str) -> str:
    return " ".join(w.capitalize() for w in rid.replace("_", " ").split())


PT_WORDS = {
    "advanced": "Avançada",
    "beehive": "Colmeia",
    "expansion": "Expansão",
    "box": "Caixa",
    "nest": "Ninho",
    "hive": "Colmeia",
    "comb": "Favo",
    "honeycomb": "Favo de Mel",
    "petrified": "Petrificado",
    "honey": "Mel",
    "upgrade": "Melhoria",
    "spawn": "Ovo",
    "egg": "de",
    "bee": "Abelha",
    "centrifuge": "Centrífuga",
    "powered": "Energizada",
    "heated": "Aquecida",
    "bottler": "Engarrafador",
    "breeding": "Reprodução",
    "chamber": "Câmara",
    "incubator": "Incubadora",
    "gene": "Gene",
    "indexer": "Indexador",
    "catcher": "Capturador",
    "generator": "Gerador",
    "feeder": "Alimentador",
    "wax": "Cera",
    "amber": "Âmbar",
}


def build_langs(blocks: List[str], items: List[str]) -> Tuple[dict, dict]:
    en = {
        "itemGroup.apiaryworks": "ApiaryWorks",
    }
    pt = {
        "itemGroup.apiaryworks": "ApiaryWorks",
    }
    for b in blocks:
        en[f"block.{MOD_ID}.{b}"] = titleize_id(b)
        pt[f"block.{MOD_ID}.{b}"] = titleize_id(b)
    for i in items:
        en[f"item.{MOD_ID}.{i}"] = titleize_id(i)
        pt[f"item.{MOD_ID}.{i}"] = titleize_id(i)
    # Polish a few flagship PT-BR names
    pt_overrides = {
        "block.apiaryworks.centrifuge": "Centrífuga",
        "block.apiaryworks.powered_centrifuge": "Centrífuga Energizada",
        "block.apiaryworks.heated_centrifuge": "Centrífuga Aquecida",
        "block.apiaryworks.bottler": "Engarrafador",
        "block.apiaryworks.breeding_chamber": "Câmara de Reprodução",
        "block.apiaryworks.incubator": "Incubadora",
        "block.apiaryworks.gene_indexer": "Indexador de Genes",
        "block.apiaryworks.catcher": "Capturador",
        "block.apiaryworks.honey_generator": "Gerador de Mel",
        "block.apiaryworks.feeder": "Alimentador",
        "block.apiaryworks.amber": "Âmbar",
        "block.apiaryworks.wax_block": "Bloco de Cera",
        "item.apiaryworks.bee_cage": "Gaiola de Abelha",
        "item.apiaryworks.sturdy_bee_cage": "Gaiola Reforçada de Abelha",
        "item.apiaryworks.nest_locator": "Localizador de Ninhos",
        "item.apiaryworks.honey_bucket": "Balde de Mel",
        "item.apiaryworks.honey_treat": "Petisco de Mel",
        "item.apiaryworks.wax": "Cera de Abelha",
    }
    pt.update(pt_overrides)
    return en, pt


# ---------------------------------------------------------------------------
# Main Generation Pipeline
# ---------------------------------------------------------------------------
def main() -> None:
    blocks = sorted(p.stem for p in (DATA_ROOT / "block").glob("*.json"))
    items = sorted(p.stem for p in (DATA_ROOT / "item").glob("*.json"))
    assert len(blocks) == 88, f"Expected 88 blocks, got {len(blocks)}"
    assert len(items) == 66, f"Expected 66 items, got {len(items)}"

    # Wipe old copied assets cleanly
    for sub in ("blockstates", "models", "items", "textures", "lang"):
        target = ASSETS_ROOT / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)

    btex = ASSETS_ROOT / "textures" / "block"
    itex = ASSETS_ROOT / "textures" / "item"
    btex.mkdir(parents=True, exist_ok=True)
    itex.mkdir(parents=True, exist_ok=True)

    # Shared machine textures
    save_png(btex / "aw_machine_chassis.png", make_machine_chassis())
    save_png(btex / "aw_machine_top.png", make_machine_top())
    make_special_block_textures(btex)

    MACHINES = {
        "centrifuge", "powered_centrifuge", "heated_centrifuge", "bottler",
        "breeding_chamber", "incubator", "gene_indexer", "catcher",
        "honey_generator", "cryo_stasis",
    }

    for bid in blocks:
        model_name = f"aw_{bid}"
        if bid in MACHINES:
            save_png(btex / f"aw_machine_{bid}_front.png", make_machine_front(bid))
            model_json = {
                "parent": "minecraft:block/orientable",
                "textures": {
                    "top": f"{MOD_ID}:block/aw_machine_top",
                    "front": f"{MOD_ID}:block/aw_machine_{bid}_front",
                    "side": f"{MOD_ID}:block/aw_machine_chassis",
                },
            }
        elif bid.startswith("advanced_") and bid.endswith("_beehive"):
            wood = bid[len("advanced_"):-len("_beehive")]
            save_png(btex / f"aw_hive_{wood}_front.png", make_hive_front(wood))
            save_png(btex / f"aw_hive_{wood}_side.png", make_hive_planks(wood, "side"))
            save_png(btex / f"aw_hive_{wood}_top.png", make_hive_top(wood))
            model_json = {
                "parent": "minecraft:block/orientable",
                "textures": {
                    "top": f"{MOD_ID}:block/aw_hive_{wood}_top",
                    "front": f"{MOD_ID}:block/aw_hive_{wood}_front",
                    "side": f"{MOD_ID}:block/aw_hive_{wood}_side",
                },
            }
        elif bid == "bamboo_hive":
            save_png(btex / "aw_hive_bamboo_solo_front.png", make_hive_front("bamboo"))
            save_png(btex / "aw_hive_bamboo_solo_side.png", make_hive_planks("bamboo", "solo_side"))
            save_png(btex / "aw_hive_bamboo_solo_top.png", make_hive_top("bamboo"))
            model_json = {
                "parent": "minecraft:block/orientable",
                "textures": {
                    "top": f"{MOD_ID}:block/aw_hive_bamboo_solo_top",
                    "front": f"{MOD_ID}:block/aw_hive_bamboo_solo_front",
                    "side": f"{MOD_ID}:block/aw_hive_bamboo_solo_side",
                },
            }
        elif bid.startswith("expansion_box_"):
            wood = bid[len("expansion_box_"):]
            save_png(btex / f"aw_expansion_{wood}.png", make_expansion_box(wood))
            model_json = {
                "parent": "minecraft:block/cube_all",
                "textures": {"all": f"{MOD_ID}:block/aw_expansion_{wood}"},
            }
        elif bid in NEST_SUBSTRATES:
            save_png(btex / f"aw_nest_{bid}.png", make_nest_texture(bid))
            model_json = {
                "parent": "minecraft:block/cube_all",
                "textures": {"all": f"{MOD_ID}:block/aw_nest_{bid}"},
            }
        elif bid == "comb_ghostly":
            save_png(btex / "aw_comb_ghostly.png", make_comb_texture("ghostly", (86, 128, 142), (168, 222, 232), (228, 248, 250)))
            model_json = {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD_ID}:block/aw_comb_ghostly"}}
        elif bid == "comb_milky":
            save_png(btex / "aw_comb_milky.png", make_comb_texture("milky", (174, 170, 160), (226, 224, 214), (248, 248, 242)))
            model_json = {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD_ID}:block/aw_comb_milky"}}
        elif bid == "comb_powdery":
            save_png(btex / "aw_comb_powdery.png", make_comb_texture("powdery", (74, 82, 88), (124, 134, 142), (182, 192, 198)))
            model_json = {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD_ID}:block/aw_comb_powdery"}}
        elif bid == "configurable_comb":
            save_png(btex / "aw_comb_configurable.png", make_comb_texture("configurable", COPPER_DARK, AMBER_RICH, AMBER_LIGHT))
            model_json = {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD_ID}:block/aw_comb_configurable"}}
        elif bid == "petrified_honey":
            save_png(btex / "aw_petrified_base.png", make_petrified_texture("base", (196, 138, 48)))
            model_json = {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD_ID}:block/aw_petrified_base"}}
        elif bid.endswith("_petrified_honey"):
            dye = bid[:-len("_petrified_honey")]
            save_png(btex / f"aw_petrified_{dye}.png", make_petrified_texture(dye, DYE_PALETTES[dye]))
            model_json = {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD_ID}:block/aw_petrified_{dye}"}}
        elif bid == "amber":
            model_json = {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD_ID}:block/aw_amber_block"}}
        elif bid == "wax_block":
            model_json = {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD_ID}:block/aw_wax_block"}}
        elif bid == "inactive_dragon_egg":
            model_json = {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD_ID}:block/aw_inactive_egg"}}
        elif bid == "dragon_egg_hive":
            model_json = {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD_ID}:block/aw_dragon_egg_hive"}}
        elif bid == "quartz_netherrack":
            model_json = {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD_ID}:block/aw_quartz_netherrack"}}
        elif bid == "invisible_redstone_block":
            model_json = {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD_ID}:block/aw_signal_core"}}
        elif bid == "feeder":
            model_json = {
                "textures": {
                    "top": f"{MOD_ID}:block/aw_feeder_top",
                    "side": f"{MOD_ID}:block/aw_feeder_side",
                    "particle": f"{MOD_ID}:block/aw_feeder_side",
                },
                "elements": [{
                    "from": [0, 0, 0], "to": [16, 8, 16],
                    "faces": {
                        "down": {"texture": "#side", "cullface": "down"},
                        "up": {"texture": "#top"},
                        "north": {"texture": "#side", "cullface": "north"},
                        "south": {"texture": "#side", "cullface": "south"},
                        "west": {"texture": "#side", "cullface": "west"},
                        "east": {"texture": "#side", "cullface": "east"},
                    },
                }],
            }
        elif bid == "jar_oak":
            model_json = {
                "textures": {
                    "glass": f"{MOD_ID}:block/aw_jar_glass",
                    "lid": f"{MOD_ID}:block/aw_jar_lid",
                    "particle": f"{MOD_ID}:block/aw_jar_glass",
                },
                "elements": [
                    {
                        "from": [3, 0, 3], "to": [13, 11, 13],
                        "faces": {
                            "down": {"texture": "#glass"},
                            "up": {"texture": "#glass"},
                            "north": {"texture": "#glass"},
                            "south": {"texture": "#glass"},
                            "west": {"texture": "#glass"},
                            "east": {"texture": "#glass"},
                        },
                    },
                    {
                        "from": [4, 11, 4], "to": [12, 13, 12],
                        "faces": {
                            "down": {"texture": "#lid"},
                            "up": {"texture": "#lid"},
                            "north": {"texture": "#lid"},
                            "south": {"texture": "#lid"},
                            "west": {"texture": "#lid"},
                            "east": {"texture": "#lid"},
                        },
                    },
                ],
            }
        else:
            raise ValueError(f"Unhandled block id: {bid}")

        write_json(ASSETS_ROOT / "models" / "block" / f"{model_name}.json", model_json)
        write_json(
            ASSETS_ROOT / "blockstates" / f"{bid}.json",
            {"variants": {"": {"model": f"{MOD_ID}:block/{model_name}"}}},
        )
        write_json(
            ASSETS_ROOT / "items" / f"{bid}.json",
            {"model": {"type": "minecraft:model", "model": f"{MOD_ID}:block/{model_name}"}},
        )

    for iid in items:
        if iid.startswith("upgrade_"):
            tex_name = f"aw_{iid}"
            save_png(itex / f"{tex_name}.png", make_upgrade_icon(iid))
        elif iid.startswith("spawn_egg_"):
            tex_name = f"aw_egg_{iid[len('spawn_egg_'):]}"
            save_png(itex / f"{tex_name}.png", make_egg_icon(iid))
        else:
            tex_name = f"aw_item_{iid}"
            save_png(itex / f"{tex_name}.png", make_generic_item_icon(iid))

        model_name = f"aw_{iid}"
        write_json(
            ASSETS_ROOT / "models" / "item" / f"{model_name}.json",
            {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD_ID}:item/{tex_name}"}},
        )
        write_json(
            ASSETS_ROOT / "items" / f"{iid}.json",
            {"model": {"type": "minecraft:model", "model": f"{MOD_ID}:item/{model_name}"}},
        )

    en, pt = build_langs(blocks, items)
    write_json(ASSETS_ROOT / "lang" / "en_us.json", en)
    write_json(ASSETS_ROOT / "lang" / "pt_br.json", pt)

    pngs = list((ASSETS_ROOT / "textures").rglob("*.png"))
    total_bytes = sum(p.stat().st_size for p in pngs)
    print(f"Generated {len(blocks)} blocks, {len(items)} items, {len(pngs)} original aw_*.png textures ({total_bytes} bytes).")


if __name__ == "__main__":
    main()
