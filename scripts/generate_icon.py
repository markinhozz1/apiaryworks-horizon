"""Generate the original ApiaryWorks 256x256 RGBA mod icon (mod/icon.png).

Design direction: Botanical Apiary / Royal Teal & Warm Copper-Amber.
- Rounded-square badge with deep royal-teal radial gradient (#122B30)
- Copper-gold beveled border frame (#E09F3E)
- Stylized interlocking copper honeycomb rosette
- Original geometric bee emblem with teal-glass wings & amber-copper stripes
"""

from __future__ import annotations

import math
import os
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

SIZE = 256
SCALE = 4  # 4x supersampling for crisp anti-aliased edges
W = SIZE * SCALE
H = SIZE * SCALE


def hex_rgba(h: str, a: int = 255) -> tuple[int, int, int, int]:
    h = h.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), a)


def lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


def lerp_color(
    c1: tuple[int, int, int], c2: tuple[int, int, int], t: float
) -> tuple[int, int, int]:
    t = max(0.0, min(1.0, t))
    return (
        int(lerp(c1[0], c2[0], t)),
        int(lerp(c1[1], c2[1], t)),
        int(lerp(c1[2], c2[2], t)),
    )


def hex_points(cx: float, cy: float, r: float, angle_offset: float = 0.0) -> list[tuple[float, float]]:
    pts = []
    for i in range(6):
        ang = math.radians(60 * i + angle_offset)
        pts.append((cx + r * math.cos(ang), cy + r * math.sin(ang)))
    return pts


def draw_beveled_hex(
    draw: ImageDraw.ImageDraw,
    cx: float,
    cy: float,
    r: float,
    fill_outer: tuple[int, int, int, int],
    fill_inner: tuple[int, int, int, int],
    rim_light: tuple[int, int, int, int],
    rim_dark: tuple[int, int, int, int],
    highlight: bool = False,
) -> None:
    outer = hex_points(cx, cy, r, angle_offset=30)
    inner = hex_points(cx, cy, r * 0.78, angle_offset=30)
    draw.polygon(outer, fill=fill_outer)
    # Bevel edge highlight on top-left edges, dark on bottom-right
    for i in range(6):
        p1 = outer[i]
        p2 = outer[(i + 1) % 6]
        col = rim_light if i in (2, 3, 4) else rim_dark
        draw.line([p1, p2], fill=col, width=max(2, int(SCALE * 2.2)))
    draw.polygon(inner, fill=fill_inner)
    # Inner glow drop
    if highlight:
        glow = hex_points(cx - r * 0.14, cy - r * 0.14, r * 0.34, angle_offset=30)
        draw.polygon(glow, fill=hex_rgba("#F6D07C", 130))


def make_background() -> Image.Image:
    # Smooth radial gradient teal background
    bg = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    px = bg.load()
    cx, cy = W * 0.5, H * 0.42
    max_d = math.hypot(W * 0.62, H * 0.62)
    c_center = (34, 84, 92)   # #22545C
    c_mid = (18, 43, 48)      # #122B30
    c_edge = (9, 24, 28)      # #09181C

    # Build at 1/2 resolution for speed then resize smoothly
    sw, sh = W // 2, H // 2
    sbg = Image.new("RGB", (sw, sh))
    spx = sbg.load()
    scx, scy = sw * 0.5, sh * 0.42
    smax_d = max_d * 0.5
    for y in range(sh):
        dy = y - scy
        for x in range(sw):
            dx = x - scx
            d = math.hypot(dx, dy) / smax_d
            if d < 0.55:
                col = lerp_color(c_center, c_mid, d / 0.55)
            else:
                col = lerp_color(c_mid, c_edge, (d - 0.55) / 0.55)
            spx[x, y] = col
    grad = sbg.resize((W, H), Image.Resampling.BILINEAR).convert("RGBA")

    # Apply rounded-square mask
    mask = Image.new("L", (W, H), 0)
    md = ImageDraw.Draw(mask)
    pad = int(10 * SCALE)
    rad = int(46 * SCALE)
    md.rounded_rectangle([pad, pad, W - pad, H - pad], radius=rad, fill=255)
    bg.paste(grad, (0, 0), mask)
    return bg


