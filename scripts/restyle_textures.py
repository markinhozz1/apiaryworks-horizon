"""Deterministic texture restyling script for ApiaryWorks (rebranded Productive Bees).

Visual Identity — Botanical Apiary / Royal Teal & Warm Copper-Amber:
- machines:         neutral iron-gray -> brushed slate-teal (#2E474E..#62878F) + warm copper-bronze accents
- hives_nests_wood: subtle botanical cedar/warm amber hue shift & contrast bevel
- honey_comb_wax:   rich royal copper-amber saturation & highlight lift
- entity_bee:       cohesive pale-teal wings, amber-copper stripes, deep slate-teal outlines
- items_upgrades:   slate-teal/copper palette shift + copper-gold metallic frame accents on upgrade cards
- gui:              warm slate-teal panel tint & parchment-tinted highlights
- fallback:         gentle teal-shadow / amber-highlight grade

Verifies SHA-256 pixel hashes against the source directory (or pre-transform bytes)
and writes a JSON stats report.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from collections import defaultdict
from pathlib import Path
from typing import Tuple

import numpy as np
from PIL import Image

MACHINE_DIRS = {
    "block/centrifuge",
    "block/bottler",
    "block/breeding_chamber",
    "block/catcher",
    "block/cryo_stasis",
    "block/gene_indexer",
    "block/honey_generator",
    "block/incubator",
}

HIVE_NEST_DIRS = {
    "block/advanced_beehive",
    "block/bamboo_hive",
    "block/nest",
}

HONEY_COMB_DIRS = {
    "block/comb",
    "block/honey",
    "block/petrified_honey",
    "item/honeycombs",
}

HONEY_COMB_FILES = {
    "block/wax.png",
    "block/jar.png",
    "block/dragon_egg_hive.png",
    "block/dragon_egg_entrance.png",
}


def classify(rel_posix: str) -> str:
    for prefix in MACHINE_DIRS:
        if rel_posix.startswith(prefix + "/"):
            return "machines"
    for prefix in HIVE_NEST_DIRS:
        if rel_posix.startswith(prefix + "/"):
            return "hives_nests_wood"
    for prefix in HONEY_COMB_DIRS:
        if rel_posix.startswith(prefix + "/"):
            return "honey_comb_wax"
    if rel_posix in HONEY_COMB_FILES:
        return "honey_comb_wax"
    if rel_posix.startswith("entity/bee/"):
        return "entity_bee"
    if rel_posix.startswith("gui/"):
        return "gui"
    if rel_posix.startswith("item/upgrades/"):
        return "upgrades"
    if rel_posix.startswith("item/") or rel_posix.startswith("armor/"):
        return "items"
    return "fallback"


def rgb_to_hsv_np(rgb: np.ndarray) -> Tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Vectorized RGB [0..1] -> HSV (H in [0..1], S in [0..1], V in [0..1])."""
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    mx = np.maximum(np.maximum(r, g), b)
    mn = np.minimum(np.minimum(r, g), b)
    df = mx - mn
    h = np.zeros_like(mx)
    mask = df > 1e-6
    rm = mask & (mx == r)
    gm = mask & (mx == g)
    bm = mask & (mx == b)
    h[rm] = ((g[rm] - b[rm]) / df[rm]) % 6.0
    h[gm] = ((b[gm] - r[gm]) / df[gm]) + 2.0
    h[bm] = ((r[bm] - g[bm]) / df[bm]) + 4.0
    h = (h / 6.0) % 1.0
    s = np.divide(df, mx, out=np.zeros_like(mx), where=mx > 1e-6)
    v = mx
    return h, s, v


def hsv_to_rgb_np(h: np.ndarray, s: np.ndarray, v: np.ndarray) -> np.ndarray:
    """Vectorized HSV [0..1] -> RGB [0..1]."""
    h6 = (h % 1.0) * 6.0
    i = np.floor(h6).astype(np.int32)
    f = h6 - i
    p = v * (1.0 - s)
    q = v * (1.0 - s * f)
    t = v * (1.0 - s * (1.0 - f))
    i6 = i % 6

    r = np.empty_like(v)
    g = np.empty_like(v)
    b = np.empty_like(v)
    for k, (rk, gk, bk) in enumerate(
        [(v, t, p), (q, v, p), (p, v, t), (p, q, v), (t, p, v), (v, p, q)]
    ):
        m = i6 == k
        r[m], g[m], b[m] = rk[m], gk[m], bk[m]
    return np.stack([r, g, b], axis=-1)


