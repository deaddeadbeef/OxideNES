# OxideNES User Guide

OxideNES is a NES-compatible emulator. It does not include game ROMs, BIOS files, screenshots, artwork, music, or other third-party game assets. Use only ROM files that you are legally allowed to use.

## Install

### Pre-built Releases

Download the latest release from the GitHub Releases page. Current release artifact names are:

| Platform | Artifact |
| --- | --- |
| Windows x64 | `oxidenes-windows-x64.exe` and `oxidenes-windows-installer` (`.msi`) |
| Linux x64 | `oxidenes-linux-x64` |
| macOS Apple Silicon | `OxideNES-macos-arm64.dmg`, `OxideNES-macos-arm64.app.zip`, and standalone `oxidenes-macos-arm64` |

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
| Live window drag-and-drop (`.nes` & folder, Menu + Game) | Win32 `WM_DROPFILES` (`DragAcceptFiles`) | AppKit `NSDraggingDestination` on window & `MTKView` |
| Native file & folder open dialogs | WinForms `OpenFileDialog` / `FolderBrowserDialog` | AppKit `NSOpenPanel` (in-process) |
| Desktop Menu Bar / Shell actions | Matching `Ctrl+*` shortcuts everywhere | Native AppKit Menu Bar + `Cmd+*` shortcuts |
| Fullscreen display resolution & toggle | `GetSystemMetrics` + `F11` / `Alt+Enter` | `NSScreen` + `F11` / `Alt+Enter` / `Ctrl+Cmd+F` |
| High-precision 60 Hz frame pacing | `timeBeginPeriod(1)` | `NSActivityLatencyCritical` (App Nap suppressed) |
| Application icon & `.nes` launch integration | Procedural CRT `.ico` in `build.rs` + MSI `.nes` ProgId | Multi-size `OxideNES.icns` + `Info.plist` + AppleEvent `odoc` |
| Auto-updater & Release URL opening | Prefers `.msi` / `.exe` + `cmd /C start` | Prefers `.dmg` / `.app.zip` + `NSWorkspace openURL` |
| Installer packaging & CI smoke checks | WiX `.msi` + `windows-installer` smoke job | `OxideNES.app` / `.dmg` + `macos-installer` smoke job |

## First Run & MetaOS Home

OxideNES boots directly to the **MetaOS Home** screen without blocking on a folder setup screen. On Home you will find your pinned **Favorites**, **Recent** cartridges, and the 5-item launcher block:

- **PLAY OXIDE RUNNER** — Launches the built-in synthetic NES test game immediately (or opens Cartridge Inspector when save states exist).
- **ROM SHELF / SEARCH** — Recursively indexes `.nes` files across favorites, recents, `~/.nes-emulator/roms`, and the active ROM directory with live keyboard search (`Backspace` edits, letter/number typing filters live) and `Tab` to toggle favorites.
- **OPEN ROM FILE...** — Opens the OS-native file picker (`Ctrl+O` / `Cmd+O`), falling back to the CRT file browser if cancelled or unavailable.
- **BROWSE FOLDERS** — Opens the folder navigator with `Tab` bookmark cycling across Home, Downloads, Desktop, `~/.nes-emulator/roms`, and your active ROM directory.
- **SETTINGS** — Audio, video/CRT filters, input remapping, and ROM Library management.

Selecting a `.nes` file with saved slots or choosing it from **ROM Shelf** opens the **Cartridge Inspector**, displaying iNES/RomDB metadata (mapper, PRG/CHR sizes, mirroring, battery flag), a framed `64x60` thumbnail preview of the selected save slot (`.thumb`), and actions to **RESUME SAVE [SLOT N]** (cycle slots with Left/Right), **START FRESH**, **FAVORITE**, or **BACK**.

| Action | Keyboard | Controller |
| --- | --- | --- |
| Move selection | Arrow keys | D-pad or left stick |
| Open / Inspect / Launch | Enter | South/A button or Start |
| Go back | Backspace (Browser) / Escape | East/B button |
| Open native ROM picker | Ctrl+O / Cmd+O | — |
| Toggle Favorite | F (Home/Inspector/Browser) / Tab (ROM Shelf) | West/X button |
| Cycle folder bookmarks (Browse Folders) | Tab | Select |

You can also launch a specific ROM directly:

```bash
oxidenes path/to/game.nes
```

To manage ROM folders inside OxideNES, open **Settings > ROM Library**. The
screen displays the fixed default library root and the currently active root.
Available actions are:

| Action | Result |
| --- | --- |
| Import Folder: Copy | Copies `.nes` files from the selected source folder into the fixed default library and makes it active |
| Import Folder: Symlink | Creates file links in the fixed default library and makes it active |
| Choose Active Folder | Uses the selected folder directly without copying or linking its files |

In either import picker, navigate with the arrow keys and Enter, use Backspace
to move to the parent folder, and press Tab to import the current folder. Escape
cancels the import and returns to ROM Library settings. Existing target files
are left untouched.

The equivalent command-line import is:

```bash
oxidenes --import-roms path/to/rom-folder --import-mode copy
```

The import command copies only `.nes` files into `~/.nes-emulator/roms`, skips
non-ROM entries, leaves existing target files untouched, and updates
`config.json` so the built-in browser opens that default library. Use
`--import-mode symlink` to leave ROM files in the source folder and create links
in the default library instead. Symlink mode depends on the operating system's
permissions for creating file links.