def draw_border(img: Image.Image) -> None:
    overlay = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(overlay)
    pad = int(10 * SCALE)
    rad = int(46 * SCALE)

    # Outer dark copper bevel
    d.rounded_rectangle(
        [pad, pad, W - pad, H - pad],
        radius=rad,
        outline=hex_rgba("#6B3E16", 255),
        width=int(9 * SCALE),
    )
    # Main copper-gold frame (#E09F3E)
    d.rounded_rectangle(
        [pad + int(2 * SCALE), pad + int(2 * SCALE), W - pad - int(2 * SCALE), H - pad - int(2 * SCALE)],
        radius=rad - int(2 * SCALE),
        outline=hex_rgba("#E09F3E", 255),
        width=int(5.5 * SCALE),
    )
    # Thin bright gold inner highlight line
    d.rounded_rectangle(
        [pad + int(11 * SCALE), pad + int(11 * SCALE), W - pad - int(11 * SCALE), H - pad - int(11 * SCALE)],
        radius=rad - int(10 * SCALE),
        outline=hex_rgba("#F4CC78", 170),
        width=int(2 * SCALE),
    )

    # Small botanical copper corner pips
    pip_off = int(38 * SCALE)
    pip_r = int(4.5 * SCALE)
    for px, py in [
        (pip_off, pip_off),
        (W - pip_off, pip_off),
        (pip_off, H - pip_off),
        (W - pip_off, H - pip_off),
    ]:
        pts = [(px, py - pip_r), (px + pip_r, py), (px, py + pip_r), (px - pip_r, py)]
        d.polygon(pts, fill=hex_rgba("#F0B956", 220))

    img.alpha_composite(overlay)


def draw_honeycomb_rosette(img: Image.Image) -> None:
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    cx, cy = W * 0.5, H * 0.54
    r = 34 * SCALE
    dx = math.sqrt(3) * r * 1.03
    dy = 1.5 * r * 1.03

    # 7-cell rosette (center + 6 surrounding)
    offsets = [
        (0, 0, True),
        (-dx, 0, False),
        (dx, 0, False),
        (-dx * 0.5, -dy, False),
        (dx * 0.5, -dy, True),
        (-dx * 0.5, dy, True),
        (dx * 0.5, dy, False),
    ]
    for ox, oy, hl in offsets:
        dist = math.hypot(ox, oy)
        if dist == 0:
            inner_col = hex_rgba("#244E54", 240)
            outer_col = hex_rgba("#C8802E", 255)
        elif hl:
            inner_col = hex_rgba("#D68F2D", 230)
            outer_col = hex_rgba("#E8AB4C", 255)
        else:
            inner_col = hex_rgba("#1A3A40", 235)
            outer_col = hex_rgba("#B47028", 245)

        draw_beveled_hex(
            d,
            cx + ox,
            cy + oy,
            r,
            fill_outer=outer_col,
            fill_inner=inner_col,
            rim_light=hex_rgba("#F7D488", 235),
            rim_dark=hex_rgba("#6E3F14", 230),
            highlight=hl,
        )

    # Subtle ambient drop shadow under rosette
    shadow = layer.split()[3].point(lambda a: int(a * 0.45))
    sh_img = Image.new("RGBA", (W, H), hex_rgba("#061215", 255))
    sh_img.putalpha(shadow)
    sh_img = sh_img.filter(ImageFilter.GaussianBlur(radius=int(8 * SCALE)))
    tmp = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    tmp.paste(sh_img, (0, int(6 * SCALE)))
    img.alpha_composite(tmp)
    img.alpha_composite(layer)


