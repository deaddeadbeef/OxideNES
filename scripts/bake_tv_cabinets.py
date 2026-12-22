#!/usr/bin/env python3
"""Bake six photorealistic 1092x880 RGB TV cabinet PNGs aligned to OxideNES's CRT SDF."""

from __future__ import annotations

import argparse
import math
from pathlib import Path
from PIL import Image, ImageDraw

WIN_W = 1092
WIN_H = 880
SCREEN_W = 900.0
SCREEN_H = 675.0
SCREEN_X = 96.0
SCREEN_Y = 64.0
SCREEN_CX = SCREEN_X + SCREEN_W * 0.5
SCREEN_CY = SCREEN_Y + SCREEN_H * 0.5
TUBE_BOW_X = 0.032
TUBE_BOW_Y = 0.036
TUBE_RADIAL_BULGE = 0.008
TUBE_CORNER_R_UV = 0.064

BACKDROP_RGB = (51, 58, 70)  # #333A46 (luma ~59)
GASKET_RGB = (13, 15, 18)  # #0D0F12

# Calibrated button hitboxes and LED positions on baked 1092x880 cabinets.
# Format: (x, y, w, h)
CABINET_SPECS = {
    "1a": {
        "out": "1a_charcoal_xbr.png",
        "buttons": {
            "power": (419, 809, 38, 30),
            "av": (602, 817, 37, 17),
            "vol_down": (653, 817, 42, 17),
            "vol_up": (697, 817, 42, 17),
            "ch_down": (748, 817, 42, 17),
            "ch_up": (792, 817, 42, 17),
        },
        "funnel_chroma_limit": 30.0,
    },
    "1b": {
        "out": "1b_titanium_hifi.png",
        "buttons": {
            "power": (419, 809, 38, 30),
            "av": (602, 817, 37, 17),
            "vol_down": (653, 817, 42, 17),
            "vol_up": (697, 817, 42, 17),
            "ch_down": (748, 817, 42, 17),
            "ch_up": (792, 817, 42, 17),
        },
        "funnel_chroma_limit": 26.0,
    },
    "2a": {
        "out": "2a_walnut_silver.png",
        "buttons": {
            "power": (525, 786, 44, 21),
            "av": (671, 786, 40, 21),
            "vol_down": (745, 786, 46, 21),
            "vol_up": (793, 786, 46, 21),
            "ch_down": (869, 786, 45, 21),
            "ch_up": (916, 786, 45, 21),
        },
        "funnel_chroma_limit": 24.0,
    },
    "2b": {
        "out": "2b_rosewood_brass.png",
        "buttons": {
            "power": (546, 808, 49, 17),
            "av": (597, 808, 37, 17),
            "vol_down": (636, 808, 46, 17),
            "vol_up": (684, 808, 46, 17),
            "ch_down": (732, 808, 45, 17),
            "ch_up": (779, 808, 45, 17),
        },
        "funnel_chroma_limit": 22.0,
    },
    "3a": {
        "out": "3a_stereo91_wings.png",
        "buttons": {
            "power": (513, 803, 38, 14),
            "av": (564, 803, 33, 14),
            "vol_down": (610, 803, 35, 14),
            "vol_up": (647, 803, 35, 14),
            "ch_down": (690, 803, 30, 14),
            "ch_up": (722, 803, 30, 14),
        },
        "funnel_chroma_limit": 30.0,
    },
    "3b": {
        "out": "3b_anthracite_visor.png",
        "buttons": {
            "power": (455, 812, 43, 17),
            "av": (514, 812, 33, 17),
            "vol_down": (557, 812, 41, 17),
            "vol_up": (600, 812, 41, 17),
            "ch_down": (644, 812, 41, 17),
            "ch_up": (687, 812, 41, 17),
        },
        "funnel_chroma_limit": 30.0,
    },
}


