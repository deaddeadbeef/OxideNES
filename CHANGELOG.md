# Changelog

## [Unreleased]

## [0.3.81] - 2026-12-30

### Changed
- **Emulator Hot-Path & Per-Frame Deslop**: Precomputed the 8x64 NES emphasis+greyscale palette and replaced `Ppu::mirror_vram_addr` branching with a pure bitwise formula; gated expansion-audio polling in `Bus::tick_apu` on a cached `Cartridge::has_expansion_audio` flag; cached APU pulse sweep mute flags and replaced power-of-two modulos with bitmasks; replaced diagnostic discarded `drain_samples()` calls with zero-allocation `Apu::clear_samples()`.
- **Cached Mapper Bank Offsets & Direct Save-State Encoding**: Cached PRG/CHR bank offsets across mappers (`Mapper002`, `Mapper003`, `Mapper007`, `Mapper009`, `Mapper010`, `Mapper011`, `Mapper019`, `Mapper024`/`026`, `Mapper034`, `Mapper066`, `Mapper069`, `Mapper071`, `Mapper079`, `Mapper085`, `Mapper206`), eliminated hot-path divisions/modulos, implemented direct `save_state_into`, and streamed `encode_save_state_bytes` into a single preallocated buffer.
- **Compiled Achievement Conditions & Cached CRT Signal LUTs**: Precompiled achievement condition strings once on load with lazy delta-RAM tracking (`prev_ram` copied only when an unlocked delta achievement exists), and cached CRT signal gamma/phosphor/scanline LUTs in a 2-slot thread-local cache (gameplay and menu/pause) keyed by active parameters with bit-exact output.
- **Zero-Allocation Menu Loop & Headless Hygiene**: Hoisted `save_state_dir()` outside the main loop, cached built-in cartridge save badges on `MenuState`, skipped redundant `RomShelf` vault counts on idle frames, replaced per-frame `selected_marquee_key` `String` formatting with a `u64` hash, reused `bus.apu.sample_buffer` and `bus.cpu_ram()` in headless runs, and removed unused `socket2` from `[dependencies]`.

## [0.3.80] - 2026-12-27

