use std::collections::HashMap;

pub const THREE_D_DEMO_PROVENANCE: &str = "Generated OxideNES original 3D NES cartridge (OXIDE 3D): 100% synthetic MMC3 TGROM (Mapper 4, 8 KB CHR-RAM) pure 6502 software 3D engine with procedural font/sprites, zero external ROM assets.";
pub const THREE_D_DEMO_TITLE: &str = "OXIDE 3D";
pub const THREE_D_DEMO_VIRTUAL_PATH: &str = "builtin://oxide-3d";
pub const THREE_D_DEMO_FILE_STEM: &str = "oxide_3d";

pub const THREE_D_DEMO_PRG_SIZE: usize = 64 * 1024; // 8 x 8 KB MMC3 PRG banks
pub const THREE_D_DEMO_CHR_SIZE: usize = 0; // 8 KB CHR-RAM on cartridge
const BANK_SIZE: usize = 8 * 1024;
const PRG_BANKS: usize = 8;

// Button bit masks in $0014 / $0015 (shifted left via LSR $4016 / ROL ZP)
pub const BTN_A: u8 = 0x80;
pub const BTN_B: u8 = 0x40;
pub const BTN_SELECT: u8 = 0x20;
pub const BTN_START: u8 = 0x10;
pub const BTN_UP: u8 = 0x08;
pub const BTN_DOWN: u8 = 0x04;
pub const BTN_LEFT: u8 = 0x02;
pub const BTN_RIGHT: u8 = 0x01;

// Public mode IDs ($0010)
pub const MODE_TITLE: u8 = 0;
pub const MODE_VECTOR_FLIGHT: u8 = 1;
pub const MODE_RAYCAST_CORRIDOR: u8 = 2;
pub const MODE_POLYHEDRON_LAB: u8 = 3;

// Public zero-page telemetry contract ($0010..=$0024)
pub const ZP_3D_MODE: u8 = 0x10;
pub const ZP_3D_CURSOR: u8 = 0x11;
pub const ZP_3D_FRAME_LO: u8 = 0x12;
pub const ZP_3D_FRAME_HI: u8 = 0x13;
pub const ZP_3D_P1_BUTTONS: u8 = 0x14;
pub const ZP_3D_P1_PRESSED: u8 = 0x15;
pub const ZP_3D_RENDER_FRAMES: u8 = 0x16;
pub const ZP_3D_FRONT_BUF: u8 = 0x17;
pub const ZP_3D_ANGLE_Y: u8 = 0x18;
pub const ZP_3D_ANGLE_X: u8 = 0x19;
pub const ZP_3D_BLIT_PENDING: u8 = 0x1A;
pub const ZP_3D_MESH_INDEX: u8 = 0x1B;
pub const ZP_3D_SCORE_LO: u8 = 0x1C;
pub const ZP_3D_SCORE_HI: u8 = 0x1D;
pub const ZP_3D_CAM_X: u8 = 0x1E;
pub const ZP_3D_CAM_Y: u8 = 0x1F;
pub const ZP_3D_AUTO_TUMBLE: u8 = 0x20;
pub const ZP_3D_SFX_COUNT: u8 = 0x21;
pub const ZP_3D_ENEMY_Z: u8 = 0x22;
pub const ZP_3D_HIT_COUNT: u8 = 0x23;
pub const ZP_3D_HIGH_SCORE_LO: u8 = 0x24;

// Zero-page scratch ($0000..=$000F)
const ZP_TMP0: u8 = 0x00;
const ZP_TMP1: u8 = 0x01;
const ZP_TMP2: u8 = 0x02;
const ZP_TMP3: u8 = 0x03;
const ZP_PTR_LO: u8 = 0x04;
const ZP_PTR_HI: u8 = 0x05;
const ZP_PTR2_LO: u8 = 0x06;
const ZP_PTR2_HI: u8 = 0x07;
const ZP_MUL_A: u8 = 0x08;
const ZP_MUL_B: u8 = 0x09;
const ZP_MUL_LO: u8 = 0x0A;
const ZP_MUL_HI: u8 = 0x0B;
const ZP_MUL_SIGN: u8 = 0x0C;
const ZP_NMI_TMP0: u8 = 0x0D;
const ZP_NMI_TMP1: u8 = 0x0E;

// Engine internal zero-page state ($0025..=$007F)
const ZP_PREV_BTN: u8 = 0x25;
const ZP_LATCHED_PRESSED: u8 = 0x26;
const ZP_MMC3_BANK_SEL: u8 = 0x27;
const ZP_SHADOW_R6: u8 = 0x28;
const ZP_SHADOW_R7: u8 = 0x29;
const ZP_BLIT_CHUNK: u8 = 0x2A;
const ZP_HIGH_SCORE_HI: u8 = 0x2B;
const ZP_HUD_DIRTY: u8 = 0x2C;
const ZP_MODE_CHANGE: u8 = 0x2D;
const ZP_SFX_TYPE: u8 = 0x2E;
const ZP_SFX_TIMER: u8 = 0x2F;
const ZP_RETICLE_X: u8 = 0x30;
const ZP_RETICLE_Y: u8 = 0x31;
const ZP_ENEMY_OFF_X: u8 = 0x32;
const ZP_ENEMY_OFF_Y: u8 = 0x33;
const ZP_ENEMY_SX: u8 = 0x34;
const ZP_ENEMY_SY: u8 = 0x35;
const ZP_ENEMY_MESH: u8 = 0x36;
const ZP_SPAWN_IDX: u8 = 0x37;
const ZP_LASER_TIMER: u8 = 0x38;
const ZP_HIT_TIMER: u8 = 0x39;
const ZP_GRID_SCROLL: u8 = 0x3A;
const ZP_DITHER_MODE: u8 = 0x3B;
const ZP_BOOST_ACTIVE: u8 = 0x3C;
const ZP_FRAME_BTN: u8 = 0x3D;
const ZP_FRAME_PRESSED: u8 = 0x3E;
const ZP_NMI_COUNT_WAIT: u8 = 0x3F;

// Line drawer / pixel plotter ZP ($0040..=$0054)
const ZP_X0: u8 = 0x40;
const ZP_Y0: u8 = 0x41;
const ZP_X1: u8 = 0x42;
const ZP_Y1: u8 = 0x43;
const ZP_COLOR: u8 = 0x44;
const ZP_DX: u8 = 0x45;
const ZP_DY: u8 = 0x46;
const ZP_SX: u8 = 0x47;
const ZP_SY: u8 = 0x48;
const ZP_ERR: u8 = 0x49;
const ZP_COUNT: u8 = 0x4A;
const ZP_PIX_X: u8 = 0x4B;
const ZP_PIX_Y: u8 = 0x4C;
const ZP_PIX_BIT: u8 = 0x4D;
const ZP_PIX_INV: u8 = 0x4E;
const ZP_DRAW_CX: u8 = 0x4F;
const ZP_DRAW_CY: u8 = 0x50;
const ZP_DRAW_Z: u8 = 0x51;
const ZP_DRAW_HALF: u8 = 0x52;
const ZP_NUM_VERTS: u8 = 0x53;
const ZP_NUM_EDGES: u8 = 0x54;

// 3D rotation / projection scratch ($0055..=$0065)
const ZP_SIN_Y: u8 = 0x55;
const ZP_COS_Y: u8 = 0x56;
const ZP_SIN_X: u8 = 0x57;
const ZP_COS_X: u8 = 0x58;
const ZP_VX: u8 = 0x59;
const ZP_VY: u8 = 0x5A;
const ZP_VZ: u8 = 0x5B;
const ZP_X1R: u8 = 0x5C;
const ZP_Y2R: u8 = 0x5D;
const ZP_Z2R: u8 = 0x5E;
const ZP_Z1R: u8 = 0x5F;
const ZP_SCALE: u8 = 0x60;
const ZP_VERT_IDX: u8 = 0x61;
const ZP_EDGE_IDX: u8 = 0x62;
const ZP_NEAR_TH: u8 = 0x63;
const ZP_MID_TH: u8 = 0x64;
const ZP_TMP4: u8 = 0x65;

// Raycaster ZP ($0066..=$007F)
const ZP_RAY_COL: u8 = 0x66;
const ZP_RAY_ANG: u8 = 0x67;
const ZP_RAY_MAP_X: u8 = 0x68;
const ZP_RAY_MAP_Y: u8 = 0x69;
const ZP_RAY_STEP_X: u8 = 0x6A;
const ZP_RAY_STEP_Y: u8 = 0x6B;
const ZP_RAY_SDX_LO: u8 = 0x6C;
const ZP_RAY_SDX_HI: u8 = 0x6D;
const ZP_RAY_SDY_LO: u8 = 0x6E;
const ZP_RAY_SDY_HI: u8 = 0x6F;
const ZP_RAY_DDX_LO: u8 = 0x70;
const ZP_RAY_DDX_HI: u8 = 0x71;
const ZP_RAY_DDY_LO: u8 = 0x72;
const ZP_RAY_DDY_HI: u8 = 0x73;
const ZP_RAY_SIDE: u8 = 0x74;
const ZP_RAY_CELL: u8 = 0x75;
const ZP_RAY_DIST: u8 = 0x76;
const ZP_RAY_STEPS: u8 = 0x77;
const ZP_RAY_H: u8 = 0x78;
const ZP_RAY_Y0: u8 = 0x79;
const ZP_RAY_Y1: u8 = 0x7A;
const ZP_RAY_MASK: u8 = 0x7B;
const ZP_RAY_INV: u8 = 0x7C;
const ZP_RAY_ROW: u8 = 0x7D;
const ZP_RAY_STEP_MOVE: u8 = 0x7E;
const ZP_DIG_H: u8 = 0x7F;

// Projected vertex cache ($0080..=$00AF): 16 vertices each
const ZP_VERT_SX: u8 = 0x80; // $80..=$8F
const ZP_VERT_SY: u8 = 0x90; // $90..=$9F
const ZP_VERT_SZ: u8 = 0xA0; // $A0..=$AF

// Scratch decimal digits & misc ($00B0..=$00BF)
const ZP_DIG_T: u8 = 0xB0;
const ZP_DIG_O: u8 = 0xB1;
const ZP_DIG_TH: u8 = 0xB2;
const ZP_NMI_R6_SAVE: u8 = 0xB3;
const ZP_NMI_SEL_SAVE: u8 = 0xB4;
const ZP_NMI_PTR_LO: u8 = 0xB5;
const ZP_NMI_PTR_HI: u8 = 0xB6;
const ZP_BURST_X: u8 = 0xB7;
const ZP_BURST_Y: u8 = 0xB8;
const ZP_NMI_DO_ROT: u8 = 0xB9;
const ZP_SCAN_BUDGET: u8 = 0xBA;

// OAM shadow ($0200..=$02FF)
const OAM_BUF: u16 = 0x0200;

// PRG-RAM / Battery SRAM layout ($6000..=$6FFF)
const SRAM_SIG0: u16 = 0x6000;
const SRAM_SIG1: u16 = 0x6001;
const SRAM_SIG2: u16 = 0x6002;
const SRAM_SIG3: u16 = 0x6003;
const SRAM_HI_LO: u16 = 0x6004;
const SRAM_HI_HI: u16 = 0x6005;
const SRAM_BOOTS: u16 = 0x6006;
const SRAM_CSUM: u16 = 0x6007;

const SHADOW_DIRTY: u16 = 0x6010; // 16 bytes
const PREV_DIRTY_0: u16 = 0x6020; // 16 bytes
const PREV_DIRTY_1: u16 = 0x6030; // 16 bytes
const NEED_CLEAR: u16 = 0x6040; // 16 bytes
const HUD_SC_DIG: u16 = 0x6050; // 4 precomputed decimal tiles for score (0000..=9999)
const HUD_HI_DIG: u16 = 0x6054; // 4 precomputed decimal tiles for high score (0000..=9999)
const HUD_HT_DIG: u16 = 0x6058; // 2 precomputed decimal tiles for hits (00..=99)
const SHADOW_FB_BASE: u16 = 0x6400; // 3,072 bytes ($6400..=$6FFF)

// Fixed tile indices in CHR-RAM Bank 0 (PT0 $0000..=$03FF)
const TILE_BLANK: u8 = 0x00;
const TILE_A: u8 = 0x01; // 'A'..'Z' = 0x01..=0x1A
const TILE_0: u8 = 0x1B; // '0'..'9' = 0x1B..=0x24
const TILE_COLON: u8 = 0x25;
const TILE_DASH: u8 = 0x26;
const TILE_PLUS: u8 = 0x27;
const TILE_SLASH: u8 = 0x28;
const TILE_DOT: u8 = 0x29;
const TILE_BANG: u8 = 0x2A;
const TILE_BEZEL_T: u8 = 0x2E;
const TILE_BEZEL_B: u8 = 0x2F;
const TILE_BEZEL_L: u8 = 0x30;
const TILE_BEZEL_R: u8 = 0x31;
const TILE_BEZEL_TL: u8 = 0x32;
const TILE_BEZEL_TR: u8 = 0x33;
const TILE_BEZEL_BL: u8 = 0x34;
const TILE_BEZEL_BR: u8 = 0x35;
const TILE_STAR_A: u8 = 0x36;
const TILE_STAR_B: u8 = 0x37;
const TILE_LINE_H: u8 = 0x3F;

// Fixed sprite tile indices in CHR-RAM Bank 1 (PT1 $1400..=$17FF via R0=0)
const SPR_CURSOR: u8 = 0x40;
const SPR_RETICLE_CORNER: u8 = 0x41;
const SPR_RETICLE_DOT: u8 = 0x42;
const SPR_MUZZLE: u8 = 0x43;
const SPR_HIT_BURST: u8 = 0x44;
const SPR_RADAR_CORNER: u8 = 0x45;
const SPR_RADAR_H: u8 = 0x46;
const SPR_RADAR_V: u8 = 0x47;
const SPR_RADAR_PLAYER: u8 = 0x48;
const SPR_RADAR_BEACON: u8 = 0x49;
const SPR_BOOST_CHEV: u8 = 0x4B;

// Fixed LUT locations inside PRG Bank 1 ($A000..=$BFFF via R7 = 1)
const LUT_SIN_ADDR: u16 = 0xA000; // 256 bytes: i8 sin(a) * 127
const LUT_PERSP_ADDR: u16 = 0xA100; // 256 bytes: round(56*64 / max(z,16)) clamped 14..=224
const LUT_SQR_LO_0: u16 = 0xA200; // 256 bytes: ((i*i)/4) & 0xFF for i=0..255
const LUT_SQR_LO_1: u16 = 0xA300; // 256 bytes: ((i*i)/4) & 0xFF for i=256..511
const LUT_SQR_HI_0: u16 = 0xA400; // 256 bytes: ((i*i)/4) >> 8 for i=0..255
const LUT_SQR_HI_1: u16 = 0xA500; // 256 bytes: ((i*i)/4) >> 8 for i=256..511
const MAP_ADDR: u16 = 0xA600; // 256 bytes: 16x16 dungeon map
const LUT_DELTA_LO: u16 = 0xA700; // 256 bytes: DDA delta_dist lo (4.4 scale: 256 / max(|cos(a)|, 1/16))
const LUT_DELTA_HI: u16 = 0xA800; // 256 bytes: DDA delta_dist hi
const LUT_WALL_H: u16 = 0xA900; // 256 bytes: column height from perp_dist (0..255)
const LUT_FOV_OFF: u16 = 0xAA00; // 64 bytes: signed ray angle offset per column
const LUT_COS_CORR: u16 = 0xAA40; // 64 bytes: fisheye cos correction (0..128)
const LUT_TILE_TO_CHUNK: u16 = 0xAB00; // 192 bytes: tile index 0..191 -> chunk 0..15
const LUT_BIT_MASK: u16 = 0xAC00; // 8 bytes
const LUT_BIT_INV: u16 = 0xAC08; // 8 bytes
const LUT_PAIR_MASK: u16 = 0xAC10; // 4 bytes: 2px pairs [0xC0, 0x30, 0x0C, 0x03]
const LUT_PAIR_INV: u16 = 0xAC14; // 4 bytes
const LUT_GRID_ROWS: u16 = 0xAC20; // 16 bytes: perspective ground line offsets
const LUT_CHUNK_LO: u16 = 0xAC30; // 16 bytes
const LUT_CHUNK_HI: u16 = 0xAC40; // 16 bytes
const LUT_PPU_CHUNK_LO: u16 = 0xAC50; // 16 bytes
const LUT_PPU_CHUNK_HI: u16 = 0xAC60; // 16 bytes
const LUT_CHUNK_BANK: u16 = 0xAC70; // 16 bytes: PRG bank (3, 4, or 5) hosting unrolled blit
const LUT_BLIT_FN_LO: u16 = 0xAC80; // 16 bytes
const LUT_BLIT_FN_HI: u16 = 0xAC90; // 16 bytes
const LUT_SPAWN_X: u16 = 0xACA0; // 8 bytes
const LUT_SPAWN_Y: u16 = 0xACA8; // 8 bytes
const CHR_BANK0_ADDR: u16 = 0xB000; // 1024 bytes: BG font + bezel tiles
const CHR_BANK1_ADDR: u16 = 0xB400; // 1024 bytes: Sprite sheet tiles

// Fixed Bank 1 LUT for 2-bit-per-pixel pairs -> solid color bytes
// For raycaster 2px column writes: color=1..3 at pair index 0..3

pub fn is_builtin_3d_demo_path(path: &str) -> bool {
    path.trim().eq_ignore_ascii_case(THREE_D_DEMO_VIRTUAL_PATH)
}

#[derive(Clone, Copy)]
enum FixupKind {
    Abs16,
    Rel8,
    LoByte,
    HiByte,
}

struct Fixup {
    file_offset: usize,
    cpu_addr: u16,
    label: String,
    kind: FixupKind,
}

struct Asm6502 {
    prg: Vec<u8>,
    cur_bank: usize,
    cur_window: u16,
    cursors: [usize; PRG_BANKS],
    labels: HashMap<String, u16>,
    fixups: Vec<Fixup>,
}

impl Asm6502 {
    fn new() -> Self {
        Self {
            prg: vec![0xFF; THREE_D_DEMO_PRG_SIZE],
            cur_bank: 7,
            cur_window: 0xE000,
            cursors: [0; PRG_BANKS],
            labels: HashMap::new(),
            fixups: Vec::new(),
        }
    }

    fn switch_bank(&mut self, bank: usize, window_base: u16) {
        assert!(bank < PRG_BANKS, "invalid PRG bank {bank}");
        assert!(
            matches!(window_base, 0x8000 | 0xA000 | 0xC000 | 0xE000),
            "invalid MMC3 window {window_base:#06X}"
        );
        self.cur_bank = bank;
        self.cur_window = window_base;
    }

    fn write_bank_bytes(&mut self, bank: usize, bank_offset: usize, bytes: &[u8]) {
        let start = bank * BANK_SIZE + bank_offset;
        let end = start + bytes.len();
        assert!(end <= (bank + 1) * BANK_SIZE, "bank {bank} write overflow");
        self.prg[start..end].copy_from_slice(bytes);
    }

    fn cur_file_offset(&self) -> usize {
        self.cur_bank * BANK_SIZE + self.cursors[self.cur_bank]
    }

    fn cur_addr(&self) -> u16 {
        self.cur_window + self.cursors[self.cur_bank] as u16
    }

    fn max_bank_limit(&self) -> usize {
        if self.cur_bank == 7 {
            0x1FFA // reserve $FFFA..=$FFFF for NMI/RESET/IRQ vectors
        } else {
            BANK_SIZE
        }
    }

    fn emit(&mut self, bytes: &[u8]) {
        let limit = self.max_bank_limit();
        for &b in bytes {
            let pos = self.cursors[self.cur_bank];
            assert!(
                pos < limit,
                "PRG bank {} overflowed limit {limit:#X} at {pos:#X}",
                self.cur_bank
            );
            self.prg[self.cur_bank * BANK_SIZE + pos] = b;
            self.cursors[self.cur_bank] += 1;
        }
    }

    fn label(&mut self, name: &str) {
        let addr = self.cur_addr();
        let prev = self.labels.insert(name.to_string(), addr);
        assert!(prev.is_none(), "duplicate 6502 label {name}");
    }

    fn b(&mut self, op: u8) {
        self.emit(&[op]);
    }
    fn b2(&mut self, op: u8, imm: u8) {
        self.emit(&[op, imm]);
    }
    fn abs(&mut self, op: u8, addr: u16) {
        self.emit(&[op, (addr & 0xFF) as u8, (addr >> 8) as u8]);
    }

    fn abs_lbl(&mut self, op: u8, lbl: &str) {
        self.b(op);
        self.fixups.push(Fixup {
            file_offset: self.cur_file_offset(),
            cpu_addr: self.cur_addr(),
            label: lbl.to_string(),
            kind: FixupKind::Abs16,
        });
        self.emit(&[0, 0]);
    }

    fn rel_lbl(&mut self, op: u8, lbl: &str) {
        self.b(op);
        self.fixups.push(Fixup {
            file_offset: self.cur_file_offset(),
            cpu_addr: self.cur_addr(),
            label: lbl.to_string(),
            kind: FixupKind::Rel8,
        });
        self.emit(&[0]);
    }

    fn lo_lbl(&mut self, op: u8, lbl: &str) {
        self.b(op);
        self.fixups.push(Fixup {
            file_offset: self.cur_file_offset(),
            cpu_addr: self.cur_addr(),
            label: lbl.to_string(),
            kind: FixupKind::LoByte,
        });
        self.emit(&[0]);
    }

    fn hi_lbl(&mut self, op: u8, lbl: &str) {
        self.b(op);
        self.fixups.push(Fixup {
            file_offset: self.cur_file_offset(),
            cpu_addr: self.cur_addr(),
            label: lbl.to_string(),
            kind: FixupKind::HiByte,
        });
        self.emit(&[0]);
    }

    // Standard 6502 instructions
    fn sei(&mut self) {
        self.b(0x78);
    }
    fn cld(&mut self) {
        self.b(0xD8);
    }
    fn clc(&mut self) {
        self.b(0x18);
    }
    fn sec(&mut self) {
        self.b(0x38);
    }
    fn rts(&mut self) {
        self.b(0x60);
    }
    fn rti(&mut self) {
        self.b(0x40);
    }
    fn pha(&mut self) {
        self.b(0x48);
    }
    fn pla(&mut self) {
        self.b(0x68);
    }
    fn tax(&mut self) {
        self.b(0xAA);
    }
    fn txa(&mut self) {
        self.b(0x8A);
    }
    fn tay(&mut self) {
        self.b(0xA8);
    }
    fn tya(&mut self) {
        self.b(0x98);
    }
    fn txs(&mut self) {
        self.b(0x9A);
    }
    fn inx(&mut self) {
        self.b(0xE8);
    }
    fn dex(&mut self) {
        self.b(0xCA);
    }
    fn iny(&mut self) {
        self.b(0xC8);
    }
    fn dey(&mut self) {
        self.b(0x88);
    }
    fn asl_a(&mut self) {
        self.b(0x0A);
    }
    fn lsr_a(&mut self) {
        self.b(0x4A);
    }
    fn rol_a(&mut self) {
        self.b(0x2A);
    }
    fn ror_a(&mut self) {
        self.b(0x6A);
    }
    fn rol_z(&mut self, z: u8) {
        self.b2(0x26, z);
    }
    fn ror_z(&mut self, z: u8) {
        self.b2(0x66, z);
    }
    fn asl_z(&mut self, z: u8) {
        self.b2(0x06, z);
    }
    fn lsr_z(&mut self, z: u8) {
        self.b2(0x46, z);
    }

    fn lda_i(&mut self, v: u8) {
        self.b2(0xA9, v);
    }
    fn lda_lo(&mut self, lbl: &str) {
        self.lo_lbl(0xA9, lbl);
    }
    fn lda_hi(&mut self, lbl: &str) {
        self.hi_lbl(0xA9, lbl);
    }
    fn lda_z(&mut self, z: u8) {
        self.b2(0xA5, z);
    }
    fn lda_zx(&mut self, z: u8) {
        self.b2(0xB5, z);
    }
    fn lda_a(&mut self, a: u16) {
        self.abs(0xAD, a);
    }
    fn lda_ax(&mut self, a: u16) {
        self.abs(0xBD, a);
    }
    fn lda_ax_lbl(&mut self, lbl: &str) {
        self.abs_lbl(0xBD, lbl);
    }
    fn lda_iy(&mut self, z: u8) {
        self.b2(0xB1, z);
    }

