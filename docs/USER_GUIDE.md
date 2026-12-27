# OxideNES User Guide

OxideNES is a NES-compatible emulator. It does not include game ROMs, BIOS files, screenshots, artwork, music, or other third-party game assets. Use only ROM files that you are legally allowed to use.

## Install

### Homebrew (Recommended — macOS & Linux)

Install both `OxideNES.app` (`/Applications/OxideNES.app`, automatically stripped of `com.apple.quarantine` via `postflight_steps`) and the `oxidenes` CLI command via the official [`deaddeadbeef/homebrew-tap`](https://github.com/deaddeadbeef/homebrew-tap):

```bash
brew install --cask deaddeadbeef/tap/oxidenes
```

To manage upgrades with short commands:

```bash
brew tap deaddeadbeef/tap
brew trust deaddeadbeef/tap
brew upgrade --cask oxidenes
```

To uninstall (`--zap` also removes `~/.nes-emulator`):

```bash
brew uninstall --cask oxidenes
brew uninstall --cask --zap oxidenes
```

### Windows Scoop Bucket (Recommended on Windows)

Install cleanly into user space with automatic Start Menu shortcuts and upgrades via [`deaddeadbeef/scoop-bucket`](https://github.com/deaddeadbeef/scoop-bucket):

```powershell
scoop bucket add deaddeadbeef https://github.com/deaddeadbeef/scoop-bucket
scoop install oxidenes
```

To upgrade later:

```powershell
scoop update && scoop update oxidenes
```

### Pre-built Releases

Grab the latest release from the GitHub Releases page. Current release artifact names are:

| Platform | Artifacts |
| --- | --- |
| Windows x64 | `oxidenes-<version>-x86_64.msi` (Desktop + Start Menu shortcuts, CRT icon, `.nes` handler), `OxideNES-windows-x64.zip` (portable), and `oxidenes-windows-x64.exe` |
| Linux x64 | `OxideNES-linux-x86_64.AppImage`, `oxidenes_<version>_amd64.deb`, `OxideNES-linux-x86_64.flatpak`, `OxideNES-linux-x86_64.tar.gz`, and standalone `oxidenes-linux-x64` |
| macOS Apple Silicon | `OxideNES-macos-arm64.dmg`, `OxideNES-macos-arm64.app.zip`, and standalone `oxidenes-macos-arm64` |

If macOS Gatekeeper warns on a manually fetched `.dmg` from your browser, install via Homebrew above instead or run `xattr -dr com.apple.quarantine ~/Downloads/OxideNES-macos-arm64.dmg` once before mounting.

### Build From Source

Install Rust with `rustup`, then run:

```bash
cargo build --release
```

The release binary is written to `target/release/oxidenes` on Linux/macOS or `target/release/oxidenes.exe` on Windows.

On macOS, assemble the native `OxideNES.app` bundle (with AppKit Menu Bar, `.nes` Finder registration, multi-resolution `OxideNES.icns`, and `.dmg` image):

```bash
python3 scripts/build_macos_bundle.py \
  --binary target/release/oxidenes \
  --output-dir target/macos-bundle \
  --arch arm64 \
  --build-dmg \
  --verify
```

### Linux Dependencies

For Ubuntu or Debian-style systems, install build dependencies before compiling:

```bash
sudo apt-get update
sudo apt-get install -y libudev-dev pkg-config libasound2-dev libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev
```

Runtime packages vary by distribution, but audio, gamepad, X11, Wayland, cursor, and keyboard-common libraries must be available.

## Windows & macOS Feature Parity

OxideNES maintains full feature parity across its Windows (Win32 / MSI) and macOS (AppKit `.app` / `.dmg`) desktop builds:

| Feature | Windows (`oxidenes.exe` / `.msi`) | macOS (`OxideNES.app` / `.dmg`) |
| --- | --- | --- |
| Live window drag-and-drop (`.nes`, `.zip`, `.nes.link` & folder, Menu + Game) | Win32 `WM_DROPFILES` (`DragAcceptFiles`) | AppKit `NSDraggingDestination` on window & `MTKView` |
| Central ROM Vault (`~/.nes-emulator/roms`) | Symlink -> `.nes.link` fallback + `explorer.exe` reveal | APFS symlinks + Finder reveal (`Cmd+Shift+L`) |
| Native file & folder open dialogs | WinForms `OpenFileDialog` (`*.nes;*.zip`) / `FolderBrowserDialog` | AppKit `NSOpenPanel` (in-process `.nes`/`.zip`) |
| Desktop Menu Bar / Shell actions | Matching `Ctrl+*` shortcuts everywhere | Native AppKit Menu Bar + `Cmd+*` shortcuts |
| Fullscreen display resolution & toggle | `GetSystemMetrics` + `F11` / `Alt+Enter` | `NSScreen` + `F11` / `Alt+Enter` / `Ctrl+Cmd+F` |
| Auto small-screen window fitting (default `1092 x 880`) | `MonitorFromWindow` / `SPI_GETWORKAREA` + `HALFTONE` + anti-moire downscale | `visibleFrame` + `backingScaleFactor` (Retina keeps full `1092 x 880`) |
| High-precision 60 Hz frame pacing | `timeBeginPeriod(1)` | `NSActivityLatencyCritical` (App Nap suppressed) |
| Application icon & `.nes` / `.zip` launch integration | Procedural CRT `.ico` in `build.rs` + MSI `.nes` ProgId | Multi-size `OxideNES.icns` + `Info.plist` + AppleEvent `odoc` |
| Auto-updater & Release URL opening | Prefers `.msi` / `.exe` + `cmd /C start` | Prefers `.dmg` / `.app.zip` + `NSWorkspace openURL` |
| Installer packaging & CI smoke checks | WiX `.msi` + `windows-installer` smoke job | `OxideNES.app` / `.dmg` + `macos-installer` smoke job |

## First Run & MetaOS Home

OxideNES boots directly to the **MetaOS Home** screen without blocking on a folder setup screen. Every `.nes` ROM and `.zip` ROM archive discovered anywhere on your system is automatically symlinked into your central **ROM Library** (`~/.nes-emulator/roms`) so one scan covers your whole collection without duplicating files. On Home you will find your pinned **Favorites**, **Recent** cartridges, an empty-library onboarding guide when no external ROMs are linked yet, and a clean 6-item launcher block:

- **PLAY OXIDE RUNNER** — Launches the built-in original MMC3 (`Mapper 4`) platformer and hardware verification cartridge immediately (or opens Cartridge Inspector when save states exist).
- **PLAY OXIDE 3D** — Launches the built-in original 3D wireframe showcase cartridge immediately (or opens Cartridge Inspector when save states exist).
- **ALL GAMES** (`[N]` total cartridge count including the 2 built-ins / `[BUSY]` live badge) — The unified centralized library displaying both built-in cartridges plus all symlinked ROMs from everywhere (`~/.nes-emulator/roms` vault plus any unlinked stragglers from active/watched folders, using `.library_index.json` v2 metadata caching and filtering out non-ROM `.zip` archives). Type letters, digits, `:`, `_`, or `/` (`Backspace` edits) for separator-insensitive fuzzy, acronym, subsequence, and origin-path search (e.g., typing `downloads`, `dropbox`, or `openemu`) ranked by relevance, or structured tokens like `m:4`, `mapper:4`, `mapper 2`, `is:zip`, `zip`, `is:fav`, `has:save`, `has:sram`, `link`, `copy`, or `broken`. Press `F5` (or click `[FIND]` in the header) to rescan all folders without leaving the library, press `Right` to inspect cartridge metadata & save thumbnails, `Tab` to toggle favorites, and `Del` to unlink a symlinked ROM cleanly while leaving the source `.nes` or `.zip` file untouched. The selected row shows an origin provenance banner (`FROM: ~/...`, `ZIP: ~/...`, `BROKEN: ...`, `VAULT: LOCAL ROM COPY`, or `BUILT-IN TEST CARTRIDGE`) alongside provenance/slot badges (`[S]` saved, `[Z]` `.zip` archive/pack, `[L]` symlink/pointer, `M#` mapper, `[!LINK]` broken link).
- **FIND MY GAMES** (`[AUTO]` / `[FIND]` / `[BUSY]`) - Triggers a two-stage sweep: Stage 1 checks priority ROM folders, Downloads, Desktop, Documents, OneDrive, sibling emulators (including Windows `scoop\persist` and `%APPDATA%` / `%LOCALAPPDATA%`), and top-level game/ROM folders on every mounted drive (`C:\`, `D:\`, `E:\`, `/Volumes`, `/media`) so games appear right away, while Stage 2 sweeps `$HOME` and secondary/external volumes in the background (skipping OS/cache/dev trees and unhydrated cloud placeholders).
- **OPEN GAME FILE...** — Optional manual picker (`Ctrl+O` / `Cmd+O` or `[OPEN]` in **ALL GAMES**) for opening or linking an extra `.nes` file, `.zip` archive, or folder (falling back to the CRT file browser if cancelled or unavailable). Opening or dropping external `.nes`/`.zip` files or folders links them straight into the vault.
- **TV & CONTROLS** — Audio, video/CRT filters (including universal scene-normalized CRT halation and ambient bezel glow), input remapping, and **Vault & Sync** maintenance.

Selecting a `.nes` file, `.zip` archive, or virtual `.nes.link` pack entry with saved slots or inspecting it (`Right`) from **ALL GAMES** opens the **Cartridge Inspector** (automatically attempting instant self-healing if a link target moved), displaying iNES/RomDB metadata (mapper, PRG/CHR sizes, mirroring, battery flag), link provenance (`SRC: SYMLINK`, `SRC: ZIP LINK`, `SRC: ZIP ARCHIVE`, `SRC: VAULT COPY`, or `SRC: BROKEN LINK`), a framed `64x60` thumbnail preview of the selected save slot (`.thumb`), and actions to **RESUME SAVE [SLOT N]** (cycle slots with Left/Right), **START FRESH**, **FAVORITE**, **UNLINK (KEEP ROM)** / **CONSOLIDATE COPY** (turns a symlink or `.zip` member pointer into a standalone `.nes` vault copy), **HEAL LINK** / **REMOVE BROKEN LINK** (on broken links), or **DELETE COPY** (requires confirmation).

| Action | Keyboard | Mouse / Controller |
| --- | --- | --- |
| Move selection | Arrow keys or WASD | Mouse hover, TV `CH` buttons, or D-pad / Left Stick |
| Open / Launch | Enter or K (`Right` opens Game Info) | Left-click row or East/A button / Start |
| Rescan all ROMs | `F5` (Home / All Games) or `Ctrl+Shift+R` / `Cmd+Shift+R` | Click `[FIND]` header in All Games or `FIND MY GAMES` on Home |
| Go back | Escape (`Esc`) or J (`Backspace`/J up folder in Browsers; `Esc` cancels Setup) | Right-click, outside modal click, TV `POWER` (in submenus), or South/B |
| Add extra ROM or folder | Ctrl+O / Cmd+O | Click `[OPEN]` in All Games or OS File Menu (`Add Extra ROM or Folder...`) |
| Toggle Favorite | F (Home/Inspector/Browser) / Tab (All Games) | West/Y button |
| Link file, `.zip`, or folder into vault | L (CRT File Browser) | — |
| Unlink symlink / open Delete prompt | Del (All Games) | — |
| Cycle folder bookmarks (File Browser) | Tab | Select |

### Ejecting a Cartridge & Returning to MetaOS

You can eject an active cartridge back to **MetaOS Home** (automatically saving battery-backed SRAM) in any of five ways:

1. **Pause Menu**: Press `Esc` (or `Ctrl+P` / `Cmd+P`), choose **MAIN MENU** at the bottom of the Pause Menu, and press `Enter` / `K` (or left-click it).
2. **Shortcut / Menu Bar**: Press `Cmd+E` (`Emulation > Eject Cartridge`) or `Cmd+W` (`File > Close ROM to MetaOS`) on macOS, or `Ctrl+E` / `Ctrl+W` on Windows and Linux.
3. **CRT TV Front Panel**: Click the TV bezel's **POWER** button at any time during gameplay.
4. **Controller Pause Menu**: Press `R3` (Right Stick click), quick-tap `Start+Select`, or press `Home`/`Guide` during gameplay to open the Pause & Quick Actions menu and select **MAIN MENU**.
5. **Controller Combo**: Hold `Start+Select` for ~1 second during gameplay until the **RETURNING TO MAIN MENU** bar fills.

> **Automatic Controller vs Keyboard Prompts:** OxideNES starts in keyboard UI mode and switches exclusively to controller mappings and prompts on your first controller button press (ignoring pure modifier keys and OS chords like `Cmd+Shift+4`). Pressing any normal keyboard key switches prompts back to keyboard mappings.

You can also launch a specific ROM or `.zip` archive directly (including symlinks and `.nes.link` pointers):

```bash
oxidenes path/to/game.nes
oxidenes path/to/game.zip
```

To configure vault maintenance or background folder watching inside OxideNES, open **TV & CONTROLS > Vault & Sync** (or launch **FIND MY GAMES** right from Home / `F5`). The screen displays the vault path, active folder, and watched root count.

| Action | Result |
| --- | --- |
| Auto-Discover ROMs | Enabled on fresh user configs; automatically sweeps on startup (`$HOME`, high-probability folders, sibling emulators, external volumes) and watches priority folders off-thread using `.library_index.json` v2 `(size, mtime)` fingerprints to skip re-reading unchanged `.nes` and `.zip` files |
| Scan & Link Now | Validates iNES headers (`NES\x1A`) inside `.nes` and `.zip` files with the incremental metadata cache, deduplicates by CRC32, creates symlinks for `.nes` / single-ROM `.zip` archives and virtual `.nes.link` pointers for multi-ROM `.zip` packs, and heals broken links if source files moved (`F5` / `Ctrl+Shift+R` / `Cmd+Shift+R`) |
| Add Watch Folder | Adds an extra source folder to watch during discovery scans (`Del` clears custom watch folders) |
| Import Folder: Symlink | Recursively links subdirectories (up to depth 6) into the vault via OS symlinks or `.nes.link` fallback (supporting `.zip` archives) and makes the vault active |
| Import Folder: Copy | Recursively copies `.nes` files (and extracts valid `.nes` ROMs from `.zip` archives) into the vault and makes the vault active |
| Open Library Folder | Reveals `~/.nes-emulator/roms` in Finder or File Explorer (`Ctrl+Shift+L` / `Cmd+Shift+L`) |
| Clean Broken Links | Removes dangling vault symlinks whose target files no longer exist |
| Restore Dismissed | Clears the `dismissed` flag in `.library_index.json` so previously unlinked ROMs can be discovered again |
| Choose Active Folder | Uses the selected folder directly without copying or linking its files |

Whenever you unlink a ROM via `Del` / `Unlink (Keep ROM)` or delete a managed symlink externally in Finder / File Explorer, OxideNES records its path (including virtual pack member `zip::entry` specs) and CRC32 as `dismissed` in `.library_index.json` so background scans never re-create deleted links behind your back. When Auto-Discover ROMs is active (or when picking/dropping a folder explicitly), external `.nes` / `.zip` files and folders automatically link into the vault (deduplicating by CRC32) and promote canonical vault paths in recents and favorites; pressing `L` on a `.nes`, `.zip`, or folder in the CRT File Browser also links it immediately and clears any prior dismissal. Broken links additionally attempt instant on-demand self-healing across watched roots whenever inspected or launched.

In either import or folder picker, navigate with the arrow keys and Enter, use Backspace
to move to the parent folder, and press Tab to select or import the current folder. Escape
cancels and returns to Vault & Sync settings.

The equivalent command-line tools are:

```bash
oxidenes --discover-roms
oxidenes --discover-roms path/to/rom-folder
oxidenes --clean-broken-links
oxidenes --restore-dismissed-roms
oxidenes --import-roms path/to/rom-folder --import-mode copy
oxidenes --import-roms path/to/rom-folder --import-mode symlink
```

On Windows without Developer Mode enabled, OxideNES automatically falls back from
symlinks to cross-platform `.nes.link` pointer files so every discovery and MetaOS
vault feature works identically to macOS and Linux.

## Controls

Input bindings and presets can be changed in-app from `Settings > Input` (`[KB P1]` offers `[WASD + J/K]` and `[ARROWS+Z/X]`; `[KB P2]` offers `[ARROWS+./,]` and `[IJKL + ./,]`). Defaults are:

| Action | Keyboard P1 (`[WASD + J/K]`) | Keyboard P2 (`[ARROWS+./,]`) | Controller (Standard) |
| --- | --- | --- | --- |
| D-pad | WASD (or Arrows solo) | Arrow keys | D-pad or left stick |
| A | K | Period | East (`A`) button |
| B | J | Comma | South (`B`) button |
| Start | Enter | Slash | Start |
| Select | Right Shift | Right Ctrl | Select |
| Turbo A | I | Semicolon | North (`X`) button |
| Turbo B | U | Apostrophe | West (`Y`) button |
| Save / Rewind / Fast-Forward | R / Backspace / Tab | - | Tap `R1` / Hold `L2` or `L1+R1` / Hold `R2` |

Menu controls:

| Action | Keyboard | Mouse / Controller |
| --- | --- | --- |
| Move | Arrow keys or WASD | Mouse hover, TV `CH v/^`, or D-pad / Left Stick |
| Confirm/open | Enter or K | Left-click row, East (`A`) button, or Start |
| Back / Step up folder | Escape (`Esc`) or J (`Backspace`/J up folder in Browsers; `Esc` closes VKB or cancels Setup) | Right-click, outside modal click, or South (`B`, steps up in Browsers) |
| Switch Input Settings tabs / Page | `[` / `]` or `Tab` (`Page Up` / `Page Down`) | `L1` / `R1` or `Select` |
| Focus Search (`All Games`) | `/` or unbound `Space` | `North` (`X`/`Y`) or `Up + A` |
| Favorite / Clear watch / Scan | `F` / `Del` (row 2 in Library) / `F5` | `West` (`Y`/`X`) favorite/clear, `North` (`X`/`Y`) scan/link in Library & Browser |
| Select current folder in setup | Tab | Select |

> **CRT TV Front-Panel Buttons:** Click `POWER` to eject an active game (or return Home from submenus, or toggle CRT Standby on Home), `AV` to toggle Pause in-game or switch between Home and All Games in MetaOS, `VOL -/+` to step audio volume by 1%, and `CH v/^` to cycle save slots 1–5 in gameplay or step menu selection.

Desktop & gameplay shortcuts (Windows `Ctrl` and macOS `Cmd` / Menu Bar):

| Key / Shortcut | Action |
| --- | --- |
| Escape | Pause menu (`MAIN MENU` to return to MetaOS) |
| Ctrl+E / Cmd+E | Return to MetaOS `MAIN MENU` (auto-saves SRAM) |
| Ctrl+W / Cmd+W | Return to MetaOS `MAIN MENU` (auto-saves SRAM) |
| Ctrl+O / Cmd+O | Add extra ROM or folder via native picker |
| Ctrl+Shift+O / Cmd+Shift+O | Link / watch ROM folder via native picker |
| Ctrl+T / Cmd+T | Launch `OXIDE RUNNER` |
| Ctrl+D / Cmd+D | Launch `OXIDE 3D` |
| Ctrl+L / Cmd+L | Open centralized ROM Library (`ALL GAMES`) |
| Ctrl+Shift+L / Cmd+Shift+L | Show ROM Vault in Explorer / Finder |
| F5 (in menu) / Ctrl+Shift+R / Cmd+Shift+R | Scan & link all ROMs into centralized Library |
| Ctrl+P / Cmd+P | Toggle Pause / Resume |
| Ctrl+Alt+P / Cmd+Option+P | Toggle TV Power (Standby), same as clicking the TV `POWER` button |
| Ctrl+R / Cmd+R / F7 | Reset loaded game |
| R / F5 / Ctrl+S / Cmd+S (in game) | Quick Save state to current slot (at any time in game) |
| F9 / Ctrl+Shift+S / Cmd+Shift+S | Open Pause focused on `LOAD STATE`; press again while paused to load with VCR Rewind undo (`L` / `L1` are inert during unpaused play) |
| 1–5 / Ctrl+1..5 / Cmd+1..5 / F2-F4, F6 | Select save slot 1–5 (Pause menu `L1/R1` & TV `CH` also cycle slots 1–5) |
| Ctrl+Shift+P / Cmd+Shift+P / F8 | Save PNG screenshot |
| Ctrl+, / Cmd+, | Open Settings |
| Ctrl+Q / Cmd+Q | Quit application (auto-saves SRAM) |
| F1 | Toggle CRT filter |
| Shift+F1 | Cycle TV cabinet theme (6 late-80s / early-90s photorealistic cabinets) |
| F10 | Cycle performance overlay |
| F11 / Alt+Enter / Ctrl+Cmd+F | Toggle fullscreen |
| F12 | Toggle help overlay (press `Esc`, `Enter`, `F12`, P1 `B`/`J`, any gamepad face/menu button, or click to close) |
| Backspace | VCR Rewind while held (1x -> 2x -> 4x shuttle with reversed audio) |
| Tab | Fast forward (4x) while held |
| M | Toggle mute |
| - / = | Decrease/increase audio volume (±5%) |
| Shift + - / = | Decrease/increase brightness (±5) |
| [ / ] | Decrease/increase contrast |
| Shift+R | Start/stop input recording |
| Shift+P | Start/stop input playback |
| Tap `R1` / `RB` | Quick Save current slot during gameplay |
| Hold `L2` / `LT` or Hold `L1 + R1` | VCR Rewind while held (`1x -> 2x -> 4x`); release to resume |
| Hold `R2` / `RT` | Fast forward (4x) while held |
| `R3` (Right Stick click), `Start+Select` tap, or `Guide`/`Home` | Toggle Pause & Quick Actions menu open or resumed |
| Start+Select held (~1s) | Return to MetaOS `MAIN MENU` from gameplay or Pause |

> **macOS Controller Home Button & Focus Loss:** For a conflict-free single-button Pause on macOS, press `R3` (Right Stick click) or quick-tap `Start+Select`. If macOS Control Center or another overlay steals focus during single-player play, OxideNES automatically pauses and clears held inputs (`PAUSED (FOCUS LOST)`). To stop macOS from opening Control Center or Games when pressing the physical `Home` button and let `Home` reach OxideNES, open `System Settings > Game Controllers` and turn off `Controller Shortcuts` (`Enable Home Button Actions`). `OxideNES.app` intentionally opts out of macOS Game Mode (`LSSupportsGameMode = false`, `public.app-category.entertainment`) to prevent `gamepolicyd` CPU, CoreAudio, and GPU-clock throttling.

## Data Locations

OxideNES stores user data under the user's home directory:

| Platform | Base directory |
| --- | --- |
| Windows | `%USERPROFILE%\.nes-emulator` |
| Linux/macOS | `~/.nes-emulator` |

Important files and folders:

| Path under base directory | Purpose |
| --- | --- |
| `config.json` | Settings, input bindings, recent games, favorites, selected & watched ROM folders, `auto_discover_roms` (enabled by default for new configs) |
| `roms/` | Central ROM vault storing copies, OS symlinks, `.nes.link` pointers, and `.library_index.json` v2 (incremental file fingerprint cache, CRC32 dedup & dismissal index) |
| `romdb.json` | Optional user ROM metadata overrides |
| `saves/` | Save states, thumbnails, and battery-backed SRAM files |
| `screenshots/` | PNG screenshots saved with F8 |
| `recordings/` | Input recordings and FM2 exports |
| `cheats/` | Per-ROM cheat-code files |
| `achievements/` | Optional local achievement definitions |

## Headless CLI Automation

Run OxideNES without opening a GUI window for automated validation, library discovery, and screenshot capture:

```bash
oxidenes --headless --diagnostic-rom --frames 20 --render-mode both \
  --screenshot out/final.png --report-json out/report.json

# Scan configured/user folders and link discovered .nes files into ~/.nes-emulator/roms
oxidenes --discover-roms
oxidenes --discover-roms path/to/rom-folder

# Clean dangling links or clear dismissal markers so unlinked ROMs can be linked again
oxidenes --clean-broken-links
oxidenes --restore-dismissed-roms
```

Useful options include `--tv-theme <1a|1b|2a|2b|3a|3b|slug>` (overrides the procedural TV cabinet theme in memory: `charcoal-xbr`, `titanium-hifi`, `walnut-silver`, `rosewood-brass`, `stereo91-wings`, or `anthracite-visor`), `--test-game`, `--export-test-rom`, `--headless-menu`, `--input-script`, `--input-script-file`, `--screenshot-dir`, `--screenshot-frames`, `--screenshot-every`, `--watch-ram`, `--load-state-in`, `--save-state-out`, and `--sram-path`. Both interactive and `--headless` modes accept `.nes` symlinks and `.nes.link` pointers directly. Run `oxidenes --help` for the complete flag reference or read [TEST_GAME_CARTRIDGE.md](TEST_GAME_CARTRIDGE.md) for the built-in test cartridge guide.

Save-state and SRAM filenames are based on the canonical ROM file stem (resolving through vault symlinks so healing or moving a target preserves save slots).

## ROM Metadata

User metadata overrides live in `romdb.json` and are keyed by CRC. Keep entries factual and minimal: mapper, mirroring, PRG/CHR sizes, region, and battery-backed RAM. See [ROM_METADATA_POLICY.md](ROM_METADATA_POLICY.md) before adding or sharing metadata.

## Troubleshooting

### Changing Or Resetting The Active ROM Folder

Open **Settings > ROM Library** to toggle **Auto-Discover ROMs**, trigger **Scan & Link ROMs Now**, add watch folders via **Add Watch Folder** (`Del` clears extra watch folders), or choose **Choose Active Folder** to pick a folder via your OS file dialog or fallback browser. Inside **Browse Folders**, press `Tab` to cycle across bookmarked ROM locations.

### No ROMs Appear Or A Moved ROM Shows `[!]` BROKEN

Both **Browse Folders** and **ROM Shelf / Search** index `.nes` files and `.nes.link` pointers (ROM Shelf scans the `~/.nes-emulator/roms` vault and active folder recursively, and always lists `OXIDE RUNNER`). If a source `.nes` file moved to another watched folder, press **Scan & Link ROMs Now** (`Ctrl+Shift+R` / `Cmd+Shift+R`) or open **HEAL LINK** in Cartridge Inspector to relink automatically while keeping your saves intact. If a ROM was previously unlinked (`dismissed` in `.library_index.json`), select **Restore Dismissed** in Settings or run `oxidenes --restore-dismissed-roms`. Clear any active ROM Shelf search filter with `Backspace`.

### Audio Does Not Play On Linux

Install the Linux dependencies listed above and confirm your user session has access to the active audio device.

### A Controller Is Not Detected

Connect the controller before launching OxideNES, then check the Settings input menu. On Linux, confirm `libudev` is installed and the device is visible to the user session.

### Netplay Does Not Connect

Both players must load the same ROM content and be able to reach each other over UDP. The default port is `7777`; adjust local firewall rules if needed.

### Save States Do Not Load

Save states are tied to the current ROM file stem and the selected save slot. Select the same slot used when saving and keep ROM file names stable.

## Support And No-ROM Policy

When reporting a problem, provide the OxideNES version, operating system, ROM name only, and reproduction steps. Do not upload ROMs, BIOS files, save files from commercial games, copyrighted screenshots, box art, manuals, music, logos, or recordings containing proprietary content. See the root [SUPPORT.md](../SUPPORT.md) file for the full policy.
