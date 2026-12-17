#!/usr/bin/env python3
"""Assemble and verify Linux packages (.deb, .tar.gz, AppDir, optional .AppImage and .flatpak)."""

from __future__ import annotations

import argparse
import datetime
import gzip
import hashlib
import io
import os
import platform
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
REPO_ROOT = SCRIPT_DIR.parent
sys.path.insert(0, str(SCRIPT_DIR))

from build_macos_bundle import encode_icon_png, read_cargo_version  # noqa: E402

APP_ID = "io.github.deaddeadbeef.OxideNES"
FIXED_MTIME = 1767225600  # 2026-01-01T00:00:00Z
ICON_SIZES = (64, 128, 256, 512)

LINUX_TEMPLATES_DIR = REPO_ROOT / "linux"
DESKTOP_TEMPLATE = LINUX_TEMPLATES_DIR / f"{APP_ID}.desktop"
METAINFO_TEMPLATE = LINUX_TEMPLATES_DIR / f"{APP_ID}.metainfo.xml.in"
MIME_TEMPLATE = LINUX_TEMPLATES_DIR / f"{APP_ID}.mime.xml"


def map_deb_arch(arch: str) -> str:
    norm = arch.strip().lower()
    if norm in {"x86_64", "amd64", "x64"}:
        return "amd64"
    if norm in {"aarch64", "arm64"}:
        return "arm64"
    return norm


def render_metainfo(version: str, release_date: str) -> str:
    text = METAINFO_TEMPLATE.read_text(encoding="utf-8")
    return text.replace("@VERSION@", version).replace("@RELEASE_DATE@", release_date)


def generate_icons() -> dict[int, bytes]:
    return {size: encode_icon_png(size) for size in ICON_SIZES}


def _ar_entry(name: str, payload: bytes, mode: int = 0o100644) -> bytes:
    header = (
        f"{name:<16}"
        f"{FIXED_MTIME:<12}"
        f"{0:<6}"
        f"{0:<6}"
        f"{mode:<8o}"
        f"{len(payload):<10}"
        "`\n"
    ).encode("ascii")
    if len(header) != 60:
        raise AssertionError(f"Invalid ar header length {len(header)} for {name!r}")
    pad = b"\n" if (len(payload) % 2) == 1 else b""
    return header + payload + pad


def _build_reproducible_tar_gz(entries: list[tuple[str, bytes | None, int]]) -> bytes:
    """Create a deterministic gzipped POSIX ustar tar archive from sorted (arcname, data_or_None_for_dir, mode)."""
    buf = io.BytesIO()
    with gzip.GzipFile(filename="", mode="wb", compresslevel=6, fileobj=buf, mtime=FIXED_MTIME) as gz:
        with tarfile.open(fileobj=gz, mode="w", format=tarfile.USTAR_FORMAT) as tf:
            for arcname, data, mode in entries:
                ti = tarfile.TarInfo(name=arcname)
                ti.uid = 0
                ti.gid = 0
                ti.uname = "root"
                ti.gname = "root"
                ti.mtime = FIXED_MTIME
                ti.mode = mode
                if data is None:
                    ti.type = tarfile.DIRTYPE
                    ti.size = 0
                    tf.addfile(ti)
                else:
                    ti.type = tarfile.REGTYPE
                    ti.size = len(data)
                    tf.addfile(ti, io.BytesIO(data))
    return buf.getvalue()