    fn ldx_i(&mut self, v: u8) {
        self.b2(0xA2, v);
    }
    fn ldx_z(&mut self, z: u8) {
        self.b2(0xA6, z);
    }
    fn ldy_i(&mut self, v: u8) {
        self.b2(0xA0, v);
    }
    fn ldy_z(&mut self, z: u8) {
        self.b2(0xA4, z);
    }

    fn sta_z(&mut self, z: u8) {
        self.b2(0x85, z);
    }
    fn sta_zx(&mut self, z: u8) {
        self.b2(0x95, z);
    }
    fn sta_a(&mut self, a: u16) {
        self.abs(0x8D, a);
    }
    fn sta_ax(&mut self, a: u16) {
        self.abs(0x9D, a);
    }
    fn sta_iy(&mut self, z: u8) {
        self.b2(0x91, z);
    }
    fn stx_z(&mut self, z: u8) {
        self.b2(0x86, z);
    }
    fn stx_a(&mut self, a: u16) {
        self.abs(0x8E, a);
    }
    fn sty_a(&mut self, a: u16) {
        self.abs(0x8C, a);
    }

    fn adc_i(&mut self, v: u8) {
        self.b2(0x69, v);
    }
    fn adc_z(&mut self, z: u8) {
        self.b2(0x65, z);
    }
    fn adc_ax(&mut self, a: u16) {
        self.abs(0x7D, a);
    }
    fn sbc_i(&mut self, v: u8) {
        self.b2(0xE9, v);
    }
    fn sbc_z(&mut self, z: u8) {
        self.b2(0xE5, z);
    }
    fn sbc_ax(&mut self, a: u16) {
        self.abs(0xFD, a);
    }
    fn and_i(&mut self, v: u8) {
        self.b2(0x29, v);
    }
    fn and_z(&mut self, z: u8) {
        self.b2(0x25, z);
    }
    fn ora_i(&mut self, v: u8) {
        self.b2(0x09, v);
    }
    fn ora_z(&mut self, z: u8) {
        self.b2(0x05, z);
    }
    fn eor_i(&mut self, v: u8) {
        self.b2(0x49, v);
    }
    fn eor_z(&mut self, z: u8) {
        self.b2(0x45, z);
    }
    fn eor_a(&mut self, a: u16) {
        self.abs(0x4D, a);
    }

    fn cmp_i(&mut self, v: u8) {
        self.b2(0xC9, v);
    }
    fn cmp_z(&mut self, z: u8) {
        self.b2(0xC5, z);
    }
    fn cmp_a(&mut self, a: u16) {
        self.abs(0xCD, a);
    }
    fn cpx_i(&mut self, v: u8) {
        self.b2(0xE0, v);
    }
    fn cpy_i(&mut self, v: u8) {
        self.b2(0xC0, v);
    }

    fn inc_z(&mut self, z: u8) {
        self.b2(0xE6, z);
    }
    fn dec_z(&mut self, z: u8) {
        self.b2(0xC6, z);
    }
    fn inc_a(&mut self, a: u16) {
        self.abs(0xEE, a);
    }

    fn jmp(&mut self, lbl: &str) {
        self.abs_lbl(0x4C, lbl);
    }
    fn jmp_ind(&mut self, addr: u16) {
        self.abs(0x6C, addr);
    }
    fn jsr(&mut self, lbl: &str) {
        self.abs_lbl(0x20, lbl);
    }

    fn bpl(&mut self, lbl: &str) {
        self.rel_lbl(0x10, lbl);
    }
    fn bmi(&mut self, lbl: &str) {
        self.rel_lbl(0x30, lbl);
    }
    fn bcc(&mut self, lbl: &str) {
        self.rel_lbl(0x90, lbl);
    }
    fn bcs(&mut self, lbl: &str) {
        self.rel_lbl(0xB0, lbl);
    }
    fn bne(&mut self, lbl: &str) {
        self.rel_lbl(0xD0, lbl);
    }
    fn beq(&mut self, lbl: &str) {
        self.rel_lbl(0xF0, lbl);
    }

    fn resolve_fixups(&mut self) {
        for f in &self.fixups {
            let target = *self
                .labels
                .get(&f.label)
                .unwrap_or_else(|| panic!("unresolved 6502 label {}", f.label));
            match f.kind {
                FixupKind::Abs16 => {
                    self.prg[f.file_offset] = (target & 0xFF) as u8;
                    self.prg[f.file_offset + 1] = (target >> 8) as u8;
                }
                FixupKind::Rel8 => {
                    let delta = target as i32 - (f.cpu_addr as i32 + 1);
                    assert!(
                        (-128..=127).contains(&delta),
                        "branch to {} out of range: {delta}",
                        f.label
                    );
                    self.prg[f.file_offset] = delta as i8 as u8;
                }
                FixupKind::LoByte => {
                    self.prg[f.file_offset] = (target & 0xFF) as u8;
                }
                FixupKind::HiByte => {
                    self.prg[f.file_offset] = (target >> 8) as u8;
                }
            }
        }
    }

    fn set_vectors(&mut self, nmi: &str, reset: &str, irq: &str) {
        let base = 7 * BANK_SIZE + 0x1FFA;
        for (idx, name) in [nmi, reset, irq].iter().enumerate() {
            let addr = *self
                .labels
                .get(*name)
                .unwrap_or_else(|| panic!("missing vector label {name}"));
            self.prg[base + idx * 2] = (addr & 0xFF) as u8;
            self.prg[base + idx * 2 + 1] = (addr >> 8) as u8;
        }
    }
}

fn encode_tile(rows: &[&str; 8]) -> [u8; 16] {
    let mut tile = [0u8; 16];
    for (y, row) in rows.iter().enumerate() {
        let bytes = row.as_bytes();
        assert_eq!(bytes.len(), 8);
        let mut p0 = 0u8;
        let mut p1 = 0u8;
        for (x, &ch) in bytes.iter().enumerate() {
            let val = match ch {
                b'.' | b'0' | b' ' => 0,
                b'1' => 1,
                b'2' => 2,
                b'3' => 3,
                _ => panic!("bad tile pixel {ch}"),
            };
            let shift = 7 - x;
            p0 |= (val & 1) << shift;
            p1 |= ((val >> 1) & 1) << shift;
        }
        tile[y] = p0;
        tile[y + 8] = p1;
    }
    tile
}

fn put_tile(bank: &mut [u8], tile_id: u8, rows: &[&str; 8]) {
    let offset = (tile_id as usize) * 16;
    bank[offset..offset + 16].copy_from_slice(&encode_tile(rows));
}

fn put_font_glyph(bank: &mut [u8], tile_id: u8, rows: &[u8; 7]) {
    let mut tile = [0u8; 16];
    for (y, &bits) in rows.iter().enumerate() {
        let shifted = bits << 1;
        // Color 3 for maximum legibility across HUD palettes
        tile[y] = shifted;
        tile[y + 8] = shifted;
    }
    let offset = (tile_id as usize) * 16;
    bank[offset..offset + 16].copy_from_slice(&tile);
}

fn build_chr_bank0_bg() -> [u8; 1024] {
    let mut bank = [0u8; 1024];

    // Clean 5x7 uppercase glyphs shifted into 8x8 tiles (color 3)
    const LETTERS: [[u8; 7]; 26] = [
        [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11], // A
        [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E], // B
        [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E], // C
        [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C], // D
        [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F], // E
        [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10], // F
        [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F], // G
        [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11], // H
        [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E], // I
        [0x07, 0x02, 0x02, 0x02, 0x12, 0x12, 0x0C], // J
        [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11], // K
        [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F], // L
        [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11], // M
        [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11], // N
        [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E], // O
        [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10], // P
        [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D], // Q
        [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11], // R
        [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E], // S
        [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04], // T
        [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E], // U
        [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04], // V
        [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11], // W
        [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11], // X
        [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04], // Y
        [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F], // Z
    ];
    for (i, glyph) in LETTERS.iter().enumerate() {
        put_font_glyph(&mut bank, TILE_A + i as u8, glyph);
    }

    const DIGITS: [[u8; 7]; 10] = [
        [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E], // 0
        [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E], // 1
        [0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F], // 2
        [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E], // 3
        [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02], // 4
        [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E], // 5
        [0x0E, 0x10, 0x10, 0x1E, 0x11, 0x11, 0x0E], // 6
        [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08], // 7
        [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E], // 8
        [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x01, 0x0E], // 9
    ];
    for (i, glyph) in DIGITS.iter().enumerate() {
        put_font_glyph(&mut bank, TILE_0 + i as u8, glyph);
    }

    put_font_glyph(
        &mut bank,
        TILE_COLON,
        &[0x00, 0x04, 0x04, 0x00, 0x04, 0x04, 0x00],
    );
    put_font_glyph(
        &mut bank,
        TILE_DASH,
        &[0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
    );
    put_font_glyph(
        &mut bank,
        TILE_PLUS,
        &[0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00],
    );
    put_font_glyph(
        &mut bank,
        TILE_SLASH,
        &[0x01, 0x02, 0x02, 0x04, 0x08, 0x08, 0x10],
    );
    put_font_glyph(
        &mut bank,
        TILE_DOT,
        &[0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
    );
    put_font_glyph(
        &mut bank,
        TILE_BANG,
        &[0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],
    );

    // Cockpit bezel tiles
    put_tile(
        &mut bank,
        TILE_BEZEL_T,
        &[
            "........", "........", "........", "........", "11111111", "22222222", "33223322",
            "11111111",
        ],
    );
    put_tile(
        &mut bank,
        TILE_BEZEL_B,
        &[
            "11111111", "33223322", "22222222", "11111111", "........", "........", "........",
            "........",
        ],
    );
    put_tile(
        &mut bank,
        TILE_BEZEL_L,
        &[
            "....1231", "....1221", "....1231", "....1221", "....1231", "....1221", "....1231",
            "....1221",
        ],
    );
    put_tile(
        &mut bank,
        TILE_BEZEL_R,
        &[
            "1321....", "1221....", "1321....", "1221....", "1321....", "1221....", "1321....",
            "1221....",
        ],
    );
    put_tile(
        &mut bank,
        TILE_BEZEL_TL,
        &[
            "........", "........", "........", "........", "....1111", "....1222", "....1233",
            "....1231",
        ],
    );
    put_tile(
        &mut bank,
        TILE_BEZEL_TR,
        &[
            "........", "........", "........", "........", "1111....", "2221....", "3321....",
            "1321....",
        ],
    );
    put_tile(
        &mut bank,
        TILE_BEZEL_BL,
        &[
            "....1231", "....1233", "....1222", "....1111", "........", "........", "........",
            "........",
        ],
    );
    put_tile(
        &mut bank,
        TILE_BEZEL_BR,
        &[
            "1321....", "3321....", "2221....", "1111....", "........", "........", "........",
            "........",
        ],
    );
    put_tile(
        &mut bank,
        TILE_STAR_A,
        &[
            "........", "........", "...1....", "........", "........", "........", "........",
            "........",
        ],
    );
    put_tile(
        &mut bank,
        TILE_STAR_B,
        &[
            "........", "........", "........", "........", ".....2..", "........", "........",
            "........",
        ],
    );
    put_tile(
        &mut bank,
        TILE_LINE_H,
        &[
            "........", "........", "........", "11222211", "........", "........", "........",
            "........",
        ],
    );

    bank
}

fn build_chr_bank1_sprites() -> [u8; 1024] {
    let mut bank = [0u8; 1024];

    // $40: menu cursor arrow
    put_tile(
        &mut bank,
        SPR_CURSOR - 0x40,
        &[
            ".3......", ".33.....", ".233....", ".3333...", ".233....", ".33.....", ".3......",
            "........",
        ],
    );
    // $41: cockpit reticle corner (TL; H/V flip for other 3 corners)
    put_tile(
        &mut bank,
        SPR_RETICLE_CORNER - 0x40,
        &[
            "333332..", "32......", "3.......", "3.......", "3.......", "2.......", "........",
            "........",
        ],
    );
    // $42: center crosshair dot
    put_tile(
        &mut bank,
        SPR_RETICLE_DOT - 0x40,
        &[
            "........", "...2....", "...2....", ".2.3.2..", "...2....", "...2....", "........",
            "........",
        ],
    );
    // $43: laser muzzle flare
    put_tile(
        &mut bank,
        SPR_MUZZLE - 0x40,
        &[
            "...3....", ".2.3.2..", "..333...", "3333333.", "..333...", ".2.3.2..", "...3....",
            "........",
        ],
    );
    // $44: hit burst star
    put_tile(
        &mut bank,
        SPR_HIT_BURST - 0x40,
        &[
            "2..3..2.", ".2.3.2..", "..333...", "333.333.", "..333...", ".2.3.2..", "2..3..2.",
            "........",
        ],
    );
    // $45..$47: radar minimap frame
    put_tile(
        &mut bank,
        SPR_RADAR_CORNER - 0x40,
        &[
            "33333...", "32......", "3.......", "3.......", "3.......", "........", "........",
            "........",
        ],
    );
    put_tile(
        &mut bank,
        SPR_RADAR_H - 0x40,
        &[
            "22222222", "........", "........", "........", "........", "........", "........",
            "........",
        ],
    );
    put_tile(
        &mut bank,
        SPR_RADAR_V - 0x40,
        &[
            "2.......", "2.......", "2.......", "2.......", "2.......", "2.......", "2.......",
            "2.......",
        ],
    );
    // $48: radar player dot
    put_tile(
        &mut bank,
        SPR_RADAR_PLAYER - 0x40,
        &[
            "........", "..22....", ".2332...", ".2332...", "..22....", "........", "........",
            "........",
        ],
    );
    // $49: radar beacon dot
    put_tile(
        &mut bank,
        SPR_RADAR_BEACON - 0x40,
        &[
            "........", "...2....", "..232...", "...2....", "........", "........", "........",
            "........",
        ],
    );
    // $4B: boost chevron
    put_tile(
        &mut bank,
        SPR_BOOST_CHEV - 0x40,
        &[
            "..333...", ".32.23..", "32...23.", "........", "..333...", ".32.23..", "32...23.",
            "........",
        ],
    );

    bank
}

fn encode_hud_text(s: &str) -> Vec<u8> {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' => TILE_A + (b - b'A'),
            b'a'..=b'z' => TILE_A + (b - b'a'),
            b'0'..=b'9' => TILE_0 + (b - b'0'),
            b':' => TILE_COLON,
            b'-' => TILE_DASH,
            b'+' => TILE_PLUS,
            b'/' => TILE_SLASH,
            b'.' => TILE_DOT,
            b'!' => TILE_BANG,
            _ => TILE_BLANK,
        })
        .collect()
}

// 16 x 16 Raycast dungeon map (0=empty, 1=wall, 2=pillar accent)
const RAYCAST_MAP: [[u8; 16]; 16] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 1],
    [1, 1, 1, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 1, 1, 1],
    [1, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 1, 1, 0, 0, 0, 2, 0, 0, 1, 0, 0, 1],
    [1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

// 3D wireframe mesh definitions (signed i8 coords centered around origin, max radius ~38)
struct MeshDef {
    name: &'static str,
    verts: &'static [(i8, i8, i8)],
    edges: &'static [(u8, u8)],
}

const MESHES: [MeshDef; 4] = [
    MeshDef {
        name: "COBRA MK",
        verts: &[
            (0, 0, -34),    // 0: nose tip
            (-16, 4, -8),   // 1: canopy front left
            (16, 4, -8),    // 2: canopy front right
            (-36, -6, 18),  // 3: wingtip left
            (36, -6, 18),   // 4: wingtip right
            (-18, 12, 16),  // 5: dorsal left
            (18, 12, 16),   // 6: dorsal right
            (-22, -10, 22), // 7: lower stern left
            (22, -10, 22),  // 8: lower stern right
            (0, 2, 24),     // 9: tail ridge
        ],
        edges: &[
            (0, 1),
            (0, 2),
            (0, 3),
            (0, 4),
            (1, 2),
            (1, 3),
            (2, 4),
            (1, 5),
            (2, 6),
            (5, 6),
            (3, 5),
            (4, 6),
            (3, 7),
            (4, 8),
            (5, 9),
            (6, 9),
            (7, 8),
            (7, 9),
            (8, 9),
        ],
    },
    MeshDef {
        name: "CUBE    ",
        verts: &[
            (-22, -22, -22),
            (22, -22, -22),
            (22, 22, -22),
            (-22, 22, -22),
            (-22, -22, 22),
            (22, -22, 22),
            (22, 22, 22),
            (-22, 22, 22),
        ],
        edges: &[
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0),
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 4),
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7),
        ],
    },
    MeshDef {
        name: "OCTA    ",
        verts: &[
            (0, 30, 0),
            (0, -30, 0),
            (-26, 0, 0),
            (26, 0, 0),
            (0, 0, -26),
            (0, 0, 26),
        ],
        edges: &[
            (0, 2),
            (0, 3),
            (0, 4),
            (0, 5),
            (1, 2),
            (1, 3),
            (1, 4),
            (1, 5),
            (2, 4),
            (4, 3),
            (3, 5),
            (5, 2),
        ],
    },
    MeshDef {
        name: "PYRAMID ",
        verts: &[
            (0, 28, 0),
            (-26, -20, -26),
            (26, -20, -26),
            (26, -20, 26),
            (-26, -20, 26),
        ],
        edges: &[
            (0, 1),
            (0, 2),
            (0, 3),
            (0, 4),
            (1, 2),
            (2, 3),
            (3, 4),
            (4, 1),
        ],
    },
];

fn write_bank1_tables(asm: &mut Asm6502, blit_fn_addrs: &[u16; 16], blit_banks: &[u8; 16]) {
    let bank = 1usize;
    let base_off = |addr: u16| (addr - 0xA000) as usize;

    // 256-entry signed SIN LUT scaled by 127
    let mut sin_lut = [0u8; 256];
    for (i, slot) in sin_lut.iter_mut().enumerate() {
        let ang = (i as f64) * std::f64::consts::TAU / 256.0;
        let v = (ang.sin() * 127.0).round().clamp(-127.0, 127.0) as i8;
        *slot = v as u8;
    }
    asm.write_bank_bytes(bank, base_off(LUT_SIN_ADDR), &sin_lut);

    // Perspective scale LUT: round(56 * 64 / max(z, 16))
    let mut persp = [0u8; 256];
    for (z, slot) in persp.iter_mut().enumerate() {
        let zz = z.max(16) as f64;
        *slot = ((56.0 * 64.0 / zz).round()).clamp(14.0, 224.0) as u8;
    }
    asm.write_bank_bytes(bank, base_off(LUT_PERSP_ADDR), &persp);

    // Quarter-square tables for exact unsigned 8x8 -> 16-bit multiplication:
    // floor((a+b)^2 / 4) - floor((a-b)^2 / 4) == a * b for all a,b in 0..=255
    let mut sqr_lo_0 = [0u8; 256];
    let mut sqr_lo_1 = [0u8; 256];
    let mut sqr_hi_0 = [0u8; 256];
    let mut sqr_hi_1 = [0u8; 256];
    for i in 0..256usize {
        let v0 = (i * i) / 4;
        sqr_lo_0[i] = (v0 & 0xFF) as u8;
        sqr_hi_0[i] = (v0 >> 8) as u8;
        let i1 = i + 256;
        let v1 = (i1 * i1) / 4;
        sqr_lo_1[i] = (v1 & 0xFF) as u8;
        sqr_hi_1[i] = (v1 >> 8) as u8;
    }
    asm.write_bank_bytes(bank, base_off(LUT_SQR_LO_0), &sqr_lo_0);
    asm.write_bank_bytes(bank, base_off(LUT_SQR_LO_1), &sqr_lo_1);
    asm.write_bank_bytes(bank, base_off(LUT_SQR_HI_0), &sqr_hi_0);
    asm.write_bank_bytes(bank, base_off(LUT_SQR_HI_1), &sqr_hi_1);

    // 16x16 dungeon map
    let mut flat_map = [0u8; 256];
    for y in 0..16 {
        for x in 0..16 {
            flat_map[y * 16 + x] = RAYCAST_MAP[y][x];
        }
    }
    asm.write_bank_bytes(bank, base_off(MAP_ADDR), &flat_map);

    // DDA delta_dist LUT (16-bit 4.4-cell units scaled by 16 per cell, clamped at 0x0FFF)
    // delta_dist_x[a] = round(16.0 / max(|cos(a)|, 0.004)) -> sin(a + 64)
    let mut delta_lo = [0u8; 256];
    let mut delta_hi = [0u8; 256];
    for i in 0..256usize {
        let ang = (i as f64) * std::f64::consts::TAU / 256.0;
        let c = ang.cos().abs();
        let d = if c < 0.015625 {
            1024.0
        } else {
            (16.0 / c).round().min(1024.0)
        } as u16;
        delta_lo[i] = (d & 0xFF) as u8;
        delta_hi[i] = (d >> 8) as u8;
    }
    asm.write_bank_bytes(bank, base_off(LUT_DELTA_LO), &delta_lo);
    asm.write_bank_bytes(bank, base_off(LUT_DELTA_HI), &delta_hi);

    // Wall column height from perpendicular distance (in 1/16-cell units, 0..255)
    let mut wall_h = [0u8; 256];
    for (d, slot) in wall_h.iter_mut().enumerate() {
        let dd = d.max(6) as f64;
        // At distance 1.0 cell (d=16), wall fills ~80 px of 96 px viewport.
        let h = (1600.0 / dd).round().clamp(4.0, 94.0) as u8;
        *slot = h & 0xFE; // keep even for clean centering around row 48
    }
    asm.write_bank_bytes(bank, base_off(LUT_WALL_H), &wall_h);

    // 64-ray FOV angle offsets (spanning -24..=+23 of 256 circle ~ 67.5 deg) and fisheye cos
    let mut fov_off = [0u8; 64];
    let mut cos_corr = [0u8; 64];
    for col in 0..64usize {
        let norm = (col as f64 - 31.5) / 31.5; // -1..+1
        let ang_steps = (norm * 22.0).round() as i8;
        fov_off[col] = ang_steps as u8;
        let rad = (ang_steps as f64) * std::f64::consts::TAU / 256.0;
        cos_corr[col] = (rad.cos() * 128.0).round().clamp(64.0, 128.0) as u8;
    }
    asm.write_bank_bytes(bank, base_off(LUT_FOV_OFF), &fov_off);
    asm.write_bank_bytes(bank, base_off(LUT_COS_CORR), &cos_corr);

    // Tile index (0..191) -> chunk index (0..15)
    let mut tile_to_chunk = [0u8; 192];
    for (t, slot) in tile_to_chunk.iter_mut().enumerate() {
        *slot = (t / 12) as u8;
    }
    asm.write_bank_bytes(bank, base_off(LUT_TILE_TO_CHUNK), &tile_to_chunk);

    let bit_mask: [u8; 8] = [0x80, 0x40, 0x20, 0x10, 0x08, 0x04, 0x02, 0x01];
    let bit_inv: [u8; 8] = bit_mask.map(|m| !m);
    let pair_mask: [u8; 4] = [0xC0, 0x30, 0x0C, 0x03];
    let pair_inv: [u8; 4] = pair_mask.map(|m| !m);
    asm.write_bank_bytes(bank, base_off(LUT_BIT_MASK), &bit_mask);
    asm.write_bank_bytes(bank, base_off(LUT_BIT_INV), &bit_inv);
    asm.write_bank_bytes(bank, base_off(LUT_PAIR_MASK), &pair_mask);
    asm.write_bank_bytes(bank, base_off(LUT_PAIR_INV), &pair_inv);

    // Perspective ground-grid row offsets from horizon (1..47)
    let grid_rows: [u8; 16] = [2, 3, 4, 6, 8, 11, 14, 18, 22, 27, 32, 37, 42, 46, 46, 46];
    asm.write_bank_bytes(bank, base_off(LUT_GRID_ROWS), &grid_rows);

    let mut chunk_lo = [0u8; 16];
    let mut chunk_hi = [0u8; 16];
    let mut ppu_lo = [0u8; 16];
    let mut ppu_hi = [0u8; 16];
    let mut fn_lo = [0u8; 16];
    let mut fn_hi = [0u8; 16];
    for c in 0..16usize {
        let shadow_addr = SHADOW_FB_BASE + (c * 192) as u16;
        let ppu_addr = 0x0400 + (c * 192) as u16;
        chunk_lo[c] = (shadow_addr & 0xFF) as u8;
        chunk_hi[c] = (shadow_addr >> 8) as u8;
        ppu_lo[c] = (ppu_addr & 0xFF) as u8;
        ppu_hi[c] = (ppu_addr >> 8) as u8;
        fn_lo[c] = (blit_fn_addrs[c] & 0xFF) as u8;
        fn_hi[c] = (blit_fn_addrs[c] >> 8) as u8;
    }
    asm.write_bank_bytes(bank, base_off(LUT_CHUNK_LO), &chunk_lo);
    asm.write_bank_bytes(bank, base_off(LUT_CHUNK_HI), &chunk_hi);
    asm.write_bank_bytes(bank, base_off(LUT_PPU_CHUNK_LO), &ppu_lo);
    asm.write_bank_bytes(bank, base_off(LUT_PPU_CHUNK_HI), &ppu_hi);
    asm.write_bank_bytes(bank, base_off(LUT_CHUNK_BANK), blit_banks);
    asm.write_bank_bytes(bank, base_off(LUT_BLIT_FN_LO), &fn_lo);
    asm.write_bank_bytes(bank, base_off(LUT_BLIT_FN_HI), &fn_hi);

    // Deterministic Vector Flight enemy spawn offsets (signed i8 world offsets)
    let spawn_x: [u8; 8] = [
        0,
        (-16i8) as u8,
        16,
        (-10i8) as u8,
        12,
        (-18i8) as u8,
        10,
        0,
    ];
    let spawn_y: [u8; 8] = [0, 6, (-6i8) as u8, (-8i8) as u8, 8, 2, (-4i8) as u8, 4];
    asm.write_bank_bytes(bank, base_off(LUT_SPAWN_X), &spawn_x);
    asm.write_bank_bytes(bank, base_off(LUT_SPAWN_Y), &spawn_y);

    // Fixed CHR-RAM Bank 0 (BG font + bezel) and Bank 1 (Sprite sheet)
    let chr0 = build_chr_bank0_bg();
    let chr1 = build_chr_bank1_sprites();
    asm.write_bank_bytes(bank, base_off(CHR_BANK0_ADDR), &chr0);
    asm.write_bank_bytes(bank, base_off(CHR_BANK1_ADDR), &chr1);
}

