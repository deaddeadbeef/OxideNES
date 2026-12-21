# OXIDE 3D — Built-In 3D Engine Cartridge

`OXIDE 3D` (`builtin://oxide-3d`) is an original, 100% synthetic pure-6502 3D NES cartridge generated entirely in Rust (`src/three_d_demo.rs`). It targets MMC3 TGROM (Mapper 4 with 8 KB banked CHR-RAM) and renders a double-buffered `128 x 96` 2bpp viewport using zero emulator hacks and zero external assets.

## Provenance & Legal Safety

- Generated strictly at runtime/build time from 6502 opcodes, precomputed math LUTs, and procedural bitmap tiles in [`src/three_d_demo.rs`](../src/three_d_demo.rs).
- Contains zero third-party ROM code, graphics, audio, or copyrighted assets.
- Never committed to git as a binary `.nes` artifact (`scripts/ip_compliance_audit.py` enforces this); use `--export-3d-rom <PATH>` to write a standalone `.nes` file outside the repository.

## iNES Cartridge Hardware Profile

| Property | Value |
| --- | --- |
| Format | iNES 1.0 (`NES\x1A`) |
| Mapper | 4 (MMC3 TGROM) |
| PRG-ROM | 64 KB (8 x 8 KB banks) |
| CHR | 0 CHR-ROM banks (8 KB banked CHR-RAM) |
| Nametable Mirroring | Horizontal |
| Battery PRG-RAM | 8 KB (`$6000..=$7FFF`, signature `OX3D`) |

## MMC3 CHR-RAM Double-Buffer Bank Map

Uses `chr_inversion = 1` (`$8000 = $80 | reg`), BG pattern table `$0000`, and Sprite pattern table `$1000`.

| Register | PPU Range | CHR-RAM Bank(s) | Purpose |
| --- | --- | --- | --- |
| `R2` | `$0000..=$03FF` | `0` | Fixed 1 KB font, cockpit bezel, and stars (BG `$00..=$3F`) |
| `R0`, `R1` | `$1000..=$1FFF` | `0`, `0` | `R0=0` maps Bank 0 (`$1000..=$13FF`) and sprite Bank 1 (`$1400..=$17FF`, sprites `$40..=$7F`); `R1=0` maps Bank 0 (`$1800..=$1FFF`) |
| `(R3, R4, R5)` | `$0400..=$0FFF` | `(2, 3, 4)` | Double-buffer viewport page 0 (tiles `$40..=$FF`, 16x12 grid) |
| `(R3, R4, R5)` | `$0400..=$0FFF` | `(5, 6, 7)` | Double-buffer viewport page 1 (swapped atomically on flip VBlank) |

The viewport sits at nametable cols `8..=23`, rows `7..=18` using BG palette 0 (`$0F` black, `$11` cobalt, `$2C` electric cyan, `$30` phosphor white).

## PRG-RAM Layout (`$6000..=$6FFF`)

| Range | Purpose |
| --- | --- |
| `$6000..=$6007` | Battery SRAM: `"OX3D"`, 16-bit LE high score (capped at `9999`), boot count, checksum (`$6004 ^ $6005 ^ 0x3D`) |
| `$6010..=$604F` | Dirty-chunk tracking arrays (`SHADOW_DIRTY`, `PREV_DIRTY_0/1`, `NEED_CLEAR`) |
| `$6050..=$6059` | Precomputed decimal HUD tiles (`SCORE` 4 bytes, `HI` 4 bytes, `HITS` 2 bytes) updated outside VBlank |
| `$6400..=$6FFF` | Page-aligned linear CHR-order `128 x 96` 2bpp shadow framebuffer (3,072 bytes) |

## NMI Blit Cycle Budget

PRG Banks 3, 4, and 5 host 16 unrolled `192`-byte chunk copy routines (`LDA abs; STA $2007` repeated 192 times). Each NMI scans at most 4 chunks (resuming next VBlank when clean), gates `update_hud_vblank` on `ZP_HUD_DIRTY != 0`, and defers `nmi_rot_dirty` until after `nmi_ppu_reset` (`$2005`/`$2000`):

