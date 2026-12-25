#!/usr/bin/env python3
"""Assemble Windows CRT .ico, portable .zip, Scoop manifest, and Winget manifests."""

from __future__ import annotations

import argparse
import glob
import hashlib
import json
import struct
import sys
import zipfile
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
REPO_ROOT = SCRIPT_DIR.parent
sys.path.insert(0, str(SCRIPT_DIR))

from build_macos_bundle import _render_icon_pixel, read_cargo_version  # noqa: E402

ICO_SIZES = (16, 32, 48, 64, 256)
FIXED_ZIP_TIME = (2026, 1, 1, 0, 0, 0)


def _encode_ico_bmp_entry(size: int) -> bytes:
    pixel_bytes = size * size * 4
    and_row_bytes = ((size + 31) // 32) * 4
    and_bytes = and_row_bytes * size

    header = bytearray(40)
    struct.pack_into("<IiiHHII16s", header, 0, 40, size, size * 2, 1, 32, 0, pixel_bytes, b"\x00" * 16)

    pixels = bytearray(pixel_bytes)
    render = _render_icon_pixel
    pos = 0
    for y in range(size - 1, -1, -1):
        for x in range(size):
            r, g, b, a = render(x, y, size)
            pixels[pos] = b
            pixels[pos + 1] = g
            pixels[pos + 2] = r
            pixels[pos + 3] = a
            pos += 4

    return bytes(header) + bytes(pixels) + bytes(and_bytes)


def build_ico_bytes() -> bytes:
    images = [_encode_ico_bmp_entry(size) for size in ICO_SIZES]
    header_len = 6 + len(ICO_SIZES) * 16
    out = bytearray(struct.pack("<HHH", 0, 1, len(ICO_SIZES)))

    offset = header_len
    for size, img in zip(ICO_SIZES, images):
        dim = 0 if size >= 256 else size
        out.extend(struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(img), offset))
        offset += len(img)

    for img in images:
        out.extend(img)
    return bytes(out)


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        while chunk := fh.read(65536):
            h.update(chunk)
    return h.hexdigest()


def build_portable_zip(binary: Path, zip_path: Path, version: str) -> None:
    readme_txt = (
        f"OxideNES {version} (Windows x64 Portable)\r\n"
        "========================================\r\n\r\n"
        "Launch oxidenes.exe directly, or drag-and-drop a legally owned .nes or .zip\r\n"
        "cartridge onto the window.\r\n\r\n"
        "Quick Controls:\r\n"
        "  Pause / Resume      : Esc, Ctrl+P, or Right-Click  (Controller: Start+Select or Home)\r\n"
        "  Quick Save / Load   : R, F5, or Ctrl+S  (Pad: Tap R1; Load via Pause or F9)\r\n"
        "  VCR Rewind / FF     : Backspace / Tab  (Controller: Hold L2 or L1+R1 / Hold R2)\r\n"
        "  Eject to MetaOS     : Ctrl+E or hold Start+Select\r\n"
        "  Volume (-5 / +5)    : - / =  (TV Panel: VOL- / VOL+)\r\n"
        "  CRT Filter / Preset : F1 / Alt+F1  (TV Theme: Shift+F1)\r\n"
    ).encode("utf-8")

    files = [
        ("LICENSE", (REPO_ROOT / "LICENSE").read_bytes(), 0o644),
        ("README.txt", readme_txt, 0o644),
        ("oxidenes.exe", binary.read_bytes(), 0o755),
    ]
    if zip_path.exists():
        zip_path.unlink()
    with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for arcname, data, mode in files:
            zi = zipfile.ZipInfo(arcname, date_time=FIXED_ZIP_TIME)
            zi.external_attr = ((0o100000 | mode) & 0xFFFF) << 16
            zf.writestr(zi, data)


def build_scoop_manifest(version: str, arch: str, zip_name: str, zip_sha256: str) -> str:
    manifest = {
        "version": version,
        "description": "Cycle-accurate NES-compatible emulator with 1990s CRT simulation",
        "homepage": "https://github.com/deaddeadbeef/OxideNES",
        "license": "GPL-3.0-or-later",
        "architecture": {
            "64bit": {
                "url": f"https://github.com/deaddeadbeef/OxideNES/releases/download/v{version}/{zip_name}",
                "hash": zip_sha256,
            }
        },
        "bin": "oxidenes.exe",
        "shortcuts": [["oxidenes.exe", "OxideNES"]],
        "checkver": "github",
        "autoupdate": {
            "architecture": {
                "64bit": {
                    "url": f"https://github.com/deaddeadbeef/OxideNES/releases/download/v$version/OxideNES-windows-{arch}.zip"
                }
            }
        },
    }
    return json.dumps(manifest, indent=2) + "\n"