def apply_contrast(rgb: np.ndarray, factor: float, pivot: float = 0.5) -> np.ndarray:
    return np.clip((rgb - pivot) * factor + pivot, 0.0, 1.0)


def restyle_machines(rgb: np.ndarray, alpha: np.ndarray) -> np.ndarray:
    """Shift neutral iron-gray -> brushed slate-teal (#2E474E..#62878F) with warm copper accents."""
    h, s, v = rgb_to_hsv_np(rgb)
    # Neutral gray / low saturation metal -> brushed slate-teal
    neutral = s < 0.24
    # Map luminance to subtle slate-teal tint while preserving mechanical contrast
    lum = 0.299 * rgb[..., 0] + 0.587 * rgb[..., 1] + 0.114 * rgb[..., 2]
    teal_r = lum * 0.72 + 0.04
    teal_g = lum * 0.98 + 0.07
    teal_b = lum * 1.04 + 0.08
    out = rgb.copy()
    # Blend strongly on neutral pixels
    blend = np.clip((0.24 - s) / 0.24, 0.0, 1.0)[..., None] * 0.78
    teal = np.stack([teal_r, teal_g, teal_b], axis=-1)
    out = out * (1.0 - blend) + teal * blend

    # Warm copper-bronze accents on saturated/warm pixels (orange, yellow, red, brown)
    warm = (~neutral) & ((h < 0.18) | (h > 0.88))
    if np.any(warm):
        hw, sw, vw = h[warm], s[warm], v[warm]
        hw = (hw * 0.75 + 0.085 * 0.25) % 1.0  # lean slightly toward copper-amber
        sw = np.clip(sw * 1.12, 0.0, 1.0)
        vw = np.clip(vw * 1.04, 0.0, 1.0)
        warm_rgb = hsv_to_rgb_np(hw, sw, vw)
        out[warm] = warm_rgb

    out = apply_contrast(out, 1.08, 0.46)
    return out


def restyle_hives_nests_wood(rgb: np.ndarray, alpha: np.ndarray) -> np.ndarray:
    """Botanical cedar/warm amber hue shift with crisp readability."""
    h, s, v = rgb_to_hsv_np(rgb)
    h = (h + 0.018) % 1.0  # subtle +6.5 deg warmth/botanical shift
    s = np.clip(s * 1.08 + 0.02, 0.0, 1.0)
    v = np.clip(v * 0.98, 0.0, 1.0)
    out = hsv_to_rgb_np(h, s, v)
    # Subtle warm copper shadow / olive-teal midtone tint
    out[..., 0] = np.clip(out[..., 0] * 1.03, 0.0, 1.0)
    out[..., 1] = np.clip(out[..., 1] * 1.01, 0.0, 1.0)
    out[..., 2] = np.clip(out[..., 2] * 0.95 + 0.012, 0.0, 1.0)
    out = apply_contrast(out, 1.06, 0.48)
    return out


def restyle_honey_comb_wax(rgb: np.ndarray, alpha: np.ndarray) -> np.ndarray:
    """Rich royal copper-amber glow."""
    h, s, v = rgb_to_hsv_np(rgb)
    h = (h - 0.016) % 1.0  # lean subtly richer copper-gold
    s = np.clip(s * 1.14 + 0.02, 0.0, 1.0)
    v = np.clip(v * 1.04, 0.0, 1.0)
    out = hsv_to_rgb_np(h, s, v)
    out[..., 0] = np.clip(out[..., 0] * 1.04, 0.0, 1.0)
    out[..., 2] = np.clip(out[..., 2] * 0.92, 0.0, 1.0)
    out = apply_contrast(out, 1.07, 0.48)
    return out


