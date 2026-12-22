#!/usr/bin/env python3
"""Audit tracked repository files for public-distribution IP hazards."""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path


FORBIDDEN_TRACKED_SUFFIXES = {
    ".nes",
    ".fds",
    ".unf",
    ".unif",
    ".ips",
    ".bps",
    ".sav",
    ".srm",
    ".png",
    ".jpg",
    ".jpeg",
    ".gif",
    ".bmp",
    ".webp",
    ".ico",
    ".icns",
    ".mp3",
    ".wav",
    ".flac",
    ".ogg",
    ".mp4",
    ".mov",
    ".mkv",
    ".pdf",
    ".zip",
    ".7z",
    ".rar",
}

TEXT_SUFFIXES = {
    "",
    ".bat",
    ".cfg",
    ".css",
    ".desktop",
    ".h",
    ".html",
    ".in",
    ".js",
    ".json",
    ".lock",
    ".lua",
    ".m",
    ".md",
    ".plist",
    ".ps1",
    ".py",
    ".rs",
    ".rtf",
    ".sh",
    ".toml",
    ".txt",
    ".wxs",
    ".xml",
    ".yaml",
    ".yml",
}

PROBLEM_TEXT_PATTERNS = [
    (
        re.compile(r"\bdownload\s+(?:a\s+|any\s+|the\s+)?roms?\b", re.IGNORECASE),
        "documentation appears to encourage downloading ROMs",
    ),
    (
        re.compile(r"\broms?\s+download\b", re.IGNORECASE),
        "documentation appears to point users to unauthorized ROM sources",
    ),
    (
        re.compile(r"\bfree\s+roms?\b", re.IGNORECASE),
        "documentation appears to point users to unauthorized no-cost ROM sources",
    ),
]


REPO_ROOT = Path(__file__).resolve().parent.parent

ALLOWED_TRACKED_SCREENSHOTS = {
    "docs/screenshots/01_crt_gameplay.png",
    "docs/screenshots/02_metaos_vkb.png",
    "docs/screenshots/03_pause_quick_actions.png",
    "docs/screenshots/04_90s_tv_osd.png",
}

ALLOWED_TRACKED_CABINET_ASSETS = {
    "assets/tv_cabinets/1a_charcoal_xbr.png",
    "assets/tv_cabinets/1b_titanium_hifi.png",
    "assets/tv_cabinets/2a_walnut_silver.png",
    "assets/tv_cabinets/2b_rosewood_brass.png",
    "assets/tv_cabinets/3a_stereo91_wings.png",
    "assets/tv_cabinets/3b_anthracite_visor.png",
}


class AuditFailure(Exception):
    pass


def tracked_files() -> list[Path]:
    result = subprocess.run(
        ["git", "ls-files", "-z"],
        check=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    return [Path(raw.decode("utf-8")) for raw in result.stdout.split(b"\0") if raw]


def fail(message: str) -> None:
    raise AuditFailure(message)


def check_suffixes(paths: list[Path]) -> None:
    offenders: list[str] = []
    for path in paths:
        rel = path.as_posix()
        if rel in ALLOWED_TRACKED_SCREENSHOTS:
            full = REPO_ROOT / path
            try:
                header = full.read_bytes()[:8]
            except OSError as exc:
                fail(f"unable to inspect allowlisted screenshot {rel}: {exc}")
            if header != b"\x89PNG\r\n\x1a\n":
                fail(f"allowlisted screenshot is not a valid PNG: {rel}")
            continue
        if rel in ALLOWED_TRACKED_CABINET_ASSETS:
            full = REPO_ROOT / path
            try:
                data = full.read_bytes()[:29]
            except OSError as exc:
                fail(f"unable to inspect allowlisted cabinet asset {rel}: {exc}")
            if len(data) < 29 or data[:16] != b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR":
                fail(f"allowlisted cabinet asset is not a valid PNG with IHDR: {rel}")
            width = int.from_bytes(data[16:20], "big")
            height = int.from_bytes(data[20:24], "big")
            bit_depth = data[24]
            color_type = data[25]
            if (width, height, bit_depth, color_type) != (1092, 880, 8, 2) or data[26:29] != b"\x00\x00\x00":
                fail(
                    f"allowlisted cabinet asset {rel} must be non-interlaced 1092x880 8-bit RGB PNG, "
                    f"got {width}x{height} bit_depth={bit_depth} color_type={color_type} cfi={data[26:29]!r}"
                )
            continue
        if path.suffix.lower() in FORBIDDEN_TRACKED_SUFFIXES:
            offenders.append(rel)
    if offenders:
        fail("forbidden tracked asset type(s): " + ", ".join(offenders))


def check_text_patterns(paths: list[Path]) -> None:
    for path in paths:
        if path.suffix.lower() not in TEXT_SUFFIXES:
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            text = path.read_text(encoding="utf-8", errors="ignore")
        for regex, reason in PROBLEM_TEXT_PATTERNS:
            for match in regex.finditer(text):
                line = text.count("\n", 0, match.start()) + 1
                fail(f"{reason}: {path.as_posix()}:{line}")


def main() -> None:
    paths = tracked_files()
    check_suffixes(paths)
    check_text_patterns(paths)
    print(f"IP compliance audit passed ({len(paths)} tracked files checked)")


if __name__ == "__main__":
    try:
        main()
    except AuditFailure as exc:
        print(f"IP compliance audit failed: {exc}", file=sys.stderr)
        raise SystemExit(1)
