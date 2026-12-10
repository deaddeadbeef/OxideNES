# OxideNES

[![CI](https://github.com/deaddeadbeef/OxideNES/actions/workflows/ci.yml/badge.svg)](https://github.com/deaddeadbeef/OxideNES/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-2021-orange.svg)](https://www.rust-lang.org/)

A feature-rich NES-compatible emulator written in Rust.

> **Note:** This emulator does not include any game ROMs. You must provide your own legally obtained .nes ROM files.

> *Screenshot placeholder: launch the emulator with a homebrew or other legally usable `.nes` file to capture product screenshots.*

## Features

- **20 mapper support** (0, 1, 2, 3, 4, 5, 7, 9, 10, 11, 19, 24, 26, 34, 66, 69, 71, 79, 85, 206)
- **CRT simulation** — Scanlines, phosphor warmth, barrel distortion, shadow mask, aperture grille, glass reflections with chromatic aberration
- **Full input remapping** — Keyboard and controller for P1/P2, in-app rebinding UI
- **Save states** with thumbnail previews (5 slots)
- **Rewind** — Hold Backspace to rewind with VHS tape effect
- **Netplay** — Local network multiplayer via UDP
- **Lua scripting** — Write scripts to read memory, draw overlays
- **Achievement system** — Local achievement definitions with unlock notifications
- **Input recording** — Record and playback with FM2 export for TAS
- **ROM database** — CRC-based compatibility metadata with user overrides for mapper, mirroring, and battery fixes
- **Enriched NES MetaOS** — Zero-setup Home launcher with 1-click `OXIDE RUNNER`, relevance-ranked ROM Shelf with separator-insensitive fuzzy search, acronym matching, structured query filters (`m:4`, `is:fav`, `has:save`, `has:sram`, `link`, `copy`, `broken`, folder names), `Right`-arrow quick-play, `[L]`/`[C]`/`[!]` vault status badges, Cartridge Inspector with `64x60` save-slot thumbnail resume, and native OS file/folder pickers
- **Autonomous ROM discovery & symlink vault** — Enabled out of the box on fresh installs, managing `.nes` files in `~/.nes-emulator/roms` via native symlinks (with Windows `.nes.link` fallback), `.library_index.json` v2 incremental size/mtime/CRC32 metadata caching, background nested-subdirectory watching, automatic symlinking when opening/dropping external ROMs or folders, CRC32 deduplication, instant on-demand moved-file self-healing, `DEL`/Inspector unlinking that respects user removals (`dismissed`), and `Consolidate Copy` / recursive `Import` controls
- **Game Genie cheats** — Enter cheat codes in the pause menu
- **Battery save** — Automatic SRAM persistence for cartridges that use SRAM
- **Auto-updater** — Checks GitHub Releases for new versions
- **CRT settings** — Real-time adjustable scanlines, phosphor, vignette, blur, curvature, glass intensity
- **Fullscreen** — Toggle with F11

## Quick Start

### Install via Homebrew (Recommended — macOS & Linux)
```bash
# Install OxideNES.app (Apple Silicon macOS, Gatekeeper quarantine automatically cleared) + `oxidenes` CLI
brew install --cask deaddeadbeef/tap/oxidenes
```

To upgrade later with `brew upgrade`, trust the tap once:
```bash
brew tap deaddeadbeef/tap
brew trust deaddeadbeef/tap
brew upgrade --cask oxidenes
```

### Direct Releases (Windows / macOS / Linux)
Download pre-built binaries and installers (`.msi`, `.dmg`, `.app.zip`, Linux ELF) from the [Releases](../../releases) page. If macOS blocks a browser-downloaded `.dmg`, prefer Homebrew above or clear quarantine once: `xattr -dr com.apple.quarantine ~/Downloads/OxideNES-macos-arm64.dmg`. See the [user guide](docs/USER_GUIDE.md) for platform support, first-run setup, Linux dependencies, and data locations.

### Build from Source
```bash
# Prerequisites: Rust toolchain (https://rustup.rs)
cargo build --release

# Optional on macOS: package OxideNES.app, OxideNES.icns, .app.zip, and .dmg
python3 scripts/build_macos_bundle.py \
  --binary target/release/oxidenes \
  --output-dir target/macos-bundle \
  --arch arm64 \
  --build-dmg \
  --verify
```

### Run
```bash
# With a ROM file or archive (supports .nes, .zip, symlinks, and .nes.link pointers)
./target/release/oxidenes path/to/game.nes
./target/release/oxidenes path/to/game.zip

# Or launch directly into the MetaOS Home screen
./target/release/oxidenes

# Scan configured/user folders and link discovered .nes and .zip ROMs into ~/.nes-emulator/roms
./target/release/oxidenes --discover-roms
./target/release/oxidenes --discover-roms path/to/rom-folder

# Remove dangling symlinks or re-allow previously unlinked ROMs
./target/release/oxidenes --clean-broken-links
./target/release/oxidenes --restore-dismissed-roms

# Import a folder of .nes / .zip ROMs recursively into the default library
./target/release/oxidenes --import-roms path/to/rom-folder --import-mode copy

# Or leave ROMs in place and symlink them into the default library
./target/release/oxidenes --import-roms path/to/rom-folder --import-mode symlink
```

On first launch, OxideNES opens directly to the MetaOS **Home** screen with 1-click access to the built-in `OXIDE RUNNER` cartridge, **ROM Shelf / Search** (central vault `~/.nes-emulator/roms` + recursive folder indexing + fuzzy/ranked live search), **Open ROM / .ZIP...** (native OS picker or `Ctrl+O` / `Cmd+O`), **Browse & Link** (`L` links the highlighted `.nes`, `.zip`, or folder directly into the vault), **Settings**, and **Scan & Link ROMs** (triggers an immediate scan of `.nes` and `.zip` files and opens the shelf with status feedback) — no mandatory folder setup wizard required. Drag and drop or open any `.nes`, `.zip` archive (single-ROM symlinks or multi-ROM pack `.nes.link` virtual pointers), `.nes.link` pointer, or ROM folder at any time (Home, menus, CLI, or active gameplay) to auto-symlink/watch it (when auto-discovery is enabled) and load or browse it immediately.

Autonomous discovery is enabled on fresh user configurations and can be toggled in **Settings > ROM Library > Auto-Discover ROMs** (or triggered immediately via **Scan & Link ROMs** on Home, **Scan & Link ROMs Now**, or `Ctrl+Shift+R` / `Cmd+Shift+R`). OxideNES caches `(size, mtime, CRC32, iNES header)` entries inside `.library_index.json` v2 (including `.zip` archive member listings) to avoid re-reading unchanged files, monitors nested subdirectories off the main render loop, heals moved files on the spot when launching or inspecting a broken link, and remembers user unlinks (`Del` on ROM Shelf, `Unlink (Keep ROM)` in Cartridge Inspector, or deleting a symlink in Finder/Explorer) so dismissed ROMs stay hidden without touching your source `.nes` or `.zip` files.

## Controls

The table below lists default gameplay bindings. Menu controls, save slots, screenshots, recording, CRT hotkeys, and troubleshooting are covered in the [user guide](docs/USER_GUIDE.md).

| Action | Keyboard (P1) | Keyboard (P2) | Controller |
|--------|---------------|---------------|------------|
| D-Pad | WASD | Arrow Keys | D-Pad / Left Stick |
| A | K | Period | South Button |
| B | J | Comma | West Button |
| Start | Enter | Slash | Start |
| Select | Right Shift | Right Ctrl | Select |
| Turbo A | Z | Semicolon | East Button |
| Turbo B | X | Apostrophe | North Button |

### Desktop & System Shortcuts (Windows / macOS / Linux)
| Shortcut | Action |
|----------|--------|
| Escape | Pause Menu (`Eject Cartridge` to return to MetaOS) |
| Ctrl+E / Cmd+E | Eject Cartridge to MetaOS Home (auto-saves SRAM) |
| Ctrl+W / Cmd+W | Eject / Close ROM to MetaOS Home (auto-saves SRAM) |
| Ctrl+O / Cmd+O | Open ROM File (`.nes` / `.zip`, Native Picker) |
| Ctrl+Shift+O / Cmd+Shift+O | Open ROM Folder (Native Picker) |
| Ctrl+T / Cmd+T | Play Built-in `OXIDE RUNNER` |
| Ctrl+L / Cmd+L | Open ROM Shelf / Search |
| Ctrl+Shift+L / Cmd+Shift+L | Show ROM Library Folder (`~/.nes-emulator/roms`) |
| Ctrl+Shift+R / Cmd+Shift+R | Scan & Link ROMs into Library |
| Ctrl+P / Cmd+P | Toggle Pause / Resume |
| Ctrl+R / Cmd+R / F7 | Reset Cartridge |
| Ctrl+S / Cmd+S / F8 | Save PNG Screenshot |
| Ctrl+, / Cmd+, | Open Settings |
| F11 / Alt+Enter / Ctrl+Cmd+F | Toggle Fullscreen |
| Ctrl+Q / Cmd+Q | Quit (auto-saves SRAM) |
| F5 / F9 | Quick Save / Quick Load (Slots 1–5) |
| Backspace | Rewind (hold) |
| Tab | Fast Forward (hold) |
| Shift+R / Shift+P | Toggle Recording / Playback |
| F10 | Performance Overlay (Off → Basic → Detailed) |
| Start+Select (hold ~1s) / L+R | Controller Eject / Quick Menu |

> **MetaOS & Pause Navigation:** Use Arrow keys or `WASD` to move, `Enter` or `K` to confirm, and `Esc`, `J`, or Right-Click to go back. You can also hover/click rows with the mouse and click the CRT TV front-panel buttons (`POWER` to eject/back, `AV` to open Shelf / Pause / Eject, `VOL -/+` for volume, `CH v/^` for save slots or cursor movement).

## Configuration

Settings are stored in `%USERPROFILE%\.nes-emulator\config.json` on Windows and `~/.nes-emulator/config.json` on Linux/macOS. They can be edited in-app via the Settings menu.

See [docs/USER_GUIDE.md](docs/USER_GUIDE.md) for save-state, SRAM, screenshot, recording, cheat, achievement, and user metadata paths.

### ROM Metadata

OxideNES includes a small built-in compatibility metadata table and loads user overrides from `~/.nes-emulator/romdb.json`. Metadata is limited to factual cartridge fields used for compatibility, such as mapper, mirroring, PRG/CHR sizes, region, and battery-backed RAM.

User metadata is loaded after the built-in table, so matching CRC entries override built-in entries:

```json
{
  "1234ABCD": {
    "title": "Homebrew Test",
    "region": "US",
    "mapper": 0,
    "mirroring": "horizontal",
    "prg_size": 32768,
    "chr_size": 8192,
    "battery": false
  }
}
```

See [docs/ROM_METADATA_POLICY.md](docs/ROM_METADATA_POLICY.md) before adding or sharing metadata.

## Lua Scripting

Load `.lua` scripts via the `--script` flag:
```bash
oxidenes game.nes --script myscript.lua
```

### API
```lua
nes.read(addr)        -- Read byte from CPU memory
nes.framecount()      -- Current frame number
nes.message(text)     -- Show HUD message
nes.pixel(x, y, color) -- Draw overlay pixel
nes.log(text)         -- Print to stderr
```

## Headless Diagnostics & Automation

OxideNES supports headless ROM execution, MetaOS menu scripting, PNG validation screenshots, and JSON telemetry reports directly from `oxidenes`:

```bash
# Run built-in diagnostic cartridge headlessly and capture raw + CRT cabinet PNGs
oxidenes --headless --diagnostic-rom --frames 20 --render-mode both \
  --screenshot target/val/final.png --report-json target/val/report.json

# Script MetaOS menu navigation and capture intermediate cabinet frames
oxidenes --headless --headless-menu --frames 25 \
  --input-script "wait:2; tap:menu:down; tap:menu:down; tap:menu:down; tap:menu:down; tap:menu:enter; wait:5" \
  --screenshot-frames 1,10,25 --screenshot-dir target/val/menu --render-mode cabinet

# Play or verify the built-in OXIDE RUNNER test game cartridge (or export a .nes copy)
oxidenes --test-game
oxidenes --headless --test-game --frames 62 \
  --input-script "wait:8; tap:start; wait:8; hold:28:right; hold:4:a+right; hold:6:right" \
  --render-mode cabinet --screenshot target/val/oxide_runner.png --watch-ram 0x0010..=0x0024
oxidenes --export-test-rom /tmp/oxide_runner.nes
```

See [docs/TEST_GAME_CARTRIDGE.md](docs/TEST_GAME_CARTRIDGE.md) for the test cartridge controls, modes, zero-page telemetry map, and Battery SRAM contract.

OxideNES can also generate and run the full diagnostic cartridge telemetry suite:

```powershell
cargo run --bin oxidenes-diagnostic -- --bundle-dir target/diagnostics/latest-bundle --no-stdout
```

The generated cartridge exercises CPU, bus, PPU, APU, DMA, joypad, and frame/NMI paths, then emits an AI-ready bundle with telemetry JSON, Markdown report, generated cartridge, and a manifest with artifact hashes. See [docs/DIAGNOSTIC_CARTRIDGE.md](docs/DIAGNOSTIC_CARTRIDGE.md).

## Achievements

Place achievement JSON files in `~/.nes-emulator/achievements/{rom_md5}.json`:
```json
{
    "game_title": "Game Name",
    "achievements": [
        {"id": 1, "title": "Achievement", "description": "Do the thing", "points": 10, "conditions": "0xH0075>0"}
    ]
}
```

## Netplay

1. Player 1: Pause → Netplay → Host
2. Player 2: Pause → Netplay → Join → Enter IP:Port
3. Both players must load the same ROM

## Building

### Prerequisites
- Rust 1.70+ (install via [rustup](https://rustup.rs))
- Linux: `sudo apt-get install libudev-dev pkg-config libasound2-dev libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev`
- Windows/macOS: No additional dependencies

### Commands
```bash
cargo build --release    # Build
cargo test               # Run tests
cargo run --release -- game.nes  # Run
```

### Windows Installer
Requires [WiX Toolset](https://wixtoolset.org/):
```bash
# Build MSI installer
cargo build --release
# Then use WiX to compile wix/main.wxs
```

## Support

For installation help, first-run setup, troubleshooting, and the support matrix, read [docs/USER_GUIDE.md](docs/USER_GUIDE.md) and [SUPPORT.md](SUPPORT.md).

Public issues must not include ROMs, BIOS files, save files from commercial games, copyrighted screenshots, box art, manuals, music, logos, or recordings containing proprietary content. Provide the ROM name only when compatibility context is needed.

## Credits & Acknowledgments

- **Synthetic test fixtures** — Generated in `tests/common/synthetic_rom.rs` from deterministic byte patterns, with no bundled ROM content
- **NESdev Wiki** — Invaluable hardware documentation at [nesdev.org](https://www.nesdev.org/wiki/)
- **Rust Crates** — [minifb](https://crates.io/crates/minifb) (windowing), [cpal](https://crates.io/crates/cpal) (audio), [gilrs](https://crates.io/crates/gilrs) (gamepad), [serde](https://crates.io/crates/serde) (config)

## Legal

This is a clean-room NES-compatible emulator implementation. No proprietary Nintendo code, ROMs, BIOS files, artwork, screenshots, logos, manuals, or music are included. Users must supply their own legally obtained `.nes` ROM files.

See [docs/IP_COMPLIANCE.md](docs/IP_COMPLIANCE.md) and [docs/ROM_METADATA_POLICY.md](docs/ROM_METADATA_POLICY.md) for contributor and release rules that keep the public repository safe to distribute.

## License

This project is licensed under the MIT License — see [LICENSE](LICENSE) for details.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.