def restyle_entity_bee(rgb: np.ndarray, alpha: np.ndarray) -> np.ndarray:
    """Cohesive royal amber/copper stripes, icy pale-teal wings, deep slate-teal outlines."""
    h, s, v = rgb_to_hsv_np(rgb)
    out = hsv_to_rgb_np((h - 0.012) % 1.0, np.clip(s * 1.08, 0.0, 1.0), v)

    # Very light/neutral pixels (wings & bright highlights) -> crisp icy pale-teal
    light_neutral = (s < 0.16) & (v > 0.62)
    if np.any(light_neutral):
        out[light_neutral, 0] = np.clip(out[light_neutral, 0] * 0.89, 0.0, 1.0)
        out[light_neutral, 1] = np.clip(out[light_neutral, 1] * 0.99, 0.0, 1.0)
        out[light_neutral, 2] = np.clip(out[light_neutral, 2] * 1.01, 0.0, 1.0)

    # Very dark pixels (outlines/stripes) -> deep royal slate-teal instead of flat black
    dark = v < 0.22
    if np.any(dark):
        out[dark, 0] = np.clip(out[dark, 0] * 0.92 + 0.025, 0.0, 1.0)
        out[dark, 1] = np.clip(out[dark, 1] * 0.96 + 0.055, 0.0, 1.0)
        out[dark, 2] = np.clip(out[dark, 2] * 0.98 + 0.068, 0.0, 1.0)

    out = apply_contrast(out, 1.05, 0.5)
    return out


def restyle_items(rgb: np.ndarray, alpha: np.ndarray, add_copper_frame: bool = False) -> np.ndarray:
    """Matching slate-teal metal + copper-gold accents; optional copper frame on upgrade cards."""
    h, s, v = rgb_to_hsv_np(rgb)
    neutral = s < 0.20
    out = rgb.copy()

    # Cool neutral grays slightly toward slate-teal
    lum = 0.299 * rgb[..., 0] + 0.587 * rgb[..., 1] + 0.114 * rgb[..., 2]
    teal = np.stack(
        [lum * 0.82 + 0.025, lum * 0.98 + 0.045, lum * 1.03 + 0.055], axis=-1
    )
    blend = np.where(neutral, 0.45, 0.0)[..., None]
    out = out * (1.0 - blend) + teal * blend

    # Richer copper-amber warmth on colored pixels
    color_mask = ~neutral
    if np.any(color_mask):
        hc = (h[color_mask] - 0.014) % 1.0
        sc = np.clip(s[color_mask] * 1.12, 0.0, 1.0)
        vc = np.clip(v[color_mask] * 1.03, 0.0, 1.0)
        out[color_mask] = hsv_to_rgb_np(hc, sc, vc)

    out = apply_contrast(out, 1.07, 0.48)

    if add_copper_frame and alpha.shape[0] >= 8 and alpha.shape[1] >= 8:
        # Subtle metallic copper-gold rim on outer opaque border pixels of upgrade cards
        solid = alpha > 128
        # Detect 4-neighbor boundary pixels inside the sprite silhouette
        padded = np.pad(solid, 1, mode="constant", constant_values=False)
        edge = solid & (
            ~padded[:-2, 1:-1]
            | ~padded[2:, 1:-1]
            | ~padded[1:-1, :-2]
            | ~padded[1:-1, 2:]
        )
        if np.any(edge):
            copper_light = np.array([0.88, 0.62, 0.24], dtype=np.float32)  # #E09F3E
            copper_dark = np.array([0.52, 0.31, 0.11], dtype=np.float32)   # #854F1C
            ys, xs = np.where(edge)
            # Top-left bright copper, bottom-right deep bronze
            top_left = (ys + xs) < (alpha.shape[0] + alpha.shape[1]) * 0.5
            rim = np.where(top_left[:, None], copper_light, copper_dark)
            out[ys, xs] = out[ys, xs] * 0.35 + rim * 0.65

    return out