def crt_tube_sdf_px(win_x: float, win_y: float) -> float:
    hx = SCREEN_W * 0.5
    hy = SCREEN_H * 0.5
    nx = ((win_x - SCREEN_X) / SCREEN_W) * 2.0 - 1.0
    ny = ((win_y - SCREEN_Y) / SCREEN_H) * 2.0 - 1.0
    r2 = nx * nx + ny * ny
    denom = 1.0 + TUBE_RADIAL_BULGE
    u = nx * (1.0 + TUBE_BOW_X * ny * ny + TUBE_RADIAL_BULGE * r2) / denom
    v = ny * (1.0 + TUBE_BOW_Y * nx * nx + TUBE_RADIAL_BULGE * r2) / denom
    px = u * hx
    py = v * hy
    r_px = TUBE_CORNER_R_UV * hy
    qx = abs(px) - (hx - r_px)
    qy = abs(py) - (hy - r_px)
    return math.hypot(max(qx, 0.0), max(qy, 0.0)) + min(max(qx, qy), 0.0) - r_px


def target_radius_for_angle(theta: float) -> float:
    dx = math.cos(theta)
    dy = math.sin(theta)
    lo, hi = 200.0, 620.0
    for _ in range(24):
        mid = (lo + hi) * 0.5
        if crt_tube_sdf_px(SCREEN_CX + dx * mid, SCREEN_CY + dy * mid) <= 0.0:
            lo = mid
        else:
            hi = mid
    return (lo + hi) * 0.5


def luma(rgb: tuple[int, int, int]) -> float:
    return 0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2]