/// Emit 16 unrolled 192-byte CHR-RAM chunk blit routines across PRG Banks 3, 4, and 5.
/// Exact transfer budget per chunk: 192 * (LDA abs [4] + STA $2007 [4]) = 1,536 CPU cycles
/// plus 6 cycles RTS. Combined with NMI bank switch and PPUADDR setup/restore (~165 cycles),
/// every chunk blit completes in ~1,707 CPU cycles inside the ~2,273-cycle NTSC VBlank.
fn emit_unrolled_blit_chunks(asm: &mut Asm6502) -> ([u16; 16], [u8; 16]) {
    let mut fn_addrs = [0u16; 16];
    let mut banks = [0u8; 16];

    for c in 0..16usize {
        let bank = if c < 6 {
            3
        } else if c < 12 {
            4
        } else {
            5
        };
        asm.switch_bank(bank, 0x8000);
        fn_addrs[c] = asm.cur_addr();
        banks[c] = bank as u8;
        let start_addr = SHADOW_FB_BASE + (c * 192) as u16;
        for i in 0..192u16 {
            asm.lda_a(start_addr + i);
            asm.sta_a(0x2007);
        }
        asm.rts();
    }

    (fn_addrs, banks)
}

fn emit_bank6_graphics(asm: &mut Asm6502) {
    asm.switch_bank(6, 0xC000);

    // clear_dirty_chunks: zero every 192-byte shadow chunk flagged in NEED_CLEAR[0..15]
    asm.label("clear_dirty_chunks");
    asm.ldx_i(0);
    asm.label("cdc_loop");
    asm.lda_ax(NEED_CLEAR);
    asm.beq("cdc_next");
    asm.lda_i(0);
    asm.sta_ax(NEED_CLEAR);
    asm.lda_ax(LUT_CHUNK_LO);
    asm.sta_z(ZP_PTR_LO);
    asm.lda_ax(LUT_CHUNK_HI);
    asm.sta_z(ZP_PTR_HI);
    asm.ldy_i(0);
    asm.lda_i(0);
    asm.label("cdc_fill");
    asm.sta_iy(ZP_PTR_LO);
    asm.iny();
    asm.cpy_i(192);
    asm.bne("cdc_fill");
    asm.label("cdc_next");
    asm.inx();
    asm.cpx_i(16);
    asm.bne("cdc_loop");
    asm.rts();

    // plot_pixel: plots ZP_COLOR (1..3) at (ZP_PIX_X 0..127, ZP_PIX_Y 0..95)
    // Clobbers A, X, Y, ZP_PTR_LO/HI, ZP_PIX_BIT, ZP_PIX_INV
    asm.label("plot_pixel");
    asm.lda_z(ZP_PIX_X);
    asm.cmp_i(128);
    asm.bcs("pp_done");
    asm.lda_z(ZP_PIX_Y);
    asm.cmp_i(96);
    asm.bcs("pp_done");

    // tile_row = y >> 3 -> ptr_hi = $64 + tile_row
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.sta_z(ZP_TMP0); // tile_row
    asm.clc();
    asm.adc_i(0x64);
    asm.sta_z(ZP_PTR_HI);

    // tile_col = x >> 3; ptr_lo = (tile_col << 4) | (y & 7)
    asm.lda_z(ZP_PIX_X);
    asm.and_i(0xF8);
    asm.asl_a();
    asm.sta_z(ZP_TMP1);
    asm.lda_z(ZP_PIX_Y);
    asm.and_i(0x07);
    asm.ora_z(ZP_TMP1);
    asm.sta_z(ZP_PTR_LO);

    // Mark SHADOW_DIRTY[TILE_TO_CHUNK[(tile_row << 4) | (x >> 3)]] = 1
    asm.lda_z(ZP_TMP0);
    asm.asl_a();
    asm.asl_a();
    asm.asl_a();
    asm.asl_a();
    asm.sta_z(ZP_TMP1);
    asm.lda_z(ZP_PIX_X);
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.ora_z(ZP_TMP1);
    asm.tax();
    asm.ldy_i(1);
    asm.lda_ax(LUT_TILE_TO_CHUNK);
    asm.tax();
    asm.tya();
    asm.sta_ax(SHADOW_DIRTY);

    // Bit masks for x & 7
    asm.lda_z(ZP_PIX_X);
    asm.and_i(0x07);
    asm.tax();
    asm.lda_ax(LUT_BIT_MASK);
    asm.sta_z(ZP_PIX_BIT);
    asm.lda_ax(LUT_BIT_INV);
    asm.sta_z(ZP_PIX_INV);

    // Plane 0
    asm.ldy_i(0);
    asm.lda_iy(ZP_PTR_LO);
    asm.and_z(ZP_PIX_INV);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_COLOR);
    asm.and_i(1);
    asm.beq("pp_p0_store");
    asm.lda_z(ZP_TMP0);
    asm.ora_z(ZP_PIX_BIT);
    asm.sta_z(ZP_TMP0);
    asm.label("pp_p0_store");
    asm.lda_z(ZP_TMP0);
    asm.sta_iy(ZP_PTR_LO);

    // Plane 1
    asm.ldy_i(8);
    asm.lda_iy(ZP_PTR_LO);
    asm.and_z(ZP_PIX_INV);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_COLOR);
    asm.and_i(2);
    asm.beq("pp_p1_store");
    asm.lda_z(ZP_TMP0);
    asm.ora_z(ZP_PIX_BIT);
    asm.sta_z(ZP_TMP0);
    asm.label("pp_p1_store");
    asm.lda_z(ZP_TMP0);
    asm.sta_iy(ZP_PTR_LO);
    asm.label("pp_done");
    asm.rts();

    // draw_line: all-octant 8-bit major-axis Bresenham from (ZP_X0, ZP_Y0) to (ZP_X1, ZP_Y1)
    asm.label("draw_line");
    // dx = |x1 - x0|, sx = +1 or -1
    asm.lda_z(ZP_X1);
    asm.cmp_z(ZP_X0);
    asm.bcc("dl_x_neg");
    asm.sec();
    asm.sbc_z(ZP_X0);
    asm.sta_z(ZP_DX);
    asm.lda_i(1);
    asm.sta_z(ZP_SX);
    asm.jmp("dl_calc_y");
    asm.label("dl_x_neg");
    asm.lda_z(ZP_X0);
    asm.sec();
    asm.sbc_z(ZP_X1);
    asm.sta_z(ZP_DX);
    asm.lda_i(0xFF);
    asm.sta_z(ZP_SX);

    asm.label("dl_calc_y");
    asm.lda_z(ZP_Y1);
    asm.cmp_z(ZP_Y0);
    asm.bcc("dl_y_neg");
    asm.sec();
    asm.sbc_z(ZP_Y0);
    asm.sta_z(ZP_DY);
    asm.lda_i(1);
    asm.sta_z(ZP_SY);
    asm.jmp("dl_choose_axis");
    asm.label("dl_y_neg");
    asm.lda_z(ZP_Y0);
    asm.sec();
    asm.sbc_z(ZP_Y1);
    asm.sta_z(ZP_DY);
    asm.lda_i(0xFF);
    asm.sta_z(ZP_SY);

    asm.label("dl_choose_axis");
    asm.lda_z(ZP_X0);
    asm.sta_z(ZP_PIX_X);
    asm.lda_z(ZP_Y0);
    asm.sta_z(ZP_PIX_Y);
    asm.lda_z(ZP_DX);
    asm.cmp_z(ZP_DY);
    asm.bcc("dl_y_major");

    // X major
    asm.lda_z(ZP_DX);
    asm.lsr_a();
    asm.sta_z(ZP_ERR);
    asm.lda_z(ZP_DX);
    asm.sta_z(ZP_COUNT);
    asm.inc_z(ZP_COUNT);
    asm.label("dl_x_loop");
    asm.jsr("plot_pixel");
    asm.dec_z(ZP_COUNT);
    asm.beq("dl_exit");
    asm.lda_z(ZP_PIX_X);
    asm.clc();
    asm.adc_z(ZP_SX);
    asm.sta_z(ZP_PIX_X);
    asm.lda_z(ZP_ERR);
    asm.sec();
    asm.sbc_z(ZP_DY);
    asm.bcs("dl_x_no_y");
    asm.adc_z(ZP_DX);
    asm.sta_z(ZP_ERR);
    asm.lda_z(ZP_PIX_Y);
    asm.clc();
    asm.adc_z(ZP_SY);
    asm.sta_z(ZP_PIX_Y);
    asm.jmp("dl_x_loop");
    asm.label("dl_x_no_y");
    asm.sta_z(ZP_ERR);
    asm.jmp("dl_x_loop");

    // Y major
    asm.label("dl_y_major");
    asm.lda_z(ZP_DY);
    asm.lsr_a();
    asm.sta_z(ZP_ERR);
    asm.lda_z(ZP_DY);
    asm.sta_z(ZP_COUNT);
    asm.inc_z(ZP_COUNT);
    asm.label("dl_y_loop");
    asm.jsr("plot_pixel");
    asm.dec_z(ZP_COUNT);
    asm.beq("dl_exit");
    asm.lda_z(ZP_PIX_Y);
    asm.clc();
    asm.adc_z(ZP_SY);
    asm.sta_z(ZP_PIX_Y);
    asm.lda_z(ZP_ERR);
    asm.sec();
    asm.sbc_z(ZP_DX);
    asm.bcs("dl_y_no_x");
    asm.adc_z(ZP_DY);
    asm.sta_z(ZP_ERR);
    asm.lda_z(ZP_PIX_X);
    asm.clc();
    asm.adc_z(ZP_SX);
    asm.sta_z(ZP_PIX_X);
    asm.jmp("dl_y_loop");
    asm.label("dl_y_no_x");
    asm.sta_z(ZP_ERR);
    asm.jmp("dl_y_loop");
    asm.label("dl_exit");
    asm.rts();

    // mul_u8_u8: exact unsigned ZP_MUL_A * ZP_MUL_B -> (ZP_MUL_LO, ZP_MUL_HI)
    // Uses quarter-square tables in Bank 1 ($A200..=$A5FF)
    asm.label("mul_u8_u8");
    // sum = A + B (9-bit)
    asm.lda_z(ZP_MUL_A);
    asm.clc();
    asm.adc_z(ZP_MUL_B);
    asm.tax();
    asm.bcc("mu_sum_lo");
    asm.lda_ax(LUT_SQR_LO_1);
    asm.sta_z(ZP_MUL_LO);
    asm.lda_ax(LUT_SQR_HI_1);
    asm.sta_z(ZP_MUL_HI);
    asm.jmp("mu_diff");
    asm.label("mu_sum_lo");
    asm.lda_ax(LUT_SQR_LO_0);
    asm.sta_z(ZP_MUL_LO);
    asm.lda_ax(LUT_SQR_HI_0);
    asm.sta_z(ZP_MUL_HI);
    asm.label("mu_diff");
    asm.lda_z(ZP_MUL_A);
    asm.cmp_z(ZP_MUL_B);
    asm.bcc("mu_b_gt_a");
    asm.sec();
    asm.sbc_z(ZP_MUL_B);
    asm.jmp("mu_sub");
    asm.label("mu_b_gt_a");
    asm.lda_z(ZP_MUL_B);
    asm.sec();
    asm.sbc_z(ZP_MUL_A);
    asm.label("mu_sub");
    asm.tax();
    asm.lda_z(ZP_MUL_LO);
    asm.sec();
    asm.sbc_ax(LUT_SQR_LO_0);
    asm.sta_z(ZP_MUL_LO);
    asm.lda_z(ZP_MUL_HI);
    asm.sbc_ax(LUT_SQR_HI_0);
    asm.sta_z(ZP_MUL_HI);
    asm.rts();

    // mul_s8_s8: signed i8 ZP_MUL_A * signed i8 ZP_MUL_B -> signed 16-bit (ZP_MUL_LO, ZP_MUL_HI)
    asm.label("mul_s8_s8");
    asm.lda_z(ZP_MUL_A);
    asm.eor_z(ZP_MUL_B);
    asm.and_i(0x80);
    asm.sta_z(ZP_MUL_SIGN);
    asm.lda_z(ZP_MUL_A);
    asm.bpl("ms_a_ok");
    asm.eor_i(0xFF);
    asm.clc();
    asm.adc_i(1);
    asm.sta_z(ZP_MUL_A);
    asm.label("ms_a_ok");
    asm.lda_z(ZP_MUL_B);
    asm.bpl("ms_b_ok");
    asm.eor_i(0xFF);
    asm.clc();
    asm.adc_i(1);
    asm.sta_z(ZP_MUL_B);
    asm.label("ms_b_ok");
    asm.jsr("mul_u8_u8");
    asm.lda_z(ZP_MUL_SIGN);
    asm.beq("ms_done");
    asm.lda_i(0);
    asm.sec();
    asm.sbc_z(ZP_MUL_LO);
    asm.sta_z(ZP_MUL_LO);
    asm.lda_i(0);
    asm.sbc_z(ZP_MUL_HI);
    asm.sta_z(ZP_MUL_HI);
    asm.label("ms_done");
    asm.rts();

    // mul_s8_u8: signed i8 ZP_MUL_A * unsigned u8 ZP_MUL_B -> signed 16-bit (ZP_MUL_LO, ZP_MUL_HI)
    asm.label("mul_s8_u8");
    asm.lda_z(ZP_MUL_A);
    asm.and_i(0x80);
    asm.sta_z(ZP_MUL_SIGN);
    asm.lda_z(ZP_MUL_A);
    asm.bpl("msu_pos");
    asm.eor_i(0xFF);
    asm.clc();
    asm.adc_i(1);
    asm.sta_z(ZP_MUL_A);
    asm.label("msu_pos");
    asm.jsr("mul_u8_u8");
    asm.lda_z(ZP_MUL_SIGN);
    asm.beq("msu_done");
    asm.lda_i(0);
    asm.sec();
    asm.sbc_z(ZP_MUL_LO);
    asm.sta_z(ZP_MUL_LO);
    asm.lda_i(0);
    asm.sbc_z(ZP_MUL_HI);
    asm.sta_z(ZP_MUL_HI);
    asm.label("msu_done");
    asm.rts();

    // rot_and_project_mesh: pointer to mesh header in (ZP_PTR2_LO, ZP_PTR2_HI)
    // Uses ZP_3D_ANGLE_Y, ZP_3D_ANGLE_X, ZP_DRAW_CX, ZP_DRAW_CY, ZP_DRAW_Z, ZP_DRAW_HALF,
    // ZP_NEAR_TH, ZP_MID_TH. Draws all depth-cued wireframe edges.
    asm.label("draw_mesh_ptr");
    // Load sin/cos of yaw and pitch
    asm.ldx_z(ZP_3D_ANGLE_Y);
    asm.lda_ax(LUT_SIN_ADDR);
    asm.sta_z(ZP_SIN_Y);
    asm.txa();
    asm.clc();
    asm.adc_i(64);
    asm.tax();
    asm.lda_ax(LUT_SIN_ADDR);
    asm.sta_z(ZP_COS_Y);

    asm.ldx_z(ZP_3D_ANGLE_X);
    asm.lda_ax(LUT_SIN_ADDR);
    asm.sta_z(ZP_SIN_X);
    asm.txa();
    asm.clc();
    asm.adc_i(64);
    asm.tax();
    asm.lda_ax(LUT_SIN_ADDR);
    asm.sta_z(ZP_COS_X);

    asm.ldy_i(0);
    asm.lda_iy(ZP_PTR2_LO);
    asm.sta_z(ZP_NUM_VERTS);
    asm.iny();
    asm.lda_iy(ZP_PTR2_LO);
    asm.sta_z(ZP_NUM_EDGES);

    // Advance ptr2 to verts
    asm.lda_z(ZP_PTR2_LO);
    asm.clc();
    asm.adc_i(2);
    asm.sta_z(ZP_PTR2_LO);
    asm.lda_z(ZP_PTR2_HI);
    asm.adc_i(0);
    asm.sta_z(ZP_PTR2_HI);

    asm.lda_i(0);
    asm.sta_z(ZP_VERT_IDX);

    asm.label("dm_vert_loop");
    asm.ldy_i(0);
    asm.lda_iy(ZP_PTR2_LO);
    asm.sta_z(ZP_VX);
    asm.iny();
    asm.lda_iy(ZP_PTR2_LO);
    asm.sta_z(ZP_VY);
    asm.iny();
    asm.lda_iy(ZP_PTR2_LO);
    asm.sta_z(ZP_VZ);
    asm.lda_z(ZP_PTR2_LO);
    asm.clc();
    asm.adc_i(3);
    asm.sta_z(ZP_PTR2_LO);
    asm.lda_z(ZP_PTR2_HI);
    asm.adc_i(0);
    asm.sta_z(ZP_PTR2_HI);

    // Optional half-scale for distant enemy mesh in Vector Flight
    asm.lda_z(ZP_DRAW_HALF);
    asm.beq("dm_no_half");
    asm.lda_z(ZP_VX);
    asm.cmp_i(0x80);
    asm.ror_a();
    asm.sta_z(ZP_VX);
    asm.lda_z(ZP_VY);
    asm.cmp_i(0x80);
    asm.ror_a();
    asm.sta_z(ZP_VY);
    asm.lda_z(ZP_VZ);
    asm.cmp_i(0x80);
    asm.ror_a();
    asm.sta_z(ZP_VZ);
    asm.label("dm_no_half");

    // Yaw: x1 = (vx*cy + vz*sy) >> 7
    asm.lda_z(ZP_VX);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_COS_Y);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_s8");
    asm.lda_z(ZP_MUL_LO);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_MUL_HI);
    asm.sta_z(ZP_TMP1);

    asm.lda_z(ZP_VZ);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_SIN_Y);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_s8");
    asm.lda_z(ZP_MUL_LO);
    asm.clc();
    asm.adc_z(ZP_TMP0);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_MUL_HI);
    asm.adc_z(ZP_TMP1);
    asm.sta_z(ZP_TMP1);
    // >> 7 = (lo << 1 carry -> hi << 1)
    asm.asl_z(ZP_TMP0);
    asm.lda_z(ZP_TMP1);
    asm.rol_a();
    asm.sta_z(ZP_X1R);

    // z1 = (vz*cy - vx*sy) >> 7
    asm.lda_z(ZP_VZ);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_COS_Y);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_s8");
    asm.lda_z(ZP_MUL_LO);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_MUL_HI);
    asm.sta_z(ZP_TMP1);

    asm.lda_z(ZP_VX);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_SIN_Y);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_s8");
    asm.lda_z(ZP_TMP0);
    asm.sec();
    asm.sbc_z(ZP_MUL_LO);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_TMP1);
    asm.sbc_z(ZP_MUL_HI);
    asm.sta_z(ZP_TMP1);
    asm.asl_z(ZP_TMP0);
    asm.lda_z(ZP_TMP1);
    asm.rol_a();
    asm.sta_z(ZP_Z1R);

    // Pitch: y2 = (vy*cx - z1*sx) >> 7
    asm.lda_z(ZP_VY);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_COS_X);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_s8");
    asm.lda_z(ZP_MUL_LO);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_MUL_HI);
    asm.sta_z(ZP_TMP1);

    asm.lda_z(ZP_Z1R);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_SIN_X);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_s8");
    asm.lda_z(ZP_TMP0);
    asm.sec();
    asm.sbc_z(ZP_MUL_LO);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_TMP1);
    asm.sbc_z(ZP_MUL_HI);
    asm.sta_z(ZP_TMP1);
    asm.asl_z(ZP_TMP0);
    asm.lda_z(ZP_TMP1);
    asm.rol_a();
    asm.sta_z(ZP_Y2R);

    // z2 = (vy*sx + z1*cx) >> 7
    asm.lda_z(ZP_VY);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_SIN_X);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_s8");
    asm.lda_z(ZP_MUL_LO);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_MUL_HI);
    asm.sta_z(ZP_TMP1);

    asm.lda_z(ZP_Z1R);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_COS_X);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_s8");
    asm.lda_z(ZP_MUL_LO);
    asm.clc();
    asm.adc_z(ZP_TMP0);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_MUL_HI);
    asm.adc_z(ZP_TMP1);
    asm.sta_z(ZP_TMP1);
    asm.asl_z(ZP_TMP0);
    asm.lda_z(ZP_TMP1);
    asm.rol_a();
    asm.sta_z(ZP_Z2R);

    // z_cam = clamp(ZP_DRAW_Z + signed z2, 16, 250)
    asm.lda_z(ZP_Z2R);
    asm.bpl("dm_z_pos");
    // negative z2: sign-extend
    asm.lda_z(ZP_DRAW_Z);
    asm.clc();
    asm.adc_z(ZP_Z2R);
    asm.bcs("dm_z_check_min"); // no borrow -> >= 0
    asm.lda_i(16);
    asm.jmp("dm_z_ok");
    asm.label("dm_z_pos");
    asm.lda_z(ZP_DRAW_Z);
    asm.clc();
    asm.adc_z(ZP_Z2R);
    asm.bcc("dm_z_check_max");
    asm.lda_i(250);
    asm.jmp("dm_z_ok");
    asm.label("dm_z_check_max");
    asm.cmp_i(251);
    asm.bcc("dm_z_check_min");
    asm.lda_i(250);
    asm.label("dm_z_check_min");
    asm.cmp_i(16);
    asm.bcs("dm_z_ok");
    asm.lda_i(16);
    asm.label("dm_z_ok");
    asm.ldx_z(ZP_VERT_IDX);
    asm.sta_zx(ZP_VERT_SZ);
    asm.tax();
    asm.lda_ax(LUT_PERSP_ADDR);
    asm.sta_z(ZP_SCALE);

    // sx = clamp(ZP_DRAW_CX + ((x1 * scale) >> 6), 0, 127)
    asm.lda_z(ZP_X1R);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_SCALE);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_u8");
    // >> 6 = shift left twice, take hi byte (keep sign carefully via 16-bit add)
    asm.lda_z(ZP_MUL_LO);
    asm.asl_a();
    asm.rol_z(ZP_MUL_HI);
    asm.asl_a();
    asm.lda_z(ZP_MUL_HI);
    asm.rol_a(); // signed dx in A (approximate 8-bit)
    asm.sta_z(ZP_TMP0);
    asm.bpl("dm_sx_add_pos");
    asm.lda_z(ZP_DRAW_CX);
    asm.clc();
    asm.adc_z(ZP_TMP0);
    asm.bcs("dm_sx_clamp_hi");
    asm.lda_i(0);
    asm.jmp("dm_sx_store");
    asm.label("dm_sx_add_pos");
    asm.lda_z(ZP_DRAW_CX);
    asm.clc();
    asm.adc_z(ZP_TMP0);
    asm.bcc("dm_sx_clamp_hi");
    asm.lda_i(127);
    asm.jmp("dm_sx_store");
    asm.label("dm_sx_clamp_hi");
    asm.cmp_i(128);
    asm.bcc("dm_sx_store");
    asm.lda_i(127);
    asm.label("dm_sx_store");
    asm.ldx_z(ZP_VERT_IDX);
    asm.sta_zx(ZP_VERT_SX);

    // sy = clamp(ZP_DRAW_CY - ((y2 * scale) >> 6), 0, 95)
    asm.lda_z(ZP_Y2R);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_SCALE);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_u8");
    asm.lda_z(ZP_MUL_LO);
    asm.asl_a();
    asm.rol_z(ZP_MUL_HI);
    asm.asl_a();
    asm.lda_z(ZP_MUL_HI);
    asm.rol_a();
    asm.sta_z(ZP_TMP0);
    asm.bpl("dm_sy_sub_pos");
    // subtracting negative -> adding magnitude
    asm.eor_i(0xFF);
    asm.clc();
    asm.adc_i(1);
    asm.clc();
    asm.adc_z(ZP_DRAW_CY);
    asm.bcc("dm_sy_clamp_hi");
    asm.lda_i(95);
    asm.jmp("dm_sy_store");
    asm.label("dm_sy_sub_pos");
    asm.lda_z(ZP_DRAW_CY);
    asm.sec();
    asm.sbc_z(ZP_TMP0);
    asm.bcs("dm_sy_clamp_hi");
    asm.lda_i(0);
    asm.jmp("dm_sy_store");
    asm.label("dm_sy_clamp_hi");
    asm.cmp_i(96);
    asm.bcc("dm_sy_store");
    asm.lda_i(95);
    asm.label("dm_sy_store");
    asm.ldx_z(ZP_VERT_IDX);
    asm.sta_zx(ZP_VERT_SY);

    asm.inc_z(ZP_VERT_IDX);
    asm.lda_z(ZP_VERT_IDX);
    asm.cmp_z(ZP_NUM_VERTS);
    asm.beq("dm_edges_start");
    asm.jmp("dm_vert_loop");

    // Draw edges with depth-cued shading (3=near, 2=mid, 1=far)
    asm.label("dm_edges_start");
    asm.lda_i(0);
    asm.sta_z(ZP_EDGE_IDX);
    asm.label("dm_edge_loop");
    asm.ldy_i(0);
    asm.lda_iy(ZP_PTR2_LO);
    asm.tax(); // v0
    asm.lda_zx(ZP_VERT_SX);
    asm.sta_z(ZP_X0);
    asm.lda_zx(ZP_VERT_SY);
    asm.sta_z(ZP_Y0);
    asm.lda_zx(ZP_VERT_SZ);
    asm.sta_z(ZP_TMP0);

    asm.iny();
    asm.lda_iy(ZP_PTR2_LO);
    asm.tax(); // v1
    asm.lda_zx(ZP_VERT_SX);
    asm.sta_z(ZP_X1);
    asm.lda_zx(ZP_VERT_SY);
    asm.sta_z(ZP_Y1);
    asm.lda_zx(ZP_VERT_SZ);
    asm.clc();
    asm.adc_z(ZP_TMP0);
    asm.ror_a(); // avg_z = (z0 + z1) / 2 including carry!
    asm.cmp_z(ZP_NEAR_TH);
    asm.bcs("dm_check_mid");
    asm.lda_i(3);
    asm.jmp("dm_set_col");
    asm.label("dm_check_mid");
    asm.cmp_z(ZP_MID_TH);
    asm.bcs("dm_far_col");
    asm.lda_i(2);
    asm.jmp("dm_set_col");
    asm.label("dm_far_col");
    asm.lda_i(1);
    asm.label("dm_set_col");
    asm.sta_z(ZP_COLOR);

    asm.lda_z(ZP_PTR2_LO);
    asm.clc();
    asm.adc_i(2);
    asm.sta_z(ZP_PTR2_LO);
    asm.lda_z(ZP_PTR2_HI);
    asm.adc_i(0);
    asm.sta_z(ZP_PTR2_HI);

    asm.jsr("draw_line");

    asm.inc_z(ZP_EDGE_IDX);
    asm.lda_z(ZP_EDGE_IDX);
    asm.cmp_z(ZP_NUM_EDGES);
    asm.bne("dm_edge_loop");
    asm.rts();

    // draw_ray_column: ultra-fast 2px-wide vertical span drawer directly into $6400..=$6FFF
    // Inputs: ZP_RAY_COL (0..63), ZP_RAY_Y0 (0..95), ZP_RAY_Y1 (0..95),
    // ZP_COLOR (1..3), ZP_RAY_SIDE (0=EW, 1=NS), ZP_RAY_CELL (1 or 2)
    asm.label("draw_ray_column");
    asm.lda_z(ZP_RAY_COL);
    asm.and_i(0x03);
    asm.tax();
    asm.lda_ax(LUT_PAIR_MASK);
    asm.sta_z(ZP_RAY_MASK);
    asm.lda_ax(LUT_PAIR_INV);
    asm.sta_z(ZP_RAY_INV);

    // Base col_offset_in_page = (col >> 2) << 4 = (col & 0xFC) << 2
    asm.lda_z(ZP_RAY_COL);
    asm.and_i(0xFC);
    asm.asl_a();
    asm.asl_a();
    asm.sta_z(ZP_TMP3); // tile_col << 4

    // tile_col = col >> 2
    asm.lda_z(ZP_RAY_COL);
    asm.lsr_a();
    asm.lsr_a();
    asm.sta_z(ZP_TMP4);

    asm.lda_z(ZP_RAY_Y0);
    asm.sta_z(ZP_RAY_ROW);
    asm.label("drc_loop");
    // tile_row = row >> 3
    asm.lda_z(ZP_RAY_ROW);
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.sta_z(ZP_TMP0);
    asm.clc();
    asm.adc_i(0x64);
    asm.sta_z(ZP_PTR_HI);
    asm.lda_z(ZP_RAY_ROW);
    asm.and_i(0x07);
    asm.ora_z(ZP_TMP3);
    asm.sta_z(ZP_PTR_LO);

    // Mark dirty chunk on first row or row % 8 == 0
    asm.lda_z(ZP_RAY_ROW);
    asm.cmp_z(ZP_RAY_Y0);
    asm.beq("drc_mark_dirty");
    asm.lda_z(ZP_RAY_ROW);
    asm.and_i(0x07);
    asm.bne("drc_skip_dirty");
    asm.label("drc_mark_dirty");
    asm.lda_z(ZP_TMP0);
    asm.asl_a();
    asm.asl_a();
    asm.asl_a();
    asm.asl_a();
    asm.ora_z(ZP_TMP4);
    asm.tax();
    asm.lda_ax(LUT_TILE_TO_CHUNK);
    asm.tax();
    asm.lda_i(1);
    asm.sta_ax(SHADOW_DIRTY);
    asm.label("drc_skip_dirty");

    // Pick pixel color with optional N/S wall dither contrast
    asm.lda_z(ZP_COLOR);
    asm.sta_z(ZP_TMP1);
    asm.lda_z(ZP_DITHER_MODE);
    asm.beq("drc_plot");
    asm.lda_z(ZP_RAY_SIDE);
    asm.beq("drc_check_pillar");
    // N/S wall: dither alternating rows down 1 shade
    asm.lda_z(ZP_RAY_ROW);
    asm.eor_z(ZP_RAY_COL);
    asm.and_i(1);
    asm.beq("drc_check_pillar");
    asm.dec_z(ZP_TMP1);
    asm.bne("drc_check_pillar");
    asm.lda_i(1);
    asm.sta_z(ZP_TMP1);
    asm.label("drc_check_pillar");
    asm.lda_z(ZP_RAY_CELL);
    asm.cmp_i(2);
    asm.bne("drc_plot");
    // Pillar stripe accent
    asm.lda_z(ZP_RAY_ROW);
    asm.and_i(0x04);
    asm.beq("drc_plot");
    asm.lda_z(ZP_TMP1);
    asm.cmp_i(3);
    asm.beq("drc_plot");
    asm.inc_z(ZP_TMP1);

    asm.label("drc_plot");
    // Write 2bpp 2px pair directly
    asm.ldy_i(0);
    asm.lda_z(ZP_TMP1);
    asm.and_i(1);
    asm.beq("drc_p0_clr");
    asm.lda_iy(ZP_PTR_LO);
    asm.ora_z(ZP_RAY_MASK);
    asm.sta_iy(ZP_PTR_LO);
    asm.jmp("drc_p1");
    asm.label("drc_p0_clr");
    asm.lda_iy(ZP_PTR_LO);
    asm.and_z(ZP_RAY_INV);
    asm.sta_iy(ZP_PTR_LO);

    asm.label("drc_p1");
    asm.ldy_i(8);
    asm.lda_z(ZP_TMP1);
    asm.and_i(2);
    asm.beq("drc_p1_clr");
    asm.lda_iy(ZP_PTR_LO);
    asm.ora_z(ZP_RAY_MASK);
    asm.sta_iy(ZP_PTR_LO);
    asm.jmp("drc_next_row");
    asm.label("drc_p1_clr");
    asm.lda_iy(ZP_PTR_LO);
    asm.and_z(ZP_RAY_INV);
    asm.sta_iy(ZP_PTR_LO);

    asm.label("drc_next_row");
    asm.lda_z(ZP_RAY_ROW);
    asm.cmp_z(ZP_RAY_Y1);
    asm.beq("drc_done");
    asm.inc_z(ZP_RAY_ROW);
    asm.jmp("drc_loop");
    asm.label("drc_done");
    asm.rts();
}