- Unrolled payload transfer: `192 * (4 + 4) = 1,536` CPU cycles (no index math or page-crossing penalty).
- Measured max chunk-blit VBlank (entry + 7-cycle push + 6-cycle latency through `STA $2000`, 96 samples including chunk-15-only blit): `1,941` CPU cycles (`332` cycles margin inside NTSC `~2,273`-cycle VBlank).
- Measured max flip VBlank (OAM DMA + gated precomputed HUD update + atomic `(R3, R4, R5)` page flip through `STA $2000`, 72 samples): `842` CPU cycles (`1,431` cycles margin).
- Measured max clean-skip exit (4 clean chunks scanned): `227` CPU cycles.

## Modes & Controls

| Mode (`$0010`) | Name | Controls |
| --- | --- | --- |
| `0` | **Title Screen** | Spinning 3D `COBRA MK` wireframe; `Up`/`Down`: move cursor; `Start`/`A`: launch mode |
| `1` | **Vector Flight** | `D-Pad`: aim cockpit reticle; `A`: fire twin 3D lasers; `B`: boost; `Select`: Title |
| `2` | **Raycast Corridor** | `Left`/`Right`: turn; `Up`/`Down`: move with collision; `B`: sprint; `A`: ping/dither toggle; `Select`: Title |
| `3` | **Polyhedron Lab** | `D-Pad`: rotate; `A`: cycle 4 meshes; `B`: toggle auto-tumble; `Start`: reset angles; `Select`: Title |

## Zero-Page Telemetry Contract (`$0010..=$0024`)

| Address | Symbol | Description |
| --- | --- | --- |
| `$0010` | `ZP_3D_MODE` | Active mode (`0..=3`) |
| `$0011` | `ZP_3D_CURSOR` | Title menu cursor (`0..=2`) |
| `$0012..=$0013` | `ZP_3D_FRAME_LO/HI` | 16-bit NMI frame counter |
| `$0014` | `ZP_3D_P1_BUTTONS` | Held P1 buttons (`A=$80, B=$40, Sel=$20, Start=$10, Up=$08, Down=$04, Left=$02, Right=$01`) |
| `$0015` | `ZP_3D_P1_PRESSED` | Newly pressed P1 buttons |
| `$0016` | `ZP_3D_RENDER_FRAMES` | Completed atomic double-buffer page flips |
| `$0017` | `ZP_3D_FRONT_BUF` | Active front buffer (`0` or `1`) |
| `$0018..=$0019` | `ZP_3D_ANGLE_Y/X` | Model yaw/pitch or raycast 64-angle yaw |
| `$001A` | `ZP_3D_BLIT_PENDING` | `1` while NMI is uploading dirty chunks |
| `$001B` | `ZP_3D_MESH_INDEX` | Active Polyhedron Lab mesh (`0=COBRA MK, 1=CUBE, 2=OCTA, 3=PYRAMID`) |
| `$001C..=$001D` | `ZP_3D_SCORE_LO/HI` | Vector Flight 16-bit LE score (`+25` per hit) |
| `$001E..=$001F` | `ZP_3D_CAM_X/Y` | Raycast `4.4` fixed-point camera position |
| `$0020` | `ZP_3D_AUTO_TUMBLE` | Polyhedron Lab auto-tumble flag |
| `$0021` | `ZP_3D_SFX_COUNT` | Total APU SFX triggers |
| `$0022` | `ZP_3D_ENEMY_Z` | Vector Flight enemy depth (`26..=190`) |
| `$0023` | `ZP_3D_HIT_COUNT` | Vector Flight enemy hits |
| `$0024` | `ZP_3D_HIGH_SCORE_LO` | SRAM high score low byte mirror |

## CLI Recipes

```bash
# Headless boot into OXIDE 3D and capture RAM telemetry
oxidenes --headless --3d-demo --frames 90 \
  --watch-ram 0x0010..=0x0024 \
  --report-json /tmp/oxide_3d_report.json

# Export a standalone .nes image outside the repository
oxidenes --export-3d-rom /tmp/oxide_3d.nes
```