## Controls

Input bindings can be changed in-app from the Settings menu. Defaults are:

| Action | Keyboard P1 | Keyboard P2 | Controller |
| --- | --- | --- | --- |
| D-pad | WASD | Arrow keys | D-pad or left stick |
| A | K | Period | South button |
| B | J | Comma | West button |
| Start | Enter | Slash | Start |
| Select | Right Shift | Right Ctrl | Select |
| Turbo A | Z | Semicolon | East button |
| Turbo B | X | Apostrophe | North button |

Menu controls:

| Action | Keyboard | Controller |
| --- | --- | --- |
| Move | Arrow keys | D-pad or left stick |
| Confirm/open | Enter | South/A button or Start |
| Back | Escape | East/B button |
| Page | Page Up / Page Down | Left/right trigger |
| Favorite selected ROM | F | West/X button |
| Select current folder in setup | Tab | Select |

Desktop & gameplay shortcuts (Windows `Ctrl` and macOS `Cmd` / Menu Bar):

| Key / Shortcut | Action |
| --- | --- |
| Escape | Pause/menu |
| Ctrl+O / Cmd+O | Open ROM via native picker |
| Ctrl+Shift+O / Cmd+Shift+O | Open ROM folder via native picker |
| Ctrl+T / Cmd+T | Launch `OXIDE RUNNER` |
| Ctrl+L / Cmd+L | Open ROM Shelf / Search |
| Ctrl+W / Cmd+W | Return to MetaOS Home (auto-saves SRAM) |
| Ctrl+P / Cmd+P | Toggle Pause / Resume |
| Ctrl+R / Cmd+R / F7 | Reset loaded game |
| Ctrl+S / Cmd+S / F8 | Save PNG screenshot |
| Ctrl+, / Cmd+, | Open Settings |
| Ctrl+Q / Cmd+Q | Quit application |
| F1 | Toggle CRT filter |
| F2/F3/F4/F6 | Select save slot 1/2/3/4 |
| F5 | Save state to current slot |
| F9 | Load state from current slot |
| F10 | Cycle performance overlay |
| F11 / Alt+Enter / Ctrl+Cmd+F | Toggle fullscreen |
| F12 | Toggle help overlay |
| Backspace | Rewind while held |
| Tab | Fast forward while held |
| M | Toggle mute |
| - / = | Decrease/increase brightness |
| [ / ] | Decrease/increase contrast |
| Shift+R | Start/stop input recording |
| Shift+P | Start/stop input playback |
| Start+Select held | Return to the main menu from gameplay |

## Data Locations

OxideNES stores user data under the user's home directory:

| Platform | Base directory |
| --- | --- |
| Windows | `%USERPROFILE%\.nes-emulator` |
| Linux/macOS | `~/.nes-emulator` |

Important files and folders:

| Path under base directory | Purpose |
| --- | --- |
| `config.json` | Settings, input bindings, recent games, favorites, selected ROM directory |
| `romdb.json` | Optional user ROM metadata overrides |
| `saves/` | Save states, thumbnails, and battery-backed SRAM files |
| `screenshots/` | PNG screenshots saved with F8 |
| `recordings/` | Input recordings and FM2 exports |
| `cheats/` | Per-ROM cheat-code files |
| `achievements/` | Optional local achievement definitions |

## Headless CLI Automation

Run OxideNES without opening a GUI window for automated validation and screenshot capture:

```bash
oxidenes --headless --diagnostic-rom --frames 20 --render-mode both \
  --screenshot out/final.png --report-json out/report.json
```

Useful options include `--test-game`, `--export-test-rom`, `--headless-menu`, `--input-script`, `--input-script-file`, `--screenshot-dir`, `--screenshot-frames`, `--screenshot-every`, `--watch-ram`, `--load-state-in`, `--save-state-out`, and `--sram-path`. Run `oxidenes --help` for the complete flag reference or read [TEST_GAME_CARTRIDGE.md](TEST_GAME_CARTRIDGE.md) for the built-in test cartridge guide.

Save-state and SRAM filenames are based on the loaded ROM file stem. If you rename or move a ROM, old saves may not appear until the file stem matches again.

## ROM Metadata

User metadata overrides live in `romdb.json` and are keyed by CRC. Keep entries factual and minimal: mapper, mirroring, PRG/CHR sizes, region, and battery-backed RAM. See [ROM_METADATA_POLICY.md](ROM_METADATA_POLICY.md) before adding or sharing metadata.

## Troubleshooting

### Changing Or Resetting The Active ROM Folder

Open **Settings > ROM Library** and choose **Choose Active Folder** to pick a folder via your OS file dialog or fallback browser, or pass `--import-roms` from the command line. Inside **Browse Folders**, press `Tab` to cycle across bookmarked ROM locations.

### No ROMs Appear In The Browser Or ROM Shelf

Both **Browse Folders** and **ROM Shelf / Search** index `.nes` files (ROM Shelf scans subfolders recursively and always lists the built-in `OXIDE RUNNER`). Confirm your active ROM directory contains `.nes` files and clear any active search filter with `Backspace`.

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