### Fixed
- **Windows Multi-Drive, OneDrive, and Emulator Discovery**: Enumerated mounted Windows fixed and removable drives (`C:\` top-level non-`Users` folders, `D:\`, `E:\`, etc., skipping network shares, optical drives, and empty card readers via `SEM_FAILCRITICALERRORS`), `%OneDrive%` / `%OneDriveConsumer%` / `%OneDriveCommercial%` folders, `%USERPROFILE%\Saved Games`, `scoop\persist` emulators, and `%APPDATA%` / `%LOCALAPPDATA%` RetroArch/Mesen/FCEUX/Nestopia/BizHawk libraries across discovery and File Browser bookmarks, with `[DRIVE X:\]` switching at drive roots.
- **Slow Windows Scans, Cloud Stalls, and Defender Overhead**: Replaced per-directory and per-file `fs::canonicalize` calls during BFS and watch polling with zero-syscall canonical joining for non-symlink subtrees, expanded Windows skipped directories (`scoop`, `Windows`, `Program Files`, `ProgramData`, `Videos`, legacy NTFS junctions, toolchain caches, PC game stores), expanded Windows cloud placeholder detection to skip `FILE_ATTRIBUTE_RECALL_ON_OPEN` (`0x0004_0000`) before opening files, cached Windows symlink privilege fallback (`ERROR_PRIVILEGE_NOT_HELD`), normalized `\\?\` verbatim prefixes in `.library_index.json` / `.nes.link` / `~/`, added Windows `LibraryIndex::save` rename retry/copy fallback, and added a fast 512-byte ZIP EOCD tail probe.
- **Instant Native Win32 File & Folder Pickers**: Replaced slow `powershell.exe` + `System.Windows.Forms` spawns in `src/platform_dialog.rs` with in-process Win32 `GetOpenFileNameW` and `SHBrowseForFolderW` dialogs on a dedicated STA thread (zero console flash or multi-second freeze).

### Added
- **Two-Stage Progressive ROM Discovery**: Split discovery into Stage 1 (priority folders, OneDrive, sibling emulators, and drive-top-level game/ROM folders) and Stage 2 (full `$HOME` and secondary/external volumes with fair per-root budgets), committing and streaming Stage 1 games into **ALL GAMES** immediately while Stage 2 continues in the background.

## [0.3.79] - 2026-12-26

### Added
- **Automatic Small-Screen Window & Resolution Matching**: Preserves the exact default `1092 x 880` TV cabinet window and `900 x 675` CRT screen whenever the active display fits it (`max_client >= 1092 x 880`), and automatically shrinks windowed mode to the largest aspect-matched size within usable screen work area on smaller laptops, handhelds, and monitors across macOS (`visibleFrame` + `backingScaleFactor`), Windows (`MonitorFromWindow` / `SPI_GETWORKAREA` + `AdjustWindowRect` + `HALFTONE`), and Linux (Wayland `wl_output` and X11 `_NET_WORKAREA`), re-fitting dynamically on display changes and fullscreen exit.
- **Retina-Aware Presentation & Anti-Moire Area-Box Downscaler**: Passes the full `1092 x 880` buffer directly on big screens and `2x` Retina displays (zero extra CPU work or memory), and uses a lazy separable 4-tap SWAR area-box `FrameDownscaler` on physical `< 1092 x 880` screens so CRT scanlines stay smooth without nearest-neighbor moire.

## [0.3.78] - 2026-12-25

### Fixed
- **macOS Game Mode & `GameController.framework` Performance Regression**: Opted `OxideNES.app` out of macOS `gamepolicyd` Game Mode (`LSApplicationCategoryType = public.app-category.entertainment`, `LSSupportsGameMode = false`, `GCSupportsGameMode = false`, removing `GCSupportsControllerUserInteraction` and `GCSupportedGameControllers`) to prevent windowed CPU spikes, CoreAudio IO overloads, and Apple Silicon GPU clock pinning, and removed `GameController.framework` linkage, `GCController` observers, and per-frame `oxidenes_macos_is_controller_home_down()` polling from `macos/oxidenes_macos.m` and `src/macos_app.rs` while preserving `NSApplicationDidResignActiveNotification` focus-loss auto-pause (`AppDeactivated`) and conflict-free `R3` / `Start+Select` Pause.

### Changed
- **Lazy Steady-State Input Prompt Mode Polling**: Short-circuited pre-frame `prompt_mode` scans in `src/main.rs` so `non_modifier_keyboard_active` is skipped while in `Keyboard` mode and `is_any_connected_gamepad_active` is skipped while in `Gamepad` mode unless a non-modifier key is down, preserving identical behavior with zero visual change.

## [0.3.77] - 2026-12-25

### Fixed
- **macOS Controller Home System-Gesture Suppression & Native Home Bridge**: Declared `LSSupportsGameMode`, `GCSupportsControllerUserInteraction`, and `GCSupportedGameControllers` (`ExtendedGamepad`) in `macos/Info.plist.in` (verified by `build_macos_bundle.py`), linked `GameController.framework`, set `GCSystemGestureStateDisabled` on controller system buttons (`buttonHome`, `buttonMenu`, `buttonOptions`, and physical input profile buttons) in `macos/oxidenes_macos.m` to suppress macOS Control Center / Games overlay popups, and added `oxidenes_macos_is_controller_home_down` so Xbox/Bluetooth `AC Home` presses work when delivered to OxideNES while remaining ignored when unfocused.
- **Auto-Pause on App Focus Loss**: Added `DesktopMenuAction::AppDeactivated` triggered by `NSApplicationDidResignActiveNotification` so losing focus during unpaused single-player gameplay cancels active VCR rewind, clears held joypad inputs, and opens Pause (`PAUSED (FOCUS LOST)`), while leaving TV standby, already-paused games, Netplay, and replay playback untouched.

### Changed
- **Conflict-Free `R3` Controller Pause Shortcut**: Added unbound `R3` (`Button::RightThumb`, Right Stick click) as a single-button Pause/Resume and Help-dismiss toggle alongside `Start+Select` tap and `Home` (tracked via `CompiledControllerBindings::unbound_r3`, keeping `R3` rebindable in `InputSettings`), updated `Pause > SHORTCUTS & HELP` and `F12` Help labels from `HOME` to `R3`, and documented macOS `System Settings > Game Controllers > Controller Shortcuts` in `docs/USER_GUIDE.md`.

## [0.3.76] - 2026-12-25

### Changed
- **First-Button-Press Controller Detection**: Default `prompt_mode` to `Keyboard` on launch instead of `gp.is_connected()`, switch to `Gamepad` on the very first real controller press (button, D-pad, trigger, or stick tilt) with same-frame event capture across Menu, Pause, Input Rebind, Help Overlay, and Gameplay (`poll_menu_input`, `step_input_rebind_capture`, `handle_input`), and ignore pure modifier keys plus OS shortcut chords (`Cmd/Super`, `Alt/Opt`, `Ctrl`) so actions like macOS `Cmd+Shift+4` never flip controller UI back to keyboard prompts.
- **Exclusive Controller vs Keyboard UI & `MAIN MENU` Labeling**: Split `InputSettings` into 2 device-exclusive tabs (`[PAD 1]` / `[PAD 2]` vs `[KB P1]` / `[KB P2]`) with automatic P1/P2 sync when switching devices, split `Pause > SHORTCUTS & HELP` into `CONTROLLER MAPPING` vs `KEYBOARD MAPPING`, isolate `F12` Help Overlay, Settings control row preset (`[NINTENDO]`/`[MODERN]` vs `[WASD+J/K]`/`[ARROWS+ZX]`), Pause subhints, sub-modals (`Achievements`, `Cheats` with gamepad delete, `Netplay`, `Tools`), Reset undo toasts, and update banner. Renamed Pause `EJECT CARTRIDGE` to `MAIN MENU` (`HOLD ST+SL` on controller, `CMD+E`/`CTL+E` on keyboard) and the hold-to-exit bar to `RETURNING TO MAIN MENU`.

## [0.3.75] - 2026-12-25

### Added
- **Unified Keyboard & Controller Presets**: Added `KeyboardLayoutPreset` (`[WASD + J/K]` default with right-hand `Turbo B = U` / `Turbo A = I` and one-time migration from untouched legacy `Z/X`, plus `[ARROWS+Z/X]`) and `KeyboardP2LayoutPreset` (`[ARROWS+./,]` and `[IJKL + ./,]`), uniform `LAYOUT` row `0` across all 4 `InputSettings` tabs, 15-second (`900`-frame) auto-recovering single-player Arrow-key fallback after P2 inactivity, `L1/R1` / `[` / `]` / `Tab` tab switching from any row, and a 5-second gamepad rebind capture timeout with `Mode` / `Start+Select` cancel.

### Changed
- **Pause-Only Load State & Decoupled Controller Shoulders**: Made `L1` and `L` inert during unpaused gameplay to prevent accidental checkpoint loads (`F9` / `Ctrl/Cmd+Shift+S` open Pause focused on `LOAD STATE` and load when already paused). Loading from Pause pushes a pre-load snapshot onto `RewindBuffer` (and discards it on empty-slot errors) so any load can be undone via VCR Rewind. Decoupled bumpers from analog triggers: `Tap R1/RB` quick-saves, `Hold L2/LT` or `Hold L1+R1` engages `1x -> 2x -> 4x` VCR Rewind, and `Hold R2/RT` (matching `Tab`) engages `4x` Fast-Forward.
- **Menu, Browser, Search, Pause & VKB Parity**: Routed `RomShelf` through `MenuInputContext::Standard` while unfocused and empty so `WASD + J/K` navigate and launch games (`/` or unbound `Space` focuses `SEARCH:`, `Esc` closes the VKB in one press); mapped gamepad `B` to step up folders in browsers, `North` to link/scan in `FileBrowser`/`RomLibrary`, and `West` on `RomLibrary` row 2 to clear watch folders; made `Home/Mode` and `Start+Select` toggle Pause both open and resume; let gamepad buttons dismiss `F12` Help; fixed physical Arrow-key cursor movement inside Pause VKB modals; and added device- and preset-aware VKB footer legends.

## [0.3.74] - 2026-12-24

### Changed
- **Keyboard Repeat Stall Elimination & Bit-Exact Full-Frame Pipeline Acceleration**: Eliminated macOS keyboard repeat and event-loop stalls (`ApplePressAndHoldEnabled` disable, fast `OSXWindow` repeat short-circuit skipping redundant Carbon TSM character lookups, atomic native event drain gating, and wrapper view `setNeedsDisplay:NO` cleanup), added compiled `[u64; 4]` bitset input bindings and 64-slot rewind buffer recycling, and accelerated the full-frame CRT, NTSC/RF, phosphor bloom, halation, curved glass, sparse in-place chromatic aberration, and theme-baked bezel glow pipeline by 1.82x to 2.00x with runtime `x86_64` AVX2+BMI2 dispatch and strictly bit-exact visual output.

## [0.3.73] - 2026-12-23

### Changed
- **README Showroom, Packaged Quick-Controls & AppStream Metadata Refresh**: Regenerated all four allowlisted `1092x880` showroom captures in `docs/screenshots/` across four photorealistic 3D TV cabinets (`1a` Charcoal XBR, `2a` Walnut & Silver, `2b` Rosewood & Brass, `3a` Stereo '91 Wings with `OXIDE 3D` VCR rewind), updated [README.md](README.md) across all 20 mappers, 13 CRT sliders, 10 CRT presets, 10 signal filters, 6 TV cabinets, unified 13-item Pause controls, and `Hold L + R` VCR rewind, and synchronized packaged Windows portable `README.txt` ([scripts/build_windows_packages.py](scripts/build_windows_packages.py)) and Linux AppStream metadata ([linux/io.github.deaddeadbeef.OxideNES.metainfo.xml.in](linux/io.github.deaddeadbeef.OxideNES.metainfo.xml.in)).

## [0.3.72] - 2026-12-23

### Added
- **Multi-Speed VCR Rewind & `Hold L + R` Controller Chord**: Upgraded `RewindBuffer` to 30 fps (`~16s`, 480 snapshots, 136 MB cap) with 1-to-1 reversed NES audio chunks, added `GamepadShoulderState` with a 5-frame (`~83 ms`) chord window so holding `L + R` (`L1+R1`, `LB+RB`, or `ZL+ZR`) engages `1x -> 2x -> 4x` VCR Rewind while quick single `L`/`R` taps keep Load/Save State, rendered helical-scan VHS tracking snow bars, AFC scanline pull, head-switch skew, 3px chroma lag, oxide dropouts, NEC-style OSD (`<< REW`, `<< REW 2X`, `[] STOP`, `> PLAY`), `MM:SS:FF` counter, and tape capacity gauge inside `crt_buffer` before curved glass compositing, and added solenoid clicks plus continuous reversed low-pass audio with motor hum and drum swish.

### Changed
- **Headless Rewind DSL, Paused Chord Guards & Eject Hygiene**: Added headless `rewind` / `rew` / `pad_lr` / `vcr_rewind` tokens and `menu:pad_l+menu:pad_r` chord support, blocked simultaneous `QuickLoad` and `QuickSave` while paused, cleared `RewindBuffer` and canceled active VCR state across all GUI and headless eject, load, reset, pause, and standby transitions, and documented `Hold L + R` across in-game menus, help overlays, CLI `--help`, `README.md`, and `docs/USER_GUIDE.md`.

## [0.3.71] - 2026-12-23

### Added
- **Nostalgic CRT Signal Filters, Low-Pitch Masks, Tube Sliders & Ten Screen Presets**: Added five video signal and phosphor modes (`VHS VCR Deck`, `Arcade RGB`, `70s B&W TV`, `Green P1 CRT`, `Amber P3 CRT` with automatic monochrome mask and chromatic aberration suppression), two low-pitch phosphor masks (`Coarse 13" Slot`, `Arcade Delta-Dot`), three tube sliders (`Afterglow`, `RGB Fringe`, `Color`), and ten curated `CrtScreenPreset` recipes (`LivingRoom89` through `AmberMonitor85`, including `Trinitron90`) with `<CUSTOM>` detection, `Alt+F1` cycling, `--crt-preset` / `--screen-preset` CLI overrides, and headless `menu:preset`.

### Changed
- **512x240 Analog Shader Hoists & Afterglow / CLI Override Hardening**: Hoisted Q8 color saturation (`apply_saturation_in_place`) and horizontal 3-tap blur (`apply_blur_3tap_512_in_place`) onto the `512x240` analog buffer to keep all ten presets under the `16.67 ms` CRT stage budget, rendered dual headless screenshot targets once per frame so phosphor afterglow ticks once, reset afterglow on rewind, and preserved original on-disk filters under combined CLI preset and filter overrides.

## [0.3.70] - 2026-12-22

### Added
- **Device- & Preset-Aware Prompts, Mouse Controls & Reset Defaults**: Added dynamic keyboard and gamepad prompt bars (`MenuPromptLabels` adapting between `DirectAb` and `AltBy`), physical-first controller face labels (`EAST (B/A)`, `SOUTH (A/B)`), single-player Arrow key fallback until P2 acts, click- and drag-ready 10-tick OSD sliders, `[X]` search clear and `[UP ..]` mouse header targets, wake-on-move `[MENU]` pill and CRT right-click pause, two-step `Reset Game` (`F7 x2` and Pause row) with automatic `RewindBuffer` snapshot, `RESET CRT DEFAULTS`, and per-tab input `RESET DEFAULTS`.

### Changed
- **Plain-Language Navigation & Unified 13-Item Pause Menu**: Simplified menu terminology (`SETTINGS`, `TUBE CURVE`, `AUTO-UPDATES`, `GAME LIBRARY >`, two-stage `READY TO PLAY` vs `GAME INFO` cartridge cards), replaced the split Quick Overlay with a single 13-item Pause modal featuring inline `SETTINGS & CONTROLS >` and exact-slot `LOAD STATE` (staying paused on empty slots), unified `F1`/`AV` filter cycling with green OSD feedback, aligned `-`/`=` (`VOL +/-5`) vs `Shift+-`/`=` (brightness), and hardened `--config` persistence isolation and input-rebinding capture guards.

## [0.3.69] - 2026-12-22

### Added
- **Five Switchable Analog NES & Consumer CRT Filter Presets**: Added `NTSC Composite` (default), `RF Channel 3 ('87 TV)`, `S-Video Y/C`, `RGB Studio PVM`, and `Raw Pixels (Off)` presets backed by a single-threaded Q10 `512x240` (`2x` NES dot clock, `3x` NTSC colorburst) YIQ modulator/demodulator with 120-degree 3-line phase-aligned comb separation, asymmetric I/Q chroma low-pass bleed, RF ghosting and carrier snow, curved `240p` beam-blooming scanlines, and corner RGB convergence.
- **Live Filter Controls, Retro Green TV OSD & CLI Overrides**: Added live filter switching via `F1` across MetaOS and gameplay (guarded during TV standby), **Settings > FILTER**, **CRT Settings > SIGNAL**, in-game **Pause > CRT** (keyboard and mouse `<` / `>` steppers), 2-line retro green input OSD badges (`VIDEO 1 / AV COMP`, `CH 03 / RF ANT`, `VIDEO 2 / S-VIDEO`, `RGB IN / PVM 240P`, `DIRECT / CRT OFF`), headless `tap:menu:filter` / `tap:menu:f1`, and `--filter` / `--crt-filter` / `--no-crt` session overrides preserving persisted user config.

### Changed
- **Real-CRT Tone Curve, Luminance Scanlines & Moire-Free Staggered Slot Mask**: Added `ANALOG_GAMMA_TABLE` preserving deep shadow toe and saturated cobalt sky blue, Rec.601 luminance-driven scanline and highlight mask-bloom LUTs, quadratic highlight phosphor warmth, and brick-staggered `SlotMask` tie-bars eliminating horizontal beat moire against curved `240p` scanlines.

## [0.3.68] - 2026-12-22

### Added
- **Photorealistic 3D CRT Glass Reflection & Smoked Standby Tube**: Replaced 1D glare bands with a precomputed 3D convex CRT reflection LUT (`build_glare_table`) modeling an overhead-left curved studio softbox, subtle diffuser crossbars, ~12mm thick-glass inner parallax reflection, grazing Schlick Fresnel meniscus rim sheen, gasket contact occlusion, and smoked aluminized phosphor faceplate (`standby_phosphor_bed`) with 3-stage analog electron-beam collapse and warm-up ramp.
- **Dedicated TV Power Controls & Tactile Switch Audio**: Unified TV Power across MetaOS, Gameplay, Pause, Quick Overlay, and Standby so power is toggled exclusively via mouse click on the front-panel `POWER` button, `Ctrl+Alt+P` (`Cmd+Option+P` and **Emulation > TV Power (Standby)** on macOS), or headless `tap:menu:pwr`, paired with immediate game-audio flush and synthesized push-switch / flyback / degauss audio.

### Changed
- **Quadratic Phosphor Glare Masking & Global Cabinet Cycling**: Updated `composite_screen_with_glass` and `glass_inner_loop` with bit-identical quadratic phosphor masking (`MENU_GLASS_INTENSITY_CAP = 52`, unthrottled standby glass) so bright sprites and 16px retro fonts stay crisp while dark scenes show curved glass depth, and hoisted `Shift+F1` cabinet cycling to work across MetaOS, Gameplay, and Standby.

## [0.3.67] - 2026-12-21

### Added
- **Embedded Photorealistic 3D Studio TV Cabinets**: Replaced ~2,200 lines of procedural 2D cabinet drawing in [src/tv_cabinet.rs](src/tv_cabinet.rs) with six direct photorealistic 3D studio renders (`1a` Charcoal XBR, `1b` Titanium Hi-Fi, `2a` Walnut Silver, `2b` Rosewood Brass, `3a` Stereo91 Wings, and `3b` Anthracite Visor) stored as lossless `1092x880` 8-bit RGB PNGs under `assets/tv_cabinets/` (`2.59 MB` total), baked deterministically via [scripts/bake_tv_cabinets.py](scripts/bake_tv_cabinets.py) and allowlisted with strict 29-byte `IHDR` validation in [scripts/ip_compliance_audit.py](scripts/ip_compliance_audit.py).

### Changed
- **Safe Pure-Rust PNG Decoder, 3D Control Overlays & Deeper Funnel Reflections**: Added zero-`unsafe` PNG decoding (`crc32fast` plus bounded `flate2::read::ZlibDecoder::take`) with `OnceLock` caching, rounded-corner 3D button hover/press shading, green-neutralized ruby standby LED dome, and expanded `36px` 32-zone Fresnel CRT reflections bathing the full depth of the 3D inner funnel walls.

## [0.3.66] - 2026-12-21

### Added
- **Six Procedural 80s/90s TV Cabinets**: Added six live-switchable photorealistic TV cabinets (`1a` 1990 Charcoal XBR default, `1b` 1991 Titanium Hi-Fi, `2a` 1987 Walnut Silver, `2b` 1988 Rosewood Brass, `3a` 1991 Stereo91 Wings, and `3b` 1992 Anthracite Visor) in [src/tv_cabinet.rs](src/tv_cabinet.rs) with sculpted interactive front-panel controls, themed standby LED restore, and live switching via MetaOS Settings, Pause menu, `Shift+F1`, and `--tv-theme <THEME>`.

### Changed
- **Fresnel CRT Bezel Reflections & Unified Retro Fonts**: Boosted 32-zone Fresnel CRT-to-bezel inner-funnel reflections with universal phosphor aura across bright and dark scenes, unified front-panel labels to `12px` supersampled Eurostile silkscreen/etching, and upgraded all in-game HUD/OSD overlays to a `16px` (`2x`) phosphor-outlined retro CRT font clipped cleanly inside the curved glass tube.

### Fixed
- **Config Target & CLI Override Isolation**: Kept `--tv-theme` overrides in memory so unrelated config saves preserve the user's saved theme, routed all Pause menu config writes through `persist_config_target` to honor `--config <FILE>`, and eliminated 2x HUD overlap when rewind, performance overlay, and achievement toasts appear together.

## [0.3.65] - 2026-12-21

### Added
- **Home Screen `OXIDE 3D` Launch & Desktop Menu**: Added `PLAY OXIDE 3D` directly to MetaOS Home Quick Launch alongside `PLAY OXIDE RUNNER`, updated the `ALL GAMES` badge to reflect total playable games (including both built-in cartridges), and added `Play OXIDE 3D` (`Ctrl+D` / `Cmd+D`) to desktop shortcuts and the native macOS `File` menu (`src/macos_app.rs`, `macos/oxidenes_macos.m`).

### Changed
- **Universal CRT Glow & Halation**: Made `apply_bezel_ambient_glow` uniform from `glow_intensity` across dark and bright games, normalized `apply_crt_halation_glow` with 8-point peak+mean downsampling and frame-fill gain normalization so sparse dark scenes and bright skies glow consistently, and unified `glow_intensity` across Menu, Loading, Pause, Quick Overlay, and Gameplay.
- **Direct `L`/`R` Save States & Bare `1`-`5` Slots**: Bound `L` to load state and `R` to save state anytime during gameplay, Quick Overlay, and Pause (outside text entry and VKB) using unbound controller triggers/bumpers and unmodified keyboard `L`/`R`, excluding custom-bound triggers and seeding trigger state on ROM load. Removed the colliding `L+R` pause chord and enabled advertised bare `1`..`5` save-slot hotkeys.

### Fixed
- **MetaOS UI Audio & Rewind History Parity**: Restored `Cursor`, `Confirm`, `Back`, and `Error` sound effects across `ALL GAMES`, `Cartridge Inspector`, Virtual Keyboard, Home favorites/paging, mouse hover, desktop/TV panel transitions, and slot hotkeys. Cleared stale rewind snapshots across all state-load paths and synced CLI `--help`, `README.md`, and `docs/USER_GUIDE.md` (including `F2-F4, F6` slot selectors).

## [0.3.64] - 2026-12-21

### Added
- **Built-In `OXIDE 3D` Pure-6502 CHR-RAM Showcase Cartridge (`builtin://oxide-3d`)**: Added a zero-asset MMC3 TGROM (64 KB PRG-ROM, 8 KB banked CHR-RAM, 8 KB Battery PRG-RAM) software 3D cartridge in [src/three_d_demo.rs](src/three_d_demo.rs) and [docs/THREE_D_CARTRIDGE.md](docs/THREE_D_CARTRIDGE.md), playable alongside `OXIDE RUNNER` in MetaOS **ALL GAMES** or via `--3d-demo` and exportable via `--export-3d-rom <FILE>`. Includes a spinning 3D Title Screen, **Vector Flight** 3D space shooter, **Raycast Corridor** `4.4` fixed-point DDA first-person dungeon with OAM radar, and **Polyhedron Lab** 4-mesh depth-cued inspector, powered by quarter-square multiplication and a cycle-bounded NMI double-buffer CHR-RAM blitter.

### Fixed
- **Banked CHR-RAM Writes & Save-State Persistence**: Updated `Mapper000`, `Mapper001`, `Mapper002`, and `Mapper004` in [src/mapper.rs](src/mapper.rs) to track `has_chr_ram`, prevent writes from mutating 8 KB CHR-ROM cartridges, translate banked CHR-RAM writes through `chr_offsets` on MMC1 and MMC3, and persist 8 KB CHR-RAM across save states and rewind while remaining backward compatible with legacy snapshots.

## [0.3.63] - 2026-12-20

### Changed
- **License Updated to GNU GPLv3 (`GPL-3.0-or-later`)**: Replaced [LICENSE](LICENSE) with the verbatim GNU General Public License v3.0 text and synchronized `Cargo.toml`, `wix/License.rtf`, AppStream/Flatpak metadata, Scoop (`deaddeadbeef/scoop-bucket`), Winget manifests, [README.md](README.md), and packaging tests. All runtime and transitive crate dependencies are permissive and GPLv3-compatible.

## [0.3.62] - 2026-12-17

### Added
- **Windows Scoop Bucket & MSI Upgrade**: Launched the automated [`deaddeadbeef/scoop-bucket`](https://github.com/deaddeadbeef/scoop-bucket) channel (`scoop bucket add deaddeadbeef https://github.com/deaddeadbeef/scoop-bucket && scoop install oxidenes`), upgraded [wix/main.wxs](wix/main.wxs) with the procedural 1990s CRT `.ico` and a **Windows Start Menu shortcut**, and added portable `OxideNES-windows-x64.zip` + Winget v1.6 release manifests via [scripts/build_windows_packages.py](scripts/build_windows_packages.py).
- **Linux & Steam Deck Desktop Packaging**: Added Freedesktop desktop entry, shared-MIME `.nes` definition, AppStream metainfo, and Flathub manifest under `linux/`, plus [scripts/build_linux_packages.py](scripts/build_linux_packages.py) producing `OxideNES-linux-x86_64.AppImage`, `oxidenes_0.3.62_amd64.deb`, `OxideNES-linux-x86_64.flatpak`, and `OxideNES-linux-x86_64.tar.gz` (with user-local `install-desktop.sh` / `uninstall-desktop.sh`).

### Changed
- **Updater & Release CI Pipeline**: Updated [src/updater.rs](src/updater.rs) to prefer Linux desktop packages (`.AppImage` / `.deb` / `.flatpak`), updated [README.md](README.md) / [docs/USER_GUIDE.md](docs/USER_GUIDE.md) / [SUPPORT.md](SUPPORT.md), and configured [release.yml](.github/workflows/release.yml) to publish all multi-platform installers and automatically sync both `deaddeadbeef/homebrew-tap` and `deaddeadbeef/scoop-bucket`.

## [0.3.61] - 2026-12-16

### Added
- **Smart Save-Resume & Play-First Navigation**: Confirming (`A`, `START`, `Enter`, or row click) in **ALL GAMES** launches clean games immediately and opens **READY TO PLAY** with the saved state highlighted first whenever a save exists; `D-Pad Right` consistently opens **GAME INFO**.
- **2-Button Kid-First MetaOS Controls**: `SELECT` steps cursor forward like classic 1980s consoles, `Up`/`Down`/`SELECT` wrap cleanly across Home, All Games, Game Info, Settings, CRT Settings, Vault & Sync, Pause (`None`, `Tools`, `Cheats`), and Quick Overlay, and a quick `Start+Select` tap (`1..=30` frames) opens the Pause Menu while holding `Start+Select` ejects back to MetaOS.
- **Physical CRT TV Panel `AV` & `PWR` + CRT Standby**: In-game `AV` toggles Pause cleanly on/off; in-game `PWR` saves SRAM and ejects to Home; on Home, `PWR` triggers **CRT Standby** (12-frame phosphor beam collapse to dark tube glass and ruby-red standby LED) with single-press wake on any controller, keyboard, panel, or screen click back to Home.
- **1990s Channel OSD Cues**: Launching a game displays a non-intrusive `CH 03 / START+SEL:MENU` tuner banner, and waking from CRT standby flashes `CH 03 / VIDEO 1`.

### Changed
- **No Accidental Keyboard Interruptions**: Removed `D-Pad Left` auto-popup of the 1980s Virtual Keyboard on game rows; open the VKB deliberately via `Up` -> Search + `A`/`START`, `X`/`North`, clicking `SEARCH:`, or typing.
- **Kid-Friendly UI Labels & Manual**: Simplified technical jargon across MetaOS screens (`ALL GAMES`, `FIND MY GAMES`, `OPEN GAME FILE...`, `TV & CONTROLS`, `[SAVE]`/`[LOST]` badges, `A/ENT:OK   B/ESC:PLAY`), refreshed [README.md](README.md) with regenerated `02_metaos_vkb.png` and `03_pause_quick_actions.png` captures, and added an end-to-end 1980s kid navigation & TV button integration test suite.

## [0.3.60] - 2026-12-13

### Added
- **Enriched `OXIDE RUNNER` MMC3 Cartridge & 8-Subsystem Hardware Suite**: Upgraded the built-in original test cartridge (`src/test_game.rs`) from Mapper 0 (NROM) to **MMC3 (Mapper 4)** with 64 KB PRG-ROM (`8` × 8 KB banks), 32 KB CHR-ROM (`32` × 1 KB banks), and 8 KB Battery PRG-RAM (`$6000..$7FFF`), featuring a 3-stage playable platformer (stationary scanline-IRQ top HUD split, animated `R1` CHR strips, Stage 2 left-8 overscan clipping showcase, spring pad, patrol drone stomp + DPCM kick, and Player 2 `$4017` co-op spark).
- **Interactive Hardware Labs & Automated Verification Mode (`MODE_SYSTEM_SUITE = 6`)**: Expanded PPU Lab (`$A000` Vertical/Horizontal mirroring, left-8 clip / greyscale / RGB emphasis masks, scanline split + Sprite-0 Hit), Sprite Lab (64-sprite OAM DMA, H/V flip, 9-sprite overflow `0x60`, BG priority, and `8x16` mode), APU Lab (5 channels including DMC DPCM sample DMA at `$FC00`, short metallic noise mode, and `$4017` Frame Counter IRQ), P1/P2 + 8 KB SRAM + Game Genie `$FF00` Cheat Probe Lab, and the 8-check self-verifying System Suite (`ZP_SUITE_PASS_MASK = 0xFF`) covering official + 14 unofficial 6502 opcodes, 2 KB RAM mirroring & 8 KB PRG-RAM, MMC3 PRG Modes 0/1, CHR + `chr_inversion`, dynamic V/H mirroring, Sprite-0 Hit + Overflow, Scanline IRQ, and 5-channel APU + DMC DMA.
- **Built-In `OXIDE RUNNER` Achievements & End-to-End Integration Tests**: Added 6 hermetic built-in achievements for `OXIDE RUNNER` (`src/achievements.rs`), expanded `tests/test_game_cartridge_tests.rs` across Game Genie cheats, Lua 5.4 `ScriptEngine`, `.nrec`/`.fm2` dual-controller recording, mid-IRQ MMC3 save states, and hardware suites, and refreshed `docs/screenshots/` + `README.md`.

## [0.3.59] - 2026-12-12

### Fixed
- **Left Overscan Edge Framing**: Detected `PPUMASK` left-8-pixel background clipping (`Ppu::left_column_blanked`) and mapped `[8.0, 256.0)` across CRT LUTs, software scaling (`scale_simple_cropped`), dimmed pause/quick-overlay backdrops, and save thumbnails to eliminate the left vertical black stripe.
- **Volume Step Granularity & Mute Restore**: Stepped TV bezel `VOL -`/`+` buttons (with smooth hold-to-repeat), `Shift + -/=`, Pause `QuickVolume`, and MetaOS `Settings > VOLUME` by units of `1` instead of `10`/`5`, and lowered mute-restore floor clamping to `1`.

### Added
- **Keyboard & Controller Quick Save / Load Last Combos**: Added `Ctrl/Cmd+S` (`F5`) / `R+Select` to quick-save and `Ctrl/Cmd+Shift+S` (`F9`) / `L+Select` (with NES `Select` suppressed during trigger holds) to load `last_saved_slot`, plus `Ctrl/Cmd+1..5` slot selection, `Ctrl/Cmd+Shift+P` (`F8`) screenshots, `L+R` / `Guide` / quick-tap `Start+Select` Pause toggle, and direct `current_rom_path` save resolution.
- **11-Item Pause Menu Quick Actions & Eject**: Expanded `PauseMainItem` to 11 Quick Actions (`Resume Game`, `Quick Save <N>`, `Load Last [N]`, `Screenshot`, `VOL: < ###% >`, `CRT: ON/OFF`, `Reset Game`, `Favorite`, `Tools & Extras`, `Controls & Shortcuts`, and gold `Eject Cartridge`).
- **1990s Product Menu README**: Rewrote `README.md` as a 1990s CRT TV product catalog & owner's manual embedding four verified `cabinet` screenshots in `docs/screenshots/`.

## [0.3.58] - 2026-12-12

### Added
- **Controller A/B Mapping Presets**: Default gamepad mapping binds East (`A`) to menu confirm and NES `A` and South (`B`) to menu cancel and NES `B` (`North` = Turbo `A`, `West` = Turbo `B`), with an alternate `B->A / Y->B` preset (`A` = Turbo `A`, `X` = Turbo `B`) switchable in **Settings** (`INPUT`) and **Input Settings** while keeping menu `A=Confirm / B=Cancel`.
- **1980s MetaOS Virtual Keyboard**: Controller-first sculpted-keycap virtual keyboard (`src/virtual_keyboard.rs`) with `[ABC]`/`[QWE]` layout switching, D-Pad wrap navigation, command bar (`SPC`/`RUB`/`CLR`/`QWE`/`END`), blinking cursor, and pointer hover/click support for `ROM LIBRARY` live search (`FIND:`) plus Pause **Cheats** and **Netplay** entry dialogs.
- **1990s CRT TV OSD & Setting Meters**: Electric lime-green (`#28FF3C`) TV on-screen display (`render_90s_tv_osd`) with 2px black blanking outlines, 32 discrete phosphor-pipe bars, red-orange mute callout, top-right `VIDEO 1` / `SLOT` indicator, and matching phosphor tick meters across **Settings** and **CRT Settings**.
- **Two-Stage CRT Phosphor & Bezel Glow**: Tunable `CRT GLOW` (`CrtConfig::glow_intensity`, default `45%`) combining soft-knee halation bloom (`apply_crt_halation_glow`) with 16-zone ambient bezel bounce illumination (`apply_bezel_ambient_glow`).

## [0.3.57] - 2026-12-12

### Changed
- **Native macOS `MTKView` Presentation & Apple Silicon Thread QoS**: Configured AppKit's backing `MTKView` for manual on-demand presentation (`setPaused:YES`, `setEnableSetNeedsDisplay:NO`, `setPresentsWithTransaction:NO`, `maximumDrawableCount:2`) with explicit `[mtk draw]` calls from the frame loop to eliminate `60.00 Hz` vs `60.0988 Hz` dual-clock beat-frequency stutter, promoted the main thread to `QOS_CLASS_USER_INTERACTIVE`, marked background discovery/watcher threads `QOS_CLASS_UTILITY`, and linked `MetalKit`/`QuartzCore` in `build.rs`.
- **Audio Ringbuffer Cushion & Dynamic Clock Sync**: Primed a 40 ms CoreAudio startup/resume cushion, added proportional `blip_buf` clock-rate drift compensation (`set_clock_and_sample_rate` with 64 Hz hysteresis), reset frame pacing across menu/pause/dialog transitions, and reduced the non-Windows spin-wait margin to 500 µs.
- **Gameplay-Isolated Discovery & Debounced Config Saves**: Added cooperative gameplay pause checks in background ROM scanning and candidate inspection (`DiscoveryWorker::set_gameplay_active`), offloaded root canonicalization to background threads, suspended background watcher polling during active gameplay, polled keyboard keys directly in `handle_input`, and debounced hotkey config writes (flushed on eject and exit).
- **Accelerated Software CRT, Compositing & Core Hot Paths**: Routed runtime CRT + cabinet + glass compositing through 20-bit packed phosphor LUTs (`crt_filter_packed`), `PackedDistortionTable`, tiled phosphor masks (`MASK_TILE_ROWS = 12`), fast-skip `apply_phosphor_bloom`, zero-shift chromatic aberration gating (`CaTable`), and single-pass `ScreenCompositeTable` compositing (`composite_screen_with_glass`); added zero-allocation `RewindBuffer` pool recycling, direct `save_state_into` serialization across `Bus`/`Cpu`/`Ppu`/`Apu`/mappers, lazy `AchievementEngine::check_frame` checks, and cached PRG/CHR bank offsets in `Mapper001`, `Mapper003`, and `Mapper004`.

## [0.3.56] - 2026-12-11

### Added
- **One-Scan-Covers-All Discovery**: Multi-root priority BFS crawler (`collect_source_candidates_bfs` in `src/rom_discovery.rs`) across high-priority ROM/download/cloud/sibling-emulator folders, the full `$HOME` tree, configured/watched folders, and mounted external volumes (`/Volumes`, `/media`, `/run/media`), paired with separate `.nes`/`.zip` quotas, expanded non-ROM bundle/dev/backup skip filters, and 16-byte fast-fail header checks.
- **Centralized `ROM LIBRARY`**: Auto-symlinks discovered and unlinked straggler ROMs into `~/.nes-emulator/roms`, excludes non-ROM `.zip` archives, displays a live origin provenance banner (`FROM: ~/...`, `ZIP: ~/...`, `BROKEN: ...`) with origin-path search filtering, and adds inline `[SCAN]` (`F5`) and `[ADD]` (`Ctrl/Cmd+O`) controls.
- Headless native dialog suppression (`set_headless_dialog_guard`), `HeadlessMenuEvent::Scan`, and combined file/folder manual picking on macOS (`macos/oxidenes_macos.m`).

### Changed
- Streamlined MetaOS Home into a 5-item library-first launcher (`ROM LIBRARY`, `SCAN ALL ROMS`, optional `ADD EXTRA ROM...`), disambiguated `Settings > VAULT & SYNC`, shortened symlink targets in Cartridge Inspector (`shorten_home_path`), kept background directory polling lightweight via `effective_watch_roots`, and always watched/scanned explicitly picked or dropped folders.

## [0.3.55] - 2026-12-10

### Added
- Full `.zip` ROM archive support (`src/zip_rom.rs`, Stored and Deflate decompression, CRC32 and `NES\x1A` iNES validation, and `__MACOSX`/`._*` filtering) across CLI launches, window drag-and-drop, native open dialogs, `Info.plist`, `Browse & Link`, background discovery, `.library_index.json` v2 caching, single-ROM `.zip` symlinks, multi-ROM pack `.nes.link` `zip_entry` pointers, vault consolidation, per-member unlinking/dismissal, and moved-`.zip` self-healing.
- First-class `SCAN & LINK ROMS [ZIP]` launcher action on MetaOS Home, live `[N]` / `[SCAN]` vault badges, `[Z]` shelf archive badges, `zip` / `is:zip` / `archive` search tokens, `SRC: ZIP LINK` / `SRC: ZIP ARCHIVE` Cartridge Inspector labels, and empty-vault onboarding guidance.

### Changed
- Redesigned the procedural application icon into an anti-aliased 3D-sculpted 1990s Curved CRT TV squircle across macOS (`OxideNES.icns` in `scripts/build_macos_bundle.py`), Windows (`.ico` in `build.rs` across `[16, 32, 48, 64, 256]`), and runtime macOS Dock loading (`macos/oxidenes_macos.m`).
- Enabled fresh-config user ROM auto-discovery (`auto_discover_default_applied`) while keeping hermetic `load_config_from_path` test behavior intact.

## [0.3.54] - 2026-12-10

### Added
- `.library_index.json` v2 incremental file fingerprint cache (`(size, mtime)` -> validity, CRC32, and parsed iNES header) skipping redundant full-file reads in discovery scans and ROM Shelf, plus off-thread deep directory tree monitoring across MetaOS Menu and Game modes.
- Default out-of-the-box ROM auto-discovery on new configs, automatic vault symlinking and canonical favorite/recent promotion when opening or dropping external `.nes` files or folders, recursive symlink folder import, `L` file/folder linking in Browse Folders, and instant on-demand broken-link self-healing.
- Smart ranked fuzzy, acronym, subsequence, and source-folder search in ROM Shelf with structured filter tokens (`m:4`, `mapper:4`, `mapper 2`, `is:fav`, `has:save`, `has:sram`, `link`, `copy`, `broken`) and `Right` quick-play.
- Five-way cartridge eject workflows (`Esc` -> `EJECT TO METAOS`, `Ctrl+Shift+E` / `Cmd+Shift+E`, macOS `File > Eject Cartridge`, TV bezel `POWER` button, and `Start + Select` controller hold) with dedicated UI/UX unit and headless E2E tests.
- Official Homebrew Cask distribution (`brew install --cask deaddeadbeef/tap/oxidenes`) with automatic Gatekeeper quarantine removal and release sync.

### Changed
- Aligned MetaOS, Pause Menu, Quick Actions, and Cartridge Inspector framing, hit-testing, and input context handling.
- Updated `serde_json` in `Cargo.lock` to address `RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, and `RUSTSEC-2026-0659`.

## [0.3.53] - 2026-12-05

### Added
- Native macOS AppKit client (`macos/oxidenes_macos.m`), deterministic `.app`/`.dmg` bundle packager (`scripts/build_macos_bundle.py`), and Windows/macOS desktop shortcut, menu bar, drag-and-drop, and file-picker parity.
- Autonomous ROM discovery (`--discover-roms`, `--clean-broken-links`, `--restore-dismissed-roms`) and central `~/.nes-emulator/roms` symlink vault with cross-platform `.nes.link` fallback, CRC32 deduplication, self-healing moved links, and MetaOS unlink/dismiss controls.
- Enriched NES MetaOS Home launcher, recursive ROM Shelf search, and Cartridge Inspector with save-slot thumbnails.
- Built-in synthesized `OXIDE RUNNER` playable test cartridge (`--test-game`, `--export-test-rom`) and headless CLI validation runner (`--headless`, `--headless-menu`, `--input-script`, `--watch-ram`, `--report-json`, and PNG screenshots).

### Changed
- Rebuilt the emulator window into a compact stand-free `1092x880` 1990s curved CRT TV chassis with a high-contrast outer perimeter border, drop shadow, curved CRT defaults, and compact 8-cell menu sliders.
- Hardened cross-platform macOS and Windows release packaging and symlink/bundle integration tests.
- Updated `ringbuf` to `0.5` and refreshed `rustls`, `rustls-webpki`, `url`, and `webpki-roots` in `Cargo.lock` to address `RUSTSEC-2026-0285`, `RUSTSEC-2026-0293`, `RUSTSEC-2026-0346`, `RUSTSEC-2026-0348`, `RUSTSEC-2026-0349`, `RUSTSEC-2026-0381`, `RUSTSEC-2026-0382`, and `RUSTSEC-2026-0592`.

## [0.3.52] - 2026-07-12

### Changed
- Refreshed the in-cabinet menu palette, hierarchy, selected states, and supporting text contrast across the home screen, settings, ROM browser, folder pickers, and pause overlays.
- Reduced glass processing and removed chromatic aberration from software menus while preserving the configured CRT treatment for gameplay.

## [0.3.51] - 2026-07-12

### Added
- Added an in-app ROM Library settings workflow for importing a selected folder into the fixed default library with copy or symlink mode.
- Added an in-app active-folder picker so users can designate a different ROM library root without importing files.

### Changed
- Updated `crossbeam-epoch` to `0.9.20` to address `RUSTSEC-2026-0204` in the development dependency graph.

## [0.3.50] - 2026-06-21

### Added
- Expanded the CPU ALU/index diagnostic cartridge matrix with an explicit `AND zp` zero-page logical case and retained `and_zp_result` telemetry.
- Expanded the CPU ALU/index diagnostic cartridge matrix with explicit `ORA zp` and `EOR zp` zero-page logical cases and retained `ora_zp_result` and `eor_zp_result` telemetry.

### Changed
- Bumped diagnostic telemetry to schema 85 and suite version to `diagnostic-cartridge-v85`.
- Updated the CPU ALU/index matrix contract to six logic cases, logic mask `0x3F`, and ten total ALU/index cases.
- Bumped diagnostic telemetry to schema 84 and suite version to `diagnostic-cartridge-v84`.
- Updated the CPU ALU/index matrix contract to four logic cases, logic mask `0x0F`, and eight total ALU/index cases.

## [0.3.49] - 2026-06-21

### Added
- Expanded the CPU load/store/transfer diagnostic cartridge matrix with an explicit `LDX zp` zero-page load case and retained `load_x_zp_result` telemetry.
- Expanded the CPU load/store/transfer diagnostic cartridge matrix with an explicit `LDY zp,X` indexed zero-page load case and retained `load_y_zp_x_result` telemetry.

### Changed
- Bumped diagnostic telemetry to schema 83 and suite version to `diagnostic-cartridge-v83`.
- Updated the CPU load/store matrix contract to eight load cases, load mask `0xFF`, and nineteen total load/store/transfer cases.

## [0.3.48] - 2026-06-21

### Added
- Expanded the CPU load/store/transfer diagnostic cartridge matrix with an explicit `LDX zp,Y` indexed zero-page load case and retained `load_x_zp_y_result` telemetry.
- Expanded the CPU load/store/transfer diagnostic cartridge matrix with an explicit `LDA (zp),Y` indirect-indexed load case and retained `load_indirect_y_result` telemetry.

### Changed
- Bumped diagnostic telemetry to schema 81 and suite version to `diagnostic-cartridge-v81`.
- Updated the CPU load/store matrix contract to six load cases, load mask `0x3F`, and seventeen total load/store/transfer cases.
- Bumped diagnostic telemetry to schema 80 and suite version to `diagnostic-cartridge-v80`.
- Updated the CPU load/store matrix contract to five load cases, load mask `0x1F`, and sixteen total load/store/transfer cases.

## [0.3.47] - 2026-06-20

### Added
- Added local dev-build CI evidence runner output for fmt, IP compliance, offline security audit, diagnostic baseline/bundle/e2e, observability verifiers, diagnostic profile, build, test, smoke-binary, and clippy gates.
- Added host-input observability coverage for input remapping, disconnected/default controllers, injected host events, OS-typed minifb/gilrs input snapshots, and live gilrs polling paths.
- Added CLI coverage for the ROM folder import copy/symlink workflow.
- Expanded the CPU load/store/transfer diagnostic cartridge matrix with official `STA abs,X`, `STA zp,X`, `STA (zp,X)`, and `STA (zp),Y` store addressing-mode cases.

### Changed
- Bumped diagnostic telemetry to schema 79 and suite version to `diagnostic-cartridge-v79`.
- Updated the CPU load/store matrix contract to seven store cases, store mask `0x7F`, and fifteen total load/store/transfer cases.
- Made the local CI security-audit gate use cached offline advisory data so dev-build validation does not depend on GitHub during the run.

## [0.3.46] - 2026-06-20

### Added
- Added a generated Mapper 4/MMC3 sprite A12-source gate diagnostic variant that proves low-pattern sprite rendering suppresses MMC3 scanline IRQ clocks while high sprite pattern-table rendering still triggers the configured IRQ.

### Changed
- Bumped diagnostic telemetry to schema 75 and added the `mapper4.mmc3_sprite_a12_irq_gate` probe to the AI observability catalog.

## [0.3.45] - 2026-06-20

### Added
- Added a generated Mapper 4/MMC3 A12-source gate diagnostic variant that proves low-pattern background rendering suppresses MMC3 scanline IRQ clocks while high-pattern background rendering still triggers the configured IRQ.

### Changed
- Bumped diagnostic telemetry to schema 74 and added the `mapper4.mmc3_a12_irq_gate` probe to the AI observability catalog.

## [0.3.44] - 2026-06-20

### Added
- Added a generated Mapper 3/CNROM rendered CHR-bank diagnostic variant with host-sampled pixel telemetry for CHR bank writes while background rendering remains enabled.

### Changed
- Bumped diagnostic telemetry to schema 73 and added the `mapper3.rendered_chr_bank_switch` probe to the AI observability catalog.

## [0.3.43] - 2026-06-20

### Added
- Added the `ppu_attribute_quadrant_signature` diagnostic cartridge fixture with host-sampled attribute-table quadrant palette telemetry.
- Added the `ppu_attribute_quadrant_fault` scenario-suite fixture and AI route so automated debugging can localize attribute quadrant palette regressions to `ppu.attribute_quadrant`.

### Changed
- Bumped diagnostic telemetry to schema 72 and scenario-suite artifacts to schema 23 for the new 45-scenario, 37-route AI corpus.
- Hardened diagnostic AI fix-handoff generation so stale aggregate e2e reports are warnings instead of blocking per-route handoff creation.
- Updated the PPU pixel-pipeline coverage gap to account for deterministic attribute-quadrant coverage while keeping broader tile-fetch and sprite-mux risks explicit.

### Tests
- Added cartridge, CLI, verifier, e2e, and AI route-matrix coverage for the PPU attribute-quadrant fixture and route counts.

## [0.3.42] - 2026-06-20

### Added
- Added the `ppu_pixel_phase_signature` diagnostic cartridge fixture with host-sampled scanline-local background pixel phase telemetry.
- Added the `ppu_pixel_phase_fault` scenario-suite fixture and AI route so automated debugging can localize background pixel phase regressions to `ppu.pixel_phase`.

### Changed
- Bumped diagnostic telemetry to schema 71 and scenario-suite artifacts to schema 22 for the new 44-scenario, 36-route AI corpus.
- Updated the PPU pixel-pipeline coverage gap to account for deterministic pixel-phase coverage while keeping broader tile-fetch, attribute, and sprite-mux risks explicit.

### Tests
- Added cartridge, CLI, verifier, e2e, and AI artifact coverage for the PPU pixel-phase fixture and route counts.

## [0.3.41] - 2026-06-19

### Added
- Added a CPU status/BIT diagnostic cartridge matrix covering BIT zero-page/absolute status behavior plus SEC/CLC, SEI/CLI, SED/CLD, and CLV flag transitions.
- Added the `cpu_status_matrix_fault` scenario-suite fixture and AI route so automated debugging can localize status flag regressions to `cpu.status.bit_flags`.

### Changed
- Bumped diagnostic telemetry to schema 70 and scenario-suite artifacts to schema 21 for the new status/BIT telemetry and 43-scenario, 35-route AI corpus.
- Hardened the diagnostic cartridge profiler so default binary resolution honors `CARGO_TARGET_DIR`, records `config.target_dir`, and fails when sampled telemetry is missing build `version`, `build_type`, or `package_version`.

### Tests
- Added cartridge, CLI, verifier, e2e, and AI artifact coverage for the status/BIT fixture and route counts.
- Added profiler-script integration coverage for `CARGO_TARGET_DIR` plus missing-build-metadata validation.

## [0.3.40] - 2026-06-19

### Added
- Added release-vs-dev build metadata to diagnostic telemetry, triage JSON, bundle manifests, scenario-suite root artifacts, input-sweep artifacts, observability/e2e summaries, and diagnostic profiles.
- Added verifier coverage so AI-facing diagnostic suites must expose consistent `version`, `build_type`, and `package_version` fields.

### Changed
- Bumped diagnostic telemetry to schema 69 and the affected wrapper artifact schemas for bundle, triage, scenario-suite, observer, and input-sweep outputs.
- Included post-`v0.3.39` diagnostic observability work: input-sweep coverage-gap evidence, dev-build CLI version metadata, and build-identifiable diagnostic evidence.

## [0.3.4] - 2026-06-02

### Added
- Added a diagnostic cartridge profiler with JSON, Markdown, and CI release-gate output for headless performance telemetry.

### Changed
- Expanded the PPU scroll seam diagnostic into a four-sample fine-X and vertical scroll matrix.
- Updated diagnostic telemetry schema 38 and release evidence docs to expose the new scroll seam probes.

## [0.3.3] - 2026-06-02

### Added
- Added the headless diagnostic test cartridge, telemetry schema, Markdown report, triage bundle, and scenario-suite observability workflow.
- Added AI-oriented diagnostic indexes, route matrices, debug packets, localization scoring, session plans, and artifact verification.
- Added targeted CPU, PPU, DMA, APU, joypad, and mapper diagnostic fixtures for failure replay and source/test localization.

## [0.3.2] - 2026-05-23

### Security
- Updated the updater TLS dependency path by moving `rustls-webpki` from 0.103.9 to 0.103.13.
- Added `cargo audit` to CI and release workflows so dependency advisories block future releases when they become actionable vulnerabilities.

### Compliance
- Removed the bundled `nestest.nes` binary test fixture and replaced it with generated in-memory CPU program coverage.
- Added an executable IP compliance audit and documented final M4 release-candidate evidence.

### Changed
- Updated `minifb` from 0.27 to 0.28.
- Tightened release checklist validation, issue-template YAML, and public no-ROM guidance.
## [0.3.1] - 2026-04-26

### Added
- Added automatic marquee scrolling for selected long game names in the home screen favorites list, recent games list, ROM browser, and first-run folder setup browser
- Kept row markers, favorite stars, directory prefixes, and file size labels fixed while only the selected title text scrolls

### Changed
- Long unselected game names now truncate with an ellipsis instead of silently cutting off mid-title
- Added a short pause before marquee scrolling starts so readable names do not move immediately

### Fixed
- Fixed long ROM names like "TEENAGE MUTANT NINJA..." being impossible to read completely from the browser list
- Updated the release workflow so platform binaries are staged with their final download names before upload, avoiding ambiguous assets such as a generic `oxidenes` file

### Tests
- Added unit coverage for marquee pause/scroll behavior and character-count-based ellipsis truncation

## [0.3.0] - 2026-04-26

### Changed
- Rebuilt the CRT television frame around a heavier black consumer-TV cabinet instead of the previous flatter silver bezel
- Increased the window and TV canvas to give the cabinet more breathing room against the wall and table
- Redesigned the bottom control panel with a thicker face, centered OxideNES badge, speaker grilles, round front buttons, a round green LED, and a recessed input slot
- Added a more realistic wood tabletop/stand with plank seams, grain variation, contact shadow, and front lip shading
- Simplified the bezel stack after visual review so the screen surround reads as a single heavy CRT shell instead of layered LCD-like trim
- Added subtle CRT tube edge shading so the visible screen has rounded glass corners and more depth without warping gameplay geometry
- Reworked the glass reflection model with softer asymmetric highlights, side reflections, bottom bounce light, and cooler specular tint

### Fixed
- Removed the dynamic shifted-screen glass ghost that could look like lower-screen interference when sprites moved
- Kept the existing custom frame pacer after testing showed a presentation-timing change did not improve the artifact and hurt performance
- Restored the TV/background composition so the cabinet stands farther off the wall with a longer, cleaner shadow instead of clipping at the right edge
- Adjusted the TV proportions so the body feels thicker and heavier, closer to an old CRT television

### Performance
- Avoided the per-frame dynamic glass ghost blend while preserving glass tint and reflection effects
- Kept CRT screen curvature as a precomputed shading table, avoiding extra per-frame geometry work

## [0.2.3] - 2026-04-26

### Performance
- Added a flat CRT scaler fast path for the default non-barrel rendering mode
- Cached horizontally scaled NES rows and reused them during vertical blending
- Reduced `crt_filter` benchmark median from about 8.10ms to about 6.35ms on the local Windows benchmark run

### Tests
- Added byte-for-byte equivalence coverage for the new flat CRT masked/basic paths

## [0.2.2] - 2026-04-12

### Added
- Extracted rendering module (`src/rendering.rs`) with CRT filter, glass effects, bloom, and glow
- Criterion benchmarks for CRT filter and glass effects (`benches/crt_bench.rs`, `benches/glass_bench.rs`)
- 3-level performance overlay toggled with F10 (Off / Basic / Detailed)
- Parallelism regression tests

### Fixed
- Quick overlay menu (LB+RB) hidden under game frame due to unconditional CRT rendering overwriting composite buffer
- Quick overlay menu border clipping text on right side (widened from 20 to 24 tiles)
- Binary name references in README (`nes-emulator` → `oxidenes`)

## [0.2.1] - 2026-04-05

### Performance
- Precomputed fused scanline × vignette lookup table (`sv_table`) eliminating per-pixel multiply+shift in CRT hot loop

### Fixed
- CRT live-preview regression: scanline and vignette sliders now immediately rebuild `sv_table` so the preview is never stale

## [0.2.0] - 2026-04-01

### Performance
- SWAR bilinear interpolation: packs R+B channels into single u32 register, reducing per-pixel multiply count from 12 to 8
- Fused gamma/brightness/contrast LUT into CRT filter loop (eliminates separate 691K-pixel pass)
- Merged phosphor warmth × scanline/vignette into single multiply-shift stage (saves 6 ops/pixel)
- Eliminated ghost buffer memcpy (~2.7MB/frame) by reading ghost pixels directly from CRT output buffer

## [0.1.9] - 2026-03-26

### Performance
- Optimized frame pacer with additive timing to eliminate cumulative drift
- Disabled redundant minifb frame limiter (custom hybrid pacer handles timing exclusively)
- Added early exits for CRT phosphor bloom, scanline glow, and gamma/brightness when parameters are zero
- Eliminated chromatic aberration temp buffer copy (~1ms/frame savings via buffer swap)
- Removed redundant `.min(255)` bounds checks in scanline glow (mathematically proven safe)
- Added call-site guards for glass effects when intensity is zero
- Optimized rewind buffer with bulk byte serialization and pre-allocated snapshots
- Vectorization-friendly rewind deserialization using `chunks_exact` iterator pattern
- Cached PPU greyscale and emphasis flags (eliminates per-pixel mask recomputation)
- Added PPU color emphasis early exit for 61,440 pixels/frame
- Cached Mapper003 CHR bank count (eliminates division on ~200K CHR reads/frame)
- Added Bus cheat loop short-circuit with cached `has_enabled_cheats` flag
- Added APU external audio fast path (skips FP multiply when output is zero)

## [0.1.7] - 2026-03-24

### Fixed
- Crash on malformed GitHub API response in auto-updater (replaced unwrap with graceful error handling)
- Crash on corrupt/truncated ROM files with trainer flag (added bounds check before CRC hash)
- Moved version label to subtle lower-right corner (shows v0.x.y instead of prominent UPDATE banner)

### Security
- Restricted Lua scripting sandbox (removed debug library access)
- Added packet length validation tests for netplay (confirmed existing guards are safe)

### Changed
- Redesigned CRT TV bezel with thinner, proportional frame matching real vintage CRT TVs
- Game screen enlarged from 820×616 to 960×720 (integer 3× NES vertical scale)
- Screen fills ~80% of TV face (was ~53%), window reduced to 1100×954

## [0.1.6] - 2026-03-23

### Changed
- Redesigned CRT TV bezel with thinner, proportional frame matching real vintage CRT TVs
- Game screen enlarged from 820×616 to 960×720 (integer 3× NES vertical scale)
- Screen now fills ~80% of TV face (was ~53%)
- Window size reduced from 1200×1060 to 1100×954 for better 1080p compatibility
- Proportionally resized all TV elements (speaker grille, RCA jacks, buttons, badge)
- Console shelf panel reduced from 160px to 110px

## [0.1.5] - 2026-03-23

### Added
- Configurable netplay port (default remains 7777, changeable via in-game menu)
- Keepalive heartbeat every 2 seconds to prevent firewall UDP timeout
- Port picker in netplay submenu (digit entry with validation)

### Changed
- `host()` now uses the configured port instead of hardcoded 7777
- Default join address syncs when port is changed
- Host menu label shows currently configured port

## [0.1.4] - 2026-03-23

### Added
- Silver CRT TV frame with speaker grille, RCA jacks, and buttons for authentic retro aesthetic

### Fixed
- Adjusted CRT screen geometry to fit the new TV frame (screen height, position, panel spacing)

## [0.1.3] - 2026-03-23

### Fixed
- Resolved all clippy warnings for clean CI builds

### Changed
- Added libudev-dev to Linux CI build dependencies

## [0.1.2] - 2026-03-22

### Added
- First-run ROM folder setup with retro-styled UI dialog
- CRT realism enhancements for consumer TV authenticity (phosphor mask, refined scanlines)

### Changed
- Retro CRT TV-style OSD bars with segmented blocks, green phosphor pipe styling
- Full-width OSD bar spanning entire TV screen with universal brightness/contrast icons
- Thin pipe bars for cleaner OSD appearance

### Fixed
- blend_bilinear_rgb operator precedence bug and eliminated per-pixel divisions
- CRT mask visibility and controller input issues
- Distinguished dev and release builds

### Performance
- Optimized CRT pipeline: 18.4ms to 14.7ms per frame (20% faster)
- Eliminated per-pixel divisions and per-frame allocations in CRT rendering
- Single-slab ghost copy with low-intensity tint skip optimization
- Hybrid frame pacer with Windows timer resolution boost

## [0.1.1] - 2026-03-22

### Changed
- Replaced Inno Setup installer with WiX MSI (.msi) format
- MSI supports silent install via `msiexec /i`, desktop shortcut, .nes file association
- Added missing Linux build dependencies for CI (libudev-dev, libx11-dev)
- Fixed crate imports after package rename to oxidenes

## [0.1.0] - 2026-03-19

### Added
- Initial release
- 20 mapper support (0, 1, 2, 3, 4, 5, 7, 9, 10, 11, 19, 24, 26, 34, 66, 69, 71, 79, 85, 206)
- CRT filter with configurable parameters (scanlines, phosphor, vignette, blur, curvature)
- Shadow mask and aperture grille simulation
- Glass reflection with chromatic aberration
- Full input remapping for keyboard and controller (P1 + P2)
- In-app rebinding UI with conflict detection
- Save states with thumbnail previews
- Rewind with VHS tape visual effect
- UDP netplay for local network multiplayer
- Lua scripting engine
- Local achievement system
- Input recording and playback with FM2 export
- ROM database with auto-identification
- Battery SRAM persistence
- Game Genie cheat code support
- Auto-update checker (GitHub Releases)
- Cross-platform CI/CD (Windows, Linux, macOS)
- Windows installer (Inno Setup)
- Built-in file browser
- Controls reference page
