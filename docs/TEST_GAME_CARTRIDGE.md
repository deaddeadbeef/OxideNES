# OXIDE RUNNER — Built-In Test Game Cartridge

`OXIDE RUNNER` (`builtin://oxide-runner`) is OxideNES's original, 100% synthetic playable NES cartridge generated entirely in Rust (`src/test_game.rs`) with procedural 8x8 CHR graphics and custom 6502 machine code. It is designed both as an immediately playable zero-setup showcase inside MetaOS and as a deterministic automation target for agents using OxideNES's headless CLI runner (`--watch-ram`, `--input-script`, `--screenshot`, `--report-json`).

## Provenance & Legal Safety

- Generated strictly at runtime / build time from 6502 opcodes and procedural geometric bitmaps in [`src/test_game.rs`](../src/test_game.rs).
- Contains zero third-party ROM code, graphics, audio, or copyrighted character assets.
- Never committed to git as a binary `.nes` artifact (`scripts/ip_compliance_audit.py` enforces this); use `--export-test-rom <PATH>` whenever you want a standalone `.nes` copy outside the repository.

## iNES Cartridge Hardware Profile

| Property | Value |
| --- | --- |
| Format | iNES 1.0 (`NES\x1A`) |
| Mapper | 0 (NROM-256) |
| PRG-ROM | 32 KB (`$8000..=$FFFF`) |
| CHR-ROM | 8 KB (`$0000..=$1FFF`, BG table `0` / Sprite table `1`) |
| Nametable Mirroring | Vertical (`$2000` & `$2400`, 512px horizontal world) |
| Battery SRAM | 8 KB (`$6000..=$7FFF`, signature `OXHI`) |

## Modes & Controls

| Mode (`$0010`) | Name | Key Controls |
| --- | --- | --- |
| `0` | **Title Screen** | `Up` / `Down` / `Select`: move cursor (`0..=4`); `A` / `Start`: enter selected mode |
| `1` | **Playable Stage** | `Left` / `Right`: run; `B` (hold): dash; `A`: jump; `Start`: pause; `Select`: return to Title |
| `2` | **PPU Scroll + Palette Room** | `Left` / `Right`: scroll across `$2000`/`$2400` seam; `A`: toggle auto-scroll; `Select` / `B`: return to Title |
| `3` | **64-Sprite OAM Stress Room** | Displays all 64 OAM sprites (8x8 animated grid); `A`: toggle H+V flip; `Select` / `B`: return to Title |
| `4` | **APU Sound Lab** | `Up` / `Down`: select Pulse 1 / Pulse 2 / Triangle / Noise / Full Chord; `A` / `Start`: play waveform; `Select` / `B`: return to Title |
| `5` | **Controller + SRAM Lab** | Live held-button indicator sprites (`A B SEL STA UP DN LT RT`); `A` / `Start`: increment & checksum SRAM high score; `Select`: return to Title |

## Zero-Page Telemetry Contract (`$0010..=$0024`)

Agents can pass `--watch-ram 0x0010..=0x0024` in `--headless` runs to inspect live gameplay state:

| Address | Field | Notes |
| --- | --- | --- |
| `$0010` | `mode` | `0=Title`, `1=Gameplay`, `2=PPU Room`, `3=Sprite Room`, `4=APU Lab`, `5=Input+SRAM Lab` |
| `$0011` | `menu_cursor` | Selected Title menu row (`0..=4`) |
| `$0012` | `frame_lo` | Low byte of NMI-synced main-loop frame counter |
| `$0013` | `frame_hi` | High byte of frame counter |
| `$0014` | `p1_buttons` | Raw shifted Controller 1 mask (`A=$80, B=$40, Sel=$20, Start=$10, Up=$08, Down=$04, Left=$02, Right=$01`) |
| `$0015` | `p1_pressed` | Edge-triggered button mask for the current frame |
| `$0016` | `player_x` | Hero viewport X position (`16..=232`) |
| `$0017` | `player_y` | Hero viewport Y position (ground = `176`) |
| `$0018` | `player_vy` | Signed vertical velocity (`i8` encoded as `u8`) |
| `$0019` | `player_on_ground` | `1` when resting on ground or elevated platform, `0` airborne |
| `$001A` | `camera_x_lo` | Horizontal camera scroll low byte (`0..=255`) |
| `$001B` | `camera_x_hi` | Horizontal camera nametable bit (`0` or `1`) |
| `$001C` | `score_lo` | Score low byte (`+10` per collected coin) |
| `$001D` | `score_hi` | Score high byte |
| `$001E` | `coins_collected` | Total coins collected (`0..=8`) |
| `$001F` | `lives` | Remaining player lives (starts at `3`) |
| `$0020` | `paused` | `1` when paused (`Start` toggles) |
| `$0021` | `sfx_trigger_count` | Counter incremented whenever jump/coin/hurt/blip/APU SFX triggers |
| `$0022` | `room_substate` | Mode-specific state (auto-scroll flag, flip flags, APU cursor, etc.) |
| `$0023` | `coin_collected_mask` | Bitmask of collected stage coins (`bits 0..7`) |
| `$0024` | `high_score_lo` | Battery SRAM high score low byte (`$6004` mirror) |

## Battery SRAM Layout (`$6000..=$6007`)

| Address | Field | Notes |
| --- | --- | --- |
| `$6000..=$6003` | `signature` | ASCII `"OXHI"` |
| `$6004..=$6005` | `high_score` | 16-bit little-endian persistent high score |
| `$6006` | `boot_count` | Incremented on each cartridge cold reset |
| `$6007` | `checksum` | `$6004 ^ $6005 ^ 0x5A` |

## Agent CLI Recipes

```bash
# Play Title -> Stage -> Run & Jump -> Collect Coin, capturing PNG + JSON telemetry
oxidenes --headless --test-game --frames 90 \
  --input-script "wait:15; tap:start; wait:10; hold:35:right; tap:a+right; hold:20:right" \
  --render-mode cabinet \
  --screenshot target/val/oxide_runner_gameplay.png \
  --watch-ram 0x0010..=0x0024 \
  --report-json target/val/oxide_runner_report.json

# Export a standalone .nes cartridge image to a scratch path outside git
oxidenes --export-test-rom /tmp/oxide_runner.nes
```