fn emit_bank0_modes(asm: &mut Asm6502) {
    asm.switch_bank(0, 0x8000);

    // Emit mesh data table + pointers in Bank 0
    for (i, mesh) in MESHES.iter().enumerate() {
        asm.label(&format!("mesh_data_{i}"));
        asm.emit(&[mesh.verts.len() as u8, mesh.edges.len() as u8]);
        for &(x, y, z) in mesh.verts {
            asm.emit(&[x as u8, y as u8, z as u8]);
        }
        for &(v0, v1) in mesh.edges {
            asm.emit(&[v0, v1]);
        }
    }

    asm.label("mesh_ptr_lo");
    for i in 0..MESHES.len() {
        let off = asm.cur_file_offset();
        let addr = asm.cur_addr();
        asm.fixups.push(Fixup {
            file_offset: off,
            cpu_addr: addr,
            label: format!("mesh_data_{i}"),
            kind: FixupKind::LoByte,
        });
        asm.emit(&[0]);
    }
    asm.label("mesh_ptr_hi");
    for i in 0..MESHES.len() {
        let off = asm.cur_file_offset();
        let addr = asm.cur_addr();
        asm.fixups.push(Fixup {
            file_offset: off,
            cpu_addr: addr,
            label: format!("mesh_data_{i}"),
            kind: FixupKind::HiByte,
        });
        asm.emit(&[0]);
    }

    // Helper: load mesh pointer by A (0..=3) into (ZP_PTR2_LO, ZP_PTR2_HI)
    asm.label("load_mesh_ptr");
    asm.and_i(0x03);
    asm.tax();
    asm.lda_ax_lbl("mesh_ptr_lo");
    asm.sta_z(ZP_PTR2_LO);
    asm.lda_ax_lbl("mesh_ptr_hi");
    asm.sta_z(ZP_PTR2_HI);
    asm.rts();

    // Bank 0 entry point: dispatches based on ZP_3D_MODE (0, 1, or 3)
    asm.label("bank0_frame");
    asm.lda_z(ZP_3D_MODE);
    asm.cmp_i(MODE_TITLE);
    asm.beq("b0_title");
    asm.cmp_i(MODE_VECTOR_FLIGHT);
    asm.bne("b0_lab_jmp");
    asm.jmp("mode_vector_flight");
    asm.label("b0_lab_jmp");
    asm.jmp("mode_polyhedron_lab");

    // -----------------------------------------------------------------
    // Mode 0: Title Screen (spinning 3D COBRA MK + menu selection)
    // -----------------------------------------------------------------
    asm.label("b0_title");
    // Up/Down move menu cursor (0..=2)
    asm.lda_z(ZP_FRAME_PRESSED);
    asm.and_i(BTN_UP);
    asm.beq("t_chk_dn");
    asm.lda_z(ZP_3D_CURSOR);
    asm.beq("t_up_wrap");
    asm.dec_z(ZP_3D_CURSOR);
    asm.jmp("t_blip");
    asm.label("t_up_wrap");
    asm.lda_i(2);
    asm.sta_z(ZP_3D_CURSOR);
    asm.label("t_blip");
    asm.lda_i(1);
    asm.jsr("trigger_sfx");

    asm.label("t_chk_dn");
    asm.lda_z(ZP_FRAME_PRESSED);
    asm.and_i(BTN_DOWN);
    asm.beq("t_chk_go");
    asm.lda_z(ZP_3D_CURSOR);
    asm.cmp_i(2);
    asm.beq("t_dn_wrap");
    asm.inc_z(ZP_3D_CURSOR);
    asm.jmp("t_dn_blip");
    asm.label("t_dn_wrap");
    asm.lda_i(0);
    asm.sta_z(ZP_3D_CURSOR);
    asm.label("t_dn_blip");
    asm.lda_i(1);
    asm.jsr("trigger_sfx");

    asm.label("t_chk_go");
    asm.lda_z(ZP_FRAME_PRESSED);
    asm.and_i(BTN_START | BTN_A);
    asm.beq("t_draw");
    asm.lda_z(ZP_3D_CURSOR);
    asm.clc();
    asm.adc_i(1); // mode 1, 2, or 3
    asm.ora_i(0x80);
    asm.sta_z(ZP_MODE_CHANGE);
    asm.lda_i(1);
    asm.jsr("trigger_sfx");
    asm.rts();

    asm.label("t_draw");
    // Gentle horizon frame accents
    asm.lda_i(4);
    asm.sta_z(ZP_X0);
    asm.lda_i(86);
    asm.sta_z(ZP_Y0);
    asm.lda_i(123);
    asm.sta_z(ZP_X1);
    asm.lda_i(86);
    asm.sta_z(ZP_Y1);
    asm.lda_i(1);
    asm.sta_z(ZP_COLOR);
    asm.jsr("draw_line");

    asm.lda_i(0); // COBRA MK
    asm.jsr("load_mesh_ptr");
    asm.lda_i(64);
    asm.sta_z(ZP_DRAW_CX);
    asm.lda_i(44);
    asm.sta_z(ZP_DRAW_CY);
    asm.lda_i(96);
    asm.sta_z(ZP_DRAW_Z);
    asm.lda_i(0);
    asm.sta_z(ZP_DRAW_HALF);
    asm.lda_i(82);
    asm.sta_z(ZP_NEAR_TH);
    asm.lda_i(104);
    asm.sta_z(ZP_MID_TH);
    asm.jsr("draw_mesh_ptr");

    // Rotate smoothly on Title
    asm.lda_z(ZP_3D_ANGLE_Y);
    asm.clc();
    asm.adc_i(3);
    asm.sta_z(ZP_3D_ANGLE_Y);
    asm.lda_i(22);
    asm.sta_z(ZP_3D_ANGLE_X);
    asm.rts();

    // -----------------------------------------------------------------
    // Mode 1: Vector Flight (ground grid + approaching 3D enemy + lasers)
    // -----------------------------------------------------------------
    asm.label("mode_vector_flight");
    asm.lda_z(ZP_FRAME_PRESSED);
    asm.and_i(BTN_SELECT);
    asm.beq("vf_controls");
    asm.lda_i(0x80 | MODE_TITLE);
    asm.sta_z(ZP_MODE_CHANGE);
    asm.lda_i(1);
    asm.jsr("trigger_sfx");
    asm.rts();

    asm.label("vf_controls");
    // Boost state (B)
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_B);
    asm.sta_z(ZP_BOOST_ACTIVE);

    // Steer OAM cockpit reticle with D-Pad
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_LEFT);
    asm.beq("vf_chk_r");
    asm.lda_z(ZP_RETICLE_X);
    asm.cmp_i(18);
    asm.bcc("vf_chk_r");
    asm.sec();
    asm.sbc_i(5);
    asm.sta_z(ZP_RETICLE_X);
    asm.label("vf_chk_r");
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_RIGHT);
    asm.beq("vf_chk_u");
    asm.lda_z(ZP_RETICLE_X);
    asm.cmp_i(110);
    asm.bcs("vf_chk_u");
    asm.clc();
    asm.adc_i(5);
    asm.sta_z(ZP_RETICLE_X);
    asm.label("vf_chk_u");
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_UP);
    asm.beq("vf_chk_d");
    asm.lda_z(ZP_RETICLE_Y);
    asm.cmp_i(16);
    asm.bcc("vf_chk_d");
    asm.sec();
    asm.sbc_i(4);
    asm.sta_z(ZP_RETICLE_Y);
    asm.label("vf_chk_d");
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_DOWN);
    asm.beq("vf_fire");
    asm.lda_z(ZP_RETICLE_Y);
    asm.cmp_i(80);
    asm.bcs("vf_fire");
    asm.clc();
    asm.adc_i(4);
    asm.sta_z(ZP_RETICLE_Y);

    // Update enemy screen projection center BEFORE hit test
    asm.label("vf_fire");
    asm.ldx_z(ZP_3D_ENEMY_Z);
    asm.lda_ax(LUT_PERSP_ADDR);
    asm.sta_z(ZP_SCALE);
    // enemy_sx = 64 + ((enemy_off_x * scale) >> 6)
    asm.lda_z(ZP_ENEMY_OFF_X);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_SCALE);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_u8");
    asm.lda_z(ZP_MUL_LO);
    asm.asl_a();
    asm.rol_z(ZP_MUL_HI);
    asm.asl_a();
    asm.lda_z(ZP_MUL_HI);
    asm.rol_a();
    asm.clc();
    asm.adc_i(64);
    asm.sta_z(ZP_ENEMY_SX);

    asm.lda_z(ZP_ENEMY_OFF_Y);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_SCALE);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_u8");
    asm.lda_z(ZP_MUL_LO);
    asm.asl_a();
    asm.rol_z(ZP_MUL_HI);
    asm.asl_a();
    asm.lda_z(ZP_MUL_HI);
    asm.rol_a();
    asm.sta_z(ZP_TMP0);
    asm.lda_i(46);
    asm.sec();
    asm.sbc_z(ZP_TMP0);
    asm.sta_z(ZP_ENEMY_SY);

    // Fire twin converging lasers on A press (or edge latched)
    asm.lda_z(ZP_FRAME_PRESSED);
    asm.and_i(BTN_A);
    asm.bne("vf_do_fire");
    asm.jmp("vf_advance_enemy");
    asm.label("vf_do_fire");
    asm.lda_i(3);
    asm.sta_z(ZP_LASER_TIMER);
    asm.lda_i(2); // laser zap SFX
    asm.jsr("trigger_sfx");

    // Check hit: |reticle_x - enemy_sx| <= 20 && |reticle_y - enemy_sy| <= 20
    asm.lda_z(ZP_RETICLE_X);
    asm.sec();
    asm.sbc_z(ZP_ENEMY_SX);
    asm.bcs("vf_dx_pos");
    asm.eor_i(0xFF);
    asm.clc();
    asm.adc_i(1);
    asm.label("vf_dx_pos");
    asm.cmp_i(21);
    asm.bcs("vf_advance_enemy");

    asm.lda_z(ZP_RETICLE_Y);
    asm.sec();
    asm.sbc_z(ZP_ENEMY_SY);
    asm.bcs("vf_dy_pos");
    asm.eor_i(0xFF);
    asm.clc();
    asm.adc_i(1);
    asm.label("vf_dy_pos");
    asm.cmp_i(21);
    asm.bcs("vf_advance_enemy");

    // HIT! Score +25 (capped at 9999 / 0x270F), hit_count++, snapshot burst pos, SFX, SRAM, respawn
    asm.lda_z(ZP_3D_SCORE_LO);
    asm.clc();
    asm.adc_i(25);
    asm.sta_z(ZP_3D_SCORE_LO);
    asm.lda_z(ZP_3D_SCORE_HI);
    asm.adc_i(0);
    asm.sta_z(ZP_3D_SCORE_HI);
    asm.cmp_i(0x27);
    asm.bcc("vf_score_ok");
    asm.bne("vf_score_cap");
    asm.lda_z(ZP_3D_SCORE_LO);
    asm.cmp_i(0x10);
    asm.bcc("vf_score_ok");
    asm.label("vf_score_cap");
    asm.lda_i(0x0F);
    asm.sta_z(ZP_3D_SCORE_LO);
    asm.lda_i(0x27);
    asm.sta_z(ZP_3D_SCORE_HI);
    asm.label("vf_score_ok");
    asm.inc_z(ZP_3D_HIT_COUNT);
    asm.lda_z(ZP_ENEMY_SX);
    asm.sta_z(ZP_BURST_X);
    asm.lda_z(ZP_ENEMY_SY);
    asm.sta_z(ZP_BURST_Y);
    asm.lda_i(4);
    asm.sta_z(ZP_HIT_TIMER);
    asm.lda_i(1);
    asm.sta_z(ZP_HUD_DIRTY);
    asm.lda_i(3); // hit explosion SFX
    asm.jsr("trigger_sfx");
    asm.jsr("update_high_score");
    asm.jsr("respawn_enemy");
    asm.jmp("vf_draw");

    asm.label("vf_advance_enemy");
    asm.lda_z(ZP_BOOST_ACTIVE);
    asm.beq("vf_norm_spd");
    asm.lda_i(7);
    asm.sta_z(ZP_TMP0);
    asm.jmp("vf_sub_z");
    asm.label("vf_norm_spd");
    asm.lda_i(3);
    asm.sta_z(ZP_TMP0);
    asm.label("vf_sub_z");
    asm.lda_z(ZP_3D_ENEMY_Z);
    asm.sec();
    asm.sbc_z(ZP_TMP0);
    asm.cmp_i(26);
    asm.bcs("vf_store_z");
    asm.jsr("respawn_enemy");
    asm.jmp("vf_draw");
    asm.label("vf_store_z");
    asm.sta_z(ZP_3D_ENEMY_Z);

    asm.label("vf_draw");
    // Advance ground scroll and enemy spin
    asm.lda_z(ZP_BOOST_ACTIVE);
    asm.beq("vf_sc_norm");
    asm.lda_z(ZP_GRID_SCROLL);
    asm.clc();
    asm.adc_i(2);
    asm.and_i(0x0F);
    asm.sta_z(ZP_GRID_SCROLL);
    asm.jmp("vf_spin");
    asm.label("vf_sc_norm");
    asm.inc_z(ZP_GRID_SCROLL);
    asm.lda_z(ZP_GRID_SCROLL);
    asm.and_i(0x0F);
    asm.sta_z(ZP_GRID_SCROLL);
    asm.label("vf_spin");
    asm.lda_z(ZP_3D_ANGLE_Y);
    asm.clc();
    asm.adc_i(4);
    asm.sta_z(ZP_3D_ANGLE_Y);
    asm.lda_z(ZP_3D_ANGLE_X);
    asm.clc();
    asm.adc_i(2);
    asm.sta_z(ZP_3D_ANGLE_X);

    // Horizon line (banks slightly with reticle_y)
    asm.lda_z(ZP_RETICLE_Y);
    asm.sec();
    asm.sbc_i(48);
    asm.cmp_i(0x80);
    asm.ror_a();
    asm.cmp_i(0x80);
    asm.ror_a();
    asm.clc();
    asm.adc_i(48);
    asm.sta_z(ZP_TMP4); // horizon_y

    asm.lda_i(0);
    asm.sta_z(ZP_X0);
    asm.lda_i(127);
    asm.sta_z(ZP_X1);
    asm.lda_z(ZP_TMP4);
    asm.sta_z(ZP_Y0);
    asm.sta_z(ZP_Y1);
    asm.lda_i(1);
    asm.sta_z(ZP_COLOR);
    asm.jsr("draw_line");

    // Perspective ground grid rays radiating from vanishing point (64, horizon_y)
    for &bx in &[0u8, 32u8, 96u8, 127u8] {
        asm.lda_i(64);
        asm.sta_z(ZP_X0);
        asm.lda_z(ZP_TMP4);
        asm.sta_z(ZP_Y0);
        asm.lda_i(bx);
        asm.sta_z(ZP_X1);
        asm.lda_i(95);
        asm.sta_z(ZP_Y1);
        asm.lda_i(1);
        asm.sta_z(ZP_COLOR);
        asm.jsr("draw_line");
    }

    // 3 scrolling horizontal perspective grid lines
    for k in 0..3u8 {
        asm.lda_z(ZP_GRID_SCROLL);
        asm.clc();
        asm.adc_i(k * 5);
        asm.and_i(0x0F);
        asm.tax();
        asm.lda_ax(LUT_GRID_ROWS);
        asm.clc();
        asm.adc_z(ZP_TMP4);
        asm.cmp_i(95);
        asm.bcs(&format!("vf_skip_h{k}"));
        asm.sta_z(ZP_Y0);
        asm.sta_z(ZP_Y1);
        asm.lda_i(0);
        asm.sta_z(ZP_X0);
        asm.lda_i(127);
        asm.sta_z(ZP_X1);
        asm.lda_i(if k == 2 { 2 } else { 1 });
        asm.sta_z(ZP_COLOR);
        asm.jsr("draw_line");
        asm.label(&format!("vf_skip_h{k}"));
    }

    // Draw approaching 3D enemy polyhedron
    asm.lda_z(ZP_ENEMY_MESH);
    asm.jsr("load_mesh_ptr");
    asm.lda_z(ZP_ENEMY_SX);
    asm.sta_z(ZP_DRAW_CX);
    asm.lda_z(ZP_ENEMY_SY);
    asm.sta_z(ZP_DRAW_CY);
    asm.lda_z(ZP_3D_ENEMY_Z);
    asm.sta_z(ZP_DRAW_Z);
    asm.lda_i(1); // half-size vertices for close Z safety
    asm.sta_z(ZP_DRAW_HALF);
    asm.lda_i(75);
    asm.sta_z(ZP_NEAR_TH);
    asm.lda_i(130);
    asm.sta_z(ZP_MID_TH);
    asm.jsr("draw_mesh_ptr");

    // Draw twin converging 3D laser beams if firing
    asm.lda_z(ZP_LASER_TIMER);
    asm.beq("vf_no_laser");
    asm.dec_z(ZP_LASER_TIMER);
    // Left laser
    asm.lda_i(0);
    asm.sta_z(ZP_X0);
    asm.lda_i(95);
    asm.sta_z(ZP_Y0);
    asm.lda_z(ZP_RETICLE_X);
    asm.sta_z(ZP_X1);
    asm.lda_z(ZP_RETICLE_Y);
    asm.sta_z(ZP_Y1);
    asm.lda_i(3);
    asm.sta_z(ZP_COLOR);
    asm.jsr("draw_line");
    // Right laser
    asm.lda_i(127);
    asm.sta_z(ZP_X0);
    asm.lda_i(95);
    asm.sta_z(ZP_Y0);
    asm.lda_z(ZP_RETICLE_X);
    asm.sta_z(ZP_X1);
    asm.lda_z(ZP_RETICLE_Y);
    asm.sta_z(ZP_Y1);
    asm.lda_i(3);
    asm.sta_z(ZP_COLOR);
    asm.jsr("draw_line");
    asm.label("vf_no_laser");

    asm.lda_z(ZP_HIT_TIMER);
    asm.beq("vf_ret");
    asm.dec_z(ZP_HIT_TIMER);
    asm.label("vf_ret");
    asm.rts();

    asm.label("respawn_enemy");
    asm.lda_i(190);
    asm.sta_z(ZP_3D_ENEMY_Z);
    asm.inc_z(ZP_SPAWN_IDX);
    asm.lda_z(ZP_SPAWN_IDX);
    asm.and_i(0x07);
    asm.tax();
    asm.lda_ax(LUT_SPAWN_X);
    asm.sta_z(ZP_ENEMY_OFF_X);
    asm.lda_ax(LUT_SPAWN_Y);
    asm.sta_z(ZP_ENEMY_OFF_Y);
    asm.inc_z(ZP_ENEMY_MESH);
    asm.lda_z(ZP_ENEMY_MESH);
    asm.and_i(0x03);
    asm.sta_z(ZP_ENEMY_MESH);
    asm.rts();

    // -----------------------------------------------------------------
    // Mode 3: Polyhedron Lab (4 meshes, D-Pad rot, B auto-tumble, Start reset)
    // -----------------------------------------------------------------
    asm.label("mode_polyhedron_lab");
    asm.lda_z(ZP_FRAME_PRESSED);
    asm.and_i(BTN_SELECT);
    asm.beq("pl_chk_a");
    asm.lda_i(0x80 | MODE_TITLE);
    asm.sta_z(ZP_MODE_CHANGE);
    asm.lda_i(1);
    asm.jsr("trigger_sfx");
    asm.rts();

    asm.label("pl_chk_a");
    asm.lda_z(ZP_FRAME_PRESSED);
    asm.and_i(BTN_A);
    asm.beq("pl_chk_b");
    asm.inc_z(ZP_3D_MESH_INDEX);
    asm.lda_z(ZP_3D_MESH_INDEX);
    asm.and_i(0x03);
    asm.sta_z(ZP_3D_MESH_INDEX);
    asm.lda_i(1);
    asm.sta_z(ZP_HUD_DIRTY);
    asm.lda_i(1);
    asm.jsr("trigger_sfx");

    asm.label("pl_chk_b");
    asm.lda_z(ZP_FRAME_PRESSED);
    asm.and_i(BTN_B);
    asm.beq("pl_chk_start");
    asm.lda_z(ZP_3D_AUTO_TUMBLE);
    asm.eor_i(1);
    asm.sta_z(ZP_3D_AUTO_TUMBLE);
    asm.lda_i(1);
    asm.sta_z(ZP_HUD_DIRTY);
    asm.lda_i(1);
    asm.jsr("trigger_sfx");

    asm.label("pl_chk_start");
    asm.lda_z(ZP_FRAME_PRESSED);
    asm.and_i(BTN_START);
    asm.beq("pl_rot");
    asm.lda_i(0);
    asm.sta_z(ZP_3D_ANGLE_Y);
    asm.sta_z(ZP_3D_ANGLE_X);
    asm.lda_i(1);
    asm.sta_z(ZP_HUD_DIRTY);
    asm.lda_i(1);
    asm.jsr("trigger_sfx");
    asm.jmp("pl_draw");

    asm.label("pl_rot");
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_LEFT);
    asm.beq("pl_r");
    asm.lda_z(ZP_3D_ANGLE_Y);
    asm.sec();
    asm.sbc_i(4);
    asm.sta_z(ZP_3D_ANGLE_Y);
    asm.label("pl_r");
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_RIGHT);
    asm.beq("pl_u");
    asm.lda_z(ZP_3D_ANGLE_Y);
    asm.clc();
    asm.adc_i(4);
    asm.sta_z(ZP_3D_ANGLE_Y);
    asm.label("pl_u");
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_UP);
    asm.beq("pl_d");
    asm.lda_z(ZP_3D_ANGLE_X);
    asm.sec();
    asm.sbc_i(4);
    asm.sta_z(ZP_3D_ANGLE_X);
    asm.label("pl_d");
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_DOWN);
    asm.beq("pl_tumble");
    asm.lda_z(ZP_3D_ANGLE_X);
    asm.clc();
    asm.adc_i(4);
    asm.sta_z(ZP_3D_ANGLE_X);

    asm.label("pl_tumble");
    asm.lda_z(ZP_3D_AUTO_TUMBLE);
    asm.beq("pl_draw");
    asm.lda_z(ZP_3D_ANGLE_Y);
    asm.clc();
    asm.adc_i(3);
    asm.sta_z(ZP_3D_ANGLE_Y);
    asm.lda_z(ZP_3D_ANGLE_X);
    asm.clc();
    asm.adc_i(1);
    asm.sta_z(ZP_3D_ANGLE_X);

    asm.label("pl_draw");
    // Draw subtle floor frame diamond inside viewport
    asm.lda_i(20);
    asm.sta_z(ZP_X0);
    asm.lda_i(86);
    asm.sta_z(ZP_Y0);
    asm.lda_i(107);
    asm.sta_z(ZP_X1);
    asm.lda_i(86);
    asm.sta_z(ZP_Y1);
    asm.lda_i(1);
    asm.sta_z(ZP_COLOR);
    asm.jsr("draw_line");

    asm.lda_z(ZP_3D_MESH_INDEX);
    asm.jsr("load_mesh_ptr");
    asm.lda_i(64);
    asm.sta_z(ZP_DRAW_CX);
    asm.lda_i(46);
    asm.sta_z(ZP_DRAW_CY);
    asm.lda_i(96);
    asm.sta_z(ZP_DRAW_Z);
    asm.lda_i(0);
    asm.sta_z(ZP_DRAW_HALF);
    asm.lda_i(84);
    asm.sta_z(ZP_NEAR_TH);
    asm.lda_i(106);
    asm.sta_z(ZP_MID_TH);
    asm.jsr("draw_mesh_ptr");
    asm.rts();
}