def detect_cabinet_bounds(im: Image.Image) -> tuple[int, int, int, int]:
    px = im.load()
    bg = px[4, 4]

    def bg_diff(p: tuple[int, int, int]) -> int:
        return abs(p[0] - bg[0]) + abs(p[1] - bg[1]) + abs(p[2] - bg[2])

    xs = [x for x in range(WIN_W) if bg_diff(px[x, 400]) > 22]
    x0, x1 = xs[0], xs[-1]
    y0 = next(y for y in range(WIN_H) if bg_diff(px[WIN_W // 2, y]) > 22)
    # Bottom edge of main cabinet chassis (ignoring faint studio shadow below)
    y1 = max(y for y in range(800, WIN_H) if bg_diff(px[x0 + 48, y]) > 28)
    return x0, y0, x1, y1


def normalize_backdrop(im: Image.Image, cab_bounds: tuple[int, int, int, int]) -> None:
    x0, y0, x1, y1 = cab_bounds
    px = im.load()
    bg_ref = px[3, 3]
    for y in range(WIN_H):
        for x in range(WIN_W):
            inside_box = (x0 - 2 <= x <= x1 + 2) and (y0 - 2 <= y <= y1 + 2)
            if inside_box:
                continue
            r, g, b = px[x, y]
            # Keep dark bottom drop shadow strictly under the cabinet footprint
            if y > y1 + 2 and (x0 - 12 <= x <= x1 + 12):
                # Shift smoothly toward target backdrop while keeping shadow contrast
                dr = r - bg_ref[0]
                dg = g - bg_ref[1]
                db = b - bg_ref[2]
                if dr < 4 and dg < 4 and db < 4:
                    nr = max(0, min(255, BACKDROP_RGB[0] + dr))
                    ng = max(0, min(255, BACKDROP_RGB[1] + dg))
                    nb = max(0, min(255, BACKDROP_RGB[2] + db))
                    px[x, y] = (nr, ng, nb)
                    continue
            diff = abs(r - bg_ref[0]) + abs(g - bg_ref[1]) + abs(b - bg_ref[2])
            if diff <= 26:
                t = max(0.0, min(1.0, (diff - 10.0) / 16.0))
                px[x, y] = (
                    int(round(BACKDROP_RGB[0] * (1.0 - t) + r * t)),
                    int(round(BACKDROP_RGB[1] * (1.0 - t) + g * t)),
                    int(round(BACKDROP_RGB[2] * (1.0 - t) + b * t)),
                )


def calibrate_emerald_led(im: Image.Image) -> tuple[int, int]:
    px = im.load()
    pts: list[tuple[int, int, float]] = []
    for y in range(740, 865):
        for x in range(180, 940):
            r, g, b = px[x, y]
            greenness = g - max(r, b)
            if g >= 135 and greenness >= 35:
                pts.append((x, y, float(greenness)))
    if not pts:
        raise RuntimeError("failed to locate emerald power LED on baked cabinet")
    w_sum = sum(p[2] for p in pts)
    cx = int(round(sum(p[0] * p[2] for p in pts) / w_sum))
    cy = int(round(sum(p[1] * p[2] for p in pts) / w_sum))

    # Reinforce saturated emerald core at (cx, cy) with glint offset at (cx-1, cy-1)
    # so standby-wake assertions (G > R + 60) always hold cleanly.
    for dy in range(-2, 3):
        for dx in range(-2, 3):
            dist = math.hypot(dx, dy)
            if dist > 2.3:
                continue
            r, g, b = px[cx + dx, cy + dy]
            if dx == -1 and dy == -1:
                px[cx + dx, cy + dy] = (max(r, 175), max(g, 250), max(b, 195))
            elif dist <= 1.2:
                px[cx + dx, cy + dy] = (min(r, 64), max(g, 232), min(b, 108))
            else:
                px[cx + dx, cy + dy] = (
                    min(r, 72),
                    max(g, int(round(195 - dist * 16))),
                    min(b, 118),
                )
    return cx, cy


def bake_one(tag: str, src_path: Path, dst_path: Path) -> tuple[Image.Image, tuple[int, int]]:
    src = Image.open(src_path).convert("RGB")
    scale = WIN_H / src.height  # exact isotropic 880 / 864
    scaled_w = int(round(src.width * scale))
    base_full = src.resize((scaled_w, WIN_H), Image.Resampling.BICUBIC)
    x_off = (scaled_w - WIN_W) // 2
    base = base_full.crop((x_off, 0, x_off + WIN_W, WIN_H))

    # Pure isotropic 880/864 scaling keeps all four 3D funnel walls, diagonal corner
    # creases, circular RCA jacks, and speaker grilles distortion-free because the
    # source renders were generated directly from OxideNES's mapped CRT aperture guide.
    src_bytes = base.tobytes()
    out = Image.new("RGB", (WIN_W, WIN_H), (0, 0, 0))
    out_px = out.load()
    chroma_lim = CABINET_SPECS[tag]["funnel_chroma_limit"]

    for y in range(WIN_H):
        win_y = y + 0.5
        for x in range(WIN_W):
            win_x = x + 0.5
            tube_d = crt_tube_sdf_px(win_x, win_y)

            if tube_d < -2.0:
                out_px[x, y] = (0, 0, 0)
                continue

            off = (y * WIN_W + x) * 3
            rgb = (src_bytes[off], src_bytes[off + 1], src_bytes[off + 2])

            # Neutralize stray non-neutral color cast inside the dark inner plastic funnel
            # while keeping luminance, diagonal creases, and outer trim colors intact.
            if 0.0 <= tube_d <= chroma_lim:
                r_c, g_c, b_c = rgb
                lum = luma(rgb)
                fade = 1.0 if tube_d <= chroma_lim - 8.0 else (chroma_lim - tube_d) / 8.0
                fade = max(0.0, min(1.0, fade))
                # Neutral slightly cool charcoal funnel tint (matches studio ABS)
                neutral = (lum * 0.96, lum * 1.00, lum * 1.04)
                rgb = (
                    max(0, min(255, int(round(r_c * (1.0 - 0.72 * fade) + neutral[0] * (0.72 * fade))))),
                    max(0, min(255, int(round(g_c * (1.0 - 0.72 * fade) + neutral[1] * (0.72 * fade))))),
                    max(0, min(255, int(round(b_c * (1.0 - 0.72 * fade) + neutral[2] * (0.72 * fade))))),
                )

            # Smooth anti-aliased dark rubber gasket rim across -2.0 <= tube_d <= +1.5
            if tube_d < -1.5:
                t = max(0.0, min(1.0, (tube_d + 2.0) / 0.5))
                rgb = (
                    int(round(GASKET_RGB[0] * t)),
                    int(round(GASKET_RGB[1] * t)),
                    int(round(GASKET_RGB[2] * t)),
                )
            elif tube_d <= 1.5:
                t = max(0.0, min(1.0, (tube_d - 0.0) / 1.5)) if tube_d > 0.0 else 0.0
                rgb = (
                    int(round(GASKET_RGB[0] * (1.0 - t) + rgb[0] * t)),
                    int(round(GASKET_RGB[1] * (1.0 - t) + rgb[1] * t)),
                    int(round(GASKET_RGB[2] * (1.0 - t) + rgb[2] * t)),
                )

            out_px[x, y] = rgb

    bounds = detect_cabinet_bounds(out)
    normalize_backdrop(out, bounds)
    led = calibrate_emerald_led(out)

    # Clear corner pixels check
    dst_path.parent.mkdir(parents=True, exist_ok=True)
    out.save(dst_path, format="PNG", compress_level=9, optimize=True)
    return out, led


def draw_audit_overlay(
    baked: list[tuple[str, Image.Image, tuple[int, int]]],
    audit_path: Path,
) -> None:
    cols, rows = 2, 3
    tw, th = WIN_W // 2, WIN_H // 2
    grid = Image.new("RGB", (cols * tw, rows * th), (20, 20, 24))
    draw_full = ImageDraw.Draw(grid)
    for idx, (tag, im, (lx, ly)) in enumerate(baked):
        copy = im.copy()
        d = ImageDraw.Draw(copy)
        # Draw CRT seam dots
        for i in range(0, 360, 2):
            th_rad = math.radians(i)
            r = target_radius_for_angle(th_rad)
            x = int(round(SCREEN_CX + math.cos(th_rad) * r))
            y = int(round(SCREEN_CY + math.sin(th_rad) * r))
            d.rectangle([x - 1, y - 1, x + 1, y + 1], fill=(0, 255, 255))
        # Draw button hitboxes
        for name, (bx, by, bw, bh) in CABINET_SPECS[tag]["buttons"].items():
            color = (255, 90, 90) if name == "power" else (255, 220, 60)
            d.rectangle([bx, by, bx + bw - 1, by + bh - 1], outline=color, width=2)
        # Draw LED restore rect (25x25)
        d.rectangle([lx - 12, ly - 12, lx + 12, ly + 12], outline=(60, 255, 110), width=2)
        thumb = copy.resize((tw, th), Image.Resampling.LANCZOS)
        gx = (idx % cols) * tw
        gy = (idx // cols) * th
        grid.paste(thumb, (gx, gy))
        draw_full.text((gx + 10, gy + 10), f"{tag.upper()}  LED=({lx},{ly})", fill=(255, 255, 0))
    audit_path.parent.mkdir(parents=True, exist_ok=True)
    grid.save(audit_path, format="PNG")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--src-1a", required=True, type=Path)
    parser.add_argument("--src-1b", required=True, type=Path)
    parser.add_argument("--src-2a", required=True, type=Path)
    parser.add_argument("--src-2b", required=True, type=Path)
    parser.add_argument("--src-3a", required=True, type=Path)
    parser.add_argument("--src-3b", required=True, type=Path)
    parser.add_argument("--out-dir", required=True, type=Path)
    parser.add_argument("--audit-grid", type=Path, default=None)
    args = parser.parse_args()

    sources = {
        "1a": args.src_1a,
        "1b": args.src_1b,
        "2a": args.src_2a,
        "2b": args.src_2b,
        "3a": args.src_3a,
        "3b": args.src_3b,
    }
    baked = []
    total_bytes = 0
    for tag in ("1a", "1b", "2a", "2b", "3a", "3b"):
        dst = args.out_dir / CABINET_SPECS[tag]["out"]
        im, led = bake_one(tag, sources[tag], dst)
        size = dst.stat().st_size
        total_bytes += size
        led_px = im.getpixel(led)
        corner_px = im.getpixel((2, 2))
        print(
            f"{tag}: {dst.name} {size/1024:.1f} KB | led={led} rgb={led_px} | corner={corner_px}"
        )
        baked.append((tag, im, led))

    print(f"Total embedded PNG size: {total_bytes/1024/1024:.2f} MB ({total_bytes} bytes)")

    if args.audit_grid is not None:
        draw_audit_overlay(baked, args.audit_grid)
        print(f"Wrote audit grid: {args.audit_grid}")


if __name__ == "__main__":
    main()
