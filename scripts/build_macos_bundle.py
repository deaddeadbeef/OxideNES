#!/usr/bin/env python3
"""Assemble, verify, zip, and optionally DMG-package the native macOS OxideNES.app bundle."""

from __future__ import annotations

import argparse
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


def _render_icon_pixel(x: int, y: int, size: int) -> tuple[int, int, int, int]:
    nx = (x + 0.5) / size
    ny = (y + 0.5) / size

    dx = abs(nx - 0.5)
    dy = abs(ny - 0.5)
    corner_r = 0.08
    if dx > 0.45 or dy > 0.45:
        return (0, 0, 0, 0)
    if dx > 0.45 - corner_r and dy > 0.45 - corner_r:
        cdx = dx - (0.45 - corner_r)
        cdy = dy - (0.45 - corner_r)
        if cdx * cdx + cdy * cdy > corner_r * corner_r:
            return (0, 0, 0, 0)

    # Outer bezel shadow highlight
    if dx > 0.435 or dy > 0.435:
        return (0x12, 0x14, 0x16, 0xFF)

    # Phosphor CRT screen aperture
    if 0.14 <= nx <= 0.86 and 0.14 <= ny <= 0.72:
        # Subtle inner screen rim
        if nx < 0.155 or nx > 0.845 or ny < 0.155 or ny > 0.705:
            return (0x0A, 0x1A, 0x22, 0xFF)
        # Oxide Gold top cartridge crest & pixel highlight
        if 0.24 <= nx <= 0.76 and 0.25 <= ny <= 0.35:
            return (0xF8, 0xC8, 0x38, 0xFF)
        # Retro pixel horizon stripe
        if 0.24 <= nx <= 0.62 and 0.45 <= ny <= 0.52:
            return (0x68, 0xD8, 0xF8, 0xFF)
        scanline = 1.0 if (y & 1) == 0 else 0.78
        r = int(0x10 * scanline)
        g = int(0x46 * scanline)
        b = int(0x5A * scanline)
        return (r, g, b, 0xFF)

    # Glowing power LED at bottom-right bezel
    ldx = nx - 0.78
    ldy = ny - 0.80
    if ldx * ldx + ldy * ldy <= 0.035 * 0.035:
        return (0x48, 0xE8, 0x50, 0xFF)

    # Cassette deck slot accent bottom-left
    if 0.18 <= nx <= 0.52 and 0.785 <= ny <= 0.815:
        return (0x40, 0x45, 0x4C, 0xFF)

    return (0x1E, 0x20, 0x24, 0xFF)


def encode_icon_png(size: int) -> bytes:
    rows = bytearray()
    for y in range(size):
        rows.append(0)  # Filter type 0 (None)
        for x in range(size):
            r, g, b, a = _render_icon_pixel(x, y, size)
            rows.extend((r, g, b, a))

    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(rows), level=6)
    return (
        PNG_MAGIC
        + _png_chunk(b"IHDR", ihdr)
        + _png_chunk(b"IDAT", idat)
        + _png_chunk(b"IEND", b"")
    )


def build_icns_bytes() -> bytes:
    chunks = []
    for size, ostype in ICNS_SPECS:
        png = encode_icon_png(size)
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