def assemble_appdir(
    binary: Path,
    appdir: Path,
    version: str,
    release_date: str,
    icons: dict[int, bytes],
) -> None:
    if appdir.exists():
        shutil.rmtree(appdir)
    appdir.mkdir(parents=True, exist_ok=True)

    desktop_text = DESKTOP_TEMPLATE.read_text(encoding="utf-8")
    metainfo_text = render_metainfo(version, release_date)
    mime_text = MIME_TEMPLATE.read_text(encoding="utf-8")
    license_bytes = (REPO_ROOT / "LICENSE").read_bytes()
    binary_bytes = binary.read_bytes()

    apprun_path = appdir / "AppRun"
    apprun_path.write_text(
        "#!/bin/sh\n"
        'HERE="$(dirname "$(readlink -f "$0")")"\n'
        'export PATH="${HERE}/usr/bin:${PATH}"\n'
        'exec "${HERE}/usr/bin/oxidenes" "$@"\n',
        encoding="utf-8",
    )
    apprun_path.chmod(0o755)

    # Root desktop & icons required by AppImage tools
    (appdir / f"{APP_ID}.desktop").write_text(desktop_text, encoding="utf-8")
    (appdir / f"{APP_ID}.png").write_bytes(icons[256])
    (appdir / ".DirIcon").write_bytes(icons[256])

    usr_bin = appdir / "usr" / "bin"
    usr_apps = appdir / "usr" / "share" / "applications"
    usr_meta = appdir / "usr" / "share" / "metainfo"
    usr_mime = appdir / "usr" / "share" / "mime" / "packages"
    usr_doc = appdir / "usr" / "share" / "doc" / "oxidenes"
    for folder in (usr_bin, usr_apps, usr_meta, usr_mime, usr_doc):
        folder.mkdir(parents=True, exist_ok=True)

    bin_dest = usr_bin / "oxidenes"
    bin_dest.write_bytes(binary_bytes)
    bin_dest.chmod(0o755)

    (usr_apps / f"{APP_ID}.desktop").write_text(desktop_text, encoding="utf-8")
    (usr_meta / f"{APP_ID}.metainfo.xml").write_text(metainfo_text, encoding="utf-8")
    (usr_mime / f"{APP_ID}.xml").write_text(mime_text, encoding="utf-8")
    (usr_doc / "copyright").write_bytes(license_bytes)

    for size, png_bytes in icons.items():
        icon_dir = appdir / "usr" / "share" / "icons" / "hicolor" / f"{size}x{size}" / "apps"
        icon_dir.mkdir(parents=True, exist_ok=True)
        (icon_dir / f"{APP_ID}.png").write_bytes(png_bytes)


