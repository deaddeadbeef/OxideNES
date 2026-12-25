<div align="center">

```
================================================================================
   OXIDENES // MODEL OX-90   8-BIT ENTERTAINMENT TELEVISION & METASYSTEM OS
================================================================================
  [ 6 PHOTOREALISTIC TV CABINETS ]   [ 10 ANALOG & CRT PRESETS ]   [ VCR REWIND ]
```

# OxideNES: 8-Bit Entertainment Television System

[![Release](https://img.shields.io/github/v/release/deaddeadbeef/OxideNES?style=flat-square&color=00b84f)](https://github.com/deaddeadbeef/OxideNES/releases/latest)
[![Homebrew Tap](https://img.shields.io/badge/Homebrew-deaddeadbeef%2Ftap-f59e0b?style=flat-square)](https://github.com/deaddeadbeef/homebrew-tap)
[![Scoop Bucket](https://img.shields.io/badge/Scoop-deaddeadbeef%2Fscoop--bucket-0ea5e9?style=flat-square)](https://github.com/deaddeadbeef/scoop-bucket)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-3b82f6?style=flat-square)](LICENSE)
[![Built with Rust](https://img.shields.io/badge/Engine-Pure%20Rust-ea580c?style=flat-square)](Cargo.toml)

**A clean-room NES-compatible console and photorealistic late-80s/early-90s curved-glass CRT television cabinet in pure Rust.**  
Built for couch-first gamepad play with 10 analog NTSC/RF/VHS/phosphor presets, multi-speed VCR Rewind (`Hold L + R` / `Backspace`), instant `L`/`R` state switching, built-in `OXIDE RUNNER` and `OXIDE 3D` cartridges, and zero-hassle `.nes` / `.zip` vault management.

[**01 Showroom**](#-01--showroom--product-tour) · [**02 Setup**](#-02--quick-setup--distribution-channels) · [**03 Controls & VCR Rewind**](#-03--controls--vcr-rewind) · [**04 CRT Cabinets & Presets**](#-04--crt-cabinets--analog-presets) · [**05 MetaOS & Pause Menu**](#-05--metaos--in-game-pause-menu) · [**06 Specs & Headless CLI**](#-06--specifications--headless-cli) · [**07 Docs & Legal**](#-07--documentation--legal)

</div>

---

## :: 01 // SHOWROOM & PRODUCT TOUR

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/01_crt_gameplay.png" alt="OXIDE RUNNER running inside the 1990 Charcoal XBR CRT cabinet with Q10 NTSC composite bloom, curved glass reflection, and left-8 overscan framing" width="100%" />
      <br />
      <b>1990 CHARCOAL XBR · ANALOG NTSC &amp; 3D CURVED GLASS</b><br />
      <sub>`OXIDE RUNNER` with Q10 `512x240` NTSC composite phosphor bloom, 3D convex softbox glass reflection, universal bezel glow, and automatic left-8 overscan framing.</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/02_metaos_vkb.png" alt="MetaOS ALL GAMES shelf inside the 1987 Walnut and Silver TV cabinet showing OXIDE 3D, OXIDE RUNNER, synthetic vault cartridges, and the 1980s CRT virtual keyboard" width="100%" />
      <br />
      <b>1987 WALNUT &amp; SILVER · METAOS VAULT &amp; VIRTUAL KEYBOARD</b><br />
      <sub>Centralized `.nes` + `.zip` symlink vault with built-in `OXIDE RUNNER` &amp; `OXIDE 3D` and gamepad-driven 1980s CRT character entry.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/03_pause_quick_actions.png" alt="Unified 13-item Pause and Quick Actions modal inside the 1988 Rosewood and Brass TV cabinet with live 64x60 slot 1 thumbnail and STATE 1 SAVED toast" width="100%" />
      <br />
      <b>1988 ROSEWOOD &amp; BRASS · UNIFIED 13-ITEM PAUSE MODAL</b><br />
      <sub>Live `64x60` slot preview, Quick Save/Load, Signal &amp; Cabinet steppers, inline `SETTINGS &amp; CONTROLS &gt;`, two-step Reset, and Eject to MetaOS.</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/04_90s_tv_osd.png" alt="OXIDE 3D Vector Flight rewinding inside the 1991 Stereo 91 Wings cabinet on the VHS VCR Deck 91 preset with helical tracking snow bars, REW OSD, timecode, and tape gauge" width="100%" />
      <br />
      <b>1991 STEREO '91 WINGS · OXIDE 3D &amp; LIVE VCR REWIND</b><br />
      <sub>Pure-6502 banked CHR-RAM `OXIDE 3D` Vector Flight rewinding on `VHS/VCR Deck '91` with helical tracking snow bars, `&lt;&lt; REW` OSD, `MM:SS:FF` counter, and tape gauge.</sub>
    </td>
  </tr>
</table>

---

## :: 02 // QUICK SETUP & DISTRIBUTION CHANNELS

### Option A - macOS Homebrew Tap (Recommended)

```bash
brew tap deaddeadbeef/tap
brew install --cask oxidenes
```

Upgrade whenever a new release ships:

```bash
brew update && brew upgrade --cask oxidenes
```

> **macOS First-Run Note:** Unsigned open-source builds installed from Homebrew cask remove quarantine automatically on cask install. If running a standalone `.dmg` directly, control-click `OxideNES.app` -> **Open** once.

### Option B - Windows (`Scoop`, `.msi`, & Portable `.zip`)

Install in user space with no admin prompt and Start Menu integration via [`deaddeadbeef/scoop-bucket`](https://github.com/deaddeadbeef/scoop-bucket):

```powershell
scoop bucket add deaddeadbeef https://github.com/deaddeadbeef/scoop-bucket
scoop install oxidenes
```

Upgrade any time:

```powershell
scoop update && scoop update oxidenes
```

Prefer a traditional installer or portable folder? Grab `oxidenes-<version>-x86_64.msi` (Desktop + Start Menu shortcuts, CRT icon, `.nes` association) or `OxideNES-windows-x64.zip` from [GitHub Releases](https://github.com/deaddeadbeef/OxideNES/releases/latest).

### Option C - Linux & Steam Deck (`.AppImage`, `.flatpak`, `.deb`, `.tar.gz`, Homebrew)

Every release ships desktop-ready packages with full icon, launcher, and `.nes` MIME registration on [GitHub Releases](https://github.com/deaddeadbeef/OxideNES/releases/latest):

| Channel | Command / File | Highlights |
| :--- | :--- | :--- |
| **AppImage** (Universal / SteamOS) | `chmod +x OxideNES-linux-x86_64.AppImage && ./OxideNES-linux-x86_64.AppImage` | Single portable executable for Ubuntu, Fedora, Arch, and Steam Deck |
| **Flatpak** (Steam Deck / Sandboxed) | `flatpak install --user OxideNES-linux-x86_64.flatpak` | Sandboxed desktop app (`io.github.deaddeadbeef.OxideNES`) for GUI stores & Steam Deck |
| **Debian / Ubuntu / Mint / Pop!_OS** | `sudo apt install ./oxidenes_<ver>_amd64.deb` | Native system install with desktop entry, AppStream metadata & `.nes` association |
| **Portable Tarball / Linuxbrew** | `OxideNES-linux-x86_64.tar.gz` or `brew install --cask deaddeadbeef/tap/oxidenes` | Includes `./install-desktop.sh` (`~/.local`) or standalone `oxidenes-linux-x64` CLI binary |

### Option D - Build From Source

```bash
git clone https://github.com/deaddeadbeef/OxideNES.git
cd OxideNES
cargo run --release
```

On first launch with zero external cartridges, **MetaOS** boots inside the CRT television with original built-in cartridges ready on **Home**:

- **`OXIDE RUNNER`** (`Ctrl/Cmd+T`, `--test-game`, [docs/TEST_GAME_CARTRIDGE.md](docs/TEST_GAME_CARTRIDGE.md)): 3-stage playable MMC3 (`Mapper 4`) platformer with stationary IRQ-split HUD, 2-player co-op spark, 5-channel + DPCM soundtrack, 6 built-in achievements, 8 KB Battery SRAM, and an 8-subsystem self-verifying Hardware Suite.
- **`OXIDE 3D`** (`Ctrl/Cmd+D`, `--3d-demo`, `--export-3d-rom`, [docs/THREE_D_CARTRIDGE.md](docs/THREE_D_CARTRIDGE.md)): Pure-6502 MMC3 TGROM (`64 KB` PRG-ROM + banked `8 KB` CHR-RAM + `8 KB` Battery SRAM) software 3D engine featuring **Vector Flight** (3D wireframe shooter), **Raycast Corridor** (fixed-point DDA first-person dungeon with OAM radar), and **Polyhedron Lab** (4-mesh depth-cued inspector).
- **Hardware Diagnostic Cartridge** (`--diagnostic-rom`, [docs/DIAGNOSTIC_CARTRIDGE.md](docs/DIAGNOSTIC_CARTRIDGE.md)): Headless CPU/PPU/APU self-test cartridge emitting structured JSON telemetry.

---

## :: 03 // CONTROLS & VCR REWIND

| Function | Keyboard / Mouse | Controller / TV Panel |
| :--- | :--- | :--- |
| **Quick Save Current Slot** | `R`, `F5`, or `Ctrl/Cmd+S` | Tap `R1 / RB` |
| **Load Saved State (Pause-Guarded)** | `Pause > LOAD STATE` (`F9` / `Ctrl/Cmd+Shift+S` opens Pause there) | `Pause > LOAD STATE` (`L1/R1` cycles slots `1..5`) |
| **Multi-Speed VCR Rewind (hold)** | `Backspace` | **Hold `L2 / LT`** or **Hold `L1 + R1`** (`1x -> 2x -> 4x`) |
| **Fast Forward (4x, hold)** | `Tab` | **Hold `R2 / RT`** |
| **Select Save Slot (`1..5`)** | `1..5`, `Ctrl/Cmd+1..5`, `F2-F4, F6` | Pause `L1/R1` / `LF/RT` or TV `CH - / +` |
| **Pause / Resume & Quick Actions** | `Esc`, `Ctrl/Cmd+P`, Right-Click, `[MENU]` | `R3` (Right Stick), Tap `Start+Select`, or `Home/Guide` |
| **Main Menu (Eject -> MetaOS)** | `Ctrl/Cmd+E` or Pause > `MAIN MENU` | Hold `Start+Select` (~1s) |
| **Reset Game (with Rewind Undo)** | `F7 (x2)` or `Ctrl/Cmd+R` | Pause > `RESET GAME` (x2) |
| **Play `OXIDE 3D` / `OXIDE RUNNER`** | `Ctrl/Cmd+D` / `Ctrl/Cmd+T` | MetaOS Home Quick Launch |
| **Save PNG Screenshot** | `F8` or `Ctrl/Cmd+Shift+P` | Pause > `SCREENSHOT` |
| **Cycle Video Signal Filter (10)** | `F1` | Click TV `AV` or Pause `CRT < >` |
| **Cycle CRT Screen Preset (10)** | `Alt + F1` | `CRT SETTINGS > PRESET` |
| **Cycle TV Cabinet Theme (6)** | `Shift + F1` | Pause `TV < >` or `SETTINGS` |
| **Volume Down / Up (`±5%`)** | `-` / `=` | Click/Hold TV `VOL - / +` or Pause |
| **Mute / Restore Audio** | `M` | Pause > `VOL` (Mute / 75%) |
| **Brightness / Contrast** | `Shift + - / =` · `[` / `]` | `CRT SETTINGS` Sliders |
| **Toggle TV Power (Standby)** | `Ctrl+Alt+P` / `Cmd+Opt+P` | Click TV `POWER` Button |
| **Fullscreen / Perf / Help** | `F11` (`Alt+Enter`) / `F10` / `F12` | Any gamepad face/menu button closes Help |

### Multi-Speed VCR Rewind & Pause-Guarded State Loading

- **30 fps Ring Buffer (`~16s`)**: Keeps up to `480` full CPU/PPU/APU snapshots (`136 MB` cap) with 1-to-1 reversed NES audio chunks and ramps smoothly through `1x -> 2x -> 4x` shuttle speed while held.
- **Decoupled Shoulders & Safe Load (`GamepadShoulderState`)**: Pressing `L1` (or `L`) alone never loads an old checkpoint during live gameplay, preventing accidental progress wipes. Tap `R1` to quick-save, hold `L2 / LT` or `L1 + R1` (5-frame chord window) to rewind, and hold `R2 / RT` for `4x` fast-forward. Loading from Pause (`Pause > LOAD STATE`, or `F9` / `Ctrl/Cmd+Shift+S` twice) automatically pushes a pre-load snapshot onto `RewindBuffer` so any load can be undone via VCR Rewind.
- **Inside-CRT VHS Effects & Audio**: Renders helical-scan tracking snow bars, AFC scanline pull, bottom head-switch skew, 3px chroma lag, magnetic oxide dropouts, NEC-style `<< REW` / `<< REW 2X` / `[] STOP` / `> PLAY` OSD, `MM:SS:FF` counter, and a tape capacity gauge inside `crt_buffer` beneath the curved bezel and 3D glass reflection, paired with solenoid clicks and continuous reversed low-pass audio over motor hum and drum swish.

### 1990s TV Bezel Controls

Every physical control along the bottom television grille is live and clickable:

- **`POWER`**: Toggles **TV Power / Standby** from any screen (MetaOS, Gameplay, Pause, or Standby): auto-saves battery SRAM, plays push-switch and flyback audio, collapses the electron beam in 3 stages into smoked aluminized glass with a ruby-red standby LED, and pauses emulation. Only clicking `POWER` or pressing `Ctrl+Alt+P` (`Cmd+Option+P` on macOS) wakes the TV back up.
- **`AV`**: Cycles through all **10 analog signal & phosphor filters** (`F1`) with the retro green TV input OSD badge.
- **`VOL -` / `VOL +`**: Steps audio volume in **`±5%`** increments per click, or hold to ramp smoothly with the phosphor-green 32-pipe OSD.
- **`CH -` / `CH +`**: Cycles Save Slots `1..5` during gameplay or steps menu cursors in MetaOS and Pause.

### Gamepad & Keyboard Layouts (`Settings > Input`)

| Function | Nintendo (`[NINTENDO B/A]`, Default) | Modern (`[MODERN A/X]`) | KB P1 `[WASD + J/K]` (Default) | KB P1 `[ARROWS+Z/X]` | KB P2 `[ARROWS+./,]` / `[IJKL + ./,]` |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Confirm / Cancel (Menus)** | `A` / `B` (Switch convention) | `A` / `B` | `Enter` or `K` / `Esc` or `J` | `Enter` or `X` / `Esc` or `Z` | - |
| **NES A / NES B** | `East` / `South` face buttons | `South` / `West` face buttons | `K` / `J` | `X` / `Z` | `Period` / `Comma` |
| **Turbo A / Turbo B (~15 Hz)** | `North` / `West` | `East` / `North` | `I` / `U` | `S` / `A` | `;` / `'` |
| **Start / Select** | `Start` / `Select` | `Start` / `Select` | `Enter` / `Right Shift` | `Enter` / `Right Shift` | `/` / `Right Ctrl` |
| **Save / Rewind / FF** | Tap `R1` / Hold `L2` or `L1+R1` / Hold `R2` | Tap `R1` / Hold `L2` or `L1+R1` / Hold `R2` | `R` / `Backspace` / `Tab` | `R` / `Backspace` / `Tab` | - |
| **D-Pad / Stick** | D-Pad or Analog Stick | D-Pad or Analog Stick | `WASD` (or `Arrows` solo) | `Arrows` | `Arrows` / `IJKL` |

Footer prompts, virtual keyboard legends, and Pause controls adapt dynamically to your active input device and layout preset. Single-player **Arrow Keys** automatically drive Player 1 and recover after 15s of Player 2 inactivity. All 4 tabs share row 0 `LAYOUT` presets, `L1 / R1` (or `[` / `]` / `Tab`) tab switching, `RESET DEFAULTS`, and a 5s pad rebind timeout (`Mode` or `Start+Select` cancels immediately).

---

## :: 04 // CRT CABINETS & ANALOG PRESETS

### 6 Embedded Photorealistic 3D Studio TV Cabinets

Switch live via **`Shift + F1`**, **Settings**, **Pause `TV < >`**, or `--tv-theme <THEME>`:

| Code | Cabinet Theme | Style |
| :--- | :--- | :--- |
| `1a` | **1990 Charcoal XBR** (default) | Matte graphite broadcast frame with dark grille and green power LED |
| `1b` | **1991 Titanium Hi-Fi** | Brushed metallic silver enclosure with sculpted stereo sidebars |
| `2a` | **1987 Walnut & Silver** | Warm walnut woodgrain cabinet with brushed aluminum control strip |
| `2b` | **1988 Rosewood & Brass** | Deep rosewood veneer with bronze trim and classic slatted speakers |
| `3a` | **1991 Stereo '91 Wings** | Wide twin-speaker angled stereo wings with compact central panel |
| `3b` | **1992 Anthracite Visor** | Deep recessed anthracite bezel visor tuned for dark-room glare |

Each cabinet pairs lossless `1092x880` 8-bit RGB studio renders with 32-zone Fresnel funnel bounce glow, a precomputed 3D convex softbox glass reflection LUT (`build_glare_table`), and 3-stage standby beam collapse over smoked aluminized phosphor glass.

### 10 One-Key Nostalgic CRT Screen Presets

Cycle live with **`Alt + F1`**, **CRT Settings > PRESET**, headless `menu:preset`, or `--crt-preset <PRESET>`:

| CLI Slug | Preset Label | Signal Mode | Phosphor Mask | Character |
| :--- | :--- | :--- | :--- | :--- |
| `living-room-89` | `LIVING RM 89` (default) | NTSC Composite | Slot Mask | Warm living-room AV composite tube |
| `trinitron-90` | `TRINITRON 90` | S-Video Y/C | Aperture Grille | Crisp vertical-stripe Trinitron punch |
| `bedroom-13-rf-86` | `BEDROOM 13IN` | RF Ch.03 '87 | Coarse 13" Slot | Soft RF coax snow, fringe, and coarse grille |
| `basement-wood-82` | `BASEMENT 82` | NTSC Composite | Coarse 13" Slot | Warm amber-tinted woodgrain console set |
| `vhs-vcr-deck-91` | `VHS VCR DECK` | VHS Tape | Slot Mask | Soft luma, chroma delay, and trailing warmth |
| `arcade-cab-83` | `ARCADE CAB83` | Arcade RGB | Arcade Delta-Dot | High-contrast curved cabinet dot triad |
| `sony-pvm-20m2` | `SONY PVM 20M` | RGB Studio PVM | Aperture Grille | Sharp broadcast monitor scanlines |
| `bw-portable-77` | `70S B&W PORT` | 70s B&W TV | Off (Mono) | High-contrast black-and-white portable tube |
| `green-terminal-84` | `GREEN P1 MON` | Green P1 CRT | Off (Mono) | Persistent green P1 phosphor afterglow |
| `amber-monitor-85` | `AMBER P3 MON` | Amber P3 CRT | Off (Mono) | Warm amber P3 monochrome glow & trails |

### 10 Video Signal Filters, 5 Phosphor Masks & Tube Sliders

- **Video Signal & Phosphor Filters** (`F1`, TV `AV`, `--filter <MODE>`): `composite`, `rf`, `svideo`, `rgb`, `vhs`, `arcade`, `bw`, `green`, `amber`, `off` (monochrome modes automatically suppress color masks and chromatic aberration).
- **Phosphor Masks**: `Shadow Mask`, `Aperture Grille`, `Slot Mask`, `Coarse 13" Slot`, `Arcade Delta-Dot` (plus `Off`).
- **Tube Sliders** (`CRT SETTINGS`): `Scanlines`, `Phosphor`, `CRT Glow`, `Afterglow`, `Blur`, `RGB Fringe`, `Curvature`, `Vignette`, `Glass`, `Mask Int`, `Color`, `Brightness`, and `Contrast`, with automatic `<CUSTOM>` preset detection and one-click `RESET CRT DEFAULTS`.

---

## :: 05 // METAOS & IN-GAME PAUSE MENU

1. **Play-First Console Navigation**: Point at **OXIDE RUNNER**, **OXIDE 3D**, or any game in **All Games** and press **`A` / `Start`** to launch right away (or pick **`Continue [Save N]`** / **`Start New Game`** when saves exist). Press **`D-Pad Right`** for **Game Info** with live `64x60` save-slot thumbnails across all 5 slots.
2. **Centralized Symlink Vault (`~/.nes-emulator/roms/`)**: Pick **Find My Games** once or drag-and-drop `.nes` / `.zip` files onto the TV. A non-blocking background scan indexes cartridges via symlinks and `.nes.link` pointers with CRC32 deduplication and automatic broken-link self-healing.
3. **1980s Full-Screen CRT Virtual Keyboard**: Push **`Up`** onto **`SEARCH:`** and press **`A`** (or press **`X`/`North`**, or click **`SEARCH:`**) in **All Games** for D-pad search entry (`A-Z`, `0-9`, `SPC`, `RUB`, `CLR`, `QWE`/`ABC`, `END`); Game Genie entry uses its 16-letter deck (`A,E,G,I,K,L,N,O,P,S,T,U,V,X,Y,Z`, plus `RUB`, `CLR`, `END`).
4. **Full Mouse UX Support**: Right-click the CRT (or click the wake-on-move **`[MENU]`** pill) to pause, click or drag 10-tick OSD sliders, click **`[X]`** to clear search, click **`[UP ..]`** to navigate folders, and click every live front-panel TV button.
5. **Unified 13-Item Pause & Quick Actions Modal**: Includes `Resume Game`, `Save State <N>`, `Load State <N>` (stays paused on empty slots), `Screenshot`, `VOL < ###% >`, `CRT: <FILTER>`, `TV: <THEME>`, two-step `Reset Game` (with automatic rewind undo snapshot), `Favorite`, inline **`Settings & Controls >`**, **`Tools & Extras >`** (Game Genie Cheats, LAN Netplay, Achievements, Lua 5.4 Scripts, `.nrec`/FM2 Recording), **`Shortcuts & Help >`**, and gold **`MAIN MENU`** back to MetaOS. All menus and prompts start in keyboard mode and switch exclusively to controller mappings on the first controller button press (ignoring OS modifier chords).

---

## :: 06 // SPECIFICATIONS & HEADLESS CLI

| Subsystem | Specification |
| :--- | :--- |
| **CPU** | Ricoh 2A03 / MOS 6502 clean-room core, official + documented unofficial opcodes, cycle-stepped DMA |
| **PPU** | Cycle-accurate 2C02 renderer, NTSC & PAL timing, automatic left-8-pixel overscan blanking detection (`PPUMASK` clip framing) |
| **Audio (APU)** | 5 hardware channels (`Pulse 1`, `Pulse 2`, `Triangle`, `Noise`, `DMC`), high-precision resampling, mute restore, `±5%` step hotkeys |
| **CRT Pipeline** | 6 photorealistic `1092x880` 3D TV cabinets, Q10 `512x240` analog YIQ/comb/RF/VHS shader, 10 presets, 5 masks, universal halation, 3D convex glass LUT, 32-zone Fresnel bezel reflections |
| **Mapper Support** | iNES 1.0 / NES 2.0 (20 mappers): `0` (NROM), `1` (MMC1), `2` (UxROM), `3` (CNROM), `4` (MMC3 IRQ), `5` (MMC5), `7` (AxROM), `9` (MMC2), `10` (MMC4), `11` (Color Dreams), `19` (Namco 163), `24`/`26` (VRC6), `34` (BNROM), `66` (GxROM), `69` (FME-7), `71` (Camerica), `79` (NINA-03/06), `85` (VRC7), `206` (Namco 108/DxROM); banked 8 KB CHR-RAM on mappers `1` and `4` (unbanked on `0` and `2`) |
| **Extras & Tooling** | 30 fps (`~16s`, 480 snapshots) VCR Rewind with reversed audio, TCP Peer-to-Peer Netplay, Embedded Lua 5.4 (`mlua`), Hardware Diagnostic ROM, Headless CI Runner (`--headless`) |

### Headless & Scripting CLI

```bash
# Capture OXIDE RUNNER inside the 1990 Charcoal XBR cabinet
oxidenes --headless --test-game --frames 60 --tv-theme 1a --render-mode cabinet --screenshot runner.png

# Capture OXIDE 3D rewinding via Hold L2 or L1+R1 on the VHS/VCR Deck '91 preset in Stereo '91 Wings
oxidenes --headless --3d-demo --tv-theme 3a --crt-preset vhs-vcr-deck-91 --frames 249 \
  --input-script "wait:30; hold:4:start; wait:180; hold:35:menu:pad_l+menu:pad_r" \
  --render-mode cabinet --screenshot oxide3d_rewind.png

# Override video filter for one session without altering saved config
oxidenes --headless --test-game --filter rf --frames 45 --render-mode crt --screenshot rf_ch3.png

# Run built-in CPU/PPU/APU hardware self-test cartridge
oxidenes --headless --diagnostic-rom --report-json report.json

# Script rewind token, Quick Save/Load, and Pause -> Eject
oxidenes --headless --test-game --frames 60 \
  --input-script "wait:30; hold:15:rewind; tap:menu:quicksave; wait:5; tap:menu:pause"
```

---

## :: 07 // DOCUMENTATION & LEGAL

### Documentation & Guides

- Owner's Handbook & First-Run Walkthrough: [docs/USER_GUIDE.md](docs/USER_GUIDE.md)
- Built-In Cartridges: [docs/THREE_D_CARTRIDGE.md](docs/THREE_D_CARTRIDGE.md) · [docs/TEST_GAME_CARTRIDGE.md](docs/TEST_GAME_CARTRIDGE.md) · [docs/DIAGNOSTIC_CARTRIDGE.md](docs/DIAGNOSTIC_CARTRIDGE.md)
- Troubleshooting & Compatibility Notes: [SUPPORT.md](SUPPORT.md)
- Public Repo Hygiene & Metadata Rules: [docs/IP_COMPLIANCE.md](docs/IP_COMPLIANCE.md) · [docs/ROM_METADATA_POLICY.md](docs/ROM_METADATA_POLICY.md)
- Developer Guidelines: [CONTRIBUTING.md](CONTRIBUTING.md)

### Legal Notice

This is an original, clean-room NES-compatible emulator implementation written from public hardware documentation. No proprietary Nintendo source code, BIOS images, commercial ROMs, copyrighted screenshots, artwork, manuals, or audio assets are included in this repository. Users supply their own legally owned cartridge backups or homebrew `.nes` / `.zip` files.

Public issues and pull requests must never attach commercial ROM images, BIOS dumps, saves from copyrighted software, or proprietary screenshots.

### Credits

- **Original Built-In Cartridges & Screenshots**: `OXIDE RUNNER` (`Mapper 4` multi-bank platformer & 8-subsystem hardware suite), `OXIDE 3D` (pure-6502 banked CHR-RAM 3D engine), Diagnostic ROM, and synthetic homebrew test suites generated cleanly from source.
- **Hardware Reference**: [NESdev Wiki](https://www.nesdev.org/wiki/)
- **Ecosystem Crates**: [minifb](https://crates.io/crates/minifb), [cpal](https://crates.io/crates/cpal), [gilrs](https://crates.io/crates/gilrs), [mlua](https://crates.io/crates/mlua), [serde](https://crates.io/crates/serde)
- **License**: [GNU General Public License v3.0 (GPL-3.0-or-later)](LICENSE)