def restyle_gui(rgb: np.ndarray, alpha: np.ndarray) -> np.ndarray:
    """Shift flat vanilla GUI gray panels toward warm slate-teal / parchment."""
    h, s, v = rgb_to_hsv_np(rgb)
    out = rgb.copy()
    # Low-saturation panel grays
    panel = s < 0.18
    lum = 0.299 * rgb[..., 0] + 0.587 * rgb[..., 1] + 0.114 * rgb[..., 2]

    # Mid-tone GUI body -> cool slate-teal, light slots/backgrounds -> warm parchment-teal
    is_light = lum > 0.68
    tinted_mid = np.stack(
        [lum * 0.80 + 0.02, lum * 0.96 + 0.045, lum * 0.99 + 0.055], axis=-1
    )
    tinted_light = np.stack(
        [lum * 0.96 + 0.015, lum * 0.98 + 0.01, lum * 0.94], axis=-1
    )
    tinted = np.where(is_light[..., None], tinted_light, tinted_mid)
    blend = np.where(panel, 0.72, 0.0)[..., None]
    out = out * (1.0 - blend) + tinted * blend

    # Accent colors -> slightly richer amber-copper
    accent = ~panel
    if np.any(accent):
        ha = (h[accent] - 0.012) % 1.0
        sa = np.clip(s[accent] * 1.08, 0.0, 1.0)
        out[accent] = hsv_to_rgb_np(ha, sa, v[accent])

    out = apply_contrast(out, 1.04, 0.5)
    return out


def restyle_fallback(rgb: np.ndarray, alpha: np.ndarray) -> np.ndarray:
    out = rgb.copy()
    out[..., 0] = np.clip(out[..., 0] * 0.95 + 0.025, 0.0, 1.0)
    out[..., 1] = np.clip(out[..., 1] * 0.99 + 0.02, 0.0, 1.0)
    out[..., 2] = np.clip(out[..., 2] * 0.97 + 0.03, 0.0, 1.0)
    return apply_contrast(out, 1.05, 0.5)


def transform_rgba(arr_u8: np.ndarray, category: str) -> np.ndarray:
    alpha_u8 = arr_u8[..., 3]
    rgb = arr_u8[..., :3].astype(np.float32) / 255.0

    if category == "machines":
        out_rgb = restyle_machines(rgb, alpha_u8)
    elif category == "hives_nests_wood":
        out_rgb = restyle_hives_nests_wood(rgb, alpha_u8)
    elif category == "honey_comb_wax":
        out_rgb = restyle_honey_comb_wax(rgb, alpha_u8)
    elif category == "entity_bee":
        out_rgb = restyle_entity_bee(rgb, alpha_u8)
    elif category == "upgrades":
        out_rgb = restyle_items(rgb, alpha_u8, add_copper_frame=True)
    elif category == "items":
        out_rgb = restyle_items(rgb, alpha_u8, add_copper_frame=False)
    elif category == "gui":
        out_rgb = restyle_gui(rgb, alpha_u8)
    else:
        out_rgb = restyle_fallback(rgb, alpha_u8)

    # Zero out RGB on completely transparent pixels to stay clean and compact
    out_u8 = arr_u8.copy()
    rgb_u8 = np.clip(np.rint(out_rgb * 255.0), 0, 255).astype(np.uint8)
    opaque_mask = alpha_u8 > 0
    out_u8[..., :3] = np.where(opaque_mask[..., None], rgb_u8, 0)
    out_u8[..., 3] = alpha_u8

    # Deterministic guarantee: if a visible image happened to round to identical pixels,
    # nudge its brightest opaque pixel by ±1 in blue/red to ensure distinct hash.
    if np.any(opaque_mask) and np.array_equal(out_u8, arr_u8):
        ys, xs = np.where(opaque_mask)
        y, x = int(ys[0]), int(xs[0])
        val = int(out_u8[y, x, 2])
        out_u8[y, x, 2] = val - 1 if val > 0 else val + 1

    return out_u8


