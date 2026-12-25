#!/usr/bin/env python3
"""Assemble, verify, zip, and optionally DMG-package the native macOS OxideNES.app bundle."""

from __future__ import annotations

import argparse
import math
import os
import plistlib
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import zipfile
import zlib
from pathlib import Path


REPO_ROOT = Path(__file__).resolve().parent.parent
INFO_PLIST_TEMPLATE = REPO_ROOT / "macos" / "Info.plist.in"
PNG_MAGIC = b"\x89PNG\r\n\x1a\n"
ICNS_SPECS = [
    (16, b"icp4"),
    (32, b"icp5"),
    (64, b"icp6"),
    (128, b"ic07"),
    (256, b"ic08"),
    (512, b"ic09"),
    (1024, b"ic10"),
]


def read_cargo_version(cargo_toml: Path) -> str:
    text = cargo_toml.read_text(encoding="utf-8")
    m = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    if not m:
        raise RuntimeError(f"Could not locate package version in {cargo_toml}")
    return m.group(1)


def _png_chunk(tag: bytes, payload: bytes) -> bytes:
    crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
    return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)


def _sample_icon_rgba(px: float, py: float, size: int) -> tuple[float, float, float, float]:
    aa = 1.0 / max(1.0, float(size))
    aa_edge = 0.75 * aa

    # Quick transparent margin early-out before computing full SDFs
    adx = abs(px - 0.5)
    ady_sh = abs(py - 0.518)
    if adx > 0.475 or ady_sh > 0.475:
        return (0.0, 0.0, 0.0, 0.0)

    # Rounded-rect SDF helpers inlined
    qx = adx - 0.230
    qy = abs(py - 0.49) - 0.230
    ox = qx if qx > 0.0 else 0.0
    oy = qy if qy > 0.0 else 0.0
    mx = qx if qx > qy else qy
    if mx > 0.0:
        mx = 0.0
    sd_body = (ox * ox + oy * oy) ** 0.5 + mx - 0.185

    sqx = adx - 0.225
    sqy = ady_sh - 0.225
    sox = sqx if sqx > 0.0 else 0.0
    soy = sqy if sqy > 0.0 else 0.0
    smx = sqx if sqx > sqy else sqy
    if smx > 0.0:
        smx = 0.0
    sd_shadow = (sox * sox + soy * soy) ** 0.5 + smx - 0.185

    shadow_a = 0.0
    if sd_shadow < 0.055:
        t = (0.055 - sd_shadow) / 0.075
        if t >= 1.0:
            shadow_a = 0.44
        elif t > 0.0:
            s = t * t * (3.0 - 2.0 * t)
            shadow_a = 0.44 * s * s

    if sd_body >= aa_edge:
        return (6.0, 8.0, 14.0, shadow_a)
    if sd_body <= -aa_edge:
        body_cov = 1.0
    else:
        bt = (aa_edge - sd_body) / (2.0 * aa_edge)
        body_cov = bt * bt * (3.0 - 2.0 * bt)

    # 2. 3D sculpted graphite-to-obsidian metallic CRT chassis
    ty = (py - 0.075) / 0.83
    if ty < 0.0:
        ty = 0.0
    elif ty > 1.0:
        ty = 1.0
    ty_p = ty ** 0.85
    cx_norm = (px - 0.5) / 0.415
    cyl_sheen = 1.0 - min(1.0, cx_norm * cx_norm)
    sheen_mod = cyl_sheen * (1.0 - 0.45 * ty)

    inv_typ = 1.0 - ty_p
    cr = 68.0 * inv_typ + 22.0 * ty_p + 10.0 * sheen_mod
    cg = 75.0 * inv_typ + 25.0 * ty_p + 12.0 * sheen_mod
    cb = 92.0 * inv_typ + 34.0 * ty_p + 16.0 * sheen_mod

    # Dark gunmetal outer edge + top-lit warm silver-blue specular rim
    if sd_body > -0.022:
        et = (sd_body + 0.022) / 0.020
        if et >= 1.0:
            k = 0.72
        elif et <= 0.0:
            k = 0.0
        else:
            k = et * et * (3.0 - 2.0 * et) * 0.72
        ik = 1.0 - k
        cr = cr * ik + 12.0 * k
        cg = cg * ik + 14.0 * k
        cb = cb * ik + 20.0 * k
    if py < 0.49 and -0.024 < sd_body < -0.004:
        rim_arch = (0.49 - py) / 0.415
        rt = (sd_body + 0.024) / 0.020
        if 0.0 < rt < 1.0:
            rt = rt * rt * (3.0 - 2.0 * rt)
            k = 0.70 * rim_arch * math.sin(rt * math.pi)
            ik = 1.0 - k
            cr = cr * ik + 138.0 * k
            cg = cg * ik + 152.0 * k
            cb = cb * ik + 180.0 * k

    # 3. Barrel-curved CRT screen aperture centered at (0.50, 0.445)
    ux = (px - 0.50) / 0.315
    if ux < -1.5:
        ux = -1.5
    elif ux > 1.5:
        ux = 1.5
    uy = (py - 0.445) / 0.245
    if uy < -1.5:
        uy = -1.5
    elif uy > 1.5:
        uy = 1.5
    if -1.3 <= ux <= 1.3 and -1.3 <= uy <= 1.3:
        hw_eff = 0.315 * (1.0 - 0.045 * uy * uy)
        hh_eff = 0.245 * (1.0 - 0.035 * ux * ux)
        scx = abs(px - 0.50) - (hw_eff - 0.055)
        scy = abs(py - 0.445) - (hh_eff - 0.055)
        sox = scx if scx > 0.0 else 0.0
        soy = scy if scy > 0.0 else 0.0
        smx = scx if scx > scy else scy
        if smx > 0.0:
            smx = 0.0
        sd_scr = (sox * sox + soy * soy) ** 0.5 + smx - 0.055

        # Recessed bezel lip + bottom catch-light
        if -0.002 <= sd_scr < 0.026:
            bt = (0.026 - sd_scr) / 0.008
            if bt >= 1.0:
                bezel_cov = 1.0
            elif bt <= 0.0:
                bezel_cov = 0.0
            else:
                bezel_cov = bt * bt * (3.0 - 2.0 * bt)
            lr, lg, lb = 12.0, 14.0, 20.0
            if py > 0.46 and 0.013 <= sd_scr <= 0.026:
                p_t = (py - 0.46) / 0.22
                if p_t > 1.0:
                    p_t = 1.0
                s_t = (sd_scr - 0.013) / 0.013
                if 0.0 < s_t < 1.0:
                    p_s = p_t * p_t * (3.0 - 2.0 * p_t)
                    s_s = s_t * s_t * (3.0 - 2.0 * s_t)
                    ck = 0.85 * p_s * math.sin(s_s * math.pi)
                    ick = 1.0 - ck
                    lr = lr * ick + 58.0 * ck
                    lg = lg * ick + 66.0 * ck
                    lb = lb * ick + 84.0 * ck
            ibc = 1.0 - bezel_cov
            cr = cr * ibc + lr * bezel_cov
            cg = cg * ibc + lg * bezel_cov
            cb = cb * ibc + lb * bezel_cov

        if sd_scr < aa_edge:
            if sd_scr <= -aa_edge:
                scr_cov = 1.0
            else:
                st = (aa_edge - sd_scr) / (2.0 * aa_edge)
                scr_cov = st * st * (3.0 - 2.0 * st)
            rad = (ux * ux + uy * uy) ** 0.5
            bloom = 0.0 if rad >= 1.282 else (1.0 - rad * 0.78) ** 1.35
            ibloom = 1.0 - bloom
            sr = 10.0 * ibloom + 32.0 * bloom
            sg = 22.0 * ibloom + 128.0 * bloom
            sb = 40.0 * ibloom + 168.0 * bloom

            # Subtle CRT scanlines scaled cleanly for every icon resolution
            scan_period = max(2, size // 28)
            if ((int(py * size) // max(1, scan_period // 2)) & 1) == 1:
                sr *= 0.86
                sg *= 0.88
                sb *= 0.90

            # Soft phosphor halo glow behind emblem
            if 0.20 <= px <= 0.80 and 0.20 <= py <= 0.69:
                cd_x = (px - 0.50) / 0.22
                cd_y = (py - 0.305) / 0.075
                crest_d2 = cd_x * cd_x + cd_y * cd_y
                if crest_d2 < 1.0:
                    w = 0.16 * (1.0 - crest_d2 ** 0.5) ** 2
                    iw = 1.0 - w
                    sr = sr * iw + 255.0 * w
                    sg = sg * iw + 198.0 * w
                    sb = sb * iw + 72.0 * w
                dd_x = (px - 0.352) / 0.14
                dd_y = (py - 0.49) / 0.13
                dpad_d2 = dd_x * dd_x + dd_y * dd_y
                if dpad_d2 < 1.0:
                    w = 0.14 * (1.0 - dpad_d2 ** 0.5) ** 2
                    iw = 1.0 - w
                    sr = sr * iw + 140.0 * w
                    sg = sg * iw + 225.0 * w
                    sb = sb * iw + 255.0 * w
                bd_x = (px - 0.64) / 0.15
                bd_y = (py - 0.47) / 0.13
                btn_d2 = bd_x * bd_x + bd_y * bd_y
                if btn_d2 < 1.0:
                    w = 0.14 * (1.0 - btn_d2 ** 0.5) ** 2
                    iw = 1.0 - w
                    sr = sr * iw + 255.0 * w
                    sg = sg * iw + 110.0 * w
                    sb = sb * iw + 130.0 * w

            # Crisp Retro Pixel-Art Emblem on square-cell 16x11 Virtual Screen Grid (cell = 0.032)
            if 0.244 <= px < 0.756 and 0.264 <= py < 0.616:
                gx_f = (px - 0.244) / 0.032
                gy_f = (py - 0.264) / 0.032
                gx = int(gx_f)
                gy = int(gy_f)

                # Top horizon crest
                if gy == 1:
                    if gx == 3 or gx == 12:
                        sr, sg, sb = 92.0, 225.0, 230.0
                    elif 6 <= gx <= 9:
                        if gy_f - gy < 0.55:
                            sr, sg, sb = 255.0, 242.0, 178.0
                        else:
                            sr, sg, sb = 255.0, 210.0, 76.0
                    elif 4 <= gx <= 11:
                        sr, sg, sb = 255.0, 210.0, 76.0
                # 5x5 D-Pad cross on the left (clean seamless sculptural shading)
                elif (gx == 4 and 4 <= gy <= 8) or (gy == 6 and 2 <= gx <= 6):
                    if gx == 4 and gy == 6:
                        sr, sg, sb = 104.0, 117.0, 140.0
                    elif gy == 4 or gx == 2 or (gy == 5 and gx == 4) or (gy == 6 and gx == 3):
                        sr, sg, sb = 240.0, 244.0, 252.0
                    else:
                        sr, sg, sb = 184.0, 196.0, 216.0
                # Coral-Crimson B button (exact 2x2 square at gx in 9..10, gy in 6..7)
                elif (gx == 9 or gx == 10) and (gy == 6 or gy == 7):
                    if gx == 9 and gy == 6:
                        sr, sg, sb = 255.0, 166.0, 184.0
                    elif gx == 10 and gy == 7:
                        sr, sg, sb = 214.0, 44.0, 80.0
                    else:
                        sr, sg, sb = 255.0, 71.0, 105.0
                # Oxide Gold A button (exact 2x2 square at gx in 12..13, gy in 4..5)
                elif (gx == 12 or gx == 13) and (gy == 4 or gy == 5):
                    if gx == 12 and gy == 4:
                        sr, sg, sb = 255.0, 236.0, 158.0
                    elif gx == 13 and gy == 5:
                        sr, sg, sb = 224.0, 148.0, 24.0
                    else:
                        sr, sg, sb = 255.0, 184.0, 46.0

            # Curved upper-left diagonal glass reflection sheen
            gloss_axis = (px - 0.22) * 0.72 + (py - 0.22) * 0.98
            if 0.0 <= gloss_axis <= 0.28 and py < 0.56:
                gt = (0.56 - py) / 0.32
                if gt > 1.0:
                    gt = 1.0
                sheen = (1.0 - gloss_axis / 0.28) ** 2 * (gt * gt * (3.0 - 2.0 * gt)) * 0.18
                ish = 1.0 - sheen
                sr = sr * ish + 232.0 * sheen
                sg = sg * ish + 246.0 * sheen
                sb = sb * ish + 255.0 * sheen

            isc = 1.0 - scr_cov
            cr = cr * isc + sr * scr_cov
            cg = cg * isc + sg * scr_cov
            cb = cb * isc + sb * scr_cov

    # 4. Lower Control Deck (ny in [0.76, 0.85]): 3 speaker grilles, 2 CH pills, Emerald Power LED
    if 0.75 <= py <= 0.86:
        if 0.175 <= px <= 0.405:
            sx_o = max(0.0, abs(px - 0.29) - 0.094)
            for slot_y in (0.774, 0.800, 0.826):
                sy_raw = abs(py - slot_y) - 0.001
                sy_o = sy_raw if sy_raw > 0.0 else 0.0
                sm = sx_o if sx_o > sy_raw else sy_raw
                if sm > 0.0:
                    sm = 0.0
                sd_slot = (sx_o * sx_o + sy_o * sy_o) ** 0.5 + sm - 0.006
                if sd_slot < 0.003:
                    slt = (aa_edge - sd_slot) / (2.0 * aa_edge)
                    if slt >= 1.0:
                        sc = 0.92
                    elif slt <= 0.0:
                        sc = 0.0
                    else:
                        sc = slt * slt * (3.0 - 2.0 * slt) * 0.92
                    isc = 1.0 - sc
                    cr = cr * isc + 10.0 * sc
                    cg = cg * isc + 12.0 * sc
                    cb = cb * isc + 18.0 * sc
                elif 0.003 <= sd_slot < 0.009 and py > slot_y:
                    cr = cr * 0.65 + 76.0 * 0.35
                    cg = cg * 0.65 + 84.0 * 0.35
                    cb = cb * 0.65 + 102.0 * 0.35

        if 0.48 <= px <= 0.67:
            for pill_cx in (0.525, 0.625):
                px_raw = abs(px - pill_cx) - 0.020
                py_raw = abs(py - 0.800) - 0.002
                pox = px_raw if px_raw > 0.0 else 0.0
                poy = py_raw if py_raw > 0.0 else 0.0
                pm = px_raw if px_raw > py_raw else py_raw
                if pm > 0.0:
                    pm = 0.0
                sd_pill = (pox * pox + poy * poy) ** 0.5 + pm - 0.015
                if sd_pill < 0.003:
                    pt = (aa_edge - sd_pill) / (2.0 * aa_edge)
                    if pt >= 1.0:
                        pc = 1.0
                    elif pt <= 0.0:
                        pc = 0.0
                    else:
                        pc = pt * pt * (3.0 - 2.0 * pt)
                    pr, pg, pb = (74.0, 82.0, 100.0) if py < 0.800 else (44.0, 50.0, 64.0)
                    ipc = 1.0 - pc
                    cr = cr * ipc + pr * pc
                    cg = cg * ipc + pg * pc
                    cb = cb * ipc + pb * pc

    # Glowing Emerald Power LED at (0.785, 0.800) with radial bezel halo
    if 0.71 <= px <= 0.86 and 0.72 <= py <= 0.88:
        ldx = px - 0.785
        ldy = py - 0.800
        led_dist = (ldx * ldx + ldy * ldy) ** 0.5
        if led_dist < 0.072:
            halo = 0.36 * (1.0 - led_dist / 0.072) ** 2.2
            iha = 1.0 - halo
            cr = cr * iha + 46.0 * halo
            cg = cg * iha + 232.0 * halo
            cb = cb * iha + 104.0 * halo
            if led_dist < 0.025:
                lt = (0.025 - led_dist) / 0.006
                led_cov = 1.0 if lt >= 1.0 else lt * lt * (3.0 - 2.0 * lt)
                spx = px - 0.778
                spy = py - 0.793
                spec = (spx * spx + spy * spy) ** 0.5
                sp = max(0.0, 1.0 - spec / 0.014)
                isp = 1.0 - sp
                lr = 50.0 * isp + 216.0 * sp
                lg = 242.0 * isp + 255.0 * sp
                lb = 106.0 * isp + 228.0 * sp
                ilc = 1.0 - led_cov
                cr = cr * ilc + lr * led_cov
                cg = cg * ilc + lg * led_cov
                cb = cb * ilc + lb * led_cov

    if body_cov >= 0.999 or shadow_a <= 0.0:
        return (cr, cg, cb, body_cov)

    out_a = body_cov + shadow_a * (1.0 - body_cov)
    if out_a <= 0.0:
        return (0.0, 0.0, 0.0, 0.0)
    inv_a = 1.0 / out_a
    sh_factor = shadow_a * (1.0 - body_cov)
    return (
        (cr * body_cov + 6.0 * sh_factor) * inv_a,
        (cg * body_cov + 8.0 * sh_factor) * inv_a,
        (cb * body_cov + 14.0 * sh_factor) * inv_a,
        out_a,
    )


def _render_icon_pixel(x: int, y: int, size: int) -> tuple[int, int, int, int]:
    if size <= 64:
        acc_r = acc_g = acc_b = acc_a = 0.0
        for sy in (0.25, 0.75):
            py = (y + sy) / size
            for sx in (0.25, 0.75):
                px = (x + sx) / size
                r, g, b, a = _sample_icon_rgba(px, py, size)
                acc_r += r * a
                acc_g += g * a
                acc_b += b * a
                acc_a += a
        out_a = acc_a * 0.25
        if out_a <= 0.001:
            return (0, 0, 0, 0)
        inv = 1.0 / acc_a
        return (
            max(0, min(255, int(acc_r * inv + 0.5))),
            max(0, min(255, int(acc_g * inv + 0.5))),
            max(0, min(255, int(acc_b * inv + 0.5))),
            max(0, min(255, int(out_a * 255.0 + 0.5))),
        )

    px = (x + 0.5) / size
    py = (y + 0.5) / size
    r, g, b, a = _sample_icon_rgba(px, py, size)
    return (
        max(0, min(255, int(r + 0.5))),
        max(0, min(255, int(g + 0.5))),
        max(0, min(255, int(b + 0.5))),
        max(0, min(255, int(a * 255.0 + 0.5))),
    )


def _render_rgba_grid(size: int) -> bytearray:
    buf = bytearray(size * size * 4)
    render = _render_icon_pixel
    pos = 0
    for y in range(size):
        for x in range(size):
            r, g, b, a = render(x, y, size)
            buf[pos] = r
            buf[pos + 1] = g
            buf[pos + 2] = b
            buf[pos + 3] = a
            pos += 4
    return buf


def _upscale_2x_rgba(src: bytearray, src_size: int) -> bytearray:
    dst_size = src_size * 2
    src_stride = src_size * 4
    dst_stride = dst_size * 4
    dst = bytearray(dst_size * dst_stride)
    row_buf = bytearray(dst_stride)
    for y in range(src_size):
        src_row = src[y * src_stride : (y + 1) * src_stride]
        for ch in range(4):
            chan = src_row[ch::4]
            row_buf[ch::8] = chan
            row_buf[ch + 4 :: 8] = chan
        dst_y = (y * 2) * dst_stride
        dst[dst_y : dst_y + dst_stride] = row_buf
        dst[dst_y + dst_stride : dst_y + 2 * dst_stride] = row_buf
    return dst


def _encode_png_from_rgba(size: int, rgba: bytearray) -> bytes:
    row_bytes = size * 4
    rows = bytearray((row_bytes + 1) * size)
    for y in range(size):
        src_off = y * row_bytes
        dst_off = y * (row_bytes + 1)
        rows[dst_off] = 0
        rows[dst_off + 1 : dst_off + 1 + row_bytes] = rgba[src_off : src_off + row_bytes]
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(rows), level=4)
    return (
        PNG_MAGIC
        + _png_chunk(b"IHDR", ihdr)
        + _png_chunk(b"IDAT", idat)
        + _png_chunk(b"IEND", b"")
    )


def encode_icon_png(size: int) -> bytes:
    if size == 1024:
        return _encode_png_from_rgba(1024, _upscale_2x_rgba(_render_rgba_grid(512), 512))
    return _encode_png_from_rgba(size, _render_rgba_grid(size))


def build_icns_bytes() -> bytes:
    chunks = []
    cached_512: bytearray | None = None
    for size, ostype in ICNS_SPECS:
        if size == 512:
            cached_512 = _render_rgba_grid(512)
            png = _encode_png_from_rgba(512, cached_512)
        elif size == 1024:
            if cached_512 is None:
                cached_512 = _render_rgba_grid(512)
            png = _encode_png_from_rgba(1024, _upscale_2x_rgba(cached_512, 512))
        else:
            png = _encode_png_from_rgba(size, _render_rgba_grid(size))
        chunks.append(ostype + struct.pack(">I", 8 + len(png)) + png)
    body = b"".join(chunks)
    return b"icns" + struct.pack(">I", 8 + len(body)) + body


def create_deterministic_app_zip(app_dir: Path, zip_path: Path) -> None:
    root_parent = app_dir.parent
    files = []
    for base, dirs, filenames in os.walk(app_dir):
        dirs.sort()
        for name in sorted(filenames):
            files.append(Path(base) / name)

    with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for file_path in files:
            rel = file_path.relative_to(root_parent).as_posix()
            data = file_path.read_bytes()
            zi = zipfile.ZipInfo(rel, date_time=(2026, 1, 1, 0, 0, 0))
            st_mode = file_path.stat().st_mode & 0o777
            if rel == "OxideNES.app/Contents/MacOS/oxidenes":
                st_mode |= 0o755
            zi.external_attr = ((0o100000 | st_mode) & 0xFFFF) << 16
            zf.writestr(zi, data)


def verify_bundle(app_dir: Path, zip_path: Path, expected_version: str, source_binary: Path) -> None:
    plist_path = app_dir / "Contents" / "Info.plist"
    pkginfo_path = app_dir / "Contents" / "PkgInfo"
    exe_path = app_dir / "Contents" / "MacOS" / "oxidenes"
    icns_path = app_dir / "Contents" / "Resources" / "OxideNES.icns"

    for required in (plist_path, pkginfo_path, exe_path, icns_path):
        if not required.is_file():
            raise AssertionError(f"Missing bundle artifact: {required}")

    with plist_path.open("rb") as fh:
        plist = plistlib.load(fh)

    assert plist.get("CFBundleIdentifier") == "io.github.deaddeadbeef.oxidenes"
    assert plist.get("CFBundleExecutable") == "oxidenes"
    assert plist.get("CFBundleIconFile") == "OxideNES"
    assert plist.get("CFBundleShortVersionString") == expected_version
    assert plist.get("NSHighResolutionCapable") is True
    assert plist.get("LSApplicationCategoryType") == "public.app-category.games"
    assert plist.get("LSSupportsGameMode") is True
    assert plist.get("GCSupportsControllerUserInteraction") is True
    gc_profiles = plist.get("GCSupportedGameControllers") or []
    assert any(
        isinstance(entry, dict) and entry.get("ProfileName") == "ExtendedGamepad"
        for entry in gc_profiles
    ), f"Expected ExtendedGamepad in GCSupportedGameControllers, got {gc_profiles!r}"
    doc_types = plist.get("CFBundleDocumentTypes") or []
    exts = {ext.lower() for dt in doc_types for ext in dt.get("CFBundleTypeExtensions", [])}
    assert "nes" in exts, f"Expected .nes in CFBundleDocumentTypes, got {doc_types!r}"

    assert pkginfo_path.read_bytes() == b"APPL????"
    if sys.platform == "darwin":
        assert os.access(exe_path, os.X_OK), f"{exe_path} is not executable"
        assert exe_path.stat().st_size > 0
        subprocess.run(
            ["codesign", "--verify", "--deep", "--strict", str(app_dir)],
            check=True,
        )
    else:
        if os.name != "nt":
            assert os.access(exe_path, os.X_OK), f"{exe_path} is not executable"
        assert exe_path.read_bytes() == source_binary.read_bytes()

    icns_bytes = icns_path.read_bytes()
    assert icns_bytes[:4] == b"icns", "Invalid ICNS header"
    total_len = struct.unpack(">I", icns_bytes[4:8])[0]
    assert total_len == len(icns_bytes), f"ICNS length mismatch: {total_len} != {len(icns_bytes)}"

    offset = 8
    seen_types = []
    while offset < len(icns_bytes):
        chunk_type = icns_bytes[offset : offset + 4]
        chunk_len = struct.unpack(">I", icns_bytes[offset + 4 : offset + 8])[0]
        assert chunk_len > 16 and offset + chunk_len <= len(icns_bytes)
        payload = icns_bytes[offset + 8 : offset + chunk_len]
        assert payload.startswith(PNG_MAGIC), f"Chunk {chunk_type!r} missing PNG header"
        seen_types.append(chunk_type)
        offset += chunk_len
    assert seen_types == [t for _, t in ICNS_SPECS], f"Unexpected ICNS chunks: {seen_types!r}"

    if not zip_path.is_file():
        raise AssertionError(f"Missing zip archive: {zip_path}")
    with zipfile.ZipFile(zip_path, "r") as zf:
        info = zf.getinfo("OxideNES.app/Contents/MacOS/oxidenes")
        mode = (info.external_attr >> 16) & 0o777
        assert (mode & 0o100) != 0, f"Zipped binary missing +x permission: {oct(mode)}"


def assemble_bundle(
    binary: Path,
    output_dir: Path,
    version: str,
    arch: str,
    build_dmg: bool,
    verify: bool,
) -> tuple[Path, Path, Path | None]:
    if not binary.is_file():
        raise FileNotFoundError(f"Input binary not found: {binary}")
    if not INFO_PLIST_TEMPLATE.is_file():
        raise FileNotFoundError(f"Missing template: {INFO_PLIST_TEMPLATE}")

    output_dir.mkdir(parents=True, exist_ok=True)
    app_dir = output_dir / "OxideNES.app"
    if app_dir.exists():
        shutil.rmtree(app_dir)

    contents = app_dir / "Contents"
    macos_dir = contents / "MacOS"
    resources_dir = contents / "Resources"
    macos_dir.mkdir(parents=True, exist_ok=True)
    resources_dir.mkdir(parents=True, exist_ok=True)

    plist_text = INFO_PLIST_TEMPLATE.read_text(encoding="utf-8").replace("@VERSION@", version)
    (contents / "Info.plist").write_text(plist_text, encoding="utf-8")
    (contents / "PkgInfo").write_bytes(b"APPL????")

    target_bin = macos_dir / "oxidenes"
    shutil.copy2(binary, target_bin)
    target_bin.chmod(0o755)

    (resources_dir / "OxideNES.icns").write_bytes(build_icns_bytes())
    license_src = REPO_ROOT / "LICENSE"
    if license_src.is_file():
        shutil.copy2(license_src, resources_dir / "LICENSE")

    if sys.platform == "darwin":
        subprocess.run(
            ["codesign", "--force", "--deep", "--sign", "-", str(app_dir)],
            check=True,
        )

    zip_path = output_dir / f"OxideNES-macos-{arch}.app.zip"
    if zip_path.exists():
        zip_path.unlink()
    create_deterministic_app_zip(app_dir, zip_path)

    dmg_path: Path | None = None
    if build_dmg:
        if sys.platform != "darwin":
            raise RuntimeError("--build-dmg requires macOS (hdiutil)")
        dmg_path = output_dir / f"OxideNES-macos-{arch}.dmg"
        if dmg_path.exists():
            dmg_path.unlink()
        with tempfile.TemporaryDirectory(prefix="oxidenes-dmg-") as tmp:
            stage = Path(tmp) / "stage"
            stage.mkdir(parents=True, exist_ok=True)
            shutil.copytree(app_dir, stage / "OxideNES.app", symlinks=True)
            os.symlink("/Applications", stage / "Applications")
            for attempt in range(1, 4):
                try:
                    subprocess.run(
                        [
                            "hdiutil",
                            "create",
                            "-volname",
                            "OxideNES",
                            "-srcfolder",
                            str(stage),
                            "-ov",
                            "-format",
                            "UDZO",
                            str(dmg_path),
                        ],
                        check=True,
                    )
                    break
                except subprocess.CalledProcessError:
                    if dmg_path.exists():
                        dmg_path.unlink()
                    if attempt == 3:
                        raise
                    time.sleep(2)

    if verify:
        verify_bundle(app_dir, zip_path, version, binary)

    return app_dir, zip_path, dmg_path


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True, help="Path to built oxidenes binary")
    parser.add_argument("--output-dir", type=Path, required=True, help="Directory for .app/.zip/.dmg")
    parser.add_argument("--version", help="Override bundle version (defaults to Cargo.toml)")
    parser.add_argument("--arch", default="arm64", help="Architecture suffix (e.g. arm64, x64)")
    parser.add_argument("--build-dmg", action="store_true", help="Build .dmg image via hdiutil on macOS")
    parser.add_argument("--verify", action="store_true", help="Verify assembled bundle layout and contents")
    args = parser.parse_args()

    version = args.version or read_cargo_version(REPO_ROOT / "Cargo.toml")
    app_dir, zip_path, dmg_path = assemble_bundle(
        binary=args.binary,
        output_dir=args.output_dir,
        version=version,
        arch=args.arch,
        build_dmg=args.build_dmg,
        verify=args.verify,
    )
    print(f"Assembled bundle: {app_dir}")
    print(f"Assembled zip:    {zip_path}")
    if dmg_path:
        print(f"Assembled dmg:    {dmg_path}")


if __name__ == "__main__":
    main()
