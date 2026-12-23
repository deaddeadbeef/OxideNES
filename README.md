<div align="center">

```
================================================================================
   OXIDENES // MODEL OX-90   8-BIT ENTERTAINMENT TELEVISION & METASYSTEM OS
================================================================================
  [ 1990s CURVED CRT CABINET ]   [ AUTO OVERSCAN FRAMING ]   [ PRECISION AUDIO ]
```

# OxideNES — 8-Bit Entertainment Television System

[![Release](https://img.shields.io/github/v/release/deaddeadbeef/OxideNES?style=flat-square&color=00b84f)](https://github.com/deaddeadbeef/OxideNES/releases/latest)
[![Homebrew Tap](https://img.shields.io/badge/Homebrew-deaddeadbeef%2Ftap-f59e0b?style=flat-square)](https://github.com/deaddeadbeef/homebrew-tap)
[![Scoop Bucket](https://img.shields.io/badge/Scoop-deaddeadbeef%2Fscoop--bucket-0ea5e9?style=flat-square)](https://github.com/deaddeadbeef/scoop-bucket)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-3b82f6?style=flat-square)](LICENSE)
[![Built with Rust](https://img.shields.io/badge/Engine-Pure%20Rust-ea580c?style=flat-square)](Cargo.toml)

**A clean-room NES-compatible console & 1990s curved-glass CRT television cabinet engineered in Rust.**  
Designed for couch-first gamepad play, instant state switching, precision 1-unit audio/picture tuning, and zero-hassle `.nes` / `.zip` vault management.

[**01 Showroom**](#-01--showroom--product-tour) · [**02 Setup**](#-02--quick-setup--distribution-channels) · [**03 Quick-Action Controls**](#-03--front-panel--dual-input-quick-reference) · [**04 MetaOS Vault**](#-04--metaos-vault--virtual-keyboard) · [**05 Technical Specs**](#-05--hardware--system-specifications) · [**06 Support & Legal**](#-06--support--legal)

</div>

---

## :: 01 // SHOWROOM & PRODUCT TOUR

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/01_crt_gameplay.png" alt="OxideNES 1990s CRT gameplay with curved glass, phosphor halation, bezel glow, and automatic overscan framing" width="100%" />
      <br />
      <b>CHANNEL 03 · TRINITRON-CLASS CRT TUBE</b><br />
      <sub>Curved glass glare, phosphor bloom, halation glow, bezel reflections & automatic left-8 overscan framing (`OXIDE RUNNER`).</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/02_metaos_vkb.png" alt="MetaOS ALL GAMES shelf displaying symlinked .nes and .zip cartridges with the 1980s virtual keyboard open" width="100%" />
      <br />
      <b>METAOS · ALL GAMES &amp; 1980s VIRTUAL KEYBOARD</b><br />
      <sub>Centralized `.nes` + `.zip` symlink vault with full D-pad character entry — zero physical keyboard required.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/03_pause_quick_actions.png" alt="In-game Pause Menu displaying Quick Actions, live slot thumbnail, last-saved indicator, and Eject Cartridge" width="100%" />
      <br />
      <b>SYSTEM MENU · QUICK ACTIONS &amp; EJECT</b><br />
      <sub>Live 64×60 slot preview, one-tap Quick Save, Load Last Saved State, Screenshot, ±1 Volume, CRT toggle &amp; Eject to MetaOS.</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/04_90s_tv_osd.png" alt="1990s lime-green TV Volume OSD bar incremented by single units over Settings" width="100%" />
      <br />
      <b>TELEVISION OSD · PRECISION 1-UNIT TUNING</b><br />
      <sub>Authentic 1990s phosphor-green 32-pipe OSD bars with fine `±1` volume control from keyboard, menus, or TV bezel buttons.</sub>
    </td>
  </tr>
</table>

---

## :: 02 // QUICK SETUP & DISTRIBUTION CHANNELS

### Option A — macOS Homebrew Tap (Recommended)

```bash
brew tap deaddeadbeef/tap
brew install --cask oxidenes
```

Upgrade whenever a new release ships:

```bash
brew update && brew upgrade --cask oxidenes
```

> **macOS First-Run Note:** Unsigned open-source builds installed from Homebrew cask remove quarantine automatically on cask install. If running a standalone `.dmg` directly, control-click `OxideNES.app` -> **Open** once.

### Option B — Windows (`Scoop`, `.msi`, & Portable `.zip`)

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

### Option C — Linux & Steam Deck (`.AppImage`, `.flatpak`, `.deb`, `.tar.gz`, Homebrew)

Every release ships desktop-ready packages with full icon, launcher, and `.nes` MIME registration on [GitHub Releases](https://github.com/deaddeadbeef/OxideNES/releases/latest):

| Channel | Command / File | Highlights |
| :--- | :--- | :--- |
| **AppImage** (Universal / SteamOS) | `chmod +x OxideNES-linux-x86_64.AppImage && ./OxideNES-linux-x86_64.AppImage` | Single portable executable for Ubuntu, Fedora, Arch, and Steam Deck |
| **Flatpak** (Steam Deck / Sandboxed) | `flatpak install --user OxideNES-linux-x86_64.flatpak` | Sandboxed desktop app (`io.github.deaddeadbeef.OxideNES`) for GUI stores & Steam Deck |
| **Debian / Ubuntu / Mint / Pop!_OS** | `sudo apt install ./oxidenes_<ver>_amd64.deb` | Native system install with desktop entry, AppStream metadata & `.nes` association |
| **Portable Tarball / Linuxbrew** | `OxideNES-linux-x86_64.tar.gz` or `brew install --cask deaddeadbeef/tap/oxidenes` | Includes `./install-desktop.sh` (`~/.local`) or standalone `oxidenes-linux-x64` CLI binary |

### Option D — Build From Source

```bash
git clone https://github.com/deaddeadbeef/OxideNES.git
cd OxideNES
cargo run --release
```

On first launch with zero external cartridges, **MetaOS** boots cleanly inside the CRT television and includes two built-in original cartridges right on **Home**: **OXIDE RUNNER** — a 3-stage playable MMC3 (`Mapper 4`) platformer (stationary IRQ-split HUD, 2-player co-op spark, 5-channel + DPCM soundtrack, built-in achievements, and Battery SRAM) paired with an 8-subsystem self-verifying Hardware Suite — and **OXIDE 3D** (3D wireframe showcase), alongside a headless diagnostic cartridge (`--diagnostic-rom`).

---

## :: 03 // FRONT PANEL & DUAL-INPUT QUICK REFERENCE

```
+-----------------------------------------------------------------------------+
|  INSTANT STATE & SYSTEM COMMANDS (ACTIVE GAMEPLAY OR PAUSE OVERLAY)         |
+---------------------------+------------------------+------------------------+
|  FUNCTION                 |  KEYBOARD COMBO        |  CONTROLLER COMBO      |
+---------------------------+------------------------+------------------------+
|  Quick Save Current Slot  |  R, F5, or Ctrl/Cmd+S  |  R (or ZR)             |
|  Load Last Saved State    |  L, F9, Ctrl/Cmd+Sh+S  |  L (or ZL)             |
|  Select Save Slot (1..5)  |  1..5 / Ctrl+1..5 / F2 |  Pause LF/RT, TV CH-/+ |
|  Pause & Quick Actions    |  Esc  or  Ctrl/Cmd + P |  Home / Tap Start+Sel  |
|  Eject Cartridge -> Menu  |  Ctrl/Cmd + E / Pause  |  Hold Start+Select(1s) |
|  Save PNG Screenshot      |  Ctrl/Cmd + Shift + P  |  Pause > SCREENSHOT    |
|  Volume Down / Up (±1)    |  Shift + - / Shift + = |  TV Bezel VOL - / +    |
|  Mute / Restore Audio     |  M                     |  Pause > VOL (Confirm) |
|  CRT Shader On / Off      |  F1                    |  Pause > CRT: ON/OFF   |
|  Cycle TV Cabinet Theme   |  Shift + F1            |  Pause / TV & Controls |
|  Toggle TV Power (Standby)|  Ctrl+Alt+P / Cmd+Opt+P|  Click TV POWER Button |
|  VCR Rewind (hold)        |  Backspace             |  Hold L + R (L1+R1)    |
|  Fast Forward (hold)      |  Tab                   |  -                     |
+---------------------------+------------------------+------------------------+
```

> **Instant `R` Save, `L` Load & `Hold L + R` VCR Rewind:** Each cartridge automatically remembers its most recently saved slot (`last_saved_slot`). Tap **`R`** to save the current slot or **`L`** to restore the last saved state during gameplay or from the Pause screen (both on controller shoulder triggers and keyboard when `L`/`R` are not custom-bound to a joypad button). Hold **`L + R`** together (`L1+R1`, `LB+RB`, or `ZL+ZR`) during gameplay to engage multi-speed VCR Rewind with helical-scan tracking effects and reversed audio, releasing right before death to resume cleanly.

### 1990s TV Bezel Controls

Every physical button along the bottom television grille is live and clickable:
- **`PWR`** — Toggles **TV Power / Standby** from any screen (MetaOS, Gameplay, Pause, or Quick Overlay): saves battery SRAM, collapses the CRT beam into smoked reflective glass with a red standby LED, and pauses audio/emulation. Only clicking `POWER` or pressing `Ctrl+Alt+P` (`Cmd+Option+P` on macOS) turns the TV back on.
- **`AV`** — Toggles **In-Game Pause & Quick Actions** on and off during gameplay, or switches between **Home** and **All Games** in MetaOS.
- **`VOL -` / `VOL +`** — Fine **1-unit** (`±1`) audio step per click, or hold to ramp smoothly with the lime-green 32-pipe OSD.
- **`CH -` / `CH +`** — Cycles Save Slots `1..5` during gameplay or navigates menu cursors.

Switch live between 6 photorealistic late-80s / early-90s cabinets (`1a` Charcoal XBR, `1b` Titanium Hi-Fi, `2a` Walnut & Silver, `2b` Rosewood & Brass, `3a` Stereo91 Wings, `3b` Anthracite Visor) via **TV & Controls**, the **Pause** menu, **`Shift+F1`**, or `--tv-theme <THEME>`.

### Gamepad Layouts (`Settings > Input`)

| Function | Standard / Switch-Style (Default) | Alternative (Super-Style) | Keyboard Player 1 | Keyboard Player 2 |
| :--- | :--- | :--- | :--- | :--- |
| **Confirm / Cancel** | `A` / `B` (Switch convention) | `A` / `B` | `K` / `J` | `Period` / `Comma` |
| **NES A / NES B** | `A` / `B` face buttons | `B` / `Y` face buttons | `K` / `J` | `Period` / `Comma` |
| **Turbo A / Turbo B** | `X` / `Y` (~15 Hz) | `A` / `X` (~15 Hz) | `Z` / `X` | `;` / `'` |
| **Start / Select** | `Start` / `Select` | `Start` / `Select` | `Enter` / `Right Shift` | `/` / `Right Ctrl` |
| **Save / Load State** | `R` / `L` triggers | `R` / `L` triggers | `R` / `L` (or `F5` / `F9`) | — |
| **D-Pad / Stick** | D-Pad or Analog Stick | D-Pad or Analog Stick | `WASD` | `Arrows` |

---

## :: 04 // METAOS GAME SHELF & VIRTUAL KEYBOARD

1. **Intuitive 1980s Console Navigation**
   - Point at any game on **Home** (including built-in **OXIDE RUNNER** and **OXIDE 3D**) or **All Games** and press **`A` / `Start`** to launch right away (or pick **Continue Save** / **Start Over** when saves exist). Press **`Select`** to step downward or wrap cleanly around top/bottom edges with zero dead ends.
2. **Centralized Symlink Library (`~/.nes-emulator/roms/`)**
   - Pick **Find My Games** once—or drop `.nes` / `.zip` files onto the TV—and a background scan indexes every cartridge cleanly via symlinks without duplicating files on disk.
3. **Game Info (`►`)**
   - Press **`D-Pad Right`** on any cartridge to inspect iNES mapper ID, PRG/CHR ROM sizes, mirroring mode, battery status, and live **64×60 save-slot thumbnails** across all 5 slots.
4. **1980s Full-Screen Virtual Keyboard**
   - Push **`Up`** onto the **`SEARCH:`** bar and press **`A`** (or press **`X`/`North`**, or click **`SEARCH:`**) in **All Games** or Game Genie entry to summon the CRT-styled virtual keyboard (`A-Z`, `0-9`, `SPC`, `RUB`, `CLR`, `QWE`/`ABC` layout toggle, and `END`) navigable solely by gamepad D-pad.
5. **Clean-Room In-Game Pause Menu**
   - Organized into a dedicated **Quick Actions** column (`Resume Game`, `Quick Save <N>`, `Load Last [N]`, `Screenshot`, `VOL ±1%`, `CRT On/Off`, `TV Theme`, `Reset Game`), side-by-side **Save-Slot Thumbnail Card**, **Tools & Extras** (Game Genie Cheats, LAN Netplay, Achievements, Lua Scripts, `.nrec`/FM2 Input Recording), **Controls & Shortcuts**, and gold **Eject Cartridge** back to MetaOS.

---

## :: 05 // HARDWARE & SYSTEM SPECIFICATIONS

| Subsystem | Specification |
| :--- | :--- |
| **CPU** | Ricoh 2A03 / MOS 6502 clean-room core, official + documented unofficial opcodes, cycle-stepped DMA |
| **PPU** | Cycle-accurate 2C02 renderer, NTSC & PAL timing, automatic left-8-pixel overscan blanking detection (`PPUMASK` clip framing with zero black left edge stripe) |
| **Audio (APU)** | 5 hardware channels (`Pulse 1`, `Pulse 2`, `Triangle`, `Noise`, `DMC`), high-precision resampling clock sync, mute restore & `1%` granularity mixer |
| **CRT Cabinet & Glow** | 6 procedural late-80s/early-90s TV cabinets, curved 4:3 glass tube, RGB aperture/slot mask, chromatic aberration, phosphor bloom, universal halation, and 32-zone Fresnel bezel reflections |
| **Mapper Support** | iNES 1.0 / NES 2.0: `NROM (0)`, `MMC1 (1)`, `UxROM (2)`, `CNROM (3)`, `MMC3 (4)` with scanline IRQ, `AxROM (7)`, `MMC2 (9)`, `Color Dreams (11)`, `GxROM (66)`, `Camerica (71)` |
| **Extras & Tooling** | Live Rewind (~600-frame ring buffer), TCP Peer-to-Peer Netplay, Embedded Lua 5.4 Scripting (`mlua`), Hardware Diagnostic Cartridge, Headless CI Runner (`--headless`) |

### Headless & Scripting CLI

```bash
# Run built-in OXIDE RUNNER headlessly and capture CRT cabinet output (override theme with --tv-theme)
oxidenes --headless --test-game --frames 60 --tv-theme 2a --render-mode cabinet --screenshot frame.png

# Run built-in CPU/PPU/APU hardware self-test cartridge
oxidenes --headless --diagnostic-rom --report-json report.json

# Script MetaOS menu navigation, Quick Save/Load, and Pause -> Eject
oxidenes --headless --test-game --frames 40 \
  --input-script "wait:15; tap:start; wait:10; tap:menu:quicksave; wait:5; tap:menu:pause"
```

---

## :: 06 // SUPPORT & LEGAL

### Documentation & Guides

- Owner's Handbook & First-Run Walkthrough: [docs/USER_GUIDE.md](docs/USER_GUIDE.md)
- Troubleshooting & Compatibility Notes: [SUPPORT.md](SUPPORT.md)
- Public Repo Hygiene & Metadata Rules: [docs/IP_COMPLIANCE.md](docs/IP_COMPLIANCE.md) · [docs/ROM_METADATA_POLICY.md](docs/ROM_METADATA_POLICY.md)
- Developer Guidelines: [CONTRIBUTING.md](CONTRIBUTING.md)

### Legal Notice

This is an original, clean-room NES-compatible emulator implementation written from public hardware documentation. No proprietary Nintendo source code, BIOS images, commercial ROMs, copyrighted screenshots, artwork, manuals, or audio assets are included in this repository. Users supply their own legally owned cartridge backups or homebrew `.nes` / `.zip` files.

Public issues and pull requests must never attach commercial ROM images, BIOS dumps, saves from copyrighted software, or proprietary screenshots.

### Credits

- **Original Built-In Cartridges & Screenshots** — `OXIDE RUNNER` (`Mapper 4` multi-bank playable game & 8-subsystem hardware suite), Diagnostic ROM, and synthetic homebrew test suites generated cleanly from source.
- **Hardware Reference** — [NESdev Wiki](https://www.nesdev.org/wiki/)
- **Ecosystem Crates** — [minifb](https://crates.io/crates/minifb), [cpal](https://crates.io/crates/cpal), [gilrs](https://crates.io/crates/gilrs), [mlua](https://crates.io/crates/mlua), [serde](https://crates.io/crates/serde)
- **License** — [GNU General Public License v3.0 (GPL-3.0-or-later)](LICENSE)