def build_deb_package(appdir: Path, deb_path: Path, version: str, deb_arch: str) -> None:
    usr_root = appdir / "usr"
    data_entries: list[tuple[str, bytes | None, int]] = [("./", None, 0o755), ("./usr", None, 0o755)]
    md5_lines: list[str] = []
    total_bytes = 0

    for root, dirs, files in os.walk(usr_root):
        dirs.sort()
        files.sort()
        root_path = Path(root)
        for dname in dirs:
            rel = (root_path / dname).relative_to(appdir).as_posix()
            data_entries.append((f"./{rel}", None, 0o755))
        for fname in files:
            fpath = root_path / fname
            rel = fpath.relative_to(appdir).as_posix()
            data = fpath.read_bytes()
            total_bytes += len(data)
            mode = 0o755 if rel == "usr/bin/oxidenes" else 0o644
            data_entries.append((f"./{rel}", data, mode))
            digest = hashlib.md5(data).hexdigest()
            md5_lines.append(f"{digest}  {rel}")

    installed_kib = max(1, (total_bytes + 1023) // 1024)
    control_text = (
        f"Package: oxidenes\n"
        f"Version: {version}\n"
        f"Section: games\n"
        f"Priority: optional\n"
        f"Architecture: {deb_arch}\n"
        f"Installed-Size: {installed_kib}\n"
        f"Depends: libc6, libasound2t64 | libasound2, libx11-6, libxcursor1, libxkbcommon0, libudev1\n"
        f"Maintainer: OxideNES Contributors <https://github.com/deaddeadbeef/OxideNES>\n"
        f"Homepage: https://github.com/deaddeadbeef/OxideNES\n"
        f"Description: Clean-room NES-compatible console and 1990s curved CRT television\n"
        f" OxideNES is a cycle-accurate NES-compatible emulator featuring MetaOS,\n"
        f" curved CRT phosphor simulation, dual-input pause actions, and built-in\n"
        f" homebrew hardware diagnostics.\n"
    )
    md5sums_text = "\n".join(sorted(md5_lines)) + "\n"

    control_entries: list[tuple[str, bytes | None, int]] = [
        ("./", None, 0o755),
        ("./control", control_text.encode("utf-8"), 0o644),
        ("./md5sums", md5sums_text.encode("utf-8"), 0o644),
    ]

    control_tar_gz = _build_reproducible_tar_gz(control_entries)
    data_tar_gz = _build_reproducible_tar_gz(data_entries)

    ar_bytes = (
        b"!<arch>\n"
        + _ar_entry("debian-binary", b"2.0\n")
        + _ar_entry("control.tar.gz", control_tar_gz)
        + _ar_entry("data.tar.gz", data_tar_gz)
    )
    deb_path.write_bytes(ar_bytes)


def build_tar_gz_package(
    binary: Path,
    tar_path: Path,
    version: str,
    release_date: str,
    arch: str,
    icons: dict[int, bytes],
) -> None:
    prefix = f"OxideNES-linux-{arch}"
    desktop_text = DESKTOP_TEMPLATE.read_text(encoding="utf-8")
    metainfo_text = render_metainfo(version, release_date)
    mime_text = MIME_TEMPLATE.read_text(encoding="utf-8")
    license_bytes = (REPO_ROOT / "LICENSE").read_bytes()
    binary_bytes = binary.read_bytes()

    install_sh = f'''#!/bin/sh
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
DATA_DIR="${{XDG_DATA_HOME:-$HOME/.local/share}}"
BIN_DIR="$HOME/.local/bin"

mkdir -p "$BIN_DIR" \\
  "$DATA_DIR/applications" \\
  "$DATA_DIR/metainfo" \\
  "$DATA_DIR/mime/packages"

install -m755 "$HERE/oxidenes" "$BIN_DIR/oxidenes"
install -m644 "$HERE/{APP_ID}.desktop" "$DATA_DIR/applications/{APP_ID}.desktop"
install -m644 "$HERE/{APP_ID}.metainfo.xml" "$DATA_DIR/metainfo/{APP_ID}.metainfo.xml"
install -m644 "$HERE/{APP_ID}.mime.xml" "$DATA_DIR/mime/packages/{APP_ID}.xml"

for sz in 64 128 256 512; do
  mkdir -p "$DATA_DIR/icons/hicolor/${{sz}}x${{sz}}/apps"
  install -m644 "$HERE/icons/${{sz}}/{APP_ID}.png" "$DATA_DIR/icons/hicolor/${{sz}}x${{sz}}/apps/{APP_ID}.png"
done

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$DATA_DIR/applications" || true
command -v update-mime-database >/dev/null 2>&1 && update-mime-database "$DATA_DIR/mime" || true
echo "Installed oxidenes to $BIN_DIR/oxidenes and desktop entry to $DATA_DIR/applications"
'''

    uninstall_sh = f'''#!/bin/sh
set -eu
DATA_DIR="${{XDG_DATA_HOME:-$HOME/.local/share}}"
BIN_DIR="$HOME/.local/bin"
rm -f "$BIN_DIR/oxidenes" \\
  "$DATA_DIR/applications/{APP_ID}.desktop" \\
  "$DATA_DIR/metainfo/{APP_ID}.metainfo.xml" \\
  "$DATA_DIR/mime/packages/{APP_ID}.xml"
for sz in 64 128 256 512; do
  rm -f "$DATA_DIR/icons/hicolor/${{sz}}x${{sz}}/apps/{APP_ID}.png"
done
echo "Removed OxideNES desktop integration and ~/.local/bin/oxidenes"
'''

    entries: list[tuple[str, bytes | None, int]] = [
        (prefix, None, 0o755),
        (f"{prefix}/icons", None, 0o755),
    ]
    for sz in ICON_SIZES:
        entries.append((f"{prefix}/icons/{sz}", None, 0o755))
        entries.append((f"{prefix}/icons/{sz}/{APP_ID}.png", icons[sz], 0o644))

    entries.extend(
        [
            (f"{prefix}/LICENSE", license_bytes, 0o644),
            (f"{prefix}/{APP_ID}.desktop", desktop_text.encode("utf-8"), 0o644),
            (f"{prefix}/{APP_ID}.metainfo.xml", metainfo_text.encode("utf-8"), 0o644),
            (f"{prefix}/{APP_ID}.mime.xml", mime_text.encode("utf-8"), 0o644),
            (f"{prefix}/install-desktop.sh", install_sh.encode("utf-8"), 0o755),
            (f"{prefix}/oxidenes", binary_bytes, 0o755),
            (f"{prefix}/uninstall-desktop.sh", uninstall_sh.encode("utf-8"), 0o755),
        ]
    )
    entries.sort(key=lambda item: item[0])
    tar_path.write_bytes(_build_reproducible_tar_gz(entries))


def build_appimage_package(appdir: Path, appimage_path: Path, appimagetool: str | None) -> None:
    tool = appimagetool or shutil.which("appimagetool") or shutil.which("appimagetool-x86_64.AppImage")
    if not tool:
        raise FileNotFoundError(
            "appimagetool not found on PATH; pass --appimagetool /path/to/appimagetool"
        )
    if appimage_path.exists():
        appimage_path.unlink()
    env = os.environ.copy()
    env["ARCH"] = "x86_64"
    env.setdefault("APPIMAGE_EXTRACT_AND_RUN", "1")
    subprocess.run(
        [tool, "--appimage-extract-and-run", "--no-appstream", str(appdir), str(appimage_path)],
        env=env,
        check=True,
    )
    appimage_path.chmod(0o755)


def build_flatpak_bundle(appdir: Path, flatpak_path: Path) -> None:
    flatpak_cli = shutil.which("flatpak")
    if not flatpak_cli:
        raise FileNotFoundError("flatpak CLI not found on PATH")
    if flatpak_path.exists():
        flatpak_path.unlink()

    with tempfile.TemporaryDirectory(prefix="oxidenes-flatpak-") as tmp_dir:
        tmp_path = Path(tmp_dir)
        stage_dir = tmp_path / "stage"
        files_dir = stage_dir / "files"
        repo_dir = tmp_path / "repo"
        stage_dir.mkdir(parents=True, exist_ok=True)
        shutil.copytree(appdir / "usr", files_dir)
        (files_dir / "bin" / "oxidenes").chmod(0o755)
        (stage_dir / "metadata").write_text(
            "[Application]\n"
            f"name={APP_ID}\n"
            "runtime=org.freedesktop.Platform/x86_64/24.08\n"
            "sdk=org.freedesktop.Sdk/x86_64/24.08\n"
            "command=oxidenes\n",
            encoding="utf-8",
        )

        subprocess.run(
            [
                flatpak_cli,
                "build-finish",
                str(stage_dir),
                "--command=oxidenes",
                "--socket=wayland",
                "--socket=fallback-x11",
                "--socket=pulseaudio",
                "--share=ipc",
                "--share=network",
                "--device=all",
                "--filesystem=home",
            ],
            check=True,
        )
        subprocess.run(
            [flatpak_cli, "build-export", str(repo_dir), str(stage_dir), "stable"],
            check=True,
        )
        subprocess.run(
            [
                flatpak_cli,
                "build-bundle",
                str(repo_dir),
                str(flatpak_path),
                APP_ID,
                "stable",
                "--runtime-repo=https://flathub.org/repo/flathub.flatpakrepo",
            ],
            check=True,
        )


def _parse_ar_members(data: bytes) -> dict[str, bytes]:
    if not data.startswith(b"!<arch>\n"):
        raise AssertionError("Missing Unix ar archive magic header")
    offset = 8
    members: dict[str, bytes] = {}
    while offset < len(data):
        hdr = data[offset : offset + 60]
        if len(hdr) != 60:
            raise AssertionError("Truncated ar member header")
        if hdr[58:60] != b"`\n":
            raise AssertionError(f"Invalid ar header trailer at offset {offset}: {hdr[58:60]!r}")
        name = hdr[:16].decode("ascii").strip().rstrip("/")
        size = int(hdr[48:58].decode("ascii").strip())
        start = offset + 60
        end = start + size
        if end > len(data):
            raise AssertionError(f"Truncated ar member {name!r}")
        members[name] = data[start:end]
        offset = end + (size % 2)
    return members


def verify_packages(
    appdir: Path,
    deb_path: Path,
    tar_path: Path,
    appimage_path: Path | None,
    flatpak_path: Path | None,
    expected_version: str,
    source_binary: Path,
) -> None:
    src_bytes = source_binary.read_bytes()
    required_appdir = [
        appdir / "AppRun",
        appdir / f"{APP_ID}.desktop",
        appdir / f"{APP_ID}.png",
        appdir / ".DirIcon",
        appdir / "usr" / "bin" / "oxidenes",
        appdir / "usr" / "share" / "applications" / f"{APP_ID}.desktop",
        appdir / "usr" / "share" / "metainfo" / f"{APP_ID}.metainfo.xml",
        appdir / "usr" / "share" / "mime" / "packages" / f"{APP_ID}.xml",
        appdir / "usr" / "share" / "doc" / "oxidenes" / "copyright",
    ] + [
        appdir / "usr" / "share" / "icons" / "hicolor" / f"{sz}x{sz}" / "apps" / f"{APP_ID}.png"
        for sz in ICON_SIZES
    ]
    for path in required_appdir:
        if not path.is_file():
            raise AssertionError(f"Missing AppDir artifact: {path}")

    assert (appdir / "usr" / "bin" / "oxidenes").read_bytes() == src_bytes
    if os.name != "nt":
        assert (appdir / "AppRun").stat().st_mode & stat.S_IXUSR
        assert (appdir / "usr" / "bin" / "oxidenes").stat().st_mode & stat.S_IXUSR

    desktop_validator = shutil.which("desktop-file-validate")
    if desktop_validator:
        subprocess.run(
            [desktop_validator, str(appdir / "usr" / "share" / "applications" / f"{APP_ID}.desktop")],
            check=True,
        )

    appstreamcli = shutil.which("appstreamcli")
    if appstreamcli:
        subprocess.run(
            [
                appstreamcli,
                "validate",
                "--no-net",
                "--pedantic",
                str(appdir / "usr" / "share" / "metainfo" / f"{APP_ID}.metainfo.xml"),
            ],
            check=True,
        )

    # Verify .deb ar + tar payloads
    members = _parse_ar_members(deb_path.read_bytes())
    assert list(members.keys()) == ["debian-binary", "control.tar.gz", "data.tar.gz"], (
        f"Unexpected .deb member order: {list(members.keys())!r}"
    )
    assert members["debian-binary"] == b"2.0\n"
    with tarfile.open(fileobj=io.BytesIO(members["control.tar.gz"]), mode="r:gz") as ctar:
        cnames = set(ctar.getnames())
        assert "./control" in cnames and "./md5sums" in cnames
        control_data = ctar.extractfile("./control").read().decode("utf-8")
        assert f"Version: {expected_version}" in control_data
        assert "Package: oxidenes" in control_data
    with tarfile.open(fileobj=io.BytesIO(members["data.tar.gz"]), mode="r:gz") as dtar:
        dnames = set(dtar.getnames())
        assert "./usr/bin/oxidenes" in dnames
        assert f"./usr/share/applications/{APP_ID}.desktop" in dnames
        assert f"./usr/share/metainfo/{APP_ID}.metainfo.xml" in dnames

    dpkg_deb = shutil.which("dpkg-deb")
    if dpkg_deb:
        info = subprocess.run([dpkg_deb, "--info", str(deb_path)], check=True, capture_output=True, text=True)
        assert expected_version in info.stdout
        contents = subprocess.run(
            [dpkg_deb, "--contents", str(deb_path)], check=True, capture_output=True, text=True
        )
        assert "./usr/bin/oxidenes" in contents.stdout

    # Verify .tar.gz archive
    with tarfile.open(tar_path, mode="r:gz") as tgz:
        names = tgz.getnames()
        assert any(name.endswith("/oxidenes") for name in names)
        assert any(name.endswith("/install-desktop.sh") for name in names)
        assert any(name.endswith(f"/{APP_ID}.desktop") for name in names)
        assert any(name.endswith("/icons/256/" + f"{APP_ID}.png") for name in names)

    # Verify AppImage if built
    if appimage_path is not None:
        if not appimage_path.is_file():
            raise AssertionError(f"Missing AppImage: {appimage_path}")
        hdr = appimage_path.read_bytes()[:16]
        assert hdr[:4] == b"\x7fELF", f"AppImage is not ELF: {hdr[:4]!r}"
        assert hdr[8:11] == b"AI\x02", f"Missing Type-2 AppImage magic AI\\x02: {hdr[8:11]!r}"
        if (
            platform.system().lower() == "linux"
            and platform.machine().lower() in {"x86_64", "amd64"}
            and src_bytes[:4] == b"\x7fELF"
        ):
            out = subprocess.run(
                [str(appimage_path), "--appimage-extract-and-run", "--version"],
                check=True,
                capture_output=True,
                text=True,
            )
            assert "oxidenes" in out.stdout.lower()

    # Verify Flatpak bundle if built
    if flatpak_path is not None:
        if not flatpak_path.is_file() or flatpak_path.stat().st_size == 0:
            raise AssertionError(f"Missing or empty Flatpak bundle: {flatpak_path}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True, help="Path to built oxidenes binary")
    parser.add_argument("--output-dir", type=Path, required=True, help="Directory for Linux package outputs")
    parser.add_argument("--version", help="Override package version (defaults to Cargo.toml)")
    parser.add_argument("--arch", default="x86_64", help="Target architecture suffix (default: x86_64)")
    parser.add_argument(
        "--release-date",
        default=datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d"),
        help="ISO date YYYY-MM-DD for AppStream metadata",
    )
    parser.add_argument("--build-appimage", action="store_true", help="Assemble .AppImage using appimagetool")
    parser.add_argument("--appimagetool", help="Optional explicit path to appimagetool binary")
    parser.add_argument("--build-flatpak", action="store_true", help="Assemble single-file .flatpak bundle")
    parser.add_argument("--verify", action="store_true", help="Validate generated packages")
    args = parser.parse_args()

    if not args.binary.is_file():
        raise FileNotFoundError(f"Input binary not found: {args.binary}")

    version = args.version or read_cargo_version(REPO_ROOT / "Cargo.toml")
    deb_arch = map_deb_arch(args.arch)
    args.output_dir.mkdir(parents=True, exist_ok=True)

    appdir = args.output_dir / "OxideNES.AppDir"
    deb_path = args.output_dir / f"oxidenes_{version}_{deb_arch}.deb"
    tar_path = args.output_dir / f"OxideNES-linux-{args.arch}.tar.gz"
    appimage_path: Path | None = (
        args.output_dir / f"OxideNES-linux-{args.arch}.AppImage" if args.build_appimage else None
    )
    flatpak_path: Path | None = (
        args.output_dir / f"OxideNES-linux-{args.arch}.flatpak" if args.build_flatpak else None
    )

    icons = generate_icons()
    assemble_appdir(args.binary, appdir, version, args.release_date, icons)
    build_deb_package(appdir, deb_path, version, deb_arch)
    build_tar_gz_package(args.binary, tar_path, version, args.release_date, args.arch, icons)

    if appimage_path is not None:
        build_appimage_package(appdir, appimage_path, args.appimagetool)
    if flatpak_path is not None:
        build_flatpak_bundle(appdir, flatpak_path)

    if args.verify:
        verify_packages(
            appdir=appdir,
            deb_path=deb_path,
            tar_path=tar_path,
            appimage_path=appimage_path,
            flatpak_path=flatpak_path,
            expected_version=version,
            source_binary=args.binary,
        )

    print(f"Assembled AppDir:   {appdir}")
    print(f"Assembled .deb:     {deb_path}")
    print(f"Assembled .tar.gz:  {tar_path}")
    if appimage_path is not None:
        print(f"Assembled AppImage: {appimage_path}")
    if flatpak_path is not None:
        print(f"Assembled Flatpak:  {flatpak_path}")


if __name__ == "__main__":
    main()