fn emit_bank2_raycaster(asm: &mut Asm6502) {
    asm.switch_bank(2, 0x8000);

    // -----------------------------------------------------------------
    // Mode 2: Raycast Corridor (DDA 64 rays x 2px columns + collision)
    // -----------------------------------------------------------------
    asm.label("bank2_raycast_frame");
    asm.lda_z(ZP_FRAME_PRESSED);
    asm.and_i(BTN_SELECT);
    asm.beq("rc_chk_a");
    asm.lda_i(0x80 | MODE_TITLE);
    asm.sta_z(ZP_MODE_CHANGE);
    asm.lda_i(1);
    asm.jsr("trigger_sfx");
    asm.rts();

    asm.label("rc_chk_a");
    asm.lda_z(ZP_FRAME_PRESSED);
    asm.and_i(BTN_A);
    asm.beq("rc_turn");
    asm.lda_z(ZP_DITHER_MODE);
    asm.eor_i(1);
    asm.sta_z(ZP_DITHER_MODE);
    asm.lda_i(1);
    asm.sta_z(ZP_HUD_DIRTY);
    asm.lda_i(4); // radar ping SFX
    asm.jsr("trigger_sfx");

    // Turning (64-angle yaw in $0018)
    asm.label("rc_turn");
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_LEFT);
    asm.beq("rc_turn_r");
    asm.lda_z(ZP_3D_ANGLE_Y);
    asm.sec();
    asm.sbc_i(2);
    asm.and_i(0x3F);
    asm.sta_z(ZP_3D_ANGLE_Y);
    asm.lda_i(1);
    asm.sta_z(ZP_HUD_DIRTY);
    asm.label("rc_turn_r");
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_RIGHT);
    asm.beq("rc_move");
    asm.lda_z(ZP_3D_ANGLE_Y);
    asm.clc();
    asm.adc_i(2);
    asm.and_i(0x3F);
    asm.sta_z(ZP_3D_ANGLE_Y);
    asm.lda_i(1);
    asm.sta_z(ZP_HUD_DIRTY);

    // Forward/back movement with B sprint & wall collision
    asm.label("rc_move");
    asm.lda_i(4);
    asm.sta_z(ZP_RAY_STEP_MOVE);
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_B);
    asm.beq("rc_chk_fwd");
    asm.lda_i(7);
    asm.sta_z(ZP_RAY_STEP_MOVE);

    asm.label("rc_chk_fwd");
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_UP);
    asm.beq("rc_chk_back");
    asm.jsr("rc_try_step");
    asm.jmp("rc_render");

    asm.label("rc_chk_back");
    asm.lda_z(ZP_FRAME_BTN);
    asm.and_i(BTN_DOWN);
    asm.beq("rc_render");
    // Negate step magnitude
    asm.lda_i(0);
    asm.sec();
    asm.sbc_z(ZP_RAY_STEP_MOVE);
    asm.sta_z(ZP_RAY_STEP_MOVE);
    asm.jsr("rc_try_step");

    // -----------------------------------------------------------------
    // Cast 64 DDA rays (2px wide columns across 128 x 96 viewport)
    // -----------------------------------------------------------------
    asm.label("rc_render");
    asm.lda_i(0);
    asm.sta_z(ZP_RAY_COL);

    asm.label("rc_col_loop");
    asm.ldx_z(ZP_RAY_COL);
    asm.lda_z(ZP_3D_ANGLE_Y);
    asm.asl_a();
    asm.asl_a();
    asm.clc();
    asm.adc_ax(LUT_FOV_OFF);
    asm.sta_z(ZP_RAY_ANG);

    // Starting map cell
    asm.lda_z(ZP_3D_CAM_X);
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.sta_z(ZP_RAY_MAP_X);
    asm.lda_z(ZP_3D_CAM_Y);
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.sta_z(ZP_RAY_MAP_Y);

    // delta_dist_x, delta_dist_y (16-bit)
    asm.ldx_z(ZP_RAY_ANG);
    asm.lda_ax(LUT_DELTA_LO);
    asm.sta_z(ZP_RAY_DDX_LO);
    asm.lda_ax(LUT_DELTA_HI);
    asm.sta_z(ZP_RAY_DDX_HI);

    asm.lda_z(ZP_RAY_ANG);
    asm.sec();
    asm.sbc_i(64); // sin(a) = cos(a - 64)
    asm.tax();
    asm.lda_ax(LUT_DELTA_LO);
    asm.sta_z(ZP_RAY_DDY_LO);
    asm.lda_ax(LUT_DELTA_HI);
    asm.sta_z(ZP_RAY_DDY_HI);

    // X step & initial side_dist_x = (frac * delta_x) >> 4
    asm.lda_z(ZP_RAY_ANG);
    asm.clc();
    asm.adc_i(64); // cos(a) = sin(a + 64)
    asm.tax();
    asm.lda_ax(LUT_SIN_ADDR);
    asm.bmi("rc_dx_neg");
    asm.lda_i(1);
    asm.sta_z(ZP_RAY_STEP_X);
    asm.lda_z(ZP_3D_CAM_X);
    asm.and_i(0x0F);
    asm.sta_z(ZP_TMP0);
    asm.lda_i(16);
    asm.sec();
    asm.sbc_z(ZP_TMP0); // 16 - frac_x (1..16)
    asm.jmp("rc_calc_sdx");
    asm.label("rc_dx_neg");
    asm.lda_i(0xFF);
    asm.sta_z(ZP_RAY_STEP_X);
    asm.lda_z(ZP_3D_CAM_X);
    asm.and_i(0x0F); // frac_x (0..15)
    asm.label("rc_calc_sdx");
    // Multiply A (0..16) * (DDX_LO, DDX_HI) >> 4 by 4-bit shift-add or fast byte mul
    asm.jsr("rc_scale_dist_x");

    // Y step & initial side_dist_y
    asm.ldx_z(ZP_RAY_ANG);
    asm.lda_ax(LUT_SIN_ADDR);
    asm.bmi("rc_dy_neg");
    asm.lda_i(1);
    asm.sta_z(ZP_RAY_STEP_Y);
    asm.lda_z(ZP_3D_CAM_Y);
    asm.and_i(0x0F);
    asm.sta_z(ZP_TMP0);
    asm.lda_i(16);
    asm.sec();
    asm.sbc_z(ZP_TMP0);
    asm.jmp("rc_calc_sdy");
    asm.label("rc_dy_neg");
    asm.lda_i(0xFF);
    asm.sta_z(ZP_RAY_STEP_Y);
    asm.lda_z(ZP_3D_CAM_Y);
    asm.and_i(0x0F);
    asm.label("rc_calc_sdy");
    asm.jsr("rc_scale_dist_y");

    // DDA stepping loop (max 18 steps)
    asm.lda_i(0);
    asm.sta_z(ZP_RAY_CELL);
    asm.sta_z(ZP_RAY_SIDE);
    asm.lda_i(18);
    asm.sta_z(ZP_RAY_STEPS);

    asm.label("rc_dda_loop");
    // Compare 16-bit side_dist_x vs side_dist_y
    asm.lda_z(ZP_RAY_SDX_HI);
    asm.cmp_z(ZP_RAY_SDY_HI);
    asm.bcc("rc_step_in_x");
    asm.bne("rc_step_in_y");
    asm.lda_z(ZP_RAY_SDX_LO);
    asm.cmp_z(ZP_RAY_SDY_LO);
    asm.bcc("rc_step_in_x");

    asm.label("rc_step_in_y");
    asm.lda_z(ZP_RAY_SDY_LO);
    asm.clc();
    asm.adc_z(ZP_RAY_DDY_LO);
    asm.sta_z(ZP_RAY_SDY_LO);
    asm.lda_z(ZP_RAY_SDY_HI);
    asm.adc_z(ZP_RAY_DDY_HI);
    asm.sta_z(ZP_RAY_SDY_HI);
    asm.lda_z(ZP_RAY_MAP_Y);
    asm.clc();
    asm.adc_z(ZP_RAY_STEP_Y);
    asm.sta_z(ZP_RAY_MAP_Y);
    asm.lda_i(1);
    asm.sta_z(ZP_RAY_SIDE);
    asm.jmp("rc_check_map");

    asm.label("rc_step_in_x");
    asm.lda_z(ZP_RAY_SDX_LO);
    asm.clc();
    asm.adc_z(ZP_RAY_DDX_LO);
    asm.sta_z(ZP_RAY_SDX_LO);
    asm.lda_z(ZP_RAY_SDX_HI);
    asm.adc_z(ZP_RAY_DDX_HI);
    asm.sta_z(ZP_RAY_SDX_HI);
    asm.lda_z(ZP_RAY_MAP_X);
    asm.clc();
    asm.adc_z(ZP_RAY_STEP_X);
    asm.sta_z(ZP_RAY_MAP_X);
    asm.lda_i(0);
    asm.sta_z(ZP_RAY_SIDE);

    asm.label("rc_check_map");
    asm.lda_z(ZP_RAY_MAP_X);
    asm.cmp_i(16);
    asm.bcs("rc_hit_border");
    asm.lda_z(ZP_RAY_MAP_Y);
    asm.cmp_i(16);
    asm.bcs("rc_hit_border");
    asm.asl_a();
    asm.asl_a();
    asm.asl_a();
    asm.asl_a();
    asm.ora_z(ZP_RAY_MAP_X);
    asm.tax();
    asm.lda_ax(MAP_ADDR);
    asm.beq("rc_dda_next");
    asm.sta_z(ZP_RAY_CELL);
    asm.jmp("rc_hit");
    asm.label("rc_hit_border");
    asm.lda_i(1);
    asm.sta_z(ZP_RAY_CELL);
    asm.jmp("rc_hit");

    asm.label("rc_dda_next");
    asm.dec_z(ZP_RAY_STEPS);
    asm.bne("rc_dda_loop");
    asm.lda_i(1);
    asm.sta_z(ZP_RAY_CELL);

    // Compute perpendicular distance = (side_dist - delta_dist) * cos_corr >> 7
    asm.label("rc_hit");
    asm.lda_z(ZP_RAY_SIDE);
    asm.bne("rc_dist_y");
    asm.lda_z(ZP_RAY_SDX_LO);
    asm.sec();
    asm.sbc_z(ZP_RAY_DDX_LO);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_RAY_SDX_HI);
    asm.sbc_z(ZP_RAY_DDX_HI);
    asm.jmp("rc_dist_clamp");
    asm.label("rc_dist_y");
    asm.lda_z(ZP_RAY_SDY_LO);
    asm.sec();
    asm.sbc_z(ZP_RAY_DDY_LO);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_RAY_SDY_HI);
    asm.sbc_z(ZP_RAY_DDY_HI);

    asm.label("rc_dist_clamp");
    // Clamp 16-bit raw distance into 8-bit 6..=255
    asm.beq("rc_dist_low_ok");
    asm.bpl("rc_dist_hi_cap");
    asm.lda_i(6);
    asm.jmp("rc_fisheye");
    asm.label("rc_dist_hi_cap");
    asm.lda_i(255);
    asm.jmp("rc_fisheye");
    asm.label("rc_dist_low_ok");
    asm.lda_z(ZP_TMP0);
    asm.cmp_i(6);
    asm.bcs("rc_fisheye");
    asm.lda_i(6);

    asm.label("rc_fisheye");
    asm.sta_z(ZP_MUL_A);
    asm.ldx_z(ZP_RAY_COL);
    asm.lda_ax(LUT_COS_CORR);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_u8_u8");
    // >> 7
    asm.asl_z(ZP_MUL_LO);
    asm.lda_z(ZP_MUL_HI);
    asm.rol_a();
    asm.cmp_i(6);
    asm.bcs("rc_dist_final");
    asm.lda_i(6);
    asm.label("rc_dist_final");
    asm.sta_z(ZP_RAY_DIST);

    // Distance shade (3 close, 2 mid, 1 far)
    asm.cmp_i(48);
    asm.bcs("rc_sh_mid");
    asm.lda_i(3);
    asm.jmp("rc_sh_ok");
    asm.label("rc_sh_mid");
    asm.cmp_i(96);
    asm.bcs("rc_sh_far");
    asm.lda_i(2);
    asm.jmp("rc_sh_ok");
    asm.label("rc_sh_far");
    asm.lda_i(1);
    asm.label("rc_sh_ok");
    asm.sta_z(ZP_COLOR);

    // Column height & y0/y1 centered around row 48
    asm.ldx_z(ZP_RAY_DIST);
    asm.lda_ax(LUT_WALL_H);
    asm.sta_z(ZP_RAY_H);
    asm.lsr_a();
    asm.sta_z(ZP_TMP0);
    asm.lda_i(48);
    asm.sec();
    asm.sbc_z(ZP_TMP0);
    asm.sta_z(ZP_RAY_Y0);
    asm.lda_i(48);
    asm.clc();
    asm.adc_z(ZP_TMP0);
    asm.cmp_i(95);
    asm.bcc("rc_y1_ok");
    asm.lda_i(95);
    asm.label("rc_y1_ok");
    asm.sta_z(ZP_RAY_Y1);

    asm.jsr("draw_ray_column");

    asm.inc_z(ZP_RAY_COL);
    asm.lda_z(ZP_RAY_COL);
    asm.cmp_i(64);
    asm.beq("rc_done");
    asm.jmp("rc_col_loop");
    asm.label("rc_done");
    asm.rts();

    // Helper: (A in 0..=16) * (DDX_LO, DDX_HI) >> 4 -> (SDX_LO, SDX_HI)
    asm.label("rc_scale_dist_x");
    asm.sta_z(ZP_TMP0);
    asm.lda_i(0);
    asm.sta_z(ZP_RAY_SDX_LO);
    asm.sta_z(ZP_RAY_SDX_HI);
    asm.lda_z(ZP_RAY_DDX_LO);
    asm.sta_z(ZP_TMP1);
    asm.lda_z(ZP_RAY_DDX_HI);
    asm.sta_z(ZP_TMP2);
    asm.ldx_i(5); // bits 0..4 (for value 16)
    asm.label("rsdx_loop");
    asm.lsr_z(ZP_TMP0);
    asm.bcc("rsdx_noadd");
    asm.lda_z(ZP_RAY_SDX_LO);
    asm.clc();
    asm.adc_z(ZP_TMP1);
    asm.sta_z(ZP_RAY_SDX_LO);
    asm.lda_z(ZP_RAY_SDX_HI);
    asm.adc_z(ZP_TMP2);
    asm.sta_z(ZP_RAY_SDX_HI);
    asm.label("rsdx_noadd");
    asm.asl_z(ZP_TMP1);
    asm.rol_z(ZP_TMP2);
    asm.dex();
    asm.bne("rsdx_loop");
    // >> 4
    asm.ldx_i(4);
    asm.label("rsdx_sh");
    asm.lsr_z(ZP_RAY_SDX_HI);
    asm.ror_z(ZP_RAY_SDX_LO);
    asm.dex();
    asm.bne("rsdx_sh");
    asm.rts();

    asm.label("rc_scale_dist_y");
    asm.sta_z(ZP_TMP0);
    asm.lda_i(0);
    asm.sta_z(ZP_RAY_SDY_LO);
    asm.sta_z(ZP_RAY_SDY_HI);
    asm.lda_z(ZP_RAY_DDY_LO);
    asm.sta_z(ZP_TMP1);
    asm.lda_z(ZP_RAY_DDY_HI);
    asm.sta_z(ZP_TMP2);
    asm.ldx_i(5);
    asm.label("rsdy_loop");
    asm.lsr_z(ZP_TMP0);
    asm.bcc("rsdy_noadd");
    asm.lda_z(ZP_RAY_SDY_LO);
    asm.clc();
    asm.adc_z(ZP_TMP1);
    asm.sta_z(ZP_RAY_SDY_LO);
    asm.lda_z(ZP_RAY_SDY_HI);
    asm.adc_z(ZP_TMP2);
    asm.sta_z(ZP_RAY_SDY_HI);
    asm.label("rsdy_noadd");
    asm.asl_z(ZP_TMP1);
    asm.rol_z(ZP_TMP2);
    asm.dex();
    asm.bne("rsdy_loop");
    asm.ldx_i(4);
    asm.label("rsdy_sh");
    asm.lsr_z(ZP_RAY_SDY_HI);
    asm.ror_z(ZP_RAY_SDY_LO);
    asm.dex();
    asm.bne("rsdy_sh");
    asm.rts();

    // Helper: try moving cam_x/cam_y separately along yaw by signed ZP_RAY_STEP_MOVE
    asm.label("rc_try_step");
    // dx = (cos(yaw) * step) >> 7 (rounded with minimum +/-1 when |cos| >= 32)
    asm.lda_z(ZP_3D_ANGLE_Y);
    asm.asl_a();
    asm.asl_a();
    asm.clc();
    asm.adc_i(64);
    asm.tax();
    asm.lda_ax(LUT_SIN_ADDR);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_RAY_STEP_MOVE);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_s8");
    // Add +64 before arithmetic >> 7 for exact nearest rounding on both positive and negative values
    asm.lda_z(ZP_MUL_LO);
    asm.clc();
    asm.adc_i(64);
    asm.sta_z(ZP_MUL_LO);
    asm.lda_z(ZP_MUL_HI);
    asm.adc_i(0);
    asm.sta_z(ZP_MUL_HI);
    asm.asl_z(ZP_MUL_LO);
    asm.lda_z(ZP_MUL_HI);
    asm.rol_a();
    asm.sta_z(ZP_TMP0); // dx

    // Candidate new X
    asm.clc();
    asm.adc_z(ZP_3D_CAM_X);
    asm.sta_z(ZP_TMP1);
    // Margin check along direction of travel (+/- 2 sub-units)
    asm.lda_z(ZP_TMP0);
    asm.beq("rc_try_y");
    asm.bmi("rc_chk_x_neg");
    asm.lda_z(ZP_TMP1);
    asm.clc();
    asm.adc_i(2);
    asm.jmp("rc_chk_x_cell");
    asm.label("rc_chk_x_neg");
    asm.lda_z(ZP_TMP1);
    asm.sec();
    asm.sbc_i(2);
    asm.label("rc_chk_x_cell");
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.sta_z(ZP_TMP2);
    asm.lda_z(ZP_3D_CAM_Y);
    asm.and_i(0xF0);
    asm.ora_z(ZP_TMP2);
    asm.tax();
    asm.lda_ax(MAP_ADDR);
    asm.bne("rc_try_y");
    asm.lda_z(ZP_TMP1);
    asm.sta_z(ZP_3D_CAM_X);
    asm.lda_i(1);
    asm.sta_z(ZP_HUD_DIRTY);

    asm.label("rc_try_y");
    asm.lda_z(ZP_3D_ANGLE_Y);
    asm.asl_a();
    asm.asl_a();
    asm.tax();
    asm.lda_ax(LUT_SIN_ADDR);
    asm.sta_z(ZP_MUL_A);
    asm.lda_z(ZP_RAY_STEP_MOVE);
    asm.sta_z(ZP_MUL_B);
    asm.jsr("mul_s8_s8");
    asm.lda_z(ZP_MUL_LO);
    asm.clc();
    asm.adc_i(64);
    asm.sta_z(ZP_MUL_LO);
    asm.lda_z(ZP_MUL_HI);
    asm.adc_i(0);
    asm.sta_z(ZP_MUL_HI);
    asm.asl_z(ZP_MUL_LO);
    asm.lda_z(ZP_MUL_HI);
    asm.rol_a();
    asm.sta_z(ZP_TMP0); // dy

    asm.clc();
    asm.adc_z(ZP_3D_CAM_Y);
    asm.sta_z(ZP_TMP1);
    asm.lda_z(ZP_TMP0);
    asm.beq("rc_step_done");
    asm.bmi("rc_chk_y_neg");
    asm.lda_z(ZP_TMP1);
    asm.clc();
    asm.adc_i(2);
    asm.jmp("rc_chk_y_cell");
    asm.label("rc_chk_y_neg");
    asm.lda_z(ZP_TMP1);
    asm.sec();
    asm.sbc_i(2);
    asm.label("rc_chk_y_cell");
    asm.and_i(0xF0);
    asm.sta_z(ZP_TMP2);
    asm.lda_z(ZP_3D_CAM_X);
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.ora_z(ZP_TMP2);
    asm.tax();
    asm.lda_ax(MAP_ADDR);
    asm.bne("rc_step_done");
    asm.lda_z(ZP_TMP1);
    asm.sta_z(ZP_3D_CAM_Y);
    asm.lda_i(1);
    asm.sta_z(ZP_HUD_DIRTY);
    asm.label("rc_step_done");
    asm.rts();
}