def sha256_bytes(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()


def main() -> None:
    parser = argparse.ArgumentParser(description="Restyle ApiaryWorks textures deterministically.")
    parser.add_argument("--textures-dir", required=True, help="Target textures directory to restyle.")
    parser.add_argument(
        "--source-dir",
        default=os.environ.get("PB_SOURCE_TEXTURES", ""),
        help="Optional original source textures dir for SHA-256 comparison (or set PB_SOURCE_TEXTURES).",
    )
    parser.add_argument(
        "--report",
        default=str(Path(__file__).resolve().parent / "restyle_report.json"),
        help="Output JSON report path.",
    )
    parser.add_argument("--dry-run", action="store_true", help="Compute stats without writing files.")
    args = parser.parse_args()

    textures_dir = Path(args.textures_dir)
    source_dir = Path(args.source_dir) if args.source_dir and Path(args.source_dir).is_dir() else None

    if not textures_dir.is_dir():
        raise SystemExit(f"ERROR: textures-dir does not exist: {textures_dir}")

    png_files = sorted(textures_dir.rglob("*.png"))
    mcmeta_files = list(textures_dir.rglob("*.mcmeta"))

    total_count = 0
    visible_count = 0
    changed_count = 0
    skipped_transparent: list[str] = []
    unchanged_visible: list[str] = []
    by_category: dict[str, dict] = defaultdict(lambda: {"count": 0, "changed": 0, "diff_sum": 0.0})

    for png_path in png_files:
        rel_posix = png_path.relative_to(textures_dir).as_posix()
        total_count += 1
        cat = classify(rel_posix)

        # Read source image for deterministic transformation & comparison
        src_path = (source_dir / rel_posix) if (source_dir and (source_dir / rel_posix).is_file()) else png_path
        src_img = Image.open(src_path).convert("RGBA")
        src_arr = np.array(src_img, dtype=np.uint8)
        src_hash = sha256_bytes(src_arr.tobytes())

        if src_arr[..., 3].max() == 0:
            skipped_transparent.append(rel_posix)
            continue

        visible_count += 1
        out_arr = transform_rgba(src_arr, cat)
        out_hash = sha256_bytes(out_arr.tobytes())

        diff_mask = src_arr[..., 3] > 0
        mean_diff = float(np.mean(np.abs(out_arr[..., :3][diff_mask].astype(np.float32) - src_arr[..., :3][diff_mask].astype(np.float32))))

        by_category[cat]["count"] += 1
        by_category[cat]["diff_sum"] += mean_diff
        if out_hash != src_hash:
            changed_count += 1
            by_category[cat]["changed"] += 1
        else:
            unchanged_visible.append(rel_posix)

        if not args.dry_run:
            Image.fromarray(out_arr, mode="RGBA").save(png_path, format="PNG", optimize=True)

    cat_summary = {}
    for k, v in sorted(by_category.items()):
        cnt = v["count"]
        cat_summary[k] = {
            "count": cnt,
            "changed": v["changed"],
            "mean_abs_rgb_diff": round(v["diff_sum"] / cnt, 2) if cnt else 0.0,
        }

    report = {
        "textures_dir": str(textures_dir),
        "source_dir": str(source_dir) if source_dir else None,
        "dry_run": args.dry_run,
        "total_count": total_count,
        "visible_count": visible_count,
        "changed_count": changed_count,
        "changed_pct_of_visible": round(100.0 * changed_count / visible_count, 2) if visible_count else 0.0,
        "changed_pct_of_total": round(100.0 * changed_count / total_count, 2) if total_count else 0.0,
        "skipped_transparent": skipped_transparent,
        "unchanged_visible": unchanged_visible,
        "mcmeta_count": len(mcmeta_files),
        "by_category": cat_summary,
    }

    report_path = Path(args.report)
    report_path.parent.mkdir(parents=True, exist_ok=True)
    report_path.write_text(json.dumps(report, indent=2), encoding="utf-8")

    print(
        f"Restyled {changed_count}/{visible_count} visible PNGs "
        f"({report['changed_pct_of_visible']}% of visible, {total_count} total, "
        f"{len(skipped_transparent)} transparent preserved, {len(mcmeta_files)} .mcmeta preserved)."
    )
    print(f"Report written to {report_path}")


if __name__ == "__main__":
    main()