def emit_winget_manifests(winget_dir: Path, version: str, msi_path: Path) -> list[Path]:
    pkg_id = "deaddeadbeef.OxideNES"
    manifest_dir = winget_dir / "manifests" / "d" / "deaddeadbeef" / "OxideNES" / version
    manifest_dir.mkdir(parents=True, exist_ok=True)

    msi_sha256 = sha256_file(msi_path).upper()
    msi_url = f"https://github.com/deaddeadbeef/OxideNES/releases/download/v{version}/{msi_path.name}"

    version_yaml = (
        "# yaml-language-server: $schema=https://aka.ms/winget-manifest.version.1.6.0.schema.json\n"
        f"PackageIdentifier: {pkg_id}\n"
        f"PackageVersion: {version}\n"
        "DefaultLocale: en-US\n"
        "ManifestType: version\n"
        "ManifestVersion: 1.6.0\n"
    )
    installer_yaml = (
        "# yaml-language-server: $schema=https://aka.ms/winget-manifest.installer.1.6.0.schema.json\n"
        f"PackageIdentifier: {pkg_id}\n"
        f"PackageVersion: {version}\n"
        "Platform:\n"
        "  - Windows.Desktop\n"
        "MinimumOSVersion: 10.0.17763.0\n"
        "InstallerType: wix\n"
        "Scope: machine\n"
        "InstallModes:\n"
        "  - interactive\n"
        "  - silent\n"
        "  - silentWithProgress\n"
        "UpgradeBehavior: install\n"
        "Commands:\n"
        "  - oxidenes\n"
        "FileExtensions:\n"
        "  - nes\n"
        "  - zip\n"
        "Installers:\n"
        "  - Architecture: x64\n"
        f"    InstallerUrl: {msi_url}\n"
        f"    InstallerSha256: {msi_sha256}\n"
        "ManifestType: installer\n"
        "ManifestVersion: 1.6.0\n"
    )
    locale_yaml = (
        "# yaml-language-server: $schema=https://aka.ms/winget-manifest.defaultLocale.1.6.0.schema.json\n"
        f"PackageIdentifier: {pkg_id}\n"
        f"PackageVersion: {version}\n"
        "PackageLocale: en-US\n"
        "Publisher: OxideNES Contributors\n"
        "PublisherUrl: https://github.com/deaddeadbeef/OxideNES\n"
        "PublisherSupportUrl: https://github.com/deaddeadbeef/OxideNES/issues\n"
        "PackageName: OxideNES\n"
        "PackageUrl: https://github.com/deaddeadbeef/OxideNES\n"
        "License: GPL-3.0-or-later\n"
        "LicenseUrl: https://github.com/deaddeadbeef/OxideNES/blob/main/LICENSE\n"
        "ShortDescription: Clean-room NES-compatible console and 1990s curved CRT television.\n"
        "Description: >-\n"
        "  OxideNES is a clean-room NES-compatible emulator engineered in Rust featuring\n"
        "  MetaOS library management, curved CRT phosphor simulation, instant state slots,\n"
        "  and an original built-in MMC3 platformer and hardware verification cartridge.\n"
        "Moniker: oxidenes\n"
        "Tags:\n"
        "  - nes\n"
        "  - emulator\n"
        "  - retro\n"
        "  - gaming\n"
        "ReleaseNotesUrl: https://github.com/deaddeadbeef/OxideNES/releases/tag/v"
        + version
        + "\n"
        "ManifestType: defaultLocale\n"
        "ManifestVersion: 1.6.0\n"
    )

    out_files = [
        (manifest_dir / f"{pkg_id}.yaml", version_yaml),
        (manifest_dir / f"{pkg_id}.installer.yaml", installer_yaml),
        (manifest_dir / f"{pkg_id}.locale.en-US.yaml", locale_yaml),
    ]
    written: list[Path] = []
    for path, content in out_files:
        path.write_text(content, encoding="utf-8")
        written.append(path)
    return written


def verify_ico(ico_path: Path) -> None:
    data = ico_path.read_bytes()
    reserved, img_type, count = struct.unpack_from("<HHH", data, 0)
    assert reserved == 0 and img_type == 1 and count == len(ICO_SIZES), (
        f"Invalid ICO header in {ico_path}: {(reserved, img_type, count)!r}"
    )
    for idx, expected_size in enumerate(ICO_SIZES):
        w, h, _, _, planes, bpp, size_bytes, offset = struct.unpack_from(
            "<BBBBHHII", data, 6 + idx * 16
        )
        expected_dim = 0 if expected_size >= 256 else expected_size
        assert (w, h, planes, bpp) == (expected_dim, expected_dim, 1, 32)
        assert size_bytes > 40 and offset + size_bytes <= len(data)