fn emit_bank7_kernel(asm: &mut Asm6502) {
    asm.switch_bank(7, 0xE000);

    // Palettes ($3F00..=$3F1F)
    asm.label("palette_data");
    asm.emit(&[
        // BG 0: 3D Viewport (deep space black, far cobalt, mid electric cyan, near phosphor white)
        0x0F, 0x11, 0x2C, 0x30, // BG 1: Title & gold accents
        0x0F, 0x00, 0x27, 0x37, // BG 2: Cockpit bezel frame
        0x0F, 0x0C, 0x1C, 0x2C, // BG 3: HUD telemetry / white text
        0x0F, 0x01, 0x21, 0x30, // SPR 0: Reticle & beacons
        0x0F, 0x16, 0x26, 0x30, // SPR 1: Menu cursor & gold highlights
        0x0F, 0x17, 0x27, 0x37, // SPR 2: Radar player dot
        0x0F, 0x1A, 0x2A, 0x30, // SPR 3: Laser flare / boost spark
        0x0F, 0x1C, 0x2C, 0x30,
    ]);

    // Fixed HUD text strings
    let emit_str = |asm: &mut Asm6502, lbl: &str, s: &str| {
        asm.label(lbl);
        let bytes = encode_hud_text(s);
        asm.emit(&[bytes.len() as u8]);
        asm.emit(&bytes);
    };
    emit_str(asm, "str_oxide3d", "OXIDE 3D");
    emit_str(asm, "str_m_vf", "VECTOR FLIGHT");
    emit_str(asm, "str_m_rc", "RAYCAST CORRIDOR");
    emit_str(asm, "str_m_pl", "POLYHEDRON LAB");
    emit_str(asm, "str_t_hint", "UP/DN  START:PLAY");
    emit_str(asm, "str_vf_hdr", "SC:0000  HI:0000  HT:00");
    emit_str(asm, "str_vf_ctl", "DPAD:AIM A:FIRE B:BST");
    emit_str(asm, "str_sel_title", "SELECT:TITLE");
    emit_str(asm, "str_rc_hdr", "X:00 Y:00 ANG:00 DTH:1");
    emit_str(asm, "str_rc_ctl", "L/R:TURN U/D:MOVE");
    emit_str(asm, "str_rc_ctl2", "A:DITHER B:SPR SEL:MENU");
    emit_str(asm, "str_pl_hdr", "MESH:COBRA MK  AUTO:ON ");
    emit_str(asm, "str_pl_ctl", "DPAD:ROT A:MESH B:AUTO");
    emit_str(asm, "str_pl_ctl2", "STA:RST  SEL:TITLE");
    emit_str(asm, "str_hi_lbl", "HI:");

    // Mesh name strings in Bank 7 for fast HUD update inside NMI Flip
    asm.label("hud_mesh_names");
    for mesh in &MESHES {
        asm.emit(&encode_hud_text(mesh.name));
    }

    // Helper: set MMC3 R6 (safe shadow update before hardware write)
    asm.label("set_r6");
    asm.sta_z(ZP_SHADOW_R6);
    asm.lda_i(0x86); // chr_inversion=1 | R6
    asm.sta_z(ZP_MMC3_BANK_SEL);
    asm.sta_a(0x8000);
    asm.lda_z(ZP_SHADOW_R6);
    asm.sta_a(0x8001);
    asm.rts();

    // Helper: set MMC3 R7
    asm.label("set_r7");
    asm.sta_z(ZP_SHADOW_R7);
    asm.lda_i(0x87); // chr_inversion=1 | R7
    asm.sta_z(ZP_MMC3_BANK_SEL);
    asm.sta_a(0x8000);
    asm.lda_z(ZP_SHADOW_R7);
    asm.sta_a(0x8001);
    asm.rts();

    // Helper: map viewport CHR-RAM buffer A (0 -> banks 2,3,4; 1 -> banks 5,6,7)
    asm.label("map_chr_buf");
    asm.beq("mcb_buf0");
    asm.lda_i(0x83);
    asm.sta_a(0x8000);
    asm.lda_i(5);
    asm.sta_a(0x8001);
    asm.lda_i(0x84);
    asm.sta_a(0x8000);
    asm.lda_i(6);
    asm.sta_a(0x8001);
    asm.lda_i(0x85);
    asm.sta_a(0x8000);
    asm.lda_i(7);
    asm.sta_a(0x8001);
    asm.rts();
    asm.label("mcb_buf0");
    asm.lda_i(0x83);
    asm.sta_a(0x8000);
    asm.lda_i(2);
    asm.sta_a(0x8001);
    asm.lda_i(0x84);
    asm.sta_a(0x8000);
    asm.lda_i(3);
    asm.sta_a(0x8001);
    asm.lda_i(0x85);
    asm.sta_a(0x8000);
    asm.lda_i(4);
    asm.sta_a(0x8001);
    asm.rts();

    // Trigger SFX type in A (1=blip, 2=laser, 3=explosion, 4=ping)
    asm.label("trigger_sfx");
    asm.sta_z(ZP_SFX_TYPE);
    asm.inc_z(ZP_3D_SFX_COUNT);
    asm.cmp_i(2);
    asm.beq("sfx_laser");
    asm.cmp_i(3);
    asm.beq("sfx_boom");
    asm.cmp_i(4);
    asm.beq("sfx_ping");
    // Blip
    asm.lda_i(6);
    asm.sta_z(ZP_SFX_TIMER);
    asm.lda_i(0x9C); // duty 50%, env const, vol 12
    asm.sta_a(0x4000);
    asm.lda_i(0x00);
    asm.sta_a(0x4001);
    asm.lda_i(0xA0);
    asm.sta_a(0x4002);
    asm.lda_i(0x08);
    asm.sta_a(0x4003);
    asm.rts();
    asm.label("sfx_laser");
    asm.lda_i(10);
    asm.sta_z(ZP_SFX_TIMER);
    asm.lda_i(0x5E); // duty 25%, vol 14
    asm.sta_a(0x4000);
    asm.lda_i(0x8B); // sweep down fast
    asm.sta_a(0x4001);
    asm.lda_i(0x50);
    asm.sta_a(0x4002);
    asm.lda_i(0x18);
    asm.sta_a(0x4003);
    asm.rts();
    asm.label("sfx_boom");
    asm.lda_i(14);
    asm.sta_z(ZP_SFX_TIMER);
    asm.lda_i(0x3F); // noise const vol 15
    asm.sta_a(0x400C);
    asm.lda_i(0x0A);
    asm.sta_a(0x400E);
    asm.lda_i(0x28);
    asm.sta_a(0x400F);
    asm.rts();
    asm.label("sfx_ping");
    asm.lda_i(8);
    asm.sta_z(ZP_SFX_TIMER);
    asm.lda_i(0x9A);
    asm.sta_a(0x4004);
    asm.lda_i(0x00);
    asm.sta_a(0x4005);
    asm.lda_i(0x60);
    asm.sta_a(0x4006);
    asm.lda_i(0x10);
    asm.sta_a(0x4007);
    asm.rts();

    // Per-NMI APU envelope fade
    asm.label("tick_sfx");
    asm.lda_z(ZP_SFX_TIMER);
    asm.beq("ts_done");
    asm.dec_z(ZP_SFX_TIMER);
    asm.bne("ts_done");
    asm.lda_i(0x30); // silent const vol 0
    asm.sta_a(0x4000);
    asm.sta_a(0x4004);
    asm.sta_a(0x400C);
    asm.sta_z(ZP_SFX_TYPE);
    asm.label("ts_done");
    asm.rts();

    // SRAM "OX3D" validate / load on cold boot
    asm.label("init_sram");
    asm.lda_a(SRAM_SIG0);
    asm.cmp_i(b'O');
    asm.bne("sram_reset");
    asm.lda_a(SRAM_SIG1);
    asm.cmp_i(b'X');
    asm.bne("sram_reset");
    asm.lda_a(SRAM_SIG2);
    asm.cmp_i(b'3');
    asm.bne("sram_reset");
    asm.lda_a(SRAM_SIG3);
    asm.cmp_i(b'D');
    asm.bne("sram_reset");
    // Verify checksum: hi_lo ^ hi_hi ^ 0x3D
    asm.lda_a(SRAM_HI_LO);
    asm.eor_a(SRAM_HI_HI);
    asm.eor_i(0x3D);
    asm.cmp_a(SRAM_CSUM);
    asm.bne("sram_reset");
    // Valid SRAM: load high score (clamped to 9999 / 0x270F) and increment boot count
    asm.lda_a(SRAM_HI_LO);
    asm.sta_z(ZP_3D_HIGH_SCORE_LO);
    asm.lda_a(SRAM_HI_HI);
    asm.sta_z(ZP_HIGH_SCORE_HI);
    asm.cmp_i(0x27);
    asm.bcc("sram_hi_ok");
    asm.bne("sram_hi_cap");
    asm.lda_z(ZP_3D_HIGH_SCORE_LO);
    asm.cmp_i(0x10);
    asm.bcc("sram_hi_ok");
    asm.label("sram_hi_cap");
    asm.lda_i(0x0F);
    asm.sta_z(ZP_3D_HIGH_SCORE_LO);
    asm.sta_a(SRAM_HI_LO);
    asm.lda_i(0x27);
    asm.sta_z(ZP_HIGH_SCORE_HI);
    asm.sta_a(SRAM_HI_HI);
    asm.lda_i(0x0F ^ 0x27 ^ 0x3D);
    asm.sta_a(SRAM_CSUM);
    asm.label("sram_hi_ok");
    asm.inc_a(SRAM_BOOTS);
    asm.rts();

    asm.label("sram_reset");
    asm.lda_i(b'O');
    asm.sta_a(SRAM_SIG0);
    asm.lda_i(b'X');
    asm.sta_a(SRAM_SIG1);
    asm.lda_i(b'3');
    asm.sta_a(SRAM_SIG2);
    asm.lda_i(b'D');
    asm.sta_a(SRAM_SIG3);
    asm.lda_i(0);
    asm.sta_a(SRAM_HI_LO);
    asm.sta_a(SRAM_HI_HI);
    asm.sta_z(ZP_3D_HIGH_SCORE_LO);
    asm.sta_z(ZP_HIGH_SCORE_HI);
    asm.lda_i(1);
    asm.sta_a(SRAM_BOOTS);
    asm.lda_i(0x3D);
    asm.sta_a(SRAM_CSUM);
    asm.rts();

    // Update high score (capped at 9999 / 0x270F) & write checksummed SRAM
    asm.label("update_high_score");
    asm.lda_z(ZP_3D_SCORE_HI);
    asm.cmp_z(ZP_HIGH_SCORE_HI);
    asm.bcc("uhs_done");
    asm.bne("uhs_save");
    asm.lda_z(ZP_3D_SCORE_LO);
    asm.cmp_z(ZP_3D_HIGH_SCORE_LO);
    asm.bcc("uhs_done");
    asm.beq("uhs_done");
    asm.label("uhs_save");
    asm.lda_z(ZP_3D_SCORE_LO);
    asm.sta_z(ZP_3D_HIGH_SCORE_LO);
    asm.lda_z(ZP_3D_SCORE_HI);
    asm.sta_z(ZP_HIGH_SCORE_HI);
    asm.cmp_i(0x27);
    asm.bcc("uhs_cap_ok");
    asm.bne("uhs_cap");
    asm.lda_z(ZP_3D_HIGH_SCORE_LO);
    asm.cmp_i(0x10);
    asm.bcc("uhs_cap_ok");
    asm.label("uhs_cap");
    asm.lda_i(0x0F);
    asm.sta_z(ZP_3D_HIGH_SCORE_LO);
    asm.lda_i(0x27);
    asm.sta_z(ZP_HIGH_SCORE_HI);
    asm.label("uhs_cap_ok");
    asm.lda_z(ZP_3D_HIGH_SCORE_LO);
    asm.sta_a(SRAM_HI_LO);
    asm.lda_z(ZP_HIGH_SCORE_HI);
    asm.sta_a(SRAM_HI_HI);
    asm.lda_i(b'O');
    asm.sta_a(SRAM_SIG0);
    asm.lda_i(b'X');
    asm.sta_a(SRAM_SIG1);
    asm.lda_i(b'3');
    asm.sta_a(SRAM_SIG2);
    asm.lda_i(b'D');
    asm.sta_a(SRAM_SIG3);
    asm.lda_a(SRAM_HI_LO);
    asm.eor_a(SRAM_HI_HI);
    asm.eor_i(0x3D);
    asm.sta_a(SRAM_CSUM);
    asm.label("uhs_done");
    asm.rts();

    // Convert byte A (clamped to 99) into 2 decimal tiles in ZP_DIG_T, ZP_DIG_O
    asm.label("byte_to_2dec");
    asm.cmp_i(100);
    asm.bcc("b2d_ok");
    asm.lda_i(99);
    asm.label("b2d_ok");
    asm.ldx_i(TILE_0);
    asm.stx_z(ZP_DIG_T);
    asm.label("b2d_10");
    asm.cmp_i(10);
    asm.bcc("b2d_1");
    asm.sec();
    asm.sbc_i(10);
    asm.inc_z(ZP_DIG_T);
    asm.jmp("b2d_10");
    asm.label("b2d_1");
    asm.clc();
    asm.adc_i(TILE_0);
    asm.sta_z(ZP_DIG_O);
    asm.rts();

    // Convert u16 (ZP_TMP0=lo, ZP_TMP1=hi, clamped to 9999) into 4 decimal tiles
    // at ZP_DIG_TH, ZP_DIG_H, ZP_DIG_T, ZP_DIG_O (called strictly outside VBlank)
    asm.label("u16_to_4dig");
    asm.lda_z(ZP_TMP1);
    asm.cmp_i(0x27);
    asm.bcc("u16_ok");
    asm.bne("u16_cap");
    asm.lda_z(ZP_TMP0);
    asm.cmp_i(0x10);
    asm.bcc("u16_ok");
    asm.label("u16_cap");
    asm.lda_i(0x0F);
    asm.sta_z(ZP_TMP0);
    asm.lda_i(0x27);
    asm.sta_z(ZP_TMP1);
    asm.label("u16_ok");
    asm.lda_i(TILE_0);
    asm.sta_z(ZP_DIG_TH);
    asm.sta_z(ZP_DIG_H);
    asm.sta_z(ZP_DIG_T);
    asm.label("w16_1000");
    asm.lda_z(ZP_TMP1);
    asm.cmp_i(0x03);
    asm.bcc("w16_100");
    asm.bne("w16_sub1000");
    asm.lda_z(ZP_TMP0);
    asm.cmp_i(0xE8);
    asm.bcc("w16_100");
    asm.label("w16_sub1000");
    asm.lda_z(ZP_TMP0);
    asm.sec();
    asm.sbc_i(0xE8);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_TMP1);
    asm.sbc_i(0x03);
    asm.sta_z(ZP_TMP1);
    asm.inc_z(ZP_DIG_TH);
    asm.jmp("w16_1000");
    asm.label("w16_100");
    asm.lda_z(ZP_TMP1);
    asm.bne("w16_sub100");
    asm.lda_z(ZP_TMP0);
    asm.cmp_i(100);
    asm.bcc("w16_10");
    asm.label("w16_sub100");
    asm.lda_z(ZP_TMP0);
    asm.sec();
    asm.sbc_i(100);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_TMP1);
    asm.sbc_i(0);
    asm.sta_z(ZP_TMP1);
    asm.inc_z(ZP_DIG_H);
    asm.jmp("w16_100");
    asm.label("w16_10");
    asm.lda_z(ZP_TMP0);
    asm.cmp_i(10);
    asm.bcc("w16_out");
    asm.sec();
    asm.sbc_i(10);
    asm.sta_z(ZP_TMP0);
    asm.inc_z(ZP_DIG_T);
    asm.jmp("w16_10");
    asm.label("w16_out");
    asm.lda_z(ZP_TMP0);
    asm.clc();
    asm.adc_i(TILE_0);
    asm.sta_z(ZP_DIG_O);
    asm.rts();

    // Precompute decimal tile buffers in PRG-RAM ($6050..=$6059) outside VBlank
    asm.label("precompute_hud_digits");
    asm.lda_z(ZP_3D_SCORE_LO);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_3D_SCORE_HI);
    asm.sta_z(ZP_TMP1);
    asm.jsr("u16_to_4dig");
    asm.lda_z(ZP_DIG_TH);
    asm.sta_a(HUD_SC_DIG);
    asm.lda_z(ZP_DIG_H);
    asm.sta_a(HUD_SC_DIG + 1);
    asm.lda_z(ZP_DIG_T);
    asm.sta_a(HUD_SC_DIG + 2);
    asm.lda_z(ZP_DIG_O);
    asm.sta_a(HUD_SC_DIG + 3);

    asm.lda_z(ZP_3D_HIGH_SCORE_LO);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_HIGH_SCORE_HI);
    asm.sta_z(ZP_TMP1);
    asm.jsr("u16_to_4dig");
    asm.lda_z(ZP_DIG_TH);
    asm.sta_a(HUD_HI_DIG);
    asm.lda_z(ZP_DIG_H);
    asm.sta_a(HUD_HI_DIG + 1);
    asm.lda_z(ZP_DIG_T);
    asm.sta_a(HUD_HI_DIG + 2);
    asm.lda_z(ZP_DIG_O);
    asm.sta_a(HUD_HI_DIG + 3);

    asm.lda_z(ZP_3D_HIT_COUNT);
    asm.jsr("byte_to_2dec");
    asm.lda_z(ZP_DIG_T);
    asm.sta_a(HUD_HT_DIG);
    asm.lda_z(ZP_DIG_O);
    asm.sta_a(HUD_HT_DIG + 1);
    asm.rts();

    // Write 2 hex digits of A to current PPUADDR
    asm.label("write_hex_byte");
    asm.pha();
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.jsr("whb_nib");
    asm.pla();
    asm.and_i(0x0F);
    asm.label("whb_nib");
    asm.cmp_i(10);
    asm.bcc("whb_dig");
    asm.sec();
    asm.sbc_i(10);
    asm.clc();
    asm.adc_i(TILE_A);
    asm.sta_a(0x2007);
    asm.rts();
    asm.label("whb_dig");
    asm.clc();
    asm.adc_i(TILE_0);
    asm.sta_a(0x2007);
    asm.rts();

    // Write length-prefixed string at (ZP_PTR_LO, ZP_PTR_HI) to PPUADDR = (X=hi, Y=lo)
    asm.label("write_nt_str");
    asm.lda_a(0x2002);
    asm.stx_a(0x2006);
    asm.sty_a(0x2006);
    asm.ldy_i(0);
    asm.lda_iy(ZP_PTR_LO);
    asm.sta_z(ZP_TMP0);
    asm.beq("wns_done");
    asm.iny();
    asm.label("wns_loop");
    asm.lda_iy(ZP_PTR_LO);
    asm.sta_a(0x2007);
    asm.iny();
    asm.dec_z(ZP_TMP0);
    asm.bne("wns_loop");
    asm.label("wns_done");
    asm.rts();

    // Update dynamic HUD digits/labels outside viewport (gated on ZP_HUD_DIRTY != 0).
    // Decimal tiles are precomputed in the main loop so VBlank only blasts cached bytes.
    asm.label("update_hud_vblank");
    asm.lda_z(ZP_HUD_DIRTY);
    asm.bne("uh_active");
    asm.rts();
    asm.label("uh_active");
    asm.lda_z(ZP_3D_MODE);
    asm.cmp_i(MODE_VECTOR_FLIGHT);
    asm.beq("uh_vf");
    asm.cmp_i(MODE_RAYCAST_CORRIDOR);
    asm.bne("uh_not_rc");
    asm.jmp("uh_rc");
    asm.label("uh_not_rc");
    asm.cmp_i(MODE_POLYHEDRON_LAB);
    asm.bne("uh_not_pl");
    asm.jmp("uh_pl");
    asm.label("uh_not_pl");
    // Title: update HI score at row 4, col 15 ($208F)
    asm.lda_a(0x2002);
    asm.lda_i(0x20);
    asm.sta_a(0x2006);
    asm.lda_i(0x8F);
    asm.sta_a(0x2006);
    for i in 0..4u16 {
        asm.lda_a(HUD_HI_DIG + i);
        asm.sta_a(0x2007);
    }
    asm.rts();

    asm.label("uh_vf");
    // Row 4 col 4: "SC:0000  HI:0000  HT:00" -> digits at col 7 ($2087), 16 ($2090), 25 ($2099)
    asm.lda_a(0x2002);
    asm.lda_i(0x20);
    asm.sta_a(0x2006);
    asm.lda_i(0x87);
    asm.sta_a(0x2006);
    for i in 0..4u16 {
        asm.lda_a(HUD_SC_DIG + i);
        asm.sta_a(0x2007);
    }
    asm.lda_a(0x2002);
    asm.lda_i(0x20);
    asm.sta_a(0x2006);
    asm.lda_i(0x90);
    asm.sta_a(0x2006);
    for i in 0..4u16 {
        asm.lda_a(HUD_HI_DIG + i);
        asm.sta_a(0x2007);
    }
    asm.lda_a(0x2002);
    asm.lda_i(0x20);
    asm.sta_a(0x2006);
    asm.lda_i(0x99);
    asm.sta_a(0x2006);
    asm.lda_a(HUD_HT_DIG);
    asm.sta_a(0x2007);
    asm.lda_a(HUD_HT_DIG + 1);
    asm.sta_a(0x2007);
    asm.rts();

    asm.label("uh_rc");
    // Row 4 col 5: "X:00 Y:00 ANG:00 DTH:1" -> X=$2087, Y=$208C, ANG=$2093, DTH=$209A
    asm.lda_a(0x2002);
    asm.lda_i(0x20);
    asm.sta_a(0x2006);
    asm.lda_i(0x87);
    asm.sta_a(0x2006);
    asm.lda_z(ZP_3D_CAM_X);
    asm.jsr("write_hex_byte");
    asm.lda_a(0x2002);
    asm.lda_i(0x20);
    asm.sta_a(0x2006);
    asm.lda_i(0x8C);
    asm.sta_a(0x2006);
    asm.lda_z(ZP_3D_CAM_Y);
    asm.jsr("write_hex_byte");
    asm.lda_a(0x2002);
    asm.lda_i(0x20);
    asm.sta_a(0x2006);
    asm.lda_i(0x93);
    asm.sta_a(0x2006);
    asm.lda_z(ZP_3D_ANGLE_Y);
    asm.jsr("write_hex_byte");
    asm.lda_a(0x2002);
    asm.lda_i(0x20);
    asm.sta_a(0x2006);
    asm.lda_i(0x9A);
    asm.sta_a(0x2006);
    asm.lda_z(ZP_DITHER_MODE);
    asm.clc();
    asm.adc_i(TILE_0);
    asm.sta_a(0x2007);
    asm.rts();

    asm.label("uh_pl");
    // Row 4 col 4: "MESH:XXXXXXXX  AUTO:XX " -> name at $2089, auto at $2098
    asm.lda_a(0x2002);
    asm.lda_i(0x20);
    asm.sta_a(0x2006);
    asm.lda_i(0x89);
    asm.sta_a(0x2006);
    asm.lda_z(ZP_3D_MESH_INDEX);
    asm.and_i(0x03);
    asm.asl_a();
    asm.asl_a();
    asm.asl_a();
    asm.tax();
    asm.ldy_i(8);
    asm.label("uh_pl_nm");
    asm.lda_ax_lbl("hud_mesh_names");
    asm.sta_a(0x2007);
    asm.inx();
    asm.dey();
    asm.bne("uh_pl_nm");
    asm.lda_a(0x2002);
    asm.lda_i(0x20);
    asm.sta_a(0x2006);
    asm.lda_i(0x98);
    asm.sta_a(0x2006);
    asm.lda_z(ZP_3D_AUTO_TUMBLE);
    asm.beq("uh_pl_off");
    asm.lda_i(TILE_A + 14); // O
    asm.sta_a(0x2007);
    asm.lda_i(TILE_A + 13); // N
    asm.sta_a(0x2007);
    asm.lda_i(TILE_BLANK);
    asm.sta_a(0x2007);
    asm.rts();
    asm.label("uh_pl_off");
    asm.lda_i(TILE_A + 14); // O
    asm.sta_a(0x2007);
    asm.lda_i(TILE_A + 5); // F
    asm.sta_a(0x2007);
    asm.sta_a(0x2007);
    asm.rts();

    // Update OAM shadow buffer ($0200..=$02FF) for current mode
    asm.label("update_oam");
    // Hide all 64 sprites (Y = $FE)
    asm.ldx_i(0);
    asm.lda_i(0xFE);
    asm.label("uo_clr");
    asm.sta_ax(OAM_BUF);
    asm.inx();
    asm.inx();
    asm.inx();
    asm.inx();
    asm.bne("uo_clr");

    asm.lda_z(ZP_3D_MODE);
    asm.cmp_i(MODE_TITLE);
    asm.beq("uo_title");
    asm.cmp_i(MODE_VECTOR_FLIGHT);
    asm.beq("uo_vf");
    asm.cmp_i(MODE_RAYCAST_CORRIDOR);
    asm.bne("uo_done");
    asm.jmp("uo_rc");
    asm.label("uo_done");
    asm.rts();

    asm.label("uo_title");
    // Sprite 0: animated cursor arrow at rows 21..23 (Y = 167 + cursor * 8, X = 60)
    asm.lda_z(ZP_3D_CURSOR);
    asm.asl_a();
    asm.asl_a();
    asm.asl_a();
    asm.clc();
    asm.adc_i(167);
    asm.sta_a(OAM_BUF);
    asm.lda_i(SPR_CURSOR);
    asm.sta_a(OAM_BUF + 1);
    asm.lda_i(1); // SPR palette 1 (amber/gold)
    asm.sta_a(OAM_BUF + 2);
    asm.lda_z(ZP_3D_FRAME_LO);
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.and_i(1);
    asm.clc();
    asm.adc_i(60);
    asm.sta_a(OAM_BUF + 3);
    asm.rts();

    asm.label("uo_vf");
    // Viewport origin on screen: (64, 55) accounting for NES OAM Y+1 offset
    asm.lda_z(ZP_RETICLE_X);
    asm.clc();
    asm.adc_i(64);
    asm.sta_z(ZP_TMP0);
    asm.lda_z(ZP_RETICLE_Y);
    asm.clc();
    asm.adc_i(55);
    asm.sta_z(ZP_TMP1);

    // 4 corner brackets ($41) with H/V flips around reticle
    // TL
    asm.lda_z(ZP_TMP1);
    asm.sec();
    asm.sbc_i(10);
    asm.sta_a(OAM_BUF);
    asm.lda_i(SPR_RETICLE_CORNER);
    asm.sta_a(OAM_BUF + 1);
    asm.lda_i(0x00);
    asm.sta_a(OAM_BUF + 2);
    asm.lda_z(ZP_TMP0);
    asm.sec();
    asm.sbc_i(10);
    asm.sta_a(OAM_BUF + 3);
    // TR (H flip)
    asm.lda_z(ZP_TMP1);
    asm.sec();
    asm.sbc_i(10);
    asm.sta_a(OAM_BUF + 4);
    asm.lda_i(SPR_RETICLE_CORNER);
    asm.sta_a(OAM_BUF + 5);
    asm.lda_i(0x40);
    asm.sta_a(OAM_BUF + 6);
    asm.lda_z(ZP_TMP0);
    asm.clc();
    asm.adc_i(2);
    asm.sta_a(OAM_BUF + 7);
    // BL (V flip)
    asm.lda_z(ZP_TMP1);
    asm.clc();
    asm.adc_i(2);
    asm.sta_a(OAM_BUF + 8);
    asm.lda_i(SPR_RETICLE_CORNER);
    asm.sta_a(OAM_BUF + 9);
    asm.lda_i(0x80);
    asm.sta_a(OAM_BUF + 10);
    asm.lda_z(ZP_TMP0);
    asm.sec();
    asm.sbc_i(10);
    asm.sta_a(OAM_BUF + 11);
    // BR (HV flip)
    asm.lda_z(ZP_TMP1);
    asm.clc();
    asm.adc_i(2);
    asm.sta_a(OAM_BUF + 12);
    asm.lda_i(SPR_RETICLE_CORNER);
    asm.sta_a(OAM_BUF + 13);
    asm.lda_i(0xC0);
    asm.sta_a(OAM_BUF + 14);
    asm.lda_z(ZP_TMP0);
    asm.clc();
    asm.adc_i(2);
    asm.sta_a(OAM_BUF + 15);
    // Center dot ($42)
    asm.lda_z(ZP_TMP1);
    asm.sec();
    asm.sbc_i(4);
    asm.sta_a(OAM_BUF + 16);
    asm.lda_i(SPR_RETICLE_DOT);
    asm.sta_a(OAM_BUF + 17);
    asm.lda_i(0x00);
    asm.sta_a(OAM_BUF + 18);
    asm.lda_z(ZP_TMP0);
    asm.sec();
    asm.sbc_i(4);
    asm.sta_a(OAM_BUF + 19);

    // Hit burst sprite when ZP_HIT_TIMER > 0
    asm.lda_z(ZP_HIT_TIMER);
    asm.beq("uo_vf_boost");
    asm.lda_z(ZP_BURST_Y);
    asm.clc();
    asm.adc_i(51);
    asm.sta_a(OAM_BUF + 20);
    asm.lda_i(SPR_HIT_BURST);
    asm.sta_a(OAM_BUF + 21);
    asm.lda_i(0x03);
    asm.sta_a(OAM_BUF + 22);
    asm.lda_z(ZP_BURST_X);
    asm.clc();
    asm.adc_i(60);
    asm.sta_a(OAM_BUF + 23);

    asm.label("uo_vf_boost");
    // Boost chevrons + laser muzzle flares
    asm.lda_z(ZP_BOOST_ACTIVE);
    asm.beq("uo_vf_muz");
    asm.lda_i(144);
    asm.sta_a(OAM_BUF + 24);
    asm.lda_i(SPR_BOOST_CHEV);
    asm.sta_a(OAM_BUF + 25);
    asm.lda_i(0x03);
    asm.sta_a(OAM_BUF + 26);
    asm.lda_i(124);
    asm.sta_a(OAM_BUF + 27);
    asm.label("uo_vf_muz");
    asm.lda_z(ZP_LASER_TIMER);
    asm.beq("uo_vf_end");
    asm.lda_i(143);
    asm.sta_a(OAM_BUF + 28);
    asm.lda_i(SPR_MUZZLE);
    asm.sta_a(OAM_BUF + 29);
    asm.lda_i(0x03);
    asm.sta_a(OAM_BUF + 30);
    asm.lda_i(64);
    asm.sta_a(OAM_BUF + 31);
    asm.lda_i(143);
    asm.sta_a(OAM_BUF + 32);
    asm.lda_i(SPR_MUZZLE);
    asm.sta_a(OAM_BUF + 33);
    asm.lda_i(0x03);
    asm.sta_a(OAM_BUF + 34);
    asm.lda_i(184);
    asm.sta_a(OAM_BUF + 35);
    asm.label("uo_vf_end");
    asm.rts();

    asm.label("uo_rc");
    // Crisp closed OAM radar minimap frame in top-right bezel area (X=204..243, Y=63..102)
    // 4 frame corners (TL, TR, BL, BR)
    let mut oam_slot = 0u16;
    for &(y, x, tile, attr) in &[
        (63u8, 204u8, SPR_RADAR_CORNER, 0x03u8),
        (63, 236, SPR_RADAR_CORNER, 0x43),
        (95, 204, SPR_RADAR_CORNER, 0x83),
        (95, 236, SPR_RADAR_CORNER, 0xC3),
        // Top & bottom horizontal edges spanning x=209..238 with zero gap
        (63, 209, SPR_RADAR_H, 0x03),
        (63, 217, SPR_RADAR_H, 0x03),
        (63, 225, SPR_RADAR_H, 0x03),
        (63, 231, SPR_RADAR_H, 0x03),
        (102, 209, SPR_RADAR_H, 0x03),
        (102, 217, SPR_RADAR_H, 0x03),
        (102, 225, SPR_RADAR_H, 0x03),
        (102, 231, SPR_RADAR_H, 0x03),
        // Left & right vertical edges spanning y=68..97 with zero gap
        (68, 204, SPR_RADAR_V, 0x03),
        (76, 204, SPR_RADAR_V, 0x03),
        (84, 204, SPR_RADAR_V, 0x03),
        (90, 204, SPR_RADAR_V, 0x03),
        (68, 236, SPR_RADAR_V, 0x43),
        (76, 236, SPR_RADAR_V, 0x43),
        (84, 236, SPR_RADAR_V, 0x43),
        (90, 236, SPR_RADAR_V, 0x43),
    ] {
        let base = OAM_BUF + oam_slot * 4;
        asm.lda_i(y);
        asm.sta_a(base);
        asm.lda_i(tile);
        asm.sta_a(base + 1);
        asm.lda_i(attr);
        asm.sta_a(base + 2);
        asm.lda_i(x);
        asm.sta_a(base + 3);
        oam_slot += 1;
    }
    // Player dot mapped from 4.4 cam_x/y (0..255 >> 3 = 0..31)
    let p_base = OAM_BUF + oam_slot * 4;
    asm.lda_z(ZP_3D_CAM_Y);
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.clc();
    asm.adc_i(65);
    asm.sta_a(p_base);
    asm.lda_i(SPR_RADAR_PLAYER);
    asm.sta_a(p_base + 1);
    asm.lda_i(2); // emerald
    asm.sta_a(p_base + 2);
    asm.lda_z(ZP_3D_CAM_X);
    asm.lsr_a();
    asm.lsr_a();
    asm.lsr_a();
    asm.clc();
    asm.adc_i(206);
    asm.sta_a(p_base + 3);
    // Fixed room beacon dot at (10.5, 10.5)
    let b_base = p_base + 4;
    asm.lda_i(65 + 21);
    asm.sta_a(b_base);
    asm.lda_i(SPR_RADAR_BEACON);
    asm.sta_a(b_base + 1);
    asm.lda_i(0); // coral/red
    asm.sta_a(b_base + 2);
    asm.lda_i(206 + 21);
    asm.sta_a(b_base + 3);
    asm.rts();

    // Clear shadow framebuffer ($6400..=$6FFF) and all dirty flags ($6010..=$604F)
    asm.label("clear_all_buffers");
    asm.lda_i(0);
    asm.ldx_i(0);
    asm.label("cab_dirty");
    asm.sta_ax(SHADOW_DIRTY);
    asm.inx();
    asm.cpx_i(0x40);
    asm.bne("cab_dirty");

    asm.lda_i(0x64);
    asm.sta_z(ZP_PTR_HI);
    asm.lda_i(0x00);
    asm.sta_z(ZP_PTR_LO);
    asm.ldx_i(12); // 12 pages = 3,072 bytes
    asm.ldy_i(0);
    asm.label("cab_fb");
    asm.sta_iy(ZP_PTR_LO);
    asm.iny();
    asm.bne("cab_fb");
    asm.inc_z(ZP_PTR_HI);
    asm.dex();
    asm.bne("cab_fb");
    asm.rts();

    // Clear 3 KB of currently mapped CHR-RAM viewport ($0400..=$0FFF) with rendering off
    asm.label("clear_mapped_chr_buf");
    asm.lda_a(0x2002);
    asm.lda_i(0x04);
    asm.sta_a(0x2006);
    asm.lda_i(0x00);
    asm.sta_a(0x2006);
    asm.ldx_i(12);
    asm.ldy_i(0);
    asm.label("cmcb_loop");
    asm.sta_a(0x2007);
    asm.iny();
    asm.bne("cmcb_loop");
    asm.dex();
    asm.bne("cmcb_loop");
    asm.rts();

    // Enter mode A: blank PPU, draw static bezel + nametable + attributes, reset state, enable PPU
    asm.label("enter_mode");
    asm.sta_z(ZP_3D_MODE);
    asm.lda_i(0);
    asm.sta_z(ZP_3D_BLIT_PENDING);
    asm.sta_z(ZP_MODE_CHANGE);
    asm.sta_z(ZP_BLIT_CHUNK);
    asm.sta_z(ZP_3D_FRONT_BUF);
    asm.sta_z(ZP_LATCHED_PRESSED);
    asm.sta_a(0x2000); // disable NMI during VRAM rebuild
    asm.sta_a(0x2001); // blank screen

    // Clear both CHR-RAM viewport buffers so no pixels leak across modes
    asm.lda_i(0);
    asm.jsr("map_chr_buf");
    asm.jsr("clear_mapped_chr_buf");
    asm.lda_i(1);
    asm.jsr("map_chr_buf");
    asm.jsr("clear_mapped_chr_buf");
    asm.lda_i(0);
    asm.jsr("map_chr_buf");
    asm.jsr("clear_all_buffers");

    // Clear Nametable 0 ($2000..=$23BF) to blank + subtle starfield on outer edges
    asm.lda_a(0x2002);
    asm.lda_i(0x20);
    asm.sta_a(0x2006);
    asm.lda_i(0x00);
    asm.sta_a(0x2006);
    asm.ldx_i(4);
    asm.ldy_i(0);
    asm.label("em_clr_nt");
    asm.sta_a(0x2007);
    asm.iny();
    asm.bne("em_clr_nt");
    asm.dex();
    asm.bne("em_clr_nt");

    // Sprinkle subtle outer stars in cols 1..5 and 26..30
    for &(row, col, tile) in &[
        (3u16, 2u16, TILE_STAR_A),
        (5, 28, TILE_STAR_B),
        (9, 3, TILE_STAR_B),
        (12, 27, TILE_STAR_A),
        (15, 2, TILE_STAR_A),
        (17, 29, TILE_STAR_B),
        (22, 3, TILE_STAR_A),
        (24, 28, TILE_STAR_B),
        (8, 29, TILE_STAR_A),
        (18, 4, TILE_STAR_B),
    ] {
        let addr = 0x2000 + row * 32 + col;
        asm.lda_a(0x2002);
        asm.lda_i((addr >> 8) as u8);
        asm.sta_a(0x2006);
        asm.lda_i((addr & 0xFF) as u8);
        asm.sta_a(0x2006);
        asm.lda_i(tile);
        asm.sta_a(0x2007);
    }

    // Set attribute table ($23C0..=$23FF):
    // Rows 0..3 -> Palette 1 (amber/gold title)
    // Rows 4..5 -> Palette 3 (white telemetry)
    // Rows 6..19 -> Palette 0 for cols 8..=23 (3D viewport & glowing bezel!), Palette 2 outer
    // Rows 20..27 -> Palette 3 (HUD controls / menu)
    for attr_row in 0..8u16 {
        let addr = 0x23C0 + attr_row * 8;
        asm.lda_a(0x2002);
        asm.lda_i((addr >> 8) as u8);
        asm.sta_a(0x2006);
        asm.lda_i((addr & 0xFF) as u8);
        asm.sta_a(0x2006);
        for attr_col in 0..8u16 {
            let v = match attr_row {
                0 => 0x55, // palette 1 (amber/gold title)
                1 => {
                    // top=NT rows 4..5 (pal 3), bottom=NT rows 6..7 (pal 0 inside viewport, pal 2 outside)
                    if (2..=5).contains(&attr_col) {
                        0x0F
                    } else {
                        0xAF
                    }
                }
                2..=4 => {
                    if (2..=5).contains(&attr_col) {
                        0x00 // palette 0 for 3D viewport!
                    } else {
                        0xAA // palette 2 outer teal trim
                    }
                }
                _ => 0xFF, // palette 3 (crisp white/blue labels & menu)
            };
            asm.lda_i(v);
            asm.sta_a(0x2007);
        }
    }

    // Draw cockpit bezel frame around viewport (cols 8..=23, rows 7..=18)
    // Top bar at row 6, cols 7..=24 ($20C7..=$20D8)
    asm.lda_a(0x2002);
    asm.lda_i(0x20);
    asm.sta_a(0x2006);
    asm.lda_i(0xC7);
    asm.sta_a(0x2006);
    asm.lda_i(TILE_BEZEL_TL);
    asm.sta_a(0x2007);
    asm.ldx_i(16);
    asm.lda_i(TILE_BEZEL_T);
    asm.label("em_bt");
    asm.sta_a(0x2007);
    asm.dex();
    asm.bne("em_bt");
    asm.lda_i(TILE_BEZEL_TR);
    asm.sta_a(0x2007);

    // Viewport rows 7..=18: left bezel (col 7), sequential tiles $40..=$FF, right bezel (col 24)
    asm.lda_i(0x40);
    asm.sta_z(ZP_TMP0);
    for r in 0..12u16 {
        let addr = 0x2000 + (7 + r) * 32 + 7;
        asm.lda_a(0x2002);
        asm.lda_i((addr >> 8) as u8);
        asm.sta_a(0x2006);
        asm.lda_i((addr & 0xFF) as u8);
        asm.sta_a(0x2006);
        asm.lda_i(TILE_BEZEL_L);
        asm.sta_a(0x2007);
        asm.ldx_i(16);
        asm.label(&format!("em_vp_{r}"));
        asm.lda_z(ZP_TMP0);
        asm.sta_a(0x2007);
        asm.inc_z(ZP_TMP0);
        asm.dex();
        asm.bne(&format!("em_vp_{r}"));
        asm.lda_i(TILE_BEZEL_R);
        asm.sta_a(0x2007);
    }

    // Bottom bar at row 19, cols 7..=24 ($2267..=$2278)
    asm.lda_a(0x2002);
    asm.lda_i(0x22);
    asm.sta_a(0x2006);
    asm.lda_i(0x67);
    asm.sta_a(0x2006);
    asm.lda_i(TILE_BEZEL_BL);
    asm.sta_a(0x2007);
    asm.ldx_i(16);
    asm.lda_i(TILE_BEZEL_B);
    asm.label("em_bb");
    asm.sta_a(0x2007);
    asm.dex();
    asm.bne("em_bb");
    asm.lda_i(TILE_BEZEL_BR);
    asm.sta_a(0x2007);

    // Draw horizontal divider line on row 3, cols 6..=25
    asm.lda_a(0x2002);
    asm.lda_i(0x20);
    asm.sta_a(0x2006);
    asm.lda_i(0x66);
    asm.sta_a(0x2006);
    asm.ldx_i(20);
    asm.lda_i(TILE_LINE_H);
    asm.label("em_div");
    asm.sta_a(0x2007);
    asm.dex();
    asm.bne("em_div");

    // Mode-specific static HUD text & initial state
    let put_str = |asm: &mut Asm6502, lbl: &str, row: u16, col: u16| {
        let addr = 0x2000 + row * 32 + col;
        asm.lda_lo(lbl);
        asm.sta_z(ZP_PTR_LO);
        asm.lda_hi(lbl);
        asm.sta_z(ZP_PTR_HI);
        asm.ldx_i((addr >> 8) as u8);
        asm.ldy_i((addr & 0xFF) as u8);
        asm.jsr("write_nt_str");
    };

    asm.lda_z(ZP_3D_MODE);
    asm.cmp_i(MODE_TITLE);
    asm.beq("em_title");
    asm.cmp_i(MODE_VECTOR_FLIGHT);
    asm.beq("em_vf");
    asm.cmp_i(MODE_RAYCAST_CORRIDOR);
    asm.bne("em_pl_jmp");
    asm.jmp("em_rc");
    asm.label("em_pl_jmp");
    asm.jmp("em_pl");

    asm.label("em_title");
    put_str(asm, "str_oxide3d", 2, 12);
    put_str(asm, "str_hi_lbl", 4, 12);
    put_str(asm, "str_m_vf", 21, 9);
    put_str(asm, "str_m_rc", 22, 9);
    put_str(asm, "str_m_pl", 23, 9);
    put_str(asm, "str_t_hint", 25, 8);
    asm.lda_i(0);
    asm.sta_z(ZP_3D_ANGLE_Y);
    asm.lda_i(22);
    asm.sta_z(ZP_3D_ANGLE_X);
    asm.lda_i(1);
    asm.sta_z(ZP_3D_AUTO_TUMBLE);
    asm.jmp("em_finish");

    asm.label("em_vf");
    put_str(asm, "str_m_vf", 2, 10);
    put_str(asm, "str_vf_hdr", 4, 4);
    put_str(asm, "str_vf_ctl", 21, 6);
    put_str(asm, "str_sel_title", 23, 10);
    asm.lda_i(0);
    asm.sta_z(ZP_3D_SCORE_LO);
    asm.sta_z(ZP_3D_SCORE_HI);
    asm.sta_z(ZP_3D_HIT_COUNT);
    asm.sta_z(ZP_SPAWN_IDX);
    asm.sta_z(ZP_ENEMY_MESH);
    asm.sta_z(ZP_ENEMY_OFF_X);
    asm.sta_z(ZP_ENEMY_OFF_Y);
    asm.sta_z(ZP_LASER_TIMER);
    asm.sta_z(ZP_HIT_TIMER);
    asm.sta_z(ZP_BOOST_ACTIVE);
    asm.sta_z(ZP_GRID_SCROLL);
    asm.lda_i(64);
    asm.sta_z(ZP_RETICLE_X);
    asm.sta_z(ZP_ENEMY_SX);
    asm.lda_i(48);
    asm.sta_z(ZP_RETICLE_Y);
    asm.lda_i(46);
    asm.sta_z(ZP_ENEMY_SY);
    asm.lda_i(180);
    asm.sta_z(ZP_3D_ENEMY_Z);
    asm.lda_i(0);
    asm.sta_z(ZP_3D_ANGLE_Y);
    asm.sta_z(ZP_3D_ANGLE_X);
    asm.jmp("em_finish");

    asm.label("em_rc");
    put_str(asm, "str_m_rc", 2, 8);
    put_str(asm, "str_rc_hdr", 4, 5);
    put_str(asm, "str_rc_ctl", 21, 8);
    put_str(asm, "str_rc_ctl2", 23, 5);
    asm.lda_i(0x28); // (2.5, 2.5) facing +X (angle 0) down grand corridor
    asm.sta_z(ZP_3D_CAM_X);
    asm.sta_z(ZP_3D_CAM_Y);
    asm.lda_i(0);
    asm.sta_z(ZP_3D_ANGLE_Y);
    asm.sta_z(ZP_3D_ANGLE_X);
    asm.lda_i(1);
    asm.sta_z(ZP_DITHER_MODE);
    asm.jmp("em_finish");

    asm.label("em_pl");
    put_str(asm, "str_m_pl", 2, 9);
    put_str(asm, "str_pl_hdr", 4, 4);
    put_str(asm, "str_pl_ctl", 21, 5);
    put_str(asm, "str_pl_ctl2", 23, 7);
    asm.lda_i(0);
    asm.sta_z(ZP_3D_MESH_INDEX);
    asm.sta_z(ZP_3D_ANGLE_Y);
    asm.lda_i(18);
    asm.sta_z(ZP_3D_ANGLE_X);
    asm.lda_i(1);
    asm.sta_z(ZP_3D_AUTO_TUMBLE);

    asm.label("em_finish");
    asm.jsr("precompute_hud_digits");
    asm.lda_i(1);
    asm.sta_z(ZP_HUD_DIRTY);
    asm.jsr("update_hud_vblank");
    asm.lda_i(0);
    asm.sta_z(ZP_HUD_DIRTY);
    asm.jsr("update_oam");
    // Upload initial OAM immediately with rendering off
    asm.lda_i(0);
    asm.sta_a(0x2003);
    asm.lda_i(0x02);
    asm.sta_a(0x4014);
    // Reset scroll & enable rendering + NMI
    asm.lda_a(0x2002);
    asm.lda_i(0);
    asm.sta_a(0x2005);
    asm.sta_a(0x2005);
    asm.lda_i(0x88); // NMI on, BG PT0 ($0000), Sprite PT1 ($1000)
    asm.sta_a(0x2000);
    asm.lda_i(0x1E); // Show BG + sprites
    asm.sta_a(0x2001);
    asm.rts();

    // -----------------------------------------------------------------
    // RESET Vector
    // -----------------------------------------------------------------
    asm.label("reset");
    asm.sei();
    asm.cld();
    asm.ldx_i(0xFF);
    asm.txs();
    asm.lda_i(0);
    asm.sta_a(0x2000);
    asm.sta_a(0x2001);
    asm.sta_a(0x4010); // disable DMC IRQ
    asm.lda_i(0x40);
    asm.sta_a(0x4017); // disable APU frame IRQ

    // Wait 2 VBlanks for PPU warmup
    asm.label("vb1");
    asm.lda_a(0x2002);
    asm.bpl("vb1");

    // Clear zero-page and $0300 page ($0000..=$00FF, $0300..=$03FF)
    asm.lda_i(0);
    asm.tax();
    asm.label("clr_ram");
    asm.sta_zx(0x00);
    asm.sta_ax(0x0300);
    asm.inx();
    asm.bne("clr_ram");

    // Enable APU channels (Pulse 1, Pulse 2, Noise)
    asm.lda_i(0x0B);
    asm.sta_a(0x4015);

    // MMC3 initialization: Horizontal mirroring, PRG-RAM enabled, chr_inversion=1
    asm.lda_i(1);
    asm.sta_a(0xA000); // Horizontal mirroring
    asm.lda_i(0x80);
    asm.sta_a(0xA001); // PRG-RAM enable

    // Map Bank 1 (Math LUTs + CHR source data) into $A000..=$BFFF via R7
    asm.lda_i(1);
    asm.jsr("set_r7");
    // Map Bank 0 into $8000..=$9FFF via R6
    asm.lda_i(0);
    asm.jsr("set_r6");

    // Setup fixed CHR-RAM bank registers: R0=0, R1=0, R2=0, R3=1 (for Bank 1 upload)
    for &(reg, val) in &[
        (0x80u8, 0u8),
        (0x81, 0),
        (0x82, 0),
        (0x83, 1),
        (0x84, 2),
        (0x85, 3),
    ] {
        asm.lda_i(reg);
        asm.sta_a(0x8000);
        asm.lda_i(val);
        asm.sta_a(0x8001);
    }

    asm.label("vb2");
    asm.lda_a(0x2002);
    asm.bpl("vb2");

    // Upload CHR-RAM Bank 0 (1 KB BG font + bezel) to PPU $0000..=$03FF (R2 = 0)
    asm.lda_a(0x2002);
    asm.lda_i(0x00);
    asm.sta_a(0x2006);
    asm.sta_a(0x2006);
    asm.lda_i(CHR_BANK0_ADDR as u8);
    asm.sta_z(ZP_PTR_LO);
    asm.lda_i((CHR_BANK0_ADDR >> 8) as u8);
    asm.sta_z(ZP_PTR_HI);
    asm.ldx_i(4);
    asm.ldy_i(0);
    asm.label("up_chr0");
    asm.lda_iy(ZP_PTR_LO);
    asm.sta_a(0x2007);
    asm.iny();
    asm.bne("up_chr0");
    asm.inc_z(ZP_PTR_HI);
    asm.dex();
    asm.bne("up_chr0");

    // Upload CHR-RAM Bank 1 (1 KB Sprite sheet) to PPU $0400..=$07FF (R3 = 1!)
    asm.lda_a(0x2002);
    asm.lda_i(0x04);
    asm.sta_a(0x2006);
    asm.lda_i(0x00);
    asm.sta_a(0x2006);
    asm.lda_i(CHR_BANK1_ADDR as u8);
    asm.sta_z(ZP_PTR_LO);
    asm.lda_i((CHR_BANK1_ADDR >> 8) as u8);
    asm.sta_z(ZP_PTR_HI);
    asm.ldx_i(4);
    asm.ldy_i(0);
    asm.label("up_chr1");
    asm.lda_iy(ZP_PTR_LO);
    asm.sta_a(0x2007);
    asm.iny();
    asm.bne("up_chr1");
    asm.inc_z(ZP_PTR_HI);
    asm.dex();
    asm.bne("up_chr1");

    // Upload palettes ($3F00..=$3F1F)
    asm.lda_a(0x2002);
    asm.lda_i(0x3F);
    asm.sta_a(0x2006);
    asm.lda_i(0x00);
    asm.sta_a(0x2006);
    asm.ldx_i(0);
    asm.label("up_pal");
    asm.lda_ax_lbl("palette_data");
    asm.sta_a(0x2007);
    asm.inx();
    asm.cpx_i(32);
    asm.bne("up_pal");

    // Validate/load battery SRAM ("OX3D")
    asm.jsr("init_sram");

    // Boot into Title screen (mode 0)
    asm.lda_i(MODE_TITLE);
    asm.jsr("enter_mode");

    // -----------------------------------------------------------------
    // Main Loop (pure 6502 double-buffered 3D frame pump)
    // -----------------------------------------------------------------
    asm.label("main_loop");
    // Wait until NMI finishes blitting & flipping the previous frame
    asm.label("ml_wait_blit");
    asm.lda_z(ZP_3D_BLIT_PENDING);
    asm.bne("ml_wait_blit");

    // Clear shadow framebuffer chunks modified by the previous frame
    asm.jsr("clear_dirty_chunks");

    // Snapshot buttons & consume edge-triggered presses latched across blit VBlanks
    asm.lda_z(ZP_3D_P1_BUTTONS);
    asm.sta_z(ZP_FRAME_BTN);
    asm.lda_z(ZP_LATCHED_PRESSED);
    asm.sta_z(ZP_FRAME_PRESSED);
    asm.lda_i(0);
    asm.sta_z(ZP_LATCHED_PRESSED);

    // Clear pending mode-change sentinel (bit 7 = pending, bits 0..1 = target mode 0..=3)
    asm.lda_i(0);
    asm.sta_z(ZP_MODE_CHANGE);

    // Dispatch to Bank 0 (Modes 0, 1, 3) or Bank 2 (Mode 2)
    asm.lda_z(ZP_3D_MODE);
    asm.cmp_i(MODE_RAYCAST_CORRIDOR);
    asm.beq("ml_do_rc");
    asm.lda_i(0);
    asm.jsr("set_r6");
    asm.jsr("bank0_frame");
    asm.jmp("ml_post_frame");
    asm.label("ml_do_rc");
    asm.lda_i(2);
    asm.jsr("set_r6");
    asm.jsr("bank2_raycast_frame");

    asm.label("ml_post_frame");
    // Check if frame logic requested a mode switch (bit 7 set or direct check below)
    asm.lda_z(ZP_MODE_CHANGE);
    asm.bpl("ml_queue_blit");
    asm.and_i(0x03);
    asm.jsr("enter_mode");
    asm.jmp("main_loop");

    asm.label("ml_queue_blit");
    // Precompute decimal HUD tiles and OAM shadow outside VBlank before queuing atomic flip
    asm.jsr("precompute_hud_digits");
    asm.jsr("update_oam");
    asm.lda_i(0);
    asm.sta_z(ZP_BLIT_CHUNK);
    asm.lda_i(1);
    asm.sta_z(ZP_3D_BLIT_PENDING);
    // Wait at least 1 NMI so single-chunk idle frames still progress cleanly
    asm.lda_z(ZP_3D_FRAME_LO);
    asm.sta_z(ZP_NMI_COUNT_WAIT);
    asm.label("ml_wait_tick");
    asm.lda_z(ZP_3D_FRAME_LO);
    asm.cmp_z(ZP_NMI_COUNT_WAIT);
    asm.beq("ml_wait_tick");
    asm.jmp("main_loop");

    // -----------------------------------------------------------------
    // NMI Handler: Cycle-Safe Double-Buffer CHR-RAM Blitter + Input + APU
    // -----------------------------------------------------------------
    // Scan is bounded to at most 4 chunk checks per VBlank (resuming next VBlank)
    // and nmi_rot_dirty runs after nmi_ppu_reset so every blit and flip completes
    // strictly inside NTSC's ~2,273-cycle VBlank (exact max measured by tests).
    asm.label("nmi");
    asm.pha();
    asm.txa();
    asm.pha();
    asm.tya();
    asm.pha();

    // Save main-loop MMC3 bank select & active R6 bank
    asm.lda_z(ZP_MMC3_BANK_SEL);
    asm.sta_z(ZP_NMI_SEL_SAVE);
    asm.lda_z(ZP_SHADOW_R6);
    asm.sta_z(ZP_NMI_R6_SAVE);
    asm.lda_i(0);
    asm.sta_z(ZP_NMI_DO_ROT);

    // Increment 16-bit NMI frame counter ($0012/$0013)
    asm.inc_z(ZP_3D_FRAME_LO);
    asm.bne("nmi_fc_ok");
    asm.inc_z(ZP_3D_FRAME_HI);
    asm.label("nmi_fc_ok");

    // Only touch PPU if a blit is pending
    asm.lda_z(ZP_3D_BLIT_PENDING);
    asm.bne("nmi_blit_active");
    asm.jmp("nmi_idle_oam");

    asm.label("nmi_blit_active");
    // back_buf = ZP_3D_FRONT_BUF ^ 1
    asm.lda_z(ZP_3D_FRONT_BUF);
    asm.eor_i(1);
    asm.sta_z(ZP_NMI_TMP0); // back_buf (0 or 1)

    // Bounded scan: check at most 4 chunks per VBlank so worst-case chunk-15 blit stays << 2,273 cycles
    asm.lda_i(4);
    asm.sta_z(ZP_SCAN_BUDGET);
    asm.ldx_z(ZP_BLIT_CHUNK);
    asm.label("nmi_scan");
    asm.cpx_i(16);
    asm.bcs("nmi_do_flip");
    asm.lda_ax(SHADOW_DIRTY);
    asm.bne("nmi_found_chunk");
    asm.ldy_z(ZP_NMI_TMP0);
    asm.beq("nmi_chk_prev0");
    asm.lda_ax(PREV_DIRTY_1);
    asm.bne("nmi_found_chunk");
    asm.jmp("nmi_scan_next");
    asm.label("nmi_chk_prev0");
    asm.lda_ax(PREV_DIRTY_0);
    asm.bne("nmi_found_chunk");
    asm.label("nmi_scan_next");
    asm.inx();
    asm.dec_z(ZP_SCAN_BUDGET);
    asm.bne("nmi_scan");
    // Budget exhausted on clean chunks: persist cursor and resume next VBlank
    asm.stx_z(ZP_BLIT_CHUNK);
    asm.jmp("nmi_ppu_reset");

    asm.label("nmi_found_chunk");
    asm.stx_z(ZP_NMI_TMP1); // chunk index c
                            // Record PREV_DIRTY[back][c] = SHADOW_DIRTY[c]
    asm.lda_ax(SHADOW_DIRTY);
    asm.ldy_z(ZP_NMI_TMP0);
    asm.beq("nmi_set_p0");
    asm.sta_ax(PREV_DIRTY_1);
    asm.jmp("nmi_switch_back");
    asm.label("nmi_set_p0");
    asm.sta_ax(PREV_DIRTY_0);

    asm.label("nmi_switch_back");
    // Map hidden back buffer into (R3, R4, R5)
    asm.lda_z(ZP_NMI_TMP0);
    asm.jsr("map_chr_buf");

    // Set PPUADDR = $0400 + c * 192
    asm.ldx_z(ZP_NMI_TMP1);
    asm.lda_a(0x2002);
    asm.lda_ax(LUT_PPU_CHUNK_HI);
    asm.sta_a(0x2006);
    asm.lda_ax(LUT_PPU_CHUNK_LO);
    asm.sta_a(0x2006);

    // Map PRG bank holding unrolled chunk c routine into R6 ($8000)
    asm.lda_i(0x86);
    asm.sta_a(0x8000);
    asm.lda_ax(LUT_CHUNK_BANK);
    asm.sta_a(0x8001);

    // Indirect JSR to unrolled chunk blit routine via dedicated non-page-crossing ZP pointer
    asm.lda_ax(LUT_BLIT_FN_LO);
    asm.sta_z(ZP_NMI_PTR_LO);
    asm.lda_ax(LUT_BLIT_FN_HI);
    asm.sta_z(ZP_NMI_PTR_HI);
    asm.jsr("nmi_call_ptr");

    // Restore visible front buffer into (R3, R4, R5)
    asm.lda_z(ZP_3D_FRONT_BUF);
    asm.jsr("map_chr_buf");

    // Advance chunk cursor
    asm.ldx_z(ZP_NMI_TMP1);
    asm.inx();
    asm.stx_z(ZP_BLIT_CHUNK);
    asm.jmp("nmi_ppu_reset");

    // Flip VBlank: OAM DMA + gated HUD update + atomic buffer swap
    asm.label("nmi_do_flip");
    asm.lda_i(0);
    asm.sta_a(0x2003);
    asm.lda_i(0x02);
    asm.sta_a(0x4014);
    asm.jsr("update_hud_vblank");
    asm.lda_i(0);
    asm.sta_z(ZP_HUD_DIRTY);

    // Atomic page flip!
    asm.lda_z(ZP_3D_FRONT_BUF);
    asm.eor_i(1);
    asm.sta_z(ZP_3D_FRONT_BUF);
    asm.jsr("map_chr_buf");

    // Defer dirty-flag rotation until after nmi_ppu_reset
    asm.lda_i(1);
    asm.sta_z(ZP_NMI_DO_ROT);
    asm.jmp("nmi_ppu_reset");

    asm.label("nmi_idle_oam");
    asm.lda_i(0);
    asm.sta_a(0x2003);
    asm.lda_i(0x02);
    asm.sta_a(0x4014);

    asm.label("nmi_ppu_reset");
    asm.lda_a(0x2002);
    asm.lda_i(0);
    asm.sta_a(0x2005);
    asm.sta_a(0x2005);
    asm.lda_i(0x88);
    asm.sta_a(0x2000);

    // Restore main-loop MMC3 R6 and bank_select shadow (zero race condition!)
    asm.lda_i(0x86);
    asm.sta_a(0x8000);
    asm.lda_z(ZP_NMI_R6_SAVE);
    asm.sta_a(0x8001);
    asm.lda_z(ZP_NMI_SEL_SAVE);
    asm.sta_a(0x8000);

    // Post-VBlank housekeeping: rotate SHADOW_DIRTY -> NEED_CLEAR and release main loop
    asm.lda_z(ZP_NMI_DO_ROT);
    asm.beq("nmi_skip_rot");
    asm.ldx_i(0);
    asm.label("nmi_rot_dirty");
    asm.lda_ax(SHADOW_DIRTY);
    asm.sta_ax(NEED_CLEAR);
    asm.lda_i(0);
    asm.sta_ax(SHADOW_DIRTY);
    asm.inx();
    asm.cpx_i(16);
    asm.bne("nmi_rot_dirty");
    asm.inc_z(ZP_3D_RENDER_FRAMES);
    asm.lda_i(0);
    asm.sta_z(ZP_BLIT_CHUNK);
    asm.sta_z(ZP_NMI_DO_ROT);
    asm.sta_z(ZP_3D_BLIT_PENDING);
    asm.label("nmi_skip_rot");

    // Poll Controller 1 outside critical PPU VBlank window & latch pressed edges
    asm.lda_i(1);
    asm.sta_a(0x4016);
    asm.lda_i(0);
    asm.sta_a(0x4016);
    asm.ldx_i(8);
    asm.label("nmi_pad");
    asm.lda_a(0x4016);
    asm.lsr_a();
    asm.rol_z(ZP_NMI_TMP0);
    asm.dex();
    asm.bne("nmi_pad");
    asm.lda_z(ZP_NMI_TMP0);
    asm.sta_z(ZP_3D_P1_BUTTONS);
    asm.lda_z(ZP_PREV_BTN);
    asm.eor_i(0xFF);
    asm.and_z(ZP_NMI_TMP0);
    asm.sta_z(ZP_3D_P1_PRESSED);
    asm.ora_z(ZP_LATCHED_PRESSED);
    asm.sta_z(ZP_LATCHED_PRESSED);
    asm.lda_z(ZP_NMI_TMP0);
    asm.sta_z(ZP_PREV_BTN);

    // Tick APU SFX envelope
    asm.jsr("tick_sfx");

    asm.pla();
    asm.tay();
    asm.pla();
    asm.tax();
    asm.pla();
    asm.rti();

    asm.label("nmi_call_ptr");
    asm.jmp_ind(ZP_NMI_PTR_LO as u16);

    // -----------------------------------------------------------------
    // IRQ Handler (unused by OXIDE 3D; acknowledge safely)
    // -----------------------------------------------------------------
    asm.label("irq");
    asm.pha();
    asm.sta_a(0xE000); // disable MMC3 IRQ
    asm.pla();
    asm.rti();
}