def draw_bee_emblem(img: Image.Image) -> None:
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    cx, cy = W * 0.5, H * 0.47

    # --- Wings (symmetrical stylized botanical teal glass wings) ---
    for side in (-1, 1):
        # Upper large wing
        wing_pts = [
            (cx + side * 8 * SCALE, cy - 6 * SCALE),
            (cx + side * 52 * SCALE, cy - 42 * SCALE),
            (cx + side * 78 * SCALE, cy - 26 * SCALE),
            (cx + side * 76 * SCALE, cy - 2 * SCALE),
            (cx + side * 48 * SCALE, cy + 12 * SCALE),
            (cx + side * 12 * SCALE, cy + 6 * SCALE),
        ]
        # Smooth wing using ellipse/polygon composite
        d.polygon(wing_pts, fill=hex_rgba("#7BD8D4", 215), outline=hex_rgba("#E8C47A", 240))
        d.line(wing_pts + [wing_pts[0]], fill=hex_rgba("#E8C47A", 245), width=int(3.2 * SCALE))
        # Inner teal shimmer highlight (alpha-composited)
        w_hl = Image.new("RGBA", (W, H), (0, 0, 0, 0))
        wd = ImageDraw.Draw(w_hl)
        inner_wing = [
            (cx + side * 18 * SCALE, cy - 6 * SCALE),
            (cx + side * 50 * SCALE, cy - 30 * SCALE),
            (cx + side * 66 * SCALE, cy - 18 * SCALE),
            (cx + side * 62 * SCALE, cy - 6 * SCALE),
            (cx + side * 38 * SCALE, cy + 2 * SCALE),
        ]
        wd.polygon(inner_wing, fill=hex_rgba("#C2F4F0", 145))
        layer.alpha_composite(w_hl)
        # Wing copper vein
        d.line(
            [
                (cx + side * 14 * SCALE, cy - 2 * SCALE),
                (cx + side * 58 * SCALE, cy - 18 * SCALE),
            ],
            fill=hex_rgba("#2D6B70", 180),
            width=int(2.2 * SCALE),
        )

    # --- Body silhouette (plump oval) ---
    bw = 38 * SCALE
    bh = 48 * SCALE
    body_box = [cx - bw, cy - bh * 0.65, cx + bw, cy + bh * 1.12]

    # Mask for crisp bee stripes
    bmask = Image.new("L", (W, H), 0)
    bmd = ImageDraw.Draw(bmask)
    bmd.ellipse(body_box, fill=255)

    body = Image.new("RGBA", (W, H), hex_rgba("#E6A23C", 255))
    bd = ImageDraw.Draw(body)
    # Stripes: deep royal espresso-teal (#10262B) + warm golden highlights
    stripe_ys = [
        (cy - 18 * SCALE, cy - 4 * SCALE, "#F4CA6C"),
        (cy - 4 * SCALE, cy + 12 * SCALE, "#10262B"),
        (cy + 12 * SCALE, cy + 26 * SCALE, "#E09F3E"),
        (cy + 26 * SCALE, cy + 40 * SCALE, "#10262B"),
        (cy + 40 * SCALE, cy + 56 * SCALE, "#C87D28"),
    ]
    for y0, y1, col in stripe_ys:
        bd.rectangle([cx - bw - 4, y0, cx + bw + 4, y1], fill=hex_rgba(col, 255))

    # Subtle side shading for 3D roundness (alpha-composited so body stays 100% opaque)
    hl_layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    hld = ImageDraw.Draw(hl_layer)
    hld.ellipse(
        [cx - bw + 8 * SCALE, cy - bh * 0.55, cx + bw * 0.08, cy + bh * 0.9],
        fill=hex_rgba("#FFF2C2", 55),
    )
    body.alpha_composite(hl_layer)

    # Composite body with crisp copper-dark outline
    layer.paste(body, (0, 0), bmask)
    d.ellipse(body_box, outline=hex_rgba("#10262B", 255), width=int(4.2 * SCALE))

    # --- Stinger tip ---
    stinger = [
        (cx - 8 * SCALE, cy + bh * 1.07),
        (cx + 8 * SCALE, cy + bh * 1.07),
        (cx, cy + bh * 1.28),
    ]
    d.polygon(stinger, fill=hex_rgba("#10262B", 255))

    # --- Head ---
    hr = 25 * SCALE
    hcy = cy - 28 * SCALE
    d.ellipse(
        [cx - hr, hcy - hr * 0.88, cx + hr, hcy + hr * 0.88],
        fill=hex_rgba("#10262B", 255),
        outline=hex_rgba("#E09F3E", 255),
        width=int(3.2 * SCALE),
    )

    # Cute bright eyes
    for side in (-1, 1):
        ex = cx + side * 10 * SCALE
        ey = hcy - 1 * SCALE
        er = 5.8 * SCALE
        d.ellipse([ex - er, ey - er, ex + er, ey + er], fill=hex_rgba("#EBF9F7", 255))
        d.ellipse(
            [ex - er * 0.55, ey - er * 0.55, ex + er * 0.55, ey + er * 0.55],
            fill=hex_rgba("#0E2226", 255),
        )
        # Specular sparkle
        d.ellipse(
            [ex - er * 0.15, ey - er * 0.6, ex + er * 0.42, ey - er * 0.05],
            fill=hex_rgba("#FFFFFF", 255),
        )

    # Antennae
    for side in (-1, 1):
        ax0 = cx + side * 9 * SCALE
        ay0 = hcy - hr * 0.78
        ax1 = cx + side * 26 * SCALE
        ay1 = hcy - hr * 1.65
        d.line([(ax0, ay0), (ax1, ay1)], fill=hex_rgba("#E09F3E", 255), width=int(3.6 * SCALE))
        tr = 5.2 * SCALE
        d.ellipse(
            [ax1 - tr, ay1 - tr, ax1 + tr, ay1 + tr],
            fill=hex_rgba("#F4CA6C", 255),
            outline=hex_rgba("#10262B", 220),
            width=int(1.6 * SCALE),
        )

    # Subtle sparkle diamonds flanking emblem
    for sx, sy, sr in [
        (cx - 72 * SCALE, cy - 60 * SCALE, 6.5 * SCALE),
        (cx + 74 * SCALE, cy - 58 * SCALE, 5.5 * SCALE),
        (cx - 64 * SCALE, cy + 56 * SCALE, 4.5 * SCALE),
        (cx + 66 * SCALE, cy + 54 * SCALE, 5.2 * SCALE),
    ]:
        pts = [(sx, sy - sr), (sx + sr * 0.7, sy), (sx, sy + sr), (sx - sr * 0.7, sy)]
        d.polygon(pts, fill=hex_rgba("#F4CA6C", 225))

    # Drop shadow behind bee
    shadow = layer.split()[3].point(lambda a: int(a * 0.5))
    sh_img = Image.new("RGBA", (W, H), hex_rgba("#051013", 255))
    sh_img.putalpha(shadow)
    sh_img = sh_img.filter(ImageFilter.GaussianBlur(radius=int(7 * SCALE)))
    tmp = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    tmp.paste(sh_img, (0, int(6 * SCALE)))
    img.alpha_composite(tmp)
    img.alpha_composite(layer)


def generate_icon(out_path: Path) -> None:
    img = make_background()
    draw_honeycomb_rosette(img)
    draw_bee_emblem(img)
    draw_border(img)

    final = img.resize((SIZE, SIZE), Image.Resampling.LANCZOS)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    final.save(out_path, format="PNG", optimize=True)
    size_bytes = out_path.stat().st_size
    print(f"Generated {out_path} ({final.size[0]}x{final.size[1]} {final.mode}, {size_bytes} bytes)")


if __name__ == "__main__":
    repo = Path(__file__).resolve().parent.parent
    generate_icon(repo / "mod" / "icon.png")