def verify_windows_outputs(
    ico_path: Path,
    zip_path: Path,
    scoop_path: Path,
    winget_files: list[Path],
    version: str,
    source_binary: Path,
) -> None:
    verify_ico(ico_path)
    with zipfile.ZipFile(zip_path, "r") as zf:
        names = set(zf.namelist())
        assert names == {"oxidenes.exe", "LICENSE", "README.txt"}, f"Unexpected zip members: {names!r}"
        assert zf.read("oxidenes.exe") == source_binary.read_bytes()

    scoop = json.loads(scoop_path.read_text(encoding="utf-8"))
    assert scoop["version"] == version
    assert scoop["license"] == "GPL-3.0-or-later"
    assert scoop["architecture"]["64bit"]["hash"] == sha256_file(zip_path)
    assert scoop["bin"] == "oxidenes.exe"
    assert scoop["shortcuts"] == [["oxidenes.exe", "OxideNES"]]

    for wf in winget_files:
        assert wf.is_file() and f"PackageVersion: {version}" in wf.read_text(encoding="utf-8")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--emit-ico", type=Path, help="Write standalone procedural Windows .ico to this path")
    parser.add_argument("--binary", type=Path, help="Path to built oxidenes.exe")
    parser.add_argument("--output-dir", type=Path, help="Directory for zip, Scoop, and Winget outputs")
    parser.add_argument("--version", help="Override package version (defaults to Cargo.toml)")
    parser.add_argument("--arch", default="x64", help="Architecture suffix (default: x64)")
    parser.add_argument("--msi", type=Path, help="Explicit path to built .msi for Winget manifest")
    parser.add_argument("--msi-glob", help="Glob resolving built .msi for Winget manifest")
    parser.add_argument("--verify", action="store_true", help="Verify generated Windows artifacts")
    args = parser.parse_args()

    if args.emit_ico:
        args.emit_ico.parent.mkdir(parents=True, exist_ok=True)
        args.emit_ico.write_bytes(build_ico_bytes())
        if args.verify and not args.binary:
            verify_ico(args.emit_ico)
        print(f"Generated ICO: {args.emit_ico}")

    if not args.binary:
        if not args.emit_ico:
            parser.error("either --emit-ico or --binary + --output-dir is required")
        return

    if not args.output_dir:
        parser.error("--output-dir is required when --binary is provided")
    if not args.binary.is_file():
        raise FileNotFoundError(f"Input binary not found: {args.binary}")

    version = args.version or read_cargo_version(REPO_ROOT / "Cargo.toml")
    args.output_dir.mkdir(parents=True, exist_ok=True)

    ico_path = args.output_dir / "oxidenes.ico"
    ico_path.write_bytes(build_ico_bytes())

    zip_name = f"OxideNES-windows-{args.arch}.zip"
    zip_path = args.output_dir / zip_name
    build_portable_zip(args.binary, zip_path, version)

    scoop_dir = args.output_dir / "scoop"
    scoop_dir.mkdir(parents=True, exist_ok=True)
    scoop_path = scoop_dir / "oxidenes.json"
    scoop_path.write_text(
        build_scoop_manifest(version, args.arch, zip_name, sha256_file(zip_path)),
        encoding="utf-8",
    )

    msi_path: Path | None = args.msi
    if msi_path is None and args.msi_glob:
        matches = sorted(Path(p) for p in glob.glob(args.msi_glob))
        if len(matches) != 1:
            raise FileNotFoundError(f"Expected 1 MSI matching {args.msi_glob!r}, found {matches!r}")
        msi_path = matches[0]

    winget_files: list[Path] = []
    if msi_path is not None:
        if not msi_path.is_file():
            raise FileNotFoundError(f"MSI file not found: {msi_path}")
        winget_files = emit_winget_manifests(args.output_dir / "winget", version, msi_path)

    if args.verify:
        verify_windows_outputs(ico_path, zip_path, scoop_path, winget_files, version, args.binary)

    print(f"Assembled ICO:      {ico_path}")
    print(f"Assembled ZIP:      {zip_path}")
    print(f"Assembled Scoop:    {scoop_path}")
    for wf in winget_files:
        print(f"Assembled Winget:   {wf}")


if __name__ == "__main__":
    main()