pub fn build_3d_demo_rom() -> Vec<u8> {
    let mut asm = Asm6502::new();

    // Emit chunks first so we have exact function addresses and banks for Bank 1 LUTs
    let (blit_fn_addrs, blit_banks) = emit_unrolled_blit_chunks(&mut asm);
    write_bank1_tables(&mut asm, &blit_fn_addrs, &blit_banks);
    emit_bank6_graphics(&mut asm);
    emit_bank0_modes(&mut asm);
    emit_bank2_raycaster(&mut asm);
    emit_bank7_kernel(&mut asm);

    asm.resolve_fixups();
    asm.set_vectors("nmi", "reset", "irq");

    // iNES 1.0 Header: Mapper 4 (TGROM), 64 KB PRG (4 x 16 KB), 0 CHR (8 KB CHR-RAM),
    // Horizontal mirroring + Battery PRG-RAM ($6000..=$7FFF) -> flags6 = 0x42.
    let mut rom = Vec::with_capacity(16 + THREE_D_DEMO_PRG_SIZE);
    rom.extend_from_slice(b"NES\x1A");
    rom.push((THREE_D_DEMO_PRG_SIZE / 16384) as u8); // 4
    rom.push(0); // 0 = 8 KB CHR-RAM
    rom.push(0x42); // Mapper 4, Horizontal mirroring, Battery-backed PRG-RAM
    rom.push(0x00);
    rom.resize(16, 0);
    rom.extend_from_slice(&asm.prg);
    rom
}
