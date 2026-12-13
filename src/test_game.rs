use std::collections::HashMap;

pub const TEST_GAME_PROVENANCE: &str = "Generated OxideNES original playable test game cartridge (OXIDE RUNNER): 100% synthetic MMC3 multi-bank 6502 machine code, procedural geometric CHR banks, and DPCM audio sample, zero external ROM assets.";
pub const TEST_GAME_TITLE: &str = "OXIDE RUNNER";
pub const TEST_GAME_VIRTUAL_PATH: &str = "builtin://oxide-runner";
pub const TEST_GAME_FILE_STEM: &str = "oxide_runner";

pub const TEST_GAME_PRG_SIZE: usize = 64 * 1024; // 8 x 8KB MMC3 PRG banks
pub const TEST_GAME_CHR_SIZE: usize = 32 * 1024; // 32 x 1KB MMC3 CHR banks
const BANK_SIZE: usize = 8 * 1024;
const PRG_BANKS: usize = 8;

/// Fixed PRG address in Bank 7 read into `ZP_CHEAT_PROBE` every frame for Game Genie tests.
pub const CHEAT_PROBE_ADDR: u16 = 0xFF00;

// Zero-page internals ($0000..=$000F)
const ZP_TMP0: u8 = 0x00;
const ZP_NMI_READY: u8 = 0x01;
const ZP_TMP1: u8 = 0x02;
const ZP_PTR_LO: u8 = 0x03;
const ZP_PTR_HI: u8 = 0x04;
const ZP_SCROLL_X_LO: u8 = 0x05;
const ZP_SCROLL_X_HI: u8 = 0x06;
const ZP_PPU_CTRL: u8 = 0x07;
const ZP_INVULN: u8 = 0x08;
const ZP_PREV_BTN: u8 = 0x09;
const ZP_ENEMY_INV_HIT: u8 = 0x0A;
const ZP_MUSIC_STEP: u8 = 0x0B;
const ZP_SFX_TIMER: u8 = 0x0C;
const ZP_FACING: u8 = 0x0D;
const ZP_ANIM_TICK: u8 = 0x0E;
const ZP_WALK_SPEED: u8 = 0x0F;

// Public telemetry contract ($0010..=$0024 — preserved backward-compatible)
pub const ZP_MODE: u8 = 0x10;
pub const ZP_MENU_CURSOR: u8 = 0x11;
pub const ZP_FRAME_LO: u8 = 0x12;
pub const ZP_FRAME_HI: u8 = 0x13;
pub const ZP_P1_BUTTONS: u8 = 0x14;
pub const ZP_P1_PRESSED: u8 = 0x15;
pub const ZP_PLAYER_X: u8 = 0x16;
pub const ZP_PLAYER_Y: u8 = 0x17;
pub const ZP_PLAYER_VY: u8 = 0x18;
pub const ZP_PLAYER_ON_GROUND: u8 = 0x19;
pub const ZP_CAMERA_X_LO: u8 = 0x1A;
pub const ZP_CAMERA_X_HI: u8 = 0x1B;
pub const ZP_SCORE_LO: u8 = 0x1C;
pub const ZP_SCORE_HI: u8 = 0x1D;
pub const ZP_COINS_COLLECTED: u8 = 0x1E;
pub const ZP_LIVES: u8 = 0x1F;
pub const ZP_PAUSED: u8 = 0x20;
pub const ZP_SFX_COUNT: u8 = 0x21;
pub const ZP_ROOM_SUBSTATE: u8 = 0x22;
pub const ZP_COIN_MASK: u8 = 0x23;
pub const ZP_HIGH_SCORE_LO: u8 = 0x24;

// Extended public telemetry + scratch ($0025..=$005F)
pub const ZP_P2_BUTTONS: u8 = 0x25;
const ZP_ENEMY0_X_LO: u8 = 0x26;
const ZP_ENEMY0_X_HI: u8 = 0x27;
const ZP_ENEMY0_DIR: u8 = 0x28;
const ZP_ENEMY1_X_LO: u8 = 0x29;
const ZP_ENEMY1_X_HI: u8 = 0x2A;
const ZP_ENEMY1_DIR: u8 = 0x2B;
const ZP_WORLD_X_LO: u8 = 0x2C;
const ZP_WORLD_X_HI: u8 = 0x2D;
const ZP_REL_X_LO: u8 = 0x2E;
pub const ZP_SUITE_PASS_MASK: u8 = 0x2F;
const ZP_OAM_IDX: u8 = 0x30;
const ZP_DIGITS_HUNDREDS: u8 = 0x31;
const ZP_DIGITS_TENS: u8 = 0x32;
const ZP_DIGITS_ONES: u8 = 0x33;
const ZP_PREV_PLAYER_Y: u8 = 0x34;
const ZP_AUTO_SCROLL: u8 = 0x35;
const ZP_SPRITE_FLIP: u8 = 0x36;
const ZP_APU_CURSOR: u8 = 0x37;
const ZP_MUSIC_ACTIVE: u8 = 0x38;
const ZP_HIGH_SCORE_HI: u8 = 0x39;
pub const ZP_P2_PRESSED: u8 = 0x3A;
pub const ZP_STAGE_INDEX: u8 = 0x3B;
pub const ZP_STOMP_COUNT: u8 = 0x3C;
pub const ZP_IRQ_COUNT: u8 = 0x3D;
pub const ZP_PPU_STATUS_LATCH: u8 = 0x3E;
pub const ZP_APU_STATUS_LATCH: u8 = 0x3F;
pub const ZP_CHEAT_PROBE: u8 = 0x40;
pub const ZP_DMC_PLAY_COUNT: u8 = 0x41;
pub const ZP_ACTIVE_PRG_BANK: u8 = 0x42;
pub const ZP_ACTIVE_CHR_BANK: u8 = 0x43;
pub const ZP_MIRROR_MODE: u8 = 0x44;
pub const ZP_PPUMASK_SHADOW: u8 = 0x45;

const ZP_PREV_P2_BTN: u8 = 0x46;
const ZP_P2_ACTIVE: u8 = 0x47;
const ZP_P2_X: u8 = 0x48;
const ZP_P2_Y: u8 = 0x49;
const ZP_SPLIT_ENABLE: u8 = 0x4A;
const ZP_SPLIT_LINE: u8 = 0x4B;
const ZP_SCROLL_Y: u8 = 0x4C;
const ZP_SPR_MODE_FLAGS: u8 = 0x4D;
const ZP_NOISE_METALLIC: u8 = 0x4E;
const ZP_PPU_MASK_IDX: u8 = 0x4F;
const ZP_TMP2: u8 = 0x50;
const ZP_IND_PTR_LO: u8 = 0x52;
const ZP_IND_PTR_HI: u8 = 0x53;
const ZP_OPCODE_SCRATCH: u8 = 0x54;
const ZP_P2_REL_X_TMP: u8 = 0x56;

// Button bit masks in $0014 / $0015 / $0025 / $003A (shifted left via LSR $4016/$4017 / ROL ZP)
pub const BTN_A: u8 = 0x80;
pub const BTN_B: u8 = 0x40;
pub const BTN_SELECT: u8 = 0x20;
pub const BTN_START: u8 = 0x10;
pub const BTN_UP: u8 = 0x08;
pub const BTN_DOWN: u8 = 0x04;
pub const BTN_LEFT: u8 = 0x02;
pub const BTN_RIGHT: u8 = 0x01;

// Game modes in $0010
pub const MODE_TITLE: u8 = 0;
pub const MODE_GAMEPLAY: u8 = 1;
pub const MODE_PPU_ROOM: u8 = 2;
pub const MODE_SPRITE_ROOM: u8 = 3;
pub const MODE_APU_LAB: u8 = 4;
pub const MODE_INPUT_SRAM_LAB: u8 = 5;
pub const MODE_SYSTEM_SUITE: u8 = 6;

// Battery SRAM ($6000..=$6007 preserved + $6100..$7FFF tested by System Suite)
const SRAM_SIG0: u16 = 0x6000;
const SRAM_SIG1: u16 = 0x6001;
const SRAM_SIG2: u16 = 0x6002;
const SRAM_SIG3: u16 = 0x6003;
const SRAM_HI_LO: u16 = 0x6004;
const SRAM_HI_HI: u16 = 0x6005;
const SRAM_BOOTS: u16 = 0x6006;
const SRAM_CSUM: u16 = 0x6007;

// Tile IDs in Pattern Table 0 (Background, $0000..$0FFF)
// $00..=$5F stay mapped across biome swaps (R0 = 0 / 8 / 10); $80..=$83 live in R1 animated CHR banks
const TILE_SKY: u8 = 0x00;
const TILE_GROUND_TOP: u8 = 0x01;
const TILE_GROUND_BRICK: u8 = 0x02;
const TILE_PLATFORM: u8 = 0x03;
const TILE_CLOUD: u8 = 0x04;
const TILE_CHECKER_A: u8 = 0x05;
const TILE_CHECKER_B: u8 = 0x06;
const TILE_SOLID_C1: u8 = 0x07;
const TILE_SOLID_C2: u8 = 0x08;
const TILE_SOLID_C3: u8 = 0x09;
const TILE_GOAL_POLE: u8 = 0x0A;
const TILE_GOAL_FLAG: u8 = 0x0B;
const TILE_BORDER_H: u8 = 0x0C;
const TILE_BORDER_V: u8 = 0x0D;
const TILE_BORDER_CORNER: u8 = 0x0E;
const TILE_STAR: u8 = 0x0F;
const TILE_SPRING: u8 = 0x10;
const TILE_PILLAR: u8 = 0x11;
const TILE_ANIM_STRIP: u8 = 0x80; // Animated via MMC3 R1 rotation across CHR banks 2, 12, 14, 16

// Sprite Tile IDs in Pattern Table 1 ($1000..$1FFF)
const SPR_CURSOR: u8 = 0x00;
const SPR_HERO_IDLE: u8 = 0x01;
const SPR_HERO_RUN1: u8 = 0x02;
const SPR_HERO_RUN2: u8 = 0x03;
const SPR_HERO_JUMP: u8 = 0x04;
const SPR_COIN_0: u8 = 0x05;
const SPR_COIN_1: u8 = 0x06;
const SPR_ENEMY_0: u8 = 0x07;
const SPR_ENEMY_1: u8 = 0x08;
const SPR_HEART: u8 = 0x09;
const SPR_OAM_BOX: u8 = 0x0A;
const SPR_BTN_HL: u8 = 0x0B;
const SPR_P2_SPARK: u8 = 0x0C;
const SPR_STAGE_BADGE: u8 = 0x0D;
const SPR_DIGIT_BASE: u8 = 0x10; // '0'..'9' at 0x10..=0x19
const SPR_LETTER_P: u8 = 0x20; // 'P','A','U','S','E','D' at 0x20..=0x25
const SPR_PASS_BADGE: u8 = 0x26; // '+' checkmark / pass glyph
const SPR_FAIL_BADGE: u8 = 0x27; // '-' fail glyph
const SPR_TALL_8X16_ODD: u8 = 0x31; // Uses PT1 (odd bit 0 = 1), top=0x30, bottom=0x31 in 8x16 mode!

// MMC3 Bank Signatures & Constants
const SIG_BANK4_BYTE0: u8 = 0xB4;
const SIG_BANK4_BYTE1: u8 = b'M';
const SIG_BANK5_BYTE0: u8 = 0xB5;
const SIG_BANK5_BYTE1: u8 = b'O';
const CHR_SIG_BANK24: u8 = 24;
const CHR_SIG_BANK24_VAL: u8 = 0xD8;
const CHR_SIG_BANK26: u8 = 26;
const CHR_SIG_BANK26_VAL: u8 = 0xDA;

pub fn is_builtin_test_game_path(path: &str) -> bool {
    path.trim().eq_ignore_ascii_case(TEST_GAME_VIRTUAL_PATH)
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
            prg: vec![0xFF; TEST_GAME_PRG_SIZE],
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
            "invalid MMC3 CPU window base {window_base:#06X}"
        );
        self.cur_bank = bank;
        self.cur_window = window_base;
    }

    fn write_bank_bytes(&mut self, bank: usize, bank_offset: usize, bytes: &[u8]) {
        assert!(bank < PRG_BANKS);
        let start = bank * BANK_SIZE + bank_offset;
        let end = start + bytes.len();
        assert!(end <= (bank + 1) * BANK_SIZE);
        self.prg[start..end].copy_from_slice(bytes);
    }

    fn bank_pos(&self) -> usize {
        self.cursors[self.cur_bank]
    }

    fn cur_file_offset(&self) -> usize {
        self.cur_bank * BANK_SIZE + self.cursors[self.cur_bank]
    }

    fn cur_addr(&self) -> u16 {
        self.cur_window + self.cursors[self.cur_bank] as u16
    }

    fn max_bank_limit(&self) -> usize {
        if self.cur_bank == 7 {
            0x1C00 // reserve $FC00..$FFFF for DMC sample, CHEAT_PROBE_ADDR ($FF00), and vectors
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
                "PRG bank {} overflowed limit {:#X} at {:#X}",
                self.cur_bank,
                limit,
                pos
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

    // Standard instructions
    fn sei(&mut self) {
        self.b(0x78);
    }
    fn cli(&mut self) {
        self.b(0x58);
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
    fn nop(&mut self) {
        self.b(0xEA);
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
    fn txa(&mut self) {
        self.b(0x8A);
    }
    fn tax(&mut self) {
        self.b(0xAA);
    }
    fn tya(&mut self) {
        self.b(0x98);
    }
    fn tay(&mut self) {
        self.b(0xA8);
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
    fn lda_a(&mut self, a: u16) {
        self.abs(0xAD, a);
    }
    fn lda_ax_lbl(&mut self, lbl: &str) {
        self.abs_lbl(0xBD, lbl);
    }
    fn lda_ay_lbl(&mut self, lbl: &str) {
        self.abs_lbl(0xB9, lbl);
    }
    fn lda_ix(&mut self, z: u8) {
        self.b2(0xA1, z);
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
    fn sta_a(&mut self, a: u16) {
        self.abs(0x8D, a);
    }
    fn sta_ax(&mut self, a: u16) {
        self.abs(0x9D, a);
    }
    fn sta_ay(&mut self, a: u16) {
        self.abs(0x99, a);
    }
    fn stx_z(&mut self, z: u8) {
        self.b2(0x86, z);
    }
    fn stx_a(&mut self, a: u16) {
        self.abs(0x8E, a);
    }
    fn sty_z(&mut self, z: u8) {
        self.b2(0x84, z);
    }

    fn adc_i(&mut self, v: u8) {
        self.b2(0x69, v);
    }
    fn adc_z(&mut self, z: u8) {
        self.b2(0x65, z);
    }
    fn sbc_i(&mut self, v: u8) {
        self.b2(0xE9, v);
    }
    fn sbc_z(&mut self, z: u8) {
        self.b2(0xE5, z);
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
    fn eor_a(&mut self, a: u16) {
        self.abs(0x4D, a);
    }

    fn cmp_i(&mut self, v: u8) {
        self.b2(0xC9, v);
    }
    fn cmp_a(&mut self, a: u16) {
        self.abs(0xCD, a);
    }
    fn cmp_ax_lbl(&mut self, lbl: &str) {
        self.abs_lbl(0xDD, lbl);
    }
    fn sbc_ax_lbl(&mut self, lbl: &str) {
        self.abs_lbl(0xFD, lbl);
    }
    fn and_ax_lbl(&mut self, lbl: &str) {
        self.abs_lbl(0x3D, lbl);
    }
    fn ora_ax_lbl(&mut self, lbl: &str) {
        self.abs_lbl(0x1D, lbl);
    }
    fn cpx_i(&mut self, v: u8) {
        self.b2(0xE0, v);
    }
    fn cpy_i(&mut self, v: u8) {
        self.b2(0xC0, v);
    }

    fn bit_a(&mut self, a: u16) {
        self.abs(0x2C, a);
    }
    fn inc_z(&mut self, z: u8) {
        self.b2(0xE6, z);
    }
    fn inc_a(&mut self, a: u16) {
        self.abs(0xEE, a);
    }
    fn dec_z(&mut self, z: u8) {
        self.b2(0xC6, z);
    }

    fn asl_a(&mut self) {
        self.b(0x0A);
    }
    fn lsr_a(&mut self) {
        self.b(0x4A);
    }
    fn rol_z(&mut self, z: u8) {
        self.b2(0x26, z);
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
    fn jmp(&mut self, lbl: &str) {
        self.abs_lbl(0x4C, lbl);
    }
    fn jsr(&mut self, lbl: &str) {
        self.abs_lbl(0x20, lbl);
    }
    // Long-range conditional branches (5 bytes: inverted short skip + 3-byte JMP)
    fn j_bne(&mut self, lbl: &str) {
        self.b2(0xF0, 3); // BEQ +3
        self.jmp(lbl);
    }
    fn j_bvc(&mut self, lbl: &str) {
        self.b2(0x70, 3); // BVS +3
        self.jmp(lbl);
    }
    fn j_bcc(&mut self, lbl: &str) {
        self.b2(0xB0, 3); // BCS +3
        self.jmp(lbl);
    }
    fn j_bcs(&mut self, lbl: &str) {
        self.b2(0x90, 3); // BCC +3
        self.jmp(lbl);
    }

    // Documented unofficial 6502 opcodes exercised by Full Hardware Suite
    fn lax_z(&mut self, z: u8) {
        self.b2(0xA7, z);
    }
    fn sax_z(&mut self, z: u8) {
        self.b2(0x87, z);
    }
    fn dcp_z(&mut self, z: u8) {
        self.b2(0xC7, z);
    }
    fn isb_z(&mut self, z: u8) {
        self.b2(0xE7, z);
    }
    fn slo_z(&mut self, z: u8) {
        self.b2(0x07, z);
    }
    fn rla_z(&mut self, z: u8) {
        self.b2(0x27, z);
    }
    fn sre_z(&mut self, z: u8) {
        self.b2(0x47, z);
    }
    fn rra_z(&mut self, z: u8) {
        self.b2(0x67, z);
    }
    fn anc_i(&mut self, v: u8) {
        self.b2(0x0B, v);
    }
    fn alr_i(&mut self, v: u8) {
        self.b2(0x4B, v);
    }
    fn arr_i(&mut self, v: u8) {
        self.b2(0x6B, v);
    }
    fn axs_i(&mut self, v: u8) {
        self.b2(0xCB, v);
    }
    fn sbc_unoff_i(&mut self, v: u8) {
        self.b2(0xEB, v);
    }
    fn nop2_i(&mut self, v: u8) {
        self.b2(0x80, v);
    }
    fn nop3_a(&mut self, addr: u16) {
        self.abs(0x0C, addr);
    }

    fn data(&mut self, bytes: &[u8]) {
        self.emit(bytes);
    }

    fn ascii(&mut self, text: &str) {
        self.data(text.as_bytes());
        self.data(&[0]);
    }

    fn set_vectors(&mut self, nmi_lbl: &str, reset_lbl: &str, irq_lbl: &str) {
        let nmi = self.labels[nmi_lbl];
        let reset = self.labels[reset_lbl];
        let irq = self.labels[irq_lbl];
        let vec_base = 7 * BANK_SIZE + 0x1FFA;
        self.prg[vec_base] = (nmi & 0xFF) as u8;
        self.prg[vec_base + 1] = (nmi >> 8) as u8;
        self.prg[vec_base + 2] = (reset & 0xFF) as u8;
        self.prg[vec_base + 3] = (reset >> 8) as u8;
        self.prg[vec_base + 4] = (irq & 0xFF) as u8;
        self.prg[vec_base + 5] = (irq >> 8) as u8;
    }

    fn resolve(mut self) -> Vec<u8> {
        for fix in &self.fixups {
            let target = *self
                .labels
                .get(&fix.label)
                .unwrap_or_else(|| panic!("unresolved 6502 label '{}'", fix.label));
            match fix.kind {
                FixupKind::Abs16 => {
                    self.prg[fix.file_offset] = (target & 0xFF) as u8;
                    self.prg[fix.file_offset + 1] = (target >> 8) as u8;
                }
                FixupKind::LoByte => {
                    self.prg[fix.file_offset] = (target & 0xFF) as u8;
                }
                FixupKind::HiByte => {
                    self.prg[fix.file_offset] = (target >> 8) as u8;
                }
                FixupKind::Rel8 => {
                    let from_pc = fix.cpu_addr as i32 + 1;
                    let delta = target as i32 - from_pc;
                    assert!(
                        (-128..=127).contains(&delta),
                        "branch to '{}' out of range ({delta})",
                        fix.label
                    );
                    self.prg[fix.file_offset] = (delta as i8) as u8;
                }
            }
        }
        self.prg
    }

    // Helper macros
    fn mmc3_bank(&mut self, reg: u8, val: u8) {
        self.lda_i(reg & 0x07);
        self.sta_a(0x8000);
        self.lda_i(val);
        self.sta_a(0x8001);
    }

    fn set_ppu_addr(&mut self, addr: u16) {
        self.bit_a(0x2002);
        self.lda_i((addr >> 8) as u8);
        self.sta_a(0x2006);
        self.lda_i((addr & 0xFF) as u8);
        self.sta_a(0x2006);
    }

    fn draw_str_lbl(&mut self, str_lbl: &str) {
        self.lda_lo(str_lbl);
        self.sta_z(ZP_PTR_LO);
        self.lda_hi(str_lbl);
        self.sta_z(ZP_PTR_HI);
        self.jsr("draw_str");
    }

    fn load_pal_lbl(&mut self, pal_lbl: &str) {
        self.lda_lo(pal_lbl);
        self.sta_z(ZP_PTR_LO);
        self.lda_hi(pal_lbl);
        self.sta_z(ZP_PTR_HI);
        self.jsr("load_palette");
    }

    fn set_oam_slot(&mut self, slot: u8, y: u8, tile: u8, attr: u8, x: u8) {
        let base = 0x0200u16 + (slot as u16) * 4;
        self.lda_i(y);
        self.sta_a(base);
        self.lda_i(tile);
        self.sta_a(base + 1);
        self.lda_i(attr);
        self.sta_a(base + 2);
        self.lda_i(x);
        self.sta_a(base + 3);
    }

    fn draw_platform(&mut self, ppu_addr: u16, len: u8) {
        self.set_ppu_addr(ppu_addr);
        self.ldx_i(len);
        self.lda_i(TILE_PLATFORM);
        let lbl = format!("plat_fill_{}_{ppu_addr:04x}", self.bank_pos());
        self.label(&lbl);
        self.sta_a(0x2007);
        self.dex();
        self.bne(&lbl);
    }

    fn draw_cloud(&mut self, ppu_addr: u16) {
        self.set_ppu_addr(ppu_addr);
        self.lda_i(TILE_CLOUD);
        self.sta_a(0x2007);
        self.sta_a(0x2007);
        self.sta_a(0x2007);
    }

    fn draw_test_bars(&mut self, nt_base: u16, t0: u8, t1: u8, t2: u8) {
        for (band_idx, tile) in [t0, t1, t2, t0].iter().enumerate() {
            let addr = nt_base + ((band_idx as u16) * 3) * 32;
            self.set_ppu_addr(addr);
            self.ldx_i(64);
            self.lda_i(*tile);
            let lbl = format!("tbar_{}_{nt_base:04x}_{band_idx}", self.bank_pos());
            self.label(&lbl);
            self.sta_a(0x2007);
            self.dex();
            self.bne(&lbl);
        }
    }
}

fn font_bitmap(ch: u8) -> [u8; 8] {
    match ch {
        b' ' => [0; 8],
        b'A' => [0x3C, 0x66, 0x66, 0x7E, 0x66, 0x66, 0x66, 0x00],
        b'B' => [0x7C, 0x66, 0x66, 0x7C, 0x66, 0x66, 0x7C, 0x00],
        b'C' => [0x3C, 0x66, 0x60, 0x60, 0x60, 0x66, 0x3C, 0x00],
        b'D' => [0x78, 0x6C, 0x66, 0x66, 0x66, 0x6C, 0x78, 0x00],
        b'E' => [0x7E, 0x60, 0x60, 0x78, 0x60, 0x60, 0x7E, 0x00],
        b'F' => [0x7E, 0x60, 0x60, 0x78, 0x60, 0x60, 0x60, 0x00],
        b'G' => [0x3C, 0x66, 0x60, 0x6E, 0x66, 0x66, 0x3E, 0x00],
        b'H' => [0x66, 0x66, 0x66, 0x7E, 0x66, 0x66, 0x66, 0x00],
        b'I' => [0x3C, 0x18, 0x18, 0x18, 0x18, 0x18, 0x3C, 0x00],
        b'J' => [0x1E, 0x0C, 0x0C, 0x0C, 0x0C, 0x6C, 0x38, 0x00],
        b'K' => [0x66, 0x6C, 0x78, 0x70, 0x78, 0x6C, 0x66, 0x00],
        b'L' => [0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x7E, 0x00],
        b'M' => [0x63, 0x77, 0x7F, 0x6B, 0x63, 0x63, 0x63, 0x00],
        b'N' => [0x66, 0x76, 0x7E, 0x7E, 0x6E, 0x66, 0x66, 0x00],
        b'O' => [0x3C, 0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x00],
        b'P' => [0x7C, 0x66, 0x66, 0x7C, 0x60, 0x60, 0x60, 0x00],
        b'Q' => [0x3C, 0x66, 0x66, 0x66, 0x6A, 0x6C, 0x36, 0x00],
        b'R' => [0x7C, 0x66, 0x66, 0x7C, 0x6C, 0x66, 0x66, 0x00],
        b'S' => [0x3C, 0x66, 0x60, 0x3C, 0x06, 0x66, 0x3C, 0x00],
        b'T' => [0x7E, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x00],
        b'U' => [0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x00],
        b'V' => [0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x18, 0x00],
        b'W' => [0x63, 0x63, 0x63, 0x6B, 0x7F, 0x77, 0x63, 0x00],
        b'X' => [0x66, 0x66, 0x3C, 0x18, 0x3C, 0x66, 0x66, 0x00],
        b'Y' => [0x66, 0x66, 0x66, 0x3C, 0x18, 0x18, 0x18, 0x00],
        b'Z' => [0x7E, 0x06, 0x0C, 0x18, 0x30, 0x60, 0x7E, 0x00],
        b'0' => [0x3C, 0x66, 0x6E, 0x76, 0x66, 0x66, 0x3C, 0x00],
        b'1' => [0x18, 0x38, 0x18, 0x18, 0x18, 0x18, 0x7E, 0x00],
        b'2' => [0x3C, 0x66, 0x06, 0x1C, 0x30, 0x60, 0x7E, 0x00],
        b'3' => [0x3C, 0x66, 0x06, 0x1C, 0x06, 0x66, 0x3C, 0x00],
        b'4' => [0x0C, 0x1C, 0x3C, 0x6C, 0x7E, 0x0C, 0x0C, 0x00],
        b'5' => [0x7E, 0x60, 0x7C, 0x06, 0x06, 0x66, 0x3C, 0x00],
        b'6' => [0x3C, 0x60, 0x7C, 0x66, 0x66, 0x66, 0x3C, 0x00],
        b'7' => [0x7E, 0x06, 0x0C, 0x18, 0x30, 0x30, 0x30, 0x00],
        b'8' => [0x3C, 0x66, 0x66, 0x3C, 0x66, 0x66, 0x3C, 0x00],
        b'9' => [0x3C, 0x66, 0x66, 0x3E, 0x06, 0x0C, 0x38, 0x00],
        b':' => [0x00, 0x18, 0x18, 0x00, 0x18, 0x18, 0x00, 0x00],
        b'-' => [0x00, 0x00, 0x00, 0x7E, 0x00, 0x00, 0x00, 0x00],
        b'+' => [0x00, 0x18, 0x18, 0x7E, 0x18, 0x18, 0x00, 0x00],
        b'/' => [0x02, 0x06, 0x0C, 0x18, 0x30, 0x60, 0x40, 0x00],
        b'.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x18, 0x00],
        b'!' => [0x18, 0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x00],
        b'(' => [0x0C, 0x18, 0x30, 0x30, 0x30, 0x18, 0x0C, 0x00],
        b')' => [0x30, 0x18, 0x0C, 0x0C, 0x0C, 0x18, 0x30, 0x00],
        b'[' => [0x3C, 0x30, 0x30, 0x30, 0x30, 0x30, 0x3C, 0x00],
        b']' => [0x3C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x3C, 0x00],
        b'>' => [0x30, 0x18, 0x0C, 0x06, 0x0C, 0x18, 0x30, 0x00],
        b'$' => [0x18, 0x3E, 0x58, 0x3C, 0x1A, 0x7C, 0x18, 0x00],
        b'%' => [0x62, 0x66, 0x0C, 0x18, 0x30, 0x66, 0x46, 0x00],
        _ => [0x7E, 0x42, 0x42, 0x42, 0x42, 0x42, 0x7E, 0x00],
    }
}

fn put_tile_in_bank(chr: &mut [u8], bank_1k: usize, tile_in_bank: u8, rows: &[&str; 8]) {
    let base = bank_1k * 1024 + (tile_in_bank as usize) * 16;
    for (r, row_str) in rows.iter().enumerate() {
        let mut lo = 0u8;
        let mut hi = 0u8;
        for (c, ch) in row_str.bytes().take(8).enumerate() {
            let val = match ch {
                b'.' | b' ' => 0u8,
                b'1' | b'#' => 1u8,
                b'2' | b'+' => 2u8,
                b'3' | b'*' => 3u8,
                _ => 0u8,
            };
            let bit = 7 - c;
            lo |= (val & 1) << bit;
            hi |= ((val >> 1) & 1) << bit;
        }
        chr[base + r] = lo;
        chr[base + 8 + r] = hi;
    }
}

fn write_2bpp_font_tile_abs(chr: &mut [u8], tile_abs: usize, bitmap: [u8; 8], fg_plane_hi: bool) {
    let base = tile_abs * 16;
    for (r, &bits) in bitmap.iter().enumerate() {
        chr[base + r] = bits;
        chr[base + 8 + r] = if fg_plane_hi { bits } else { 0 };
    }
}

fn write_common_font_and_ui_to_2k_bg_pair(chr: &mut [u8], bank0_1k: usize) {
    let abs_base = bank0_1k * 64;
    for code in 0x20u8..=0x5Fu8 {
        write_2bpp_font_tile_abs(chr, abs_base + code as usize, font_bitmap(code), true);
    }
    put_tile_in_bank(
        chr,
        bank0_1k,
        TILE_CHECKER_A,
        &[
            "11112222", "11112222", "11112222", "11112222", "22221111", "22221111", "22221111",
            "22221111",
        ],
    );
    put_tile_in_bank(
        chr,
        bank0_1k,
        TILE_CHECKER_B,
        &[
            "33331111", "33331111", "33331111", "33331111", "11113333", "11113333", "11113333",
            "11113333",
        ],
    );
    put_tile_in_bank(
        chr,
        bank0_1k,
        TILE_SOLID_C1,
        &[
            "11111111", "11111111", "11111111", "11111111", "11111111", "11111111", "11111111",
            "11111111",
        ],
    );
    put_tile_in_bank(
        chr,
        bank0_1k,
        TILE_SOLID_C2,
        &[
            "22222222", "22222222", "22222222", "22222222", "22222222", "22222222", "22222222",
            "22222222",
        ],
    );
    put_tile_in_bank(
        chr,
        bank0_1k,
        TILE_SOLID_C3,
        &[
            "33333333", "33333333", "33333333", "33333333", "33333333", "33333333", "33333333",
            "33333333",
        ],
    );
    put_tile_in_bank(
        chr,
        bank0_1k,
        TILE_GOAL_POLE,
        &[
            "...23...", "...23...", "...23...", "...23...", "...23...", "...23...", "...23...",
            "...23...",
        ],
    );
    put_tile_in_bank(
        chr,
        bank0_1k,
        TILE_GOAL_FLAG,
        &[
            "...33333", "...32223", "...3333.", "...23...", "...23...", "...23...", "...23...",
            "...23...",
        ],
    );
    put_tile_in_bank(
        chr,
        bank0_1k,
        TILE_BORDER_H,
        &[
            "........", "22222222", "33333333", "........", "........", "33333333", "22222222",
            "........",
        ],
    );
    put_tile_in_bank(
        chr,
        bank0_1k,
        TILE_BORDER_V,
        &[
            ".23..32.", ".23..32.", ".23..32.", ".23..32.", ".23..32.", ".23..32.", ".23..32.",
            ".23..32.",
        ],
    );
    put_tile_in_bank(
        chr,
        bank0_1k,
        TILE_BORDER_CORNER,
        &[
            ".333333.", "32222223", "32333323", "323..323", "323..323", "32333323", "32222223",
            ".333333.",
        ],
    );
    put_tile_in_bank(
        chr,
        bank0_1k,
        TILE_STAR,
        &[
            "...3....", "...3....", "..323...", "3323233.", "..323...", "...3....", "..3.3...",
            ".3...3..",
        ],
    );
    put_tile_in_bank(
        chr,
        bank0_1k,
        TILE_SPRING,
        &[
            "........", ".333333.", "22222222", "..1221..", "..2112..", ".122221.", "11111111",
            "33333333",
        ],
    );
    put_tile_in_bank(
        chr,
        bank0_1k,
        TILE_PILLAR,
        &[
            "32233223", "31233213", "31233213", "32233223", "31122113", "31122113", "32233223",
            "33333333",
        ],
    );
}

fn build_chr_rom() -> Vec<u8> {
    let mut chr = vec![0u8; TEST_GAME_CHR_SIZE];

    // -----------------------------------------------------------------
    // Biome BG 2KB Banks (mapped to PT0 $0000..$07FF via MMC3 R0 = 0 / 8 / 10)
    // -----------------------------------------------------------------
    // Bank pair 0..1: Stage 0 — Cobalt Meadow
    write_common_font_and_ui_to_2k_bg_pair(&mut chr, 0);
    put_tile_in_bank(
        &mut chr,
        0,
        TILE_GROUND_TOP,
        &[
            "33333333", "22222222", "22122212", "11111111", "33313331", "22212221", "22212221",
            "11111111",
        ],
    );
    put_tile_in_bank(
        &mut chr,
        0,
        TILE_GROUND_BRICK,
        &[
            "22212221", "22212221", "22212221", "11111111", "12221222", "12221222", "12221222",
            "11111111",
        ],
    );
    put_tile_in_bank(
        &mut chr,
        0,
        TILE_PLATFORM,
        &[
            "33333333", "22222222", "21322132", "21122112", "11111111", "........", "........",
            "........",
        ],
    );
    put_tile_in_bank(
        &mut chr,
        0,
        TILE_CLOUD,
        &[
            "..3333..", ".333333.", "33333333", "33333333", "22222222", ".222222.", "........",
            "........",
        ],
    );

    // Bank pair 8..9: Stage 1 — Cyber Cavern (neon crystal tiles)
    write_common_font_and_ui_to_2k_bg_pair(&mut chr, 8);
    put_tile_in_bank(
        &mut chr,
        8,
        TILE_GROUND_TOP,
        &[
            "33333333", "31122113", "22233222", "12111121", "22333322", "11222211", "22111122",
            "11111111",
        ],
    );
    put_tile_in_bank(
        &mut chr,
        8,
        TILE_GROUND_BRICK,
        &[
            "12222221", "12311321", "12133121", "12133121", "12311321", "12222221", "11111111",
            "........",
        ],
    );
    put_tile_in_bank(
        &mut chr,
        8,
        TILE_PLATFORM,
        &[
            "33333333", "21111112", "23322332", "11111111", "........", "........", "........",
            "........",
        ],
    );
    put_tile_in_bank(
        &mut chr,
        8,
        TILE_CLOUD,
        &[
            "...33...", "..3223..", ".321123.", "32133123", ".321123.", "..3223..", "...33...",
            "........",
        ],
    );

    // Bank pair 10..11: Stage 2 — Oxide Core (industrial steel grates)
    write_common_font_and_ui_to_2k_bg_pair(&mut chr, 10);
    put_tile_in_bank(
        &mut chr,
        10,
        TILE_GROUND_TOP,
        &[
            "33333333", "32132132", "21321321", "11111111", "33223322", "22112211", "11331133",
            "11111111",
        ],
    );
    put_tile_in_bank(
        &mut chr,
        10,
        TILE_GROUND_BRICK,
        &[
            "22332233", "21122112", "33223322", "11111111", "33113311", "22332233", "11221122",
            "11111111",
        ],
    );
    put_tile_in_bank(
        &mut chr,
        10,
        TILE_PLATFORM,
        &[
            "33333333", "13311331", "22222222", "13311331", "11111111", "........", "........",
            "........",
        ],
    );
    put_tile_in_bank(
        &mut chr,
        10,
        TILE_CLOUD,
        &[
            "33....33", "233..332", ".233332.", "..3223..", ".233332.", "233..332", "33....33",
            "........",
        ],
    );

    // -----------------------------------------------------------------
    // Animated BG 2KB Banks (mapped to PT0 $0800..$0FFF via MMC3 R1 = 2, 12, 14, 16)
    // Tile $80 lives at index 0 inside the 1KB bank mapped by R1
    // -----------------------------------------------------------------
    let anim_frames: [(usize, [&str; 8]); 4] = [
        (
            2,
            [
                "3322..11", "2332.11.", "11223322", "22112233", "11122233", "22111222", "11111111",
                "11221122",
            ],
        ),
        (
            12,
            [
                "..113322", ".11.2332", "22332211", "33221122", "22331112", "11222211", "11111111",
                "22112211",
            ],
        ),
        (
            14,
            [
                "113322..", "112332.1", "33221122", "11223322", "33111222", "22211122", "11111111",
                "12211221",
            ],
        ),
        (
            16,
            [
                "22..1133", "32.11.23", "11223322", "22332211", "12223311", "22112211", "11111111",
                "21122112",
            ],
        ),
    ];
    for (bank, pattern) in anim_frames {
        put_tile_in_bank(&mut chr, bank, TILE_ANIM_STRIP & 0x3F, &pattern);
    }

    // -----------------------------------------------------------------
    // Pattern Table 1 ($1000..=$1FFF): Sprites in CHR Banks 4..=7
    // Tile 0..255 in PT1 corresponds to absolute 1KB bank 4..7 (`abs_tile = 256 + tile`)
    // -----------------------------------------------------------------
    let put_spr = |chr: &mut [u8], tile_id: u8, rows: &[&str; 8]| {
        let bank = 4 + (tile_id as usize >> 6);
        let in_bank = tile_id & 0x3F;
        put_tile_in_bank(chr, bank, in_bank, rows);
    };

    put_spr(
        &mut chr,
        SPR_CURSOR,
        &[
            ".3......", ".33.....", ".323....", ".3223...", ".323....", ".33.....", ".3......",
            "........",
        ],
    );
    put_spr(
        &mut chr,
        SPR_HERO_IDLE,
        &[
            "..2222..", ".233332.", ".231132.", "..2222..", ".122221.", ".123321.", "..2..2..",
            ".11..11.",
        ],
    );
    put_spr(
        &mut chr,
        SPR_HERO_RUN1,
        &[
            "..2222..", ".233332.", ".231132.", "..2222..", ".122221.", "..2332..", ".12...2.",
            ".1....11",
        ],
    );
    put_spr(
        &mut chr,
        SPR_HERO_RUN2,
        &[
            "..2222..", ".233332.", ".231132.", "..2222..", "..22221.", ".12332..", ".2..12..",
            "11...1..",
        ],
    );
    put_spr(
        &mut chr,
        SPR_HERO_JUMP,
        &[
            "1.2222.1", "12333321", ".231132.", "..2222..", ".123321.", "..2..2..", ".1....1.",
            "........",
        ],
    );
    put_spr(
        &mut chr,
        SPR_COIN_0,
        &[
            "..2222..", ".233322.", "23322222", "23323222", "23323222", "23322222", ".222221.",
            "..1111..",
        ],
    );
    put_spr(
        &mut chr,
        SPR_COIN_1,
        &[
            "...22...", "..2332..", "..2322..", "..2322..", "..2322..", "..2222..", "..2212..",
            "...11...",
        ],
    );
    put_spr(
        &mut chr,
        SPR_ENEMY_0,
        &[
            "..1111..", ".122221.", "12311321", "12222221", "12233221", ".122221.", ".1.1.1..",
            "1......1",
        ],
    );
    put_spr(
        &mut chr,
        SPR_ENEMY_1,
        &[
            "..1111..", ".122221.", "12311321", "12222221", "12233221", ".122221.", "..1..1..",
            ".1....1.",
        ],
    );
    put_spr(
        &mut chr,
        SPR_HEART,
        &[
            ".22..22.", "23222222", "23222222", "22222222", ".222222.", "..2222..", "...22...",
            "........",
        ],
    );
    put_spr(
        &mut chr,
        SPR_OAM_BOX,
        &[
            "33333333", "32222223", "32333323", "32311323", "32311323", "32333323", "32222223",
            "33333333",
        ],
    );
    put_spr(
        &mut chr,
        SPR_BTN_HL,
        &[
            "33333333", "3......3", "3.2222.3", "3.2332.3", "3.2332.3", "3.2222.3", "3......3",
            "33333333",
        ],
    );
    put_spr(
        &mut chr,
        SPR_P2_SPARK,
        &[
            "...33...", "..3223..", ".321123.", "32133123", "32133123", ".321123.", "..3223..",
            "...33...",
        ],
    );
    put_spr(
        &mut chr,
        SPR_STAGE_BADGE,
        &[
            ".333333.", "32222223", "32333323", "32311323", "32333323", "32222223", ".333333.",
            "........",
        ],
    );

    let spr_off = 256usize;
    for d in 0u8..=9u8 {
        write_2bpp_font_tile_abs(
            &mut chr,
            spr_off + SPR_DIGIT_BASE as usize + d as usize,
            font_bitmap(b'0' + d),
            true,
        );
    }
    for (idx, ch) in b"PAUSED".iter().enumerate() {
        write_2bpp_font_tile_abs(
            &mut chr,
            spr_off + SPR_LETTER_P as usize + idx,
            font_bitmap(*ch),
            true,
        );
    }
    write_2bpp_font_tile_abs(
        &mut chr,
        spr_off + SPR_PASS_BADGE as usize,
        [0x00, 0x06, 0x0C, 0x18, 0xD8, 0x70, 0x20, 0x00], // Checkmark
        true,
    );
    write_2bpp_font_tile_abs(
        &mut chr,
        spr_off + SPR_FAIL_BADGE as usize,
        [0x00, 0x66, 0x3C, 0x18, 0x3C, 0x66, 0x00, 0x00], // Cross
        true,
    );

    // Tall 8x16 Sprite Pair in PT1 at 0x30 (top) + 0x31 (bottom)
    put_spr(
        &mut chr,
        0x30,
        &[
            "..3333..", ".322223.", "32311323", "32222223", ".323323.", "..2222..", ".133331.",
            "11322311",
        ],
    );
    put_spr(
        &mut chr,
        0x31,
        &[
            "1.2222.1", "..2332..", "..2222..", ".22..22.", ".2....2.", "22....22", "11....11",
            "........",
        ],
    );

    // Signature 1KB CHR verification banks 24 & 26
    chr[CHR_SIG_BANK24 as usize * 1024] = CHR_SIG_BANK24_VAL;
    chr[CHR_SIG_BANK26 as usize * 1024] = CHR_SIG_BANK26_VAL;

    chr
}

pub fn build_test_game_rom() -> Vec<u8> {
    let mut a = Asm6502::new();

    // Signature PRG Banks 4 and 5 (read via MMC3 R6/R7 in Modes 0 & 1)
    a.write_bank_bytes(4, 0, &[SIG_BANK4_BYTE0, SIG_BANK4_BYTE1, 0x04, 0xAA]);
    a.write_bank_bytes(5, 0, &[SIG_BANK5_BYTE0, SIG_BANK5_BYTE1, 0x05, 0x55]);

    // =================================================================
    // BANK 7 ($E000..=$FFFF, Fixed Last Bank): Boot, Main, NMI, IRQ, DMC
    // =================================================================
    a.switch_bank(7, 0xE000);

    a.label("reset");
    a.sei();
    a.cld();
    a.ldx_i(0xFF);
    a.txs();
    a.inx(); // X = 0
    a.stx_a(0x2000);
    a.stx_a(0x2001);
    a.stx_a(0x4010);
    a.stx_a(0xE000); // disable & clear MMC3 IRQ
    a.lda_i(0x40);
    a.sta_a(0x4017); // inhibit APU frame IRQ
    a.lda_i(0x80);
    a.sta_a(0xA001); // enable PRG-RAM R/W
    a.lda_i(0x00);
    a.sta_a(0xA000); // vertical mirroring

    // Default MMC3 mappings (PRG Mode 0, CHR Inversion 0)
    a.mmc3_bank(0, 0); // PT0 $0000..$07FF -> Stage 0 BG
    a.mmc3_bank(1, 2); // PT0 $0800..$0FFF -> Animated strip frame 0
    a.mmc3_bank(2, 4);
    a.mmc3_bank(3, 5);
    a.mmc3_bank(4, 6);
    a.mmc3_bank(5, 7);
    a.mmc3_bank(6, 0); // $8000 -> Bank 0
    a.mmc3_bank(7, 1); // $A000 -> Bank 1

    a.jsr("wait_vblank");

    // Clear ZP & internal RAM ($0000..$07FF), park OAM off-screen ($F8)
    a.ldx_i(0x00);
    a.label("clr_ram");
    a.lda_i(0x00);
    a.sta_ax(0x0000);
    a.sta_ax(0x0300);
    a.sta_ax(0x0400);
    a.sta_ax(0x0500);
    a.sta_ax(0x0600);
    a.sta_ax(0x0700);
    a.lda_i(0xF8);
    a.sta_ax(0x0200);
    a.inx();
    a.bne("clr_ram");

    a.jsr("wait_vblank");

    a.lda_i(0x1E);
    a.sta_z(ZP_PPUMASK_SHADOW);
    a.lda_i(0x02);
    a.sta_z(ZP_ACTIVE_CHR_BANK);
    a.lda_i(0x0F);
    a.sta_a(0x4015); // Enable Pulse1, Pulse2, Triangle, Noise

    a.jsr("init_sram");

    a.lda_i(MODE_TITLE);
    a.sta_z(ZP_MODE);
    a.lda_i(0x00);
    a.sta_z(ZP_MENU_CURSOR);
    a.jsr("enter_title");
    a.cli(); // Allow MMC3 Scanline IRQ & APU Frame IRQ cleanly!

    // -----------------------------------------------------------------
    // Main Frame Loop ($E000 fixed)
    // -----------------------------------------------------------------
    a.label("main_loop");
    a.lda_i(0x00);
    a.sta_z(ZP_NMI_READY);
    a.label("wait_nmi");
    a.lda_z(ZP_NMI_READY);
    a.beq("wait_nmi");

    // 16-bit frame counter
    a.inc_z(ZP_FRAME_LO);
    a.bne("frame_no_carry");
    a.inc_z(ZP_FRAME_HI);
    a.label("frame_no_carry");

    // Read fixed ROM byte $FF00 into ZP_CHEAT_PROBE for live Game Genie observation
    a.lda_a(CHEAT_PROBE_ADDR);
    a.sta_z(ZP_CHEAT_PROBE);

    // Poll Player 1 & Player 2 controllers
    a.jsr("read_controllers");

    // Auto-mute SFX envelope if timer expired
    a.lda_z(ZP_SFX_TIMER);
    a.beq("no_sfx_tick");
    a.dec_z(ZP_SFX_TIMER);
    a.bne("no_sfx_tick");
    a.lda_i(0x30);
    a.sta_a(0x4000);
    a.sta_a(0x4004);
    a.sta_a(0x400C);
    a.lda_i(0x00);
    a.sta_a(0x4008);
    a.label("no_sfx_tick");

    // Dispatch on ZP_MODE with proper MMC3 R6 PRG bank selection
    a.lda_z(ZP_MODE);
    a.cmp_i(MODE_TITLE);
    a.bne("chk_m1");
    a.jsr("update_title");
    a.jmp("main_loop");

    a.label("chk_m1");
    a.cmp_i(MODE_GAMEPLAY);
    a.bne("chk_m2");
    a.lda_i(0);
    a.jsr("switch_r6_safe");
    a.jsr("update_gameplay");
    a.jmp("main_loop");

    a.label("chk_m2");
    a.cmp_i(MODE_PPU_ROOM);
    a.bne("chk_m3");
    a.lda_i(2);
    a.jsr("switch_r6_safe");
    a.jsr("update_ppu_room");
    a.jmp("main_loop");

    a.label("chk_m3");
    a.cmp_i(MODE_SPRITE_ROOM);
    a.bne("chk_m4");
    a.lda_i(2);
    a.jsr("switch_r6_safe");
    a.jsr("update_sprite_room");
    a.jmp("main_loop");

    a.label("chk_m4");
    a.cmp_i(MODE_APU_LAB);
    a.bne("chk_m5");
    a.lda_i(3);
    a.jsr("switch_r6_safe");
    a.jsr("update_apu_lab");
    a.jmp("main_loop");

    a.label("chk_m5");
    a.cmp_i(MODE_INPUT_SRAM_LAB);
    a.bne("chk_m6");
    a.lda_i(3);
    a.jsr("switch_r6_safe");
    a.jsr("update_input_sram_lab");
    a.jmp("main_loop");

    a.label("chk_m6");
    a.lda_i(3);
    a.jsr("switch_r6_safe");
    a.jsr("update_system_suite");
    a.jmp("main_loop");

    // Safe bank switching helper (updates ZP_ACTIVE_PRG_BANK + MMC3 R6)
    a.label("switch_r6_safe");
    a.sta_z(ZP_ACTIVE_PRG_BANK);
    a.lda_i(0x06);
    a.sta_a(0x8000);
    a.lda_z(ZP_ACTIVE_PRG_BANK);
    a.sta_a(0x8001);
    a.rts();

    // Room entry trampolines from Title Menu
    a.label("go_gameplay");
    a.jsr("ppu_off");
    a.lda_i(0);
    a.jsr("switch_r6_safe");
    a.jmp("enter_gameplay");

    a.label("go_ppu_room");
    a.jsr("ppu_off");
    a.lda_i(2);
    a.jsr("switch_r6_safe");
    a.jmp("enter_ppu_room");

    a.label("go_sprite_room");
    a.jsr("ppu_off");
    a.lda_i(2);
    a.jsr("switch_r6_safe");
    a.jmp("enter_sprite_room");

    a.label("go_apu_lab");
    a.jsr("ppu_off");
    a.lda_i(3);
    a.jsr("switch_r6_safe");
    a.jmp("enter_apu_lab");

    a.label("go_input_lab");
    a.jsr("ppu_off");
    a.lda_i(3);
    a.jsr("switch_r6_safe");
    a.jmp("enter_input_sram_lab");

    a.label("go_system_suite");
    a.jsr("ppu_off");
    a.lda_i(3);
    a.jsr("switch_r6_safe");
    a.jmp("enter_system_suite");

    // -----------------------------------------------------------------
    // NMI & IRQ Handlers (Bank 7 Fixed)
    // -----------------------------------------------------------------
    a.label("nmi_handler");
    a.pha();
    a.txa();
    a.pha();
    a.tya();
    a.pha();

    // First PPU read: capture last frame Sprite-0 Hit (0x40) & Sprite Overflow (0x20) + clear VBL & w
    a.lda_a(0x2002);
    a.and_i(0x60);
    a.sta_z(ZP_PPU_STATUS_LATCH);

    // OAM DMA from $0200
    a.lda_i(0x00);
    a.sta_a(0x2003);
    a.lda_i(0x02);
    a.sta_a(0x4014);

    // Animated CHR bank R1 update (PT0 $0800..$0FFF) & restore R6
    a.lda_i(0x01);
    a.sta_a(0x8000);
    a.lda_z(ZP_ACTIVE_CHR_BANK);
    a.sta_a(0x8001);
    a.lda_i(0x06);
    a.sta_a(0x8000);
    a.lda_z(ZP_ACTIVE_PRG_BANK);
    a.sta_a(0x8001);

    // Apply live PPUMASK shadow (left-8 clipping, grayscale, RGB emphasis)
    a.lda_z(ZP_PPUMASK_SHADOW);
    a.sta_a(0x2001);

    // Scanline IRQ split vs unsplit scroll
    a.lda_z(ZP_SPLIT_ENABLE);
    a.beq("nmi_unsplit");

    // Top HUD stationary at (0, 0) in NT0, then arm MMC3 scanline counter
    a.lda_z(ZP_PPU_CTRL);
    a.sta_a(0x2000);
    a.lda_i(0x00);
    a.sta_a(0x2005);
    a.sta_a(0x2005);
    a.sta_a(0xE000); // clear & disable first
    a.lda_z(ZP_SPLIT_LINE);
    a.sta_a(0xC000);
    a.sta_a(0xC001);
    a.sta_a(0xE001);
    a.jmp("nmi_done");

    a.label("nmi_unsplit");
    a.sta_a(0xE000);
    a.lda_z(ZP_SCROLL_X_LO);
    a.sta_a(0x2005);
    a.lda_z(ZP_SCROLL_Y);
    a.sta_a(0x2005);
    a.lda_z(ZP_SCROLL_X_HI);
    a.and_i(0x01);
    a.ora_z(ZP_PPU_CTRL);
    a.sta_a(0x2000);

    a.label("nmi_done");
    a.lda_i(0x01);
    a.sta_z(ZP_NMI_READY);

    a.pla();
    a.tay();
    a.pla();
    a.tax();
    a.pla();
    a.rti();

    a.label("irq_handler");
    a.pha();
    a.txa();
    a.pha();

    // Disable & acknowledge MMC3 IRQ for the rest of this frame
    a.sta_a(0xE000);

    // Check $4015 (also clears APU Frame Counter IRQ flag 0x40 if set!)
    a.lda_a(0x4015);
    a.ora_z(ZP_APU_STATUS_LATCH);
    a.sta_z(ZP_APU_STATUS_LATCH);

    // Mid-frame scroll split into scrolled world region if active
    a.lda_z(ZP_SPLIT_ENABLE);
    a.beq("irq_no_split");
    a.lda_z(ZP_SCROLL_X_HI);
    a.and_i(0x01);
    a.ora_z(ZP_PPU_CTRL);
    a.sta_a(0x2000);
    a.bit_a(0x2002);
    a.lda_z(ZP_SCROLL_X_LO);
    a.sta_a(0x2005);
    a.lda_z(ZP_SCROLL_Y);
    a.sta_a(0x2005);

    a.label("irq_no_split");
    a.inc_z(ZP_IRQ_COUNT);

    a.pla();
    a.tax();
    a.pla();
    a.rti();

    // -----------------------------------------------------------------
    // Core Hardware Helpers (Bank 7 Fixed)
    // -----------------------------------------------------------------
    a.label("wait_vblank");
    a.bit_a(0x2002);
    a.bpl("wait_vblank");
    a.rts();

    a.label("read_controllers");
    a.lda_z(ZP_P1_BUTTONS);
    a.sta_z(ZP_PREV_BTN);
    a.lda_z(ZP_P2_BUTTONS);
    a.sta_z(ZP_PREV_P2_BTN);
    a.lda_i(0x01);
    a.sta_a(0x4016);
    a.lda_i(0x00);
    a.sta_a(0x4016);
    a.ldx_i(0x08);
    a.label("read_pad_loop");
    a.lda_a(0x4016);
    a.lsr_a();
    a.rol_z(ZP_P1_BUTTONS);
    a.lda_a(0x4017);
    a.lsr_a();
    a.rol_z(ZP_P2_BUTTONS);
    a.dex();
    a.bne("read_pad_loop");
    a.lda_z(ZP_PREV_BTN);
    a.eor_i(0xFF);
    a.and_z(ZP_P1_BUTTONS);
    a.sta_z(ZP_P1_PRESSED);
    a.lda_z(ZP_PREV_P2_BTN);
    a.eor_i(0xFF);
    a.and_z(ZP_P2_BUTTONS);
    a.sta_z(ZP_P2_PRESSED);
    a.rts();

    a.label("init_sram");
    a.lda_a(SRAM_SIG0);
    a.cmp_i(b'O');
    a.bne("sram_reset");
    a.lda_a(SRAM_SIG1);
    a.cmp_i(b'X');
    a.bne("sram_reset");
    a.lda_a(SRAM_SIG2);
    a.cmp_i(b'H');
    a.bne("sram_reset");
    a.lda_a(SRAM_SIG3);
    a.cmp_i(b'I');
    a.bne("sram_reset");
    a.lda_a(SRAM_HI_LO);
    a.eor_a(SRAM_HI_HI);
    a.eor_i(0x5A);
    a.cmp_a(SRAM_CSUM);
    a.beq("sram_valid");

    a.label("sram_reset");
    a.lda_i(b'O');
    a.sta_a(SRAM_SIG0);
    a.lda_i(b'X');
    a.sta_a(SRAM_SIG1);
    a.lda_i(b'H');
    a.sta_a(SRAM_SIG2);
    a.lda_i(b'I');
    a.sta_a(SRAM_SIG3);
    a.lda_i(0x00);
    a.sta_a(SRAM_HI_LO);
    a.sta_a(SRAM_HI_HI);
    a.sta_a(SRAM_BOOTS);
    a.lda_i(0x5A);
    a.sta_a(SRAM_CSUM);

    a.label("sram_valid");
    a.inc_a(SRAM_BOOTS);
    a.lda_a(SRAM_HI_LO);
    a.sta_z(ZP_HIGH_SCORE_LO);
    a.lda_a(SRAM_HI_HI);
    a.sta_z(ZP_HIGH_SCORE_HI);
    a.rts();

    // DMC DPCM sample trigger (plays 65-byte sample at $FC00, increments ZP_DMC_PLAY_COUNT)
    a.label("trigger_dmc_sample");
    a.jsr("trigger_dmc_sample_silent");
    a.inc_z(ZP_DMC_PLAY_COUNT);
    a.rts();

    a.label("trigger_dmc_sample_silent");
    a.lda_i(0x0F);
    a.sta_a(0x4015);
    a.lda_i(0x0F); // rate 15 (fastest), no loop, no DMC IRQ
    a.sta_a(0x4010);
    a.lda_i(0x28);
    a.sta_a(0x4011);
    a.lda_i(0xF0); // $C000 + 0xF0 * 64 = $FC00 in fixed Bank 7
    a.sta_a(0x4012);
    a.lda_i(0x04); // 4 * 16 + 1 = 65 bytes
    a.sta_a(0x4013);
    a.lda_i(0x1F); // Enable all 5 channels (starts DMC DMA)
    a.sta_a(0x4015);
    a.rts();

    // MMC3 PRG Mode 0 & Mode 1 Self-Test safely executing from fixed $E000 Bank 7
    // Returns Carry Clear on PASS, Carry Set on FAIL; always restores Mode 0 + R6=3, R7=1
    a.label("suite_test_prg_modes_bank7");
    // Mode 0: $8000=Bank4, $A000=Bank5
    a.mmc3_bank(6, 4);
    a.mmc3_bank(7, 5);
    a.lda_a(0x8000);
    a.cmp_i(SIG_BANK4_BYTE0);
    a.bne("prg_test_fail");
    a.lda_a(0x8001);
    a.cmp_i(SIG_BANK4_BYTE1);
    a.bne("prg_test_fail");
    a.lda_a(0xA000);
    a.cmp_i(SIG_BANK5_BYTE0);
    a.bne("prg_test_fail");
    // Swap $8000=Bank5, $A000=Bank4
    a.mmc3_bank(6, 5);
    a.mmc3_bank(7, 4);
    a.lda_a(0x8000);
    a.cmp_i(SIG_BANK5_BYTE0);
    a.bne("prg_test_fail");
    a.lda_a(0xA000);
    a.cmp_i(SIG_BANK4_BYTE0);
    a.bne("prg_test_fail");
    // Mode 1: $8000 bit 6 = 1 -> $C000 becomes switchable R6!
    a.lda_i(0x46);
    a.sta_a(0x8000);
    a.lda_i(0x04);
    a.sta_a(0x8001); // $C000 -> Bank 4
    a.lda_a(0xC000);
    a.cmp_i(SIG_BANK4_BYTE0);
    a.bne("prg_test_fail");
    a.lda_i(0x05);
    a.sta_a(0x8001); // $C000 -> Bank 5
    a.lda_a(0xC000);
    a.cmp_i(SIG_BANK5_BYTE0);
    a.bne("prg_test_fail");
    // Restore Mode 0 with R6=3, R7=1
    a.mmc3_bank(6, 3);
    a.mmc3_bank(7, 1);
    a.clc();
    a.rts();

    a.label("prg_test_fail");
    a.mmc3_bank(6, 3);
    a.mmc3_bank(7, 1);
    a.sec();
    a.rts();

    // Fixed data in Bank 7:
    // - $FC00..=$FC40 (offset 0x1C00): 65-byte varied DPCM waveform
    // - $FF00 (offset 0x1F00): CHEAT_PROBE_ADDR default 0x00
    let mut dpcm_sample = [0u8; 65];
    let wave = [0xFFu8, 0xFF, 0xEA, 0xAA, 0x54, 0x00, 0x00, 0x55];
    for (i, slot) in dpcm_sample.iter_mut().enumerate() {
        *slot = wave[i % wave.len()];
    }
    a.write_bank_bytes(7, 0x1C00, &dpcm_sample);
    a.write_bank_bytes(7, 0x1F00, &[0x00]);

    // =================================================================
    // BANK 6 ($C000..=$DFFF, Fixed Second-Last Bank):
    // Shared PPU/OAM/Text/SRAM/SFX/Music + Title Screen (Mode 0)
    // =================================================================
    a.switch_bank(6, 0xC000);

    a.label("update_sram_highscore");
    a.lda_z(ZP_SCORE_HI);
    a.cmp_a(SRAM_HI_HI);
    a.bcc("sram_hi_done");
    a.bne("sram_hi_store");
    a.lda_z(ZP_SCORE_LO);
    a.cmp_a(SRAM_HI_LO);
    a.bcc("sram_hi_done");
    a.beq("sram_hi_done");
    a.label("sram_hi_store");
    a.lda_z(ZP_SCORE_LO);
    a.sta_a(SRAM_HI_LO);
    a.sta_z(ZP_HIGH_SCORE_LO);
    a.lda_z(ZP_SCORE_HI);
    a.sta_a(SRAM_HI_HI);
    a.sta_z(ZP_HIGH_SCORE_HI);
    a.lda_a(SRAM_HI_LO);
    a.eor_a(SRAM_HI_HI);
    a.eor_i(0x5A);
    a.sta_a(SRAM_CSUM);
    a.label("sram_hi_done");
    a.rts();

    a.label("clear_oam_shadow");
    a.ldx_i(0x00);
    a.lda_i(0xF8);
    a.label("clr_oam_loop");
    a.sta_ax(0x0200);
    a.inx();
    a.inx();
    a.inx();
    a.inx();
    a.bne("clr_oam_loop");
    a.rts();

    a.label("ppu_off");
    a.lda_i(0x00);
    a.sta_a(0x2000);
    a.sta_a(0x2001);
    a.sta_a(0xE000); // ensure scanline IRQ disabled when blanking
    a.sta_z(ZP_SCROLL_X_LO);
    a.sta_z(ZP_SCROLL_X_HI);
    a.sta_z(ZP_SCROLL_Y);
    a.jsr("wait_vblank");
    a.rts();

    a.label("ppu_on");
    a.jsr("wait_vblank");
    a.bit_a(0x2002);
    a.lda_z(ZP_SCROLL_X_LO);
    a.sta_a(0x2005);
    a.lda_z(ZP_SCROLL_Y);
    a.sta_a(0x2005);
    a.lda_z(ZP_PPU_CTRL);
    a.bne("ppu_ctrl_set");
    a.lda_i(0x88);
    a.label("ppu_ctrl_set");
    a.sta_z(ZP_PPU_CTRL);
    a.ora_z(ZP_SCROLL_X_HI);
    a.sta_a(0x2000);
    a.lda_z(ZP_PPUMASK_SHADOW);
    a.sta_a(0x2001);
    a.rts();

    a.label("clear_nametables");
    a.sta_z(ZP_TMP0);
    a.bit_a(0x2002);
    a.lda_i(0x20);
    a.sta_a(0x2006);
    a.lda_i(0x00);
    a.sta_a(0x2006);
    a.ldy_i(0x08);
    a.ldx_i(0x00);
    a.lda_z(ZP_TMP0);
    a.label("clr_nt_loop");
    a.sta_a(0x2007);
    a.inx();
    a.bne("clr_nt_loop");
    a.dey();
    a.bne("clr_nt_loop");
    a.lda_i(0x23);
    a.sta_a(0x2006);
    a.lda_i(0xC0);
    a.sta_a(0x2006);
    a.ldx_i(0x40);
    a.lda_i(0x00);
    a.label("clr_attr0");
    a.sta_a(0x2007);
    a.dex();
    a.bne("clr_attr0");
    a.lda_i(0x27);
    a.sta_a(0x2006);
    a.lda_i(0xC0);
    a.sta_a(0x2006);
    a.ldx_i(0x40);
    a.label("clr_attr1");
    a.sta_a(0x2007);
    a.dex();
    a.bne("clr_attr1");
    a.rts();

    a.label("load_palette");
    a.bit_a(0x2002);
    a.lda_i(0x3F);
    a.sta_a(0x2006);
    a.lda_i(0x00);
    a.sta_a(0x2006);
    a.ldy_i(0x00);
    a.label("ld_pal_loop");
    a.lda_iy(ZP_PTR_LO);
    a.sta_a(0x2007);
    a.iny();
    a.cpy_i(32);
    a.bne("ld_pal_loop");
    a.rts();

    a.label("draw_str");
    a.ldy_i(0x00);
    a.label("draw_str_loop");
    a.lda_iy(ZP_PTR_LO);
    a.beq("draw_str_done");
    a.sta_a(0x2007);
    a.iny();
    a.bne("draw_str_loop");
    a.label("draw_str_done");
    a.rts();

    a.label("byte_to_dec");
    a.ldx_i(0x00);
    a.stx_z(ZP_DIGITS_HUNDREDS);
    a.stx_z(ZP_DIGITS_TENS);
    a.label("b2d_100");
    a.cmp_i(100);
    a.bcc("b2d_10");
    a.sec();
    a.sbc_i(100);
    a.inc_z(ZP_DIGITS_HUNDREDS);
    a.jmp("b2d_100");
    a.label("b2d_10");
    a.cmp_i(10);
    a.bcc("b2d_1");
    a.sec();
    a.sbc_i(10);
    a.inc_z(ZP_DIGITS_TENS);
    a.jmp("b2d_10");
    a.label("b2d_1");
    a.sta_z(ZP_DIGITS_ONES);
    a.rts();

    a.label("draw_dec3");
    a.jsr("byte_to_dec");
    a.lda_z(ZP_DIGITS_HUNDREDS);
    a.clc();
    a.adc_i(b'0');
    a.sta_a(0x2007);
    a.lda_z(ZP_DIGITS_TENS);
    a.clc();
    a.adc_i(b'0');
    a.sta_a(0x2007);
    a.lda_z(ZP_DIGITS_ONES);
    a.clc();
    a.adc_i(b'0');
    a.sta_a(0x2007);
    a.rts();

    // SFX Triggers
    a.label("sfx_blip");
    a.lda_i(0x9C);
    a.sta_a(0x4000);
    a.lda_i(0x00);
    a.sta_a(0x4001);
    a.lda_i(0xA8);
    a.sta_a(0x4002);
    a.lda_i(0x10);
    a.sta_a(0x4003);
    a.lda_i(0x06);
    a.sta_z(ZP_SFX_TIMER);
    a.inc_z(ZP_SFX_COUNT);
    a.rts();

    a.label("sfx_jump");
    a.lda_i(0x5E);
    a.sta_a(0x4000);
    a.lda_i(0xC9);
    a.sta_a(0x4001);
    a.lda_i(0x60);
    a.sta_a(0x4002);
    a.lda_i(0x21);
    a.sta_a(0x4003);
    a.lda_i(0x0E);
    a.sta_z(ZP_SFX_TIMER);
    a.inc_z(ZP_SFX_COUNT);
    a.rts();

    a.label("sfx_coin");
    a.lda_i(0x9F);
    a.sta_a(0x4004);
    a.lda_i(0x00);
    a.sta_a(0x4005);
    a.lda_i(0x54);
    a.sta_a(0x4006);
    a.lda_i(0x20);
    a.sta_a(0x4007);
    a.lda_i(0x12);
    a.sta_z(ZP_SFX_TIMER);
    a.inc_z(ZP_SFX_COUNT);
    a.rts();

    a.label("sfx_hurt");
    a.lda_i(0x1F);
    a.sta_a(0x400C);
    a.lda_i(0x0B);
    a.sta_a(0x400E);
    a.lda_i(0x38);
    a.sta_a(0x400F);
    a.lda_i(0x10);
    a.sta_z(ZP_SFX_TIMER);
    a.inc_z(ZP_SFX_COUNT);
    a.rts();

    a.label("sfx_stomp");
    a.lda_i(0x5F);
    a.sta_a(0x4000);
    a.lda_i(0x82);
    a.sta_a(0x4001);
    a.lda_i(0x48);
    a.sta_a(0x4002);
    a.lda_i(0x18);
    a.sta_a(0x4003);
    a.lda_i(0x0C);
    a.sta_z(ZP_SFX_TIMER);
    a.inc_z(ZP_SFX_COUNT);
    a.jmp("trigger_dmc_sample");

    // Helper: draw_row_digits_3x (writes ZP_DIGITS_* to OAM at Y=A, palette=tmp0, x=tmp1)
    a.label("oam_write_dec3");
    a.sta_z(ZP_TMP2); // Y
    a.jsr("byte_to_dec");
    a.ldy_z(ZP_OAM_IDX);
    a.lda_z(ZP_TMP2);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_DIGITS_HUNDREDS);
    a.clc();
    a.adc_i(SPR_DIGIT_BASE);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_TMP0);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_TMP1);
    a.sta_ay(0x0200);
    a.iny();

    a.lda_z(ZP_TMP2);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_DIGITS_TENS);
    a.clc();
    a.adc_i(SPR_DIGIT_BASE);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_TMP0);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_TMP1);
    a.clc();
    a.adc_i(8);
    a.sta_ay(0x0200);
    a.iny();

    a.lda_z(ZP_TMP2);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_DIGITS_ONES);
    a.clc();
    a.adc_i(SPR_DIGIT_BASE);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_TMP0);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_TMP1);
    a.clc();
    a.adc_i(16);
    a.sta_ay(0x0200);
    a.iny();
    a.sty_z(ZP_OAM_IDX);
    a.rts();

    // -----------------------------------------------------------------
    // MODE 0: TITLE SCREEN (Fixed Bank 6)
    // -----------------------------------------------------------------
    a.label("enter_title");
    a.jsr("ppu_off");
    a.lda_i(MODE_TITLE);
    a.sta_z(ZP_MODE);
    a.lda_i(0x00);
    a.sta_z(ZP_PAUSED);
    a.sta_z(ZP_SPLIT_ENABLE);
    a.sta_z(ZP_MIRROR_MODE);
    a.sta_a(0xA000); // Vertical mirroring
    a.sta_a(0x4008); // silence triangle
    a.lda_i(0x40);
    a.sta_a(0x4017); // ensure APU frame IRQ off
    a.lda_i(0x88);
    a.sta_z(ZP_PPU_CTRL);
    a.lda_i(0x1E);
    a.sta_z(ZP_PPUMASK_SHADOW);
    a.mmc3_bank(0, 0);
    a.mmc3_bank(1, 2);
    a.mmc3_bank(2, 4);
    a.mmc3_bank(3, 5);
    a.mmc3_bank(4, 6);
    a.mmc3_bank(5, 7);
    a.lda_i(0x02);
    a.sta_z(ZP_ACTIVE_CHR_BANK);
    a.jsr("clear_oam_shadow");

    a.load_pal_lbl("pal_title");
    a.lda_i(TILE_SKY);
    a.jsr("clear_nametables");
    a.jsr("draw_title_border");

    // Banner attributes Row 4..7 (palette 1 = gold) and stats Row 8..11 (palette 2 = mint)
    a.bit_a(0x2002);
    a.lda_i(0x23);
    a.sta_a(0x2006);
    a.lda_i(0xC8);
    a.sta_a(0x2006);
    a.ldx_i(8);
    a.lda_i(0x55);
    a.label("t_attr1");
    a.sta_a(0x2007);
    a.dex();
    a.bne("t_attr1");

    a.lda_i(0x23);
    a.sta_a(0x2006);
    a.lda_i(0xD0);
    a.sta_a(0x2006);
    a.ldx_i(8);
    a.lda_i(0xAA);
    a.label("t_attr2");
    a.sta_a(0x2007);
    a.dex();
    a.bne("t_attr2");

    // Title strings
    a.set_ppu_addr(0x20AA); // Row 5, Col 10
    a.draw_str_lbl("str_title_banner");
    a.set_ppu_addr(0x20E5); // Row 7, Col 5
    a.draw_str_lbl("str_title_sub");

    // SRAM stats line (Row 10, Col 5)
    a.set_ppu_addr(0x2145);
    a.draw_str_lbl("str_hi_prefix");
    a.lda_z(ZP_HIGH_SCORE_LO);
    a.jsr("draw_dec3");
    a.draw_str_lbl("str_boot_prefix");
    a.lda_a(SRAM_BOOTS);
    a.jsr("draw_dec3");

    // 6 Menu options at Rows 13, 15, 17, 19, 21, 23 (Col 7)
    a.set_ppu_addr(0x21A7);
    a.draw_str_lbl("str_menu_0");
    a.set_ppu_addr(0x21E7);
    a.draw_str_lbl("str_menu_1");
    a.set_ppu_addr(0x2227);
    a.draw_str_lbl("str_menu_2");
    a.set_ppu_addr(0x2267);
    a.draw_str_lbl("str_menu_3");
    a.set_ppu_addr(0x22A7);
    a.draw_str_lbl("str_menu_4");
    a.set_ppu_addr(0x22E7);
    a.draw_str_lbl("str_menu_5");

    // Footer hint Row 26, Col 4
    a.set_ppu_addr(0x2344);
    a.draw_str_lbl("str_title_hint");

    a.jsr("ppu_on");
    a.rts();

    a.label("draw_title_border");
    a.set_ppu_addr(0x2042); // Row 2
    a.lda_i(TILE_BORDER_CORNER);
    a.sta_a(0x2007);
    a.ldx_i(26);
    a.lda_i(TILE_BORDER_H);
    a.label("tb_top");
    a.sta_a(0x2007);
    a.dex();
    a.bne("tb_top");
    a.lda_i(TILE_BORDER_CORNER);
    a.sta_a(0x2007);

    a.set_ppu_addr(0x2382); // Row 28
    a.lda_i(TILE_BORDER_CORNER);
    a.sta_a(0x2007);
    a.ldx_i(26);
    a.lda_i(TILE_BORDER_H);
    a.label("tb_bot");
    a.sta_a(0x2007);
    a.dex();
    a.bne("tb_bot");
    a.lda_i(TILE_BORDER_CORNER);
    a.sta_a(0x2007);

    a.set_ppu_addr(0x20A6);
    a.lda_i(TILE_STAR);
    a.sta_a(0x2007);
    a.set_ppu_addr(0x20B9);
    a.lda_i(TILE_STAR);
    a.sta_a(0x2007);
    a.rts();

    a.label("update_title");
    // Cursor Y = cursor * 16 + 103 (Row 13 * 8 - 1 = 103)
    a.lda_z(ZP_MENU_CURSOR);
    a.asl_a();
    a.asl_a();
    a.asl_a();
    a.asl_a();
    a.clc();
    a.adc_i(103);
    a.sta_a(0x0200);
    a.lda_i(SPR_CURSOR);
    a.sta_a(0x0201);
    a.lda_i(0x02);
    a.sta_a(0x0202);
    a.lda_i(44);
    a.sta_a(0x0203);

    // Decorative runner sprite near top-right of banner
    a.lda_i(39);
    a.sta_a(0x0204);
    a.lda_z(ZP_FRAME_LO);
    a.and_i(0x08);
    a.beq("title_hero_f0");
    a.lda_i(SPR_HERO_RUN1);
    a.jmp("title_hero_set");
    a.label("title_hero_f0");
    a.lda_i(SPR_HERO_RUN2);
    a.label("title_hero_set");
    a.sta_a(0x0205);
    a.lda_i(0x00);
    a.sta_a(0x0206);
    a.lda_i(212);
    a.sta_a(0x0207);

    // Down / Select advances cursor 0..=5
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_DOWN | BTN_SELECT);
    a.beq("title_chk_up");
    a.inc_z(ZP_MENU_CURSOR);
    a.lda_z(ZP_MENU_CURSOR);
    a.cmp_i(6);
    a.bcc("title_moved");
    a.lda_i(0);
    a.sta_z(ZP_MENU_CURSOR);
    a.label("title_moved");
    a.jsr("sfx_blip");
    a.jmp("title_chk_go");

    a.label("title_chk_up");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_UP);
    a.beq("title_chk_go");
    a.lda_z(ZP_MENU_CURSOR);
    a.bne("title_up_dec");
    a.lda_i(6);
    a.label("title_up_dec");
    a.sec();
    a.sbc_i(1);
    a.sta_z(ZP_MENU_CURSOR);
    a.jsr("sfx_blip");

    a.label("title_chk_go");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_START | BTN_A);
    a.beq("title_done");
    a.jsr("sfx_coin");
    a.lda_z(ZP_MENU_CURSOR);
    a.bne("tgo1");
    a.jmp("go_gameplay");
    a.label("tgo1");
    a.cmp_i(1);
    a.bne("tgo2");
    a.jmp("go_ppu_room");
    a.label("tgo2");
    a.cmp_i(2);
    a.bne("tgo3");
    a.jmp("go_sprite_room");
    a.label("tgo3");
    a.cmp_i(3);
    a.bne("tgo4");
    a.jmp("go_apu_lab");
    a.label("tgo4");
    a.cmp_i(4);
    a.bne("tgo5");
    a.jmp("go_input_lab");
    a.label("tgo5");
    a.jmp("go_system_suite");

    a.label("title_done");
    a.rts();

    // Shared strings & read-only palettes in fixed Bank 6
    a.label("pal_title");
    a.data(&[
        // BG Palettes 0..3
        0x0F, 0x01, 0x21, 0x30, // P0: deep black, navy, cyan, white
        0x0F, 0x07, 0x27, 0x37, // P1: black, brown, gold, cream
        0x0F, 0x1A, 0x2A, 0x30, // P2: black, green, mint, white
        0x0F, 0x06, 0x16, 0x36, // P3: black, crimson, coral, rose
        // Sprite Palettes 0..3
        0x0F, 0x02, 0x21, 0x30, // S0: Hero cyan/white
        0x0F, 0x06, 0x16, 0x30, // S1: Red/Heart
        0x0F, 0x17, 0x27, 0x37, // S2: Gold Cursor/Coin/P2
        0x0F, 0x0A, 0x1A, 0x30, // S3: Green Drone/Pass
    ]);

    a.label("attr_quad_vals");
    a.data(&[0x00, 0x55, 0xAA, 0xFF]);

    a.label("bit_masks");
    a.data(&[0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80]);

    a.label("bit_masks_msb");
    a.data(&[0x80, 0x40, 0x20, 0x10, 0x08, 0x04, 0x02, 0x01]);

    a.label("btn_oam_x");
    a.data(&[32, 56, 80, 112, 144, 168, 192, 216]);

    a.label("music_tri_lo");
    a.data(&[0x55, 0x3F, 0x1F, 0x3F, 0xFD, 0x3F, 0x1F, 0xAA]);
    a.label("music_tri_hi");
    a.data(&[0x11, 0x11, 0x11, 0x11, 0x10, 0x11, 0x11, 0x11]);
    a.label("music_p2_lo");
    a.data(&[0xD5, 0xA9, 0x8E, 0xA9, 0x7E, 0x8E, 0xA9, 0xD5]);

    a.label("str_title_banner");
    a.ascii("OXIDE RUNNER");
    a.label("str_title_sub");
    a.ascii("MMC3 SYSTEM TEST SUITE");
    a.label("str_hi_prefix");
    a.ascii("SRAM HI: ");
    a.label("str_boot_prefix");
    a.ascii("  BOOTS: ");
    a.label("str_menu_0");
    a.ascii("PLAY 3-STAGE GAME");
    a.label("str_menu_1");
    a.ascii("PPU RASTER + OVERSCAN");
    a.label("str_menu_2");
    a.ascii("64-SPRITE + 8X16 LAB");
    a.label("str_menu_3");
    a.ascii("5-CH APU + DMC LAB");
    a.label("str_menu_4");
    a.ascii("P1/P2 + 8K SRAM LAB");
    a.label("str_menu_5");
    a.ascii("FULL HARDWARE SUITE");
    a.label("str_title_hint");
    a.ascii("UP/DN:MOVE  A/START:GO");

    a.label("str_stage_hud");
    a.ascii("STG  LIFE   COIN     SCORE");

    a.label("str_ppu_hdr");
    a.ascii("PPU RASTER+MIRROR+MASK");
    a.label("str_ppu_nt1");
    a.ascii("NAMETABLE 1 [$2400] SEAM");
    a.label("str_ppu_back");
    a.ascii("A:SPLIT B:MASK ST:MIR SEL:BK");

    a.label("str_spr_hdr");
    a.ascii("64-SPRITE+OVFL+8X16 LAB");
    a.label("str_spr_hint");
    a.ascii("A:FLP UP:OVF L:PRI R:8X16");

    a.label("str_apu_hdr");
    a.ascii("APU 5-CH + DMC + FRAME IRQ");
    a.label("str_apu_0");
    a.ascii("PULSE 1 [25% SWEEP]");
    a.label("str_apu_1");
    a.ascii("PULSE 2 [50% CHIME]");
    a.label("str_apu_2");
    a.ascii("TRIANGLE[LINEAR BASS]");
    a.label("str_apu_3");
    a.ascii("NOISE   [B:METALLIC]");
    a.label("str_apu_4");
    a.ascii("DMC     [DPCM SAMPLE DMA]");
    a.label("str_apu_5");
    a.ascii("5-CH MIX + FRAME IRQ");
    a.label("str_apu_hint");
    a.ascii("UP/DN:SEL A:PLAY SEL:BACK");

    a.label("str_in_hdr");
    a.ascii("P1/P2 + 8KB SRAM + CHEAT");
    a.label("str_in_btns");
    a.ascii("A  B  SEL STA UP DN LT RT");
    a.label("str_in_p1");
    a.ascii("P1");
    a.label("str_in_p2");
    a.ascii("P2");
    a.label("str_boots_line");
    a.ascii("BOOTS: ");
    a.label("str_cheat_line");
    a.ascii("CHEAT $FF00: ");
    a.label("str_in_hint");
    a.ascii("P1/P2:TEST A:+HI SEL:BACK");

    a.label("str_suite_hdr");
    a.ascii("MMC3 HARDWARE VERIFY SUITE");
    a.label("str_suite_0");
    a.ascii("1 CPU 6502 + UNOFFICIAL");
    a.label("str_suite_1");
    a.ascii("2 2K RAM + 8K PRG-SRAM");
    a.label("str_suite_2");
    a.ascii("3 MMC3 PRG MODE 0 AND 1");
    a.label("str_suite_3");
    a.ascii("4 MMC3 CHR + INVERSION");
    a.label("str_suite_4");
    a.ascii("5 MMC3 V/H MIRRORING");
    a.label("str_suite_5");
    a.ascii("6 PPU SPR0 + 9-OVF HIT");
    a.label("str_suite_6");
    a.ascii("7 MMC3 SCANLINE IRQ");
    a.label("str_suite_7");
    a.ascii("8 APU 5-CH + DMC DMA");
    a.label("str_suite_hint");
    a.ascii("PASS MASK:        A:RERUN");

    // =================================================================
    // BANK 1 ($A000..=$BFFF, Mapped in Slot 1 via R7 = 1):
    // 3-Stage Biome Palettes, Geometry & Ground Builders
    // =================================================================
    a.switch_bank(1, 0xA000);

    a.label("pal_stage_0"); // Cobalt Meadow ($21 sky, full 256px)
    a.data(&[
        0x21, 0x11, 0x2C, 0x30, 0x21, 0x07, 0x17, 0x27, 0x21, 0x0A, 0x1A, 0x2A, 0x21, 0x0F, 0x27,
        0x30, // Sprites
        0x21, 0x0F, 0x12, 0x30, 0x21, 0x0F, 0x16, 0x36, 0x21, 0x07, 0x27, 0x37, 0x21, 0x0F, 0x24,
        0x34,
    ]);

    a.label("pal_stage_1"); // Cyber Cavern ($0F dark backdrop + PPUMASK $18 left-8 clip!)
    a.data(&[
        0x0F, 0x01, 0x11, 0x2C, 0x0F, 0x03, 0x13, 0x23, 0x0F, 0x0C, 0x1C, 0x3C, 0x0F, 0x01, 0x21,
        0x30, // Sprites
        0x0F, 0x02, 0x21, 0x30, 0x0F, 0x06, 0x16, 0x36, 0x0F, 0x17, 0x27, 0x37, 0x0F, 0x04, 0x24,
        0x34,
    ]);

    a.label("pal_stage_2"); // Oxide Core ($06 reactor fortress)
    a.data(&[
        0x07, 0x06, 0x16, 0x27, 0x07, 0x00, 0x10, 0x20, 0x07, 0x08, 0x18, 0x28, 0x07, 0x0F, 0x27,
        0x30, // Sprites
        0x07, 0x02, 0x21, 0x30, 0x07, 0x06, 0x16, 0x36, 0x07, 0x17, 0x27, 0x37, 0x07, 0x0A, 0x2A,
        0x3A,
    ]);

    // 4 Platforms: [x0_lo, x0_hi, x1_lo, x1_hi, hero_y]
    a.label("plat_x0_lo");
    a.data(&[90, 202, 42, 146]);
    a.label("plat_x0_hi");
    a.data(&[0, 0, 1, 1]);
    a.label("plat_x1_lo");
    a.data(&[160, 16, 128, 216]);
    a.label("plat_x1_hi");
    a.data(&[0, 1, 1, 1]);
    a.label("plat_hero_y");
    a.data(&[136, 120, 136, 112]);

    // 8 Coins (Coin 0 right in initial walk path!)
    a.label("coin_x_lo");
    a.data(&[88, 128, 224, 248, 64, 96, 176, 196]);
    a.label("coin_x_hi");
    a.data(&[0, 0, 0, 0, 1, 1, 1, 1]);
    a.label("coin_y");
    a.data(&[174, 134, 118, 118, 134, 134, 110, 110]);

    // Stage ground builder (draws top surface row 23, brick rows 24..27, animated liquid strip row 28, brick row 29)
    a.label("draw_stage_ground");
    a.sta_z(ZP_TMP0);
    a.bit_a(0x2002);
    a.lda_z(ZP_TMP0);
    a.sta_a(0x2006);
    a.stx_a(0x2006);
    a.ldx_i(32);
    a.lda_i(TILE_GROUND_TOP);
    a.label("gnd_top");
    a.sta_a(0x2007);
    a.dex();
    a.bne("gnd_top");
    a.ldx_i(128); // 4 rows brick
    a.lda_i(TILE_GROUND_BRICK);
    a.label("gnd_brick");
    a.sta_a(0x2007);
    a.dex();
    a.bne("gnd_brick");
    a.ldx_i(32); // 1 row animated R1 liquid/energy strip
    a.lda_i(TILE_ANIM_STRIP);
    a.label("gnd_strip");
    a.sta_a(0x2007);
    a.dex();
    a.bne("gnd_strip");
    a.ldx_i(32); // 1 bottom row brick
    a.lda_i(TILE_GROUND_BRICK);
    a.label("gnd_bot");
    a.sta_a(0x2007);
    a.dex();
    a.bne("gnd_bot");
    a.rts();

    // =================================================================
    // BANK 0 ($8000..=$9FFF, Active during MODE_GAMEPLAY = 1):
    // 3-Stage Platformer + IRQ Split HUD + Enemy Stomp + P2 Co-Op + Spring
    // =================================================================
    a.switch_bank(0, 0x8000);

    a.label("enter_gameplay");
    a.lda_i(MODE_GAMEPLAY);
    a.sta_z(ZP_MODE);
    a.lda_i(0);
    a.sta_z(ZP_SCORE_LO);
    a.sta_z(ZP_SCORE_HI);
    a.sta_z(ZP_COINS_COLLECTED);
    a.sta_z(ZP_STOMP_COUNT);
    a.sta_z(ZP_STAGE_INDEX);
    a.sta_z(ZP_PAUSED);
    a.sta_z(ZP_P2_ACTIVE);
    a.sta_z(ZP_ENEMY_INV_HIT);
    a.sta_z(ZP_MUSIC_STEP);
    a.sta_z(ZP_IRQ_COUNT);
    a.lda_i(1);
    a.sta_z(ZP_MUSIC_ACTIVE);
    a.lda_i(3);
    a.sta_z(ZP_LIVES);
    a.jmp("load_gameplay_stage_from_enter");

    a.label("gp_advance_stage");
    a.jsr("ppu_off");
    a.inc_z(ZP_STAGE_INDEX);
    a.lda_z(ZP_STAGE_INDEX);
    a.cmp_i(3);
    a.bcc("load_gameplay_stage_from_enter");
    a.lda_i(0);
    a.sta_z(ZP_STAGE_INDEX);

    a.label("load_gameplay_stage_from_enter");
    a.lda_i(40);
    a.sta_z(ZP_PLAYER_X);
    a.lda_i(176);
    a.sta_z(ZP_PLAYER_Y);
    a.sta_z(ZP_PREV_PLAYER_Y);
    a.lda_i(0);
    a.sta_z(ZP_PLAYER_VY);
    a.sta_z(ZP_CAMERA_X_LO);
    a.sta_z(ZP_CAMERA_X_HI);
    a.sta_z(ZP_COIN_MASK);
    a.sta_z(ZP_FACING);
    a.sta_z(ZP_INVULN);
    a.sta_z(ZP_ENEMY0_X_HI);
    a.sta_z(ZP_ENEMY0_DIR);
    a.sta_z(ZP_ENEMY1_DIR);
    a.sta_z(ZP_SCROLL_X_LO);
    a.sta_z(ZP_SCROLL_X_HI);
    a.sta_z(ZP_SCROLL_Y);
    a.lda_i(1);
    a.sta_z(ZP_PLAYER_ON_GROUND);
    a.sta_z(ZP_ENEMY1_X_HI);
    a.sta_z(ZP_SPLIT_ENABLE);
    a.lda_i(24);
    a.sta_z(ZP_SPLIT_LINE);
    a.lda_i(152);
    a.sta_z(ZP_ENEMY0_X_LO);
    a.lda_i(72);
    a.sta_z(ZP_ENEMY1_X_LO);
    a.lda_i(0x00);
    a.sta_z(ZP_MIRROR_MODE);
    a.sta_a(0xA000); // Vertical mirroring

    a.jsr("clear_oam_shadow");

    // Select biome palette + CHR R0 bank + PPUMASK per ZP_STAGE_INDEX
    a.lda_z(ZP_STAGE_INDEX);
    a.bne("stg_chk1");
    a.mmc3_bank(0, 0);
    a.lda_i(0x1E);
    a.sta_z(ZP_PPUMASK_SHADOW);
    a.load_pal_lbl("pal_stage_0");
    a.jmp("stg_build_world");

    a.label("stg_chk1");
    a.cmp_i(1);
    a.bne("stg_is2");
    a.mmc3_bank(0, 8);
    // Stage 1 Cyber Cavern intentionally uses $18 left-8 clipping to test left_column_blanked + overscan!
    a.lda_i(0x18);
    a.sta_z(ZP_PPUMASK_SHADOW);
    a.load_pal_lbl("pal_stage_1");
    a.jmp("stg_build_world");

    a.label("stg_is2");
    a.mmc3_bank(0, 10);
    a.lda_i(0x1E);
    a.sta_z(ZP_PPUMASK_SHADOW);
    a.load_pal_lbl("pal_stage_2");

    a.label("stg_build_world");
    a.lda_i(TILE_SKY);
    a.jsr("clear_nametables");

    // Stationary Top HUD at Row 1 of NT0 ($2023) - split by Scanline 22 IRQ!
    a.set_ppu_addr(0x2023);
    a.draw_str_lbl("str_stage_hud");

    // Ground rows in NT0 ($22E0) and NT1 ($26E0)
    a.lda_i(0x22);
    a.ldx_i(0xE0);
    a.jsr("draw_stage_ground");
    a.lda_i(0x26);
    a.ldx_i(0xE0);
    a.jsr("draw_stage_ground");

    // Ground attributes (palette 1 brick)
    a.set_ppu_addr(0x23F0);
    a.ldx_i(16);
    a.lda_i(0x55);
    a.label("gp_attr0");
    a.sta_a(0x2007);
    a.dex();
    a.bne("gp_attr0");
    a.set_ppu_addr(0x27F0);
    a.ldx_i(16);
    a.label("gp_attr1");
    a.sta_a(0x2007);
    a.dex();
    a.bne("gp_attr1");

    // Platform & goal attributes (palette 2)
    a.set_ppu_addr(0x23E0);
    a.ldx_i(16);
    a.lda_i(0xAA);
    a.label("gp_pattr0");
    a.sta_a(0x2007);
    a.dex();
    a.bne("gp_pattr0");
    a.set_ppu_addr(0x27E0);
    a.ldx_i(16);
    a.label("gp_pattr1");
    a.sta_a(0x2007);
    a.dex();
    a.bne("gp_pattr1");

    // HUD Row 0..2 attribute (palette 3 crisp contrast)
    a.set_ppu_addr(0x23C0);
    a.ldx_i(8);
    a.lda_i(0xFF);
    a.label("gp_hudattr");
    a.sta_a(0x2007);
    a.dex();
    a.bne("gp_hudattr");

    // Clouds & stars in sky
    a.draw_cloud(0x20C4);
    a.draw_cloud(0x2113);
    a.draw_cloud(0x24C6);
    a.draw_cloud(0x2516);

    // Bounce spring pad at world X=224 (NT0 Row 22, Col 28 = $22DC)
    a.set_ppu_addr(0x22DC);
    a.lda_i(TILE_SPRING);
    a.sta_a(0x2007);

    // 4 Platforms
    a.draw_platform(0x224C, 8);
    a.draw_platform(0x221A, 6);
    a.draw_platform(0x2600, 2);
    a.draw_platform(0x2646, 10);
    a.draw_platform(0x25F3, 8);

    // Goal flagpole on NT1 at col 29 ($25FD)
    a.set_ppu_addr(0x25FD);
    a.lda_i(TILE_GOAL_FLAG);
    a.sta_a(0x2007);
    a.ldx_i(7);
    a.stx_z(ZP_TMP0);
    a.lda_i(0x04);
    a.sta_a(0x2000);
    a.set_ppu_addr(0x261D);
    a.lda_i(TILE_GOAL_POLE);
    a.label("pole_col_loop");
    a.sta_a(0x2007);
    a.dec_z(ZP_TMP0);
    a.bne("pole_col_loop");
    a.lda_i(0x00);
    a.sta_a(0x2000);

    a.jsr("ppu_on");
    a.rts();

    // -----------------------------------------------------------------
    // UPDATE GAMEPLAY (Bank 0)
    // -----------------------------------------------------------------
    a.label("update_gameplay");
    // Select returns to Title
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_SELECT);
    a.beq("gp_chk_stage_warp");
    a.jsr("sfx_blip");
    a.jmp("enter_title");

    // B held + Up pressed -> advance to next biome stage
    a.label("gp_chk_stage_warp");
    a.lda_z(ZP_P1_BUTTONS);
    a.and_i(BTN_B);
    a.beq("gp_chk_start");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_UP);
    a.beq("gp_chk_start");
    a.jsr("sfx_coin");
    a.jmp("gp_advance_stage");

    // Start toggles Pause ($0020)
    a.label("gp_chk_start");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_START);
    a.beq("gp_chk_paused");
    a.lda_z(ZP_PAUSED);
    a.eor_i(0x01);
    a.sta_z(ZP_PAUSED);
    a.lda_i(0x00);
    a.sta_a(0x4008);
    a.jsr("sfx_blip");

    a.label("gp_chk_paused");
    a.lda_z(ZP_PAUSED);
    a.beq("gp_active");
    a.jsr("render_gameplay_sprites");
    a.rts();

    a.label("gp_active");
    a.inc_z(ZP_ANIM_TICK);
    a.lda_z(ZP_INVULN);
    a.beq("gp_no_inv");
    a.dec_z(ZP_INVULN);
    a.label("gp_no_inv");

    // Rotate MMC3 R1 animated background strip every 8 frames (2 -> 12 -> 14 -> 16)
    a.lda_z(ZP_FRAME_LO);
    a.and_i(0x18);
    a.beq("chr_f0");
    a.cmp_i(0x08);
    a.beq("chr_f1");
    a.cmp_i(0x10);
    a.beq("chr_f2");
    a.lda_i(16);
    a.jmp("chr_set");
    a.label("chr_f0");
    a.lda_i(2);
    a.jmp("chr_set");
    a.label("chr_f1");
    a.lda_i(12);
    a.jmp("chr_set");
    a.label("chr_f2");
    a.lda_i(14);
    a.label("chr_set");
    a.sta_z(ZP_ACTIVE_CHR_BANK);

    // 4-channel BGM loop during active gameplay
    a.jsr("step_gameplay_music");

    // Walk speed 3px if B held, else 2px
    a.lda_i(2);
    a.sta_z(ZP_WALK_SPEED);
    a.lda_z(ZP_P1_BUTTONS);
    a.and_i(BTN_B);
    a.beq("gp_chk_right");
    a.lda_i(3);
    a.sta_z(ZP_WALK_SPEED);

    // Move Right
    a.label("gp_chk_right");
    a.lda_z(ZP_P1_BUTTONS);
    a.and_i(BTN_RIGHT);
    a.beq("gp_chk_left");
    a.lda_i(0);
    a.sta_z(ZP_FACING);
    a.lda_z(ZP_CAMERA_X_HI);
    a.bne("gp_move_px_right");
    a.lda_z(ZP_PLAYER_X);
    a.cmp_i(120);
    a.bcs("gp_scroll_right");
    a.label("gp_move_px_right");
    a.lda_z(ZP_PLAYER_X);
    a.clc();
    a.adc_z(ZP_WALK_SPEED);
    a.cmp_i(232);
    a.bcc("gp_store_px_r");
    a.lda_i(232);
    a.label("gp_store_px_r");
    a.sta_z(ZP_PLAYER_X);
    a.jmp("gp_chk_jump");

    a.label("gp_scroll_right");
    a.lda_z(ZP_CAMERA_X_LO);
    a.clc();
    a.adc_z(ZP_WALK_SPEED);
    a.sta_z(ZP_CAMERA_X_LO);
    a.bcc("gp_chk_jump");
    a.lda_i(1);
    a.sta_z(ZP_CAMERA_X_HI);
    a.lda_i(0);
    a.sta_z(ZP_CAMERA_X_LO);
    a.jmp("gp_chk_jump");

    // Move Left
    a.label("gp_chk_left");
    a.lda_z(ZP_P1_BUTTONS);
    a.and_i(BTN_LEFT);
    a.beq("gp_chk_jump");
    a.lda_i(1);
    a.sta_z(ZP_FACING);
    a.lda_z(ZP_CAMERA_X_LO);
    a.ora_z(ZP_CAMERA_X_HI);
    a.beq("gp_move_px_left");
    a.lda_z(ZP_PLAYER_X);
    a.cmp_i(113);
    a.bcc("gp_scroll_left");
    a.label("gp_move_px_left");
    a.lda_z(ZP_PLAYER_X);
    a.sec();
    a.sbc_z(ZP_WALK_SPEED);
    a.cmp_i(16);
    a.bcs("gp_store_px_l");
    a.lda_i(16);
    a.label("gp_store_px_l");
    a.sta_z(ZP_PLAYER_X);
    a.jmp("gp_chk_jump");

    a.label("gp_scroll_left");
    a.lda_z(ZP_CAMERA_X_LO);
    a.sec();
    a.sbc_z(ZP_WALK_SPEED);
    a.sta_z(ZP_CAMERA_X_LO);
    a.bcs("gp_chk_jump");
    a.lda_z(ZP_CAMERA_X_HI);
    a.beq("gp_clamp_cam0");
    a.dec_z(ZP_CAMERA_X_HI);
    a.jmp("gp_chk_jump");
    a.label("gp_clamp_cam0");
    a.lda_i(0);
    a.sta_z(ZP_CAMERA_X_LO);

    // Jump if on ground & A newly pressed
    a.label("gp_chk_jump");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_A);
    a.beq("gp_physics_y");
    a.lda_z(ZP_PLAYER_ON_GROUND);
    a.beq("gp_physics_y");
    a.lda_i(0xFA);
    a.sta_z(ZP_PLAYER_VY);
    a.lda_i(0);
    a.sta_z(ZP_PLAYER_ON_GROUND);
    a.jsr("sfx_jump");

    // Vertical physics
    a.label("gp_physics_y");
    a.lda_z(ZP_PLAYER_Y);
    a.sta_z(ZP_PREV_PLAYER_Y);
    a.clc();
    a.adc_z(ZP_PLAYER_VY);
    a.cmp_i(24);
    a.bcs("gp_py_ok_top");
    a.lda_i(24);
    a.label("gp_py_ok_top");
    a.sta_z(ZP_PLAYER_Y);

    a.lda_z(ZP_FRAME_LO);
    a.and_i(0x01);
    a.bne("gp_check_land");
    a.lda_z(ZP_PLAYER_VY);
    a.bmi("gp_inc_vy");
    a.cmp_i(4);
    a.bcs("gp_check_land");
    a.label("gp_inc_vy");
    a.inc_z(ZP_PLAYER_VY);

    a.label("gp_check_land");
    a.lda_z(ZP_CAMERA_X_LO);
    a.clc();
    a.adc_z(ZP_PLAYER_X);
    a.sta_z(ZP_WORLD_X_LO);
    a.lda_z(ZP_CAMERA_X_HI);
    a.adc_i(0);
    a.sta_z(ZP_WORLD_X_HI);

    // Check Goal Flagpole (world_x >= 472 -> hi==1 && lo>=216)
    a.lda_z(ZP_WORLD_X_HI);
    a.cmp_i(1);
    a.bne("gp_no_goal");
    a.lda_z(ZP_WORLD_X_LO);
    a.cmp_i(216);
    a.bcc("gp_no_goal");
    a.lda_z(ZP_SCORE_LO);
    a.clc();
    a.adc_i(50);
    a.sta_z(ZP_SCORE_LO);
    a.bcc("goal_score_ok");
    a.inc_z(ZP_SCORE_HI);
    a.label("goal_score_ok");
    a.jsr("update_sram_highscore");
    a.jsr("sfx_stomp");
    a.jmp("gp_advance_stage");

    a.label("gp_no_goal");
    a.lda_i(0);
    a.sta_z(ZP_PLAYER_ON_GROUND);

    // Floor check (y >= 176)
    a.lda_z(ZP_PLAYER_Y);
    a.cmp_i(176);
    a.bcc("gp_chk_plats");
    a.lda_i(176);
    a.sta_z(ZP_PLAYER_Y);
    a.lda_i(0);
    a.sta_z(ZP_PLAYER_VY);
    a.lda_i(1);
    a.sta_z(ZP_PLAYER_ON_GROUND);

    // Bounce spring at world_x 218..234 on floor
    a.lda_z(ZP_WORLD_X_HI);
    a.bne("gp_update_enemies");
    a.lda_z(ZP_WORLD_X_LO);
    a.cmp_i(218);
    a.bcc("gp_update_enemies");
    a.cmp_i(235);
    a.bcs("gp_update_enemies");
    a.lda_i(0xF8); // high bounce!
    a.sta_z(ZP_PLAYER_VY);
    a.lda_i(0);
    a.sta_z(ZP_PLAYER_ON_GROUND);
    a.jsr("sfx_jump");
    a.jmp("gp_update_enemies");

    // 4 Elevated Platforms
    a.label("gp_chk_plats");
    a.lda_z(ZP_PLAYER_VY);
    a.bmi("gp_update_enemies");
    a.ldx_i(0);
    a.label("gp_plat_loop");
    a.lda_z(ZP_PREV_PLAYER_Y);
    a.cmp_ax_lbl("plat_hero_y");
    a.beq("gp_plat_chk_curr");
    a.bcs("gp_plat_next");
    a.label("gp_plat_chk_curr");
    a.lda_z(ZP_PLAYER_Y);
    a.cmp_ax_lbl("plat_hero_y");
    a.bcc("gp_plat_next");
    a.lda_z(ZP_WORLD_X_HI);
    a.cmp_ax_lbl("plat_x0_hi");
    a.bcc("gp_plat_next");
    a.bne("gp_plat_chk_x1");
    a.lda_z(ZP_WORLD_X_LO);
    a.cmp_ax_lbl("plat_x0_lo");
    a.bcc("gp_plat_next");
    a.label("gp_plat_chk_x1");
    a.lda_z(ZP_WORLD_X_HI);
    a.cmp_ax_lbl("plat_x1_hi");
    a.bcc("gp_plat_land");
    a.bne("gp_plat_next");
    a.lda_z(ZP_WORLD_X_LO);
    a.cmp_ax_lbl("plat_x1_lo");
    a.bcs("gp_plat_next");

    a.label("gp_plat_land");
    a.lda_ax_lbl("plat_hero_y");
    a.sta_z(ZP_PLAYER_Y);
    a.lda_i(0);
    a.sta_z(ZP_PLAYER_VY);
    a.lda_i(1);
    a.sta_z(ZP_PLAYER_ON_GROUND);
    a.jmp("gp_update_enemies");

    a.label("gp_plat_next");
    a.inx();
    a.cpx_i(4);
    a.bne("gp_plat_loop");

    // Patrol Enemies (faster in Stage 2)
    a.label("gp_update_enemies");
    a.lda_z(ZP_STAGE_INDEX);
    a.cmp_i(2);
    a.beq("e_upd_tick");
    a.lda_z(ZP_FRAME_LO);
    a.and_i(0x01);
    a.bne("gp_p2_coop");

    a.label("e_upd_tick");
    a.lda_z(ZP_ENEMY0_DIR);
    a.bne("e0_left");
    a.inc_z(ZP_ENEMY0_X_LO);
    a.lda_z(ZP_ENEMY0_X_LO);
    a.cmp_i(212);
    a.bcc("e1_upd");
    a.lda_i(1);
    a.sta_z(ZP_ENEMY0_DIR);
    a.jmp("e1_upd");
    a.label("e0_left");
    a.dec_z(ZP_ENEMY0_X_LO);
    a.lda_z(ZP_ENEMY0_X_LO);
    a.cmp_i(148);
    a.bcs("e1_upd");
    a.lda_i(0);
    a.sta_z(ZP_ENEMY0_DIR);

    a.label("e1_upd");
    a.lda_z(ZP_ENEMY1_DIR);
    a.bne("e1_left");
    a.inc_z(ZP_ENEMY1_X_LO);
    a.lda_z(ZP_ENEMY1_X_LO);
    a.cmp_i(120);
    a.bcc("gp_p2_coop");
    a.lda_i(1);
    a.sta_z(ZP_ENEMY1_DIR);
    a.jmp("gp_p2_coop");
    a.label("e1_left");
    a.dec_z(ZP_ENEMY1_X_LO);
    a.lda_z(ZP_ENEMY1_X_LO);
    a.cmp_i(56);
    a.bcs("gp_p2_coop");
    a.lda_i(0);
    a.sta_z(ZP_ENEMY1_DIR);

    // 2-Player Co-Op Helper Spark ($4017 -> ZP_P2_BUTTONS)
    a.label("gp_p2_coop");
    a.lda_z(ZP_P2_BUTTONS);
    a.beq("gp_p2_move");
    a.lda_z(ZP_P2_ACTIVE);
    a.bne("gp_p2_move");
    a.lda_i(1);
    a.sta_z(ZP_P2_ACTIVE);
    a.lda_i(64);
    a.sta_z(ZP_P2_X);
    a.lda_i(152);
    a.sta_z(ZP_P2_Y);

    a.label("gp_p2_move");
    a.lda_z(ZP_P2_ACTIVE);
    a.beq("gp_check_coins");
    a.lda_z(ZP_P2_BUTTONS);
    a.and_i(BTN_RIGHT);
    a.beq("p2_chk_l");
    a.lda_z(ZP_P2_X);
    a.cmp_i(236);
    a.bcs("p2_chk_l");
    a.clc();
    a.adc_i(2);
    a.sta_z(ZP_P2_X);
    a.label("p2_chk_l");
    a.lda_z(ZP_P2_BUTTONS);
    a.and_i(BTN_LEFT);
    a.beq("p2_chk_u");
    a.lda_z(ZP_P2_X);
    a.cmp_i(16);
    a.bcc("p2_chk_u");
    a.sec();
    a.sbc_i(2);
    a.sta_z(ZP_P2_X);
    a.label("p2_chk_u");
    a.lda_z(ZP_P2_BUTTONS);
    a.and_i(BTN_UP);
    a.beq("p2_chk_d");
    a.lda_z(ZP_P2_Y);
    a.cmp_i(32);
    a.bcc("p2_chk_d");
    a.sec();
    a.sbc_i(2);
    a.sta_z(ZP_P2_Y);
    a.label("p2_chk_d");
    a.lda_z(ZP_P2_BUTTONS);
    a.and_i(BTN_DOWN);
    a.beq("gp_check_coins");
    a.lda_z(ZP_P2_Y);
    a.cmp_i(180);
    a.bcs("gp_check_coins");
    a.clc();
    a.adc_i(2);
    a.sta_z(ZP_P2_Y);

    // Check 8 Coins vs P1 (and P2 co-op spark if active!)
    a.label("gp_check_coins");
    a.ldx_i(0);
    a.label("coin_chk_loop");
    a.lda_z(ZP_COIN_MASK);
    a.and_ax_lbl("bit_masks");
    a.j_bne("coin_next");

    // Check P1 pickup
    a.lda_z(ZP_WORLD_X_LO);
    a.sec();
    a.sbc_ax_lbl("coin_x_lo");
    a.sta_z(ZP_TMP0);
    a.lda_z(ZP_WORLD_X_HI);
    a.sbc_ax_lbl("coin_x_hi");
    a.beq("coin_dx_pos");
    a.cmp_i(0xFF);
    a.bne("coin_try_p2");
    a.lda_z(ZP_TMP0);
    a.cmp_i(246);
    a.bcc("coin_try_p2");
    a.jmp("coin_chk_y");
    a.label("coin_dx_pos");
    a.lda_z(ZP_TMP0);
    a.cmp_i(10);
    a.bcs("coin_try_p2");
    a.label("coin_chk_y");
    a.lda_z(ZP_PLAYER_Y);
    a.sec();
    a.sbc_ax_lbl("coin_y");
    a.bcs("coin_dy_pos");
    a.eor_i(0xFF);
    a.clc();
    a.adc_i(1);
    a.label("coin_dy_pos");
    a.cmp_i(10);
    a.bcc("coin_collect");

    // Check P2 co-op spark pickup
    a.label("coin_try_p2");
    a.lda_z(ZP_P2_ACTIVE);
    a.beq("coin_next");
    a.lda_z(ZP_CAMERA_X_LO);
    a.clc();
    a.adc_z(ZP_P2_X);
    a.sta_z(ZP_P2_REL_X_TMP);
    a.lda_z(ZP_CAMERA_X_HI);
    a.adc_i(0);
    a.sta_z(ZP_TMP1);
    a.lda_z(ZP_P2_REL_X_TMP);
    a.sec();
    a.sbc_ax_lbl("coin_x_lo");
    a.sta_z(ZP_TMP0);
    a.lda_z(ZP_TMP1);
    a.sbc_ax_lbl("coin_x_hi");
    a.beq("p2_dx_pos");
    a.cmp_i(0xFF);
    a.bne("coin_next");
    a.lda_z(ZP_TMP0);
    a.cmp_i(244);
    a.bcc("coin_next");
    a.jmp("p2_chk_y");
    a.label("p2_dx_pos");
    a.lda_z(ZP_TMP0);
    a.cmp_i(12);
    a.bcs("coin_next");
    a.label("p2_chk_y");
    a.lda_z(ZP_P2_Y);
    a.sec();
    a.sbc_ax_lbl("coin_y");
    a.bcs("p2_dy_pos");
    a.eor_i(0xFF);
    a.clc();
    a.adc_i(1);
    a.label("p2_dy_pos");
    a.cmp_i(12);
    a.bcs("coin_next");

    a.label("coin_collect");
    a.lda_z(ZP_COIN_MASK);
    a.ora_ax_lbl("bit_masks");
    a.sta_z(ZP_COIN_MASK);
    a.inc_z(ZP_COINS_COLLECTED);
    a.lda_z(ZP_SCORE_LO);
    a.clc();
    a.adc_i(10);
    a.sta_z(ZP_SCORE_LO);
    a.bcc("coin_score_ok");
    a.inc_z(ZP_SCORE_HI);
    a.label("coin_score_ok");
    a.stx_z(ZP_TMP1);
    a.jsr("update_sram_highscore");
    a.jsr("sfx_coin");
    a.ldx_z(ZP_TMP1);

    a.label("coin_next");
    a.inx();
    a.cpx_i(8);
    a.j_bne("coin_chk_loop");

    // Enemy Stomp or Damage (only when invuln == 0)
    a.lda_z(ZP_INVULN);
    a.j_bne("gp_sync_scroll");

    // Enemy 0 (page 0)
    a.lda_z(ZP_WORLD_X_HI);
    a.bne("gp_chk_e1_hit");
    a.lda_z(ZP_WORLD_X_LO);
    a.sec();
    a.sbc_z(ZP_ENEMY0_X_LO);
    a.bcs("e0_dx_abs");
    a.eor_i(0xFF);
    a.clc();
    a.adc_i(1);
    a.label("e0_dx_abs");
    a.cmp_i(10);
    a.bcs("gp_chk_e1_hit");
    a.lda_z(ZP_PLAYER_Y);
    a.cmp_i(160);
    a.bcc("gp_chk_e1_hit");
    // Falling from above onto drone -> STOMP!
    a.lda_z(ZP_PLAYER_VY);
    a.bmi("gp_e0_side");
    a.beq("gp_e0_side");
    a.lda_z(ZP_PLAYER_Y);
    a.cmp_i(174);
    a.bcs("gp_e0_side");
    a.lda_i(212);
    a.sta_z(ZP_ENEMY0_X_LO); // knock drone aside
    a.jmp("gp_enemy_stomped");
    a.label("gp_e0_side");
    a.jmp("gp_player_hurt");

    // Enemy 1 (page 1)
    a.label("gp_chk_e1_hit");
    a.lda_z(ZP_WORLD_X_HI);
    a.cmp_i(1);
    a.j_bne("gp_sync_scroll");
    a.lda_z(ZP_WORLD_X_LO);
    a.sec();
    a.sbc_z(ZP_ENEMY1_X_LO);
    a.bcs("e1_dx_abs");
    a.eor_i(0xFF);
    a.clc();
    a.adc_i(1);
    a.label("e1_dx_abs");
    a.cmp_i(10);
    a.j_bcs("gp_sync_scroll");
    a.lda_z(ZP_PLAYER_Y);
    a.cmp_i(160);
    a.j_bcc("gp_sync_scroll");
    a.lda_z(ZP_PLAYER_VY);
    a.bmi("gp_player_hurt");
    a.beq("gp_player_hurt");
    a.lda_z(ZP_PLAYER_Y);
    a.cmp_i(174);
    a.bcs("gp_player_hurt");
    a.lda_i(118);
    a.sta_z(ZP_ENEMY1_X_LO);

    a.label("gp_enemy_stomped");
    a.lda_i(0xFA); // bounce upward
    a.sta_z(ZP_PLAYER_VY);
    a.lda_i(162);
    a.sta_z(ZP_PLAYER_Y);
    a.lda_i(0);
    a.sta_z(ZP_PLAYER_ON_GROUND);
    a.lda_i(14);
    a.sta_z(ZP_INVULN);
    a.inc_z(ZP_STOMP_COUNT);
    a.lda_z(ZP_SCORE_LO);
    a.clc();
    a.adc_i(25);
    a.sta_z(ZP_SCORE_LO);
    a.bcc("stomp_sc_ok");
    a.inc_z(ZP_SCORE_HI);
    a.label("stomp_sc_ok");
    a.jsr("update_sram_highscore");
    a.jsr("sfx_stomp");
    a.jmp("gp_sync_scroll");

    a.label("gp_player_hurt");
    a.lda_i(60);
    a.sta_z(ZP_INVULN);
    a.inc_z(ZP_ENEMY_INV_HIT);
    a.jsr("sfx_hurt");
    a.dec_z(ZP_LIVES);
    a.bne("gp_sync_scroll");
    a.lda_i(3);
    a.sta_z(ZP_LIVES);
    a.lda_i(40);
    a.sta_z(ZP_PLAYER_X);
    a.lda_i(0);
    a.sta_z(ZP_CAMERA_X_LO);
    a.sta_z(ZP_CAMERA_X_HI);

    a.label("gp_sync_scroll");
    a.lda_z(ZP_CAMERA_X_LO);
    a.sta_z(ZP_SCROLL_X_LO);
    a.lda_z(ZP_CAMERA_X_HI);
    a.sta_z(ZP_SCROLL_X_HI);
    a.jsr("render_gameplay_sprites");
    a.rts();

    // 4-channel procedural soundtrack (Triangle bass + Pulse 2 melody + soft Noise hat)
    a.label("step_gameplay_music");
    a.lda_z(ZP_ANIM_TICK);
    a.and_i(0x0F);
    a.bne("music_done");
    a.lda_z(ZP_MUSIC_STEP);
    a.and_i(0x07);
    a.tax();
    a.lda_i(0x98);
    a.sta_a(0x4008);
    a.lda_ax_lbl("music_tri_lo");
    a.sta_a(0x400A);
    a.lda_ax_lbl("music_tri_hi");
    a.sta_a(0x400B);
    // Pulse 2 harmony when no coin/SFX envelope active
    a.lda_z(ZP_SFX_TIMER);
    a.bne("music_step_inc");
    a.lda_i(0x94); // 50% duty, gentle vol 4
    a.sta_a(0x4004);
    a.lda_i(0x00);
    a.sta_a(0x4005);
    a.lda_ax_lbl("music_p2_lo");
    a.sta_a(0x4006);
    a.lda_i(0x18);
    a.sta_a(0x4007);
    // Crisp hi-hat noise on odd beats
    a.lda_z(ZP_MUSIC_STEP);
    a.and_i(0x01);
    a.beq("music_step_inc");
    a.lda_i(0x14);
    a.sta_a(0x400C);
    a.lda_i(0x02);
    a.sta_a(0x400E);
    a.lda_i(0x08);
    a.sta_a(0x400F);
    a.label("music_step_inc");
    a.inc_z(ZP_MUSIC_STEP);
    a.label("music_done");
    a.rts();

    // Populate OAM Shadow for HUD (8 sprites at Y=15 under Row 1 headers) + Hero (Slot 8) + P2/Enemies/Coins
    a.label("render_gameplay_sprites");
    a.jsr("clear_oam_shadow");

    // HUD Row 2 (Y=15, scanlines 16..23) cleanly underneath Row 1 "STG  LIFE   COIN     SCORE":
    // Slot 0 ($0200): Stage digit 1..3 at X=32
    a.lda_z(ZP_STAGE_INDEX);
    a.clc();
    a.adc_i(SPR_DIGIT_BASE + 1);
    a.sta_a(0x0201);
    a.lda_i(15);
    a.sta_a(0x0200);
    a.lda_i(0x02);
    a.sta_a(0x0202);
    a.lda_i(32);
    a.sta_a(0x0203);

    // Slot 1 ($0204): Heart at X=68 + Slot 2 ($0208): Lives digit at X=78
    a.set_oam_slot(1, 15, SPR_HEART, 0x01, 68);
    a.lda_z(ZP_LIVES);
    a.clc();
    a.adc_i(SPR_DIGIT_BASE);
    a.sta_a(0x0209);
    a.lda_i(15);
    a.sta_a(0x0208);
    a.lda_i(0x00);
    a.sta_a(0x020A);
    a.lda_i(78);
    a.sta_a(0x020B);

    // Slot 3 ($020C): Coin icon at X=124 + Slot 4 ($0210): Coins digit at X=134
    a.set_oam_slot(3, 15, SPR_COIN_0, 0x02, 124);
    a.lda_z(ZP_COINS_COLLECTED);
    a.clc();
    a.adc_i(SPR_DIGIT_BASE);
    a.sta_a(0x0211);
    a.lda_i(15);
    a.sta_a(0x0210);
    a.lda_i(0x02);
    a.sta_a(0x0212);
    a.lda_i(134);
    a.sta_a(0x0213);

    // Slots 5, 6, 7 ($0214, $0218, $021C): Score 3 digits at X=196, 204, 212
    a.lda_z(ZP_SCORE_LO);
    a.jsr("byte_to_dec");
    a.lda_i(15);
    a.sta_a(0x0214);
    a.sta_a(0x0218);
    a.sta_a(0x021C);
    a.lda_z(ZP_DIGITS_HUNDREDS);
    a.clc();
    a.adc_i(SPR_DIGIT_BASE);
    a.sta_a(0x0215);
    a.lda_z(ZP_DIGITS_TENS);
    a.clc();
    a.adc_i(SPR_DIGIT_BASE);
    a.sta_a(0x0219);
    a.lda_z(ZP_DIGITS_ONES);
    a.clc();
    a.adc_i(SPR_DIGIT_BASE);
    a.sta_a(0x021D);
    a.lda_i(0x00);
    a.sta_a(0x0216);
    a.sta_a(0x021A);
    a.sta_a(0x021E);
    a.lda_i(196);
    a.sta_a(0x0217);
    a.lda_i(204);
    a.sta_a(0x021B);
    a.lda_i(212);
    a.sta_a(0x021F);

    // Slot 8 ($0220..$0223): Player Hero sprite
    a.lda_z(ZP_INVULN);
    a.and_i(0x04);
    a.bne("skip_hero_draw");
    a.lda_z(ZP_PLAYER_Y);
    a.sec();
    a.sbc_i(1);
    a.sta_a(0x0220);
    a.lda_z(ZP_PLAYER_ON_GROUND);
    a.bne("hero_tile_ground");
    a.lda_i(SPR_HERO_JUMP);
    a.jmp("hero_tile_set");
    a.label("hero_tile_ground");
    a.lda_z(ZP_P1_BUTTONS);
    a.and_i(BTN_LEFT | BTN_RIGHT);
    a.beq("hero_tile_idle");
    a.lda_z(ZP_ANIM_TICK);
    a.and_i(0x08);
    a.beq("hero_tile_r1");
    a.lda_i(SPR_HERO_RUN2);
    a.jmp("hero_tile_set");
    a.label("hero_tile_r1");
    a.lda_i(SPR_HERO_RUN1);
    a.jmp("hero_tile_set");
    a.label("hero_tile_idle");
    a.lda_i(SPR_HERO_IDLE);
    a.label("hero_tile_set");
    a.sta_a(0x0221);
    a.lda_z(ZP_FACING);
    a.beq("hero_face_r");
    a.lda_i(0x40);
    a.jmp("hero_attr_set");
    a.label("hero_face_r");
    a.lda_i(0x00);
    a.label("hero_attr_set");
    a.sta_a(0x0222);
    a.lda_z(ZP_PLAYER_X);
    a.sta_a(0x0223);

    a.label("skip_hero_draw");
    a.lda_i(36);
    a.sta_z(ZP_OAM_IDX);

    // Draw P2 Co-Op Helper Spark if active
    a.lda_z(ZP_P2_ACTIVE);
    a.beq("draw_e0");
    a.ldy_z(ZP_OAM_IDX);
    a.lda_z(ZP_P2_Y);
    a.sec();
    a.sbc_i(1);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(SPR_P2_SPARK);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(0x02);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_P2_X);
    a.sta_ay(0x0200);
    a.iny();
    a.sty_z(ZP_OAM_IDX);

    // Enemy 0 & 1
    a.label("draw_e0");
    a.lda_z(ZP_ENEMY0_X_LO);
    a.sec();
    a.sbc_z(ZP_CAMERA_X_LO);
    a.sta_z(ZP_REL_X_LO);
    a.lda_z(ZP_ENEMY0_X_HI);
    a.sbc_z(ZP_CAMERA_X_HI);
    a.bne("draw_e1");
    a.lda_z(ZP_REL_X_LO);
    a.cmp_i(248);
    a.bcs("draw_e1");
    a.ldy_z(ZP_OAM_IDX);
    a.lda_i(175);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_ANIM_TICK);
    a.and_i(0x08);
    a.beq("e0_t0");
    a.lda_i(SPR_ENEMY_1);
    a.jmp("e0_ts");
    a.label("e0_t0");
    a.lda_i(SPR_ENEMY_0);
    a.label("e0_ts");
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(0x03);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_REL_X_LO);
    a.sta_ay(0x0200);
    a.iny();
    a.sty_z(ZP_OAM_IDX);

    a.label("draw_e1");
    a.lda_z(ZP_ENEMY1_X_LO);
    a.sec();
    a.sbc_z(ZP_CAMERA_X_LO);
    a.sta_z(ZP_REL_X_LO);
    a.lda_z(ZP_ENEMY1_X_HI);
    a.sbc_z(ZP_CAMERA_X_HI);
    a.bne("draw_coins");
    a.lda_z(ZP_REL_X_LO);
    a.cmp_i(248);
    a.bcs("draw_coins");
    a.ldy_z(ZP_OAM_IDX);
    a.lda_i(175);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(SPR_ENEMY_0);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(0x03);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_REL_X_LO);
    a.sta_ay(0x0200);
    a.iny();
    a.sty_z(ZP_OAM_IDX);

    // Visible Coins
    a.label("draw_coins");
    a.ldx_i(0);
    a.label("dc_loop");
    a.lda_z(ZP_COIN_MASK);
    a.and_ax_lbl("bit_masks");
    a.bne("dc_next");
    a.lda_ax_lbl("coin_x_lo");
    a.sec();
    a.sbc_z(ZP_CAMERA_X_LO);
    a.sta_z(ZP_REL_X_LO);
    a.lda_ax_lbl("coin_x_hi");
    a.sbc_z(ZP_CAMERA_X_HI);
    a.bne("dc_next");
    a.lda_z(ZP_REL_X_LO);
    a.cmp_i(248);
    a.bcs("dc_next");

    a.ldy_z(ZP_OAM_IDX);
    a.lda_ax_lbl("coin_y");
    a.sec();
    a.sbc_i(1);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_ANIM_TICK);
    a.and_i(0x08);
    a.beq("dc_t0");
    a.lda_i(SPR_COIN_1);
    a.jmp("dc_ts");
    a.label("dc_t0");
    a.lda_i(SPR_COIN_0);
    a.label("dc_ts");
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(0x02);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_z(ZP_REL_X_LO);
    a.sta_ay(0x0200);
    a.iny();
    a.sty_z(ZP_OAM_IDX);

    a.label("dc_next");
    a.inx();
    a.cpx_i(8);
    a.bne("dc_loop");

    // "PAUSED" overlay
    a.lda_z(ZP_PAUSED);
    a.beq("gp_oam_done");
    a.ldx_i(0);
    a.ldy_z(ZP_OAM_IDX);
    a.label("pause_spr_loop");
    a.lda_i(112);
    a.sta_ay(0x0200);
    a.iny();
    a.txa();
    a.clc();
    a.adc_i(SPR_LETTER_P);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(0x02);
    a.sta_ay(0x0200);
    a.iny();
    a.txa();
    a.asl_a();
    a.asl_a();
    a.asl_a();
    a.clc();
    a.adc_i(104);
    a.sta_ay(0x0200);
    a.iny();
    a.inx();
    a.cpx_i(6);
    a.bne("pause_spr_loop");

    a.label("gp_oam_done");
    a.rts();

    // =================================================================
    // BANK 2 ($8000..=$9FFF, Active during MODE_PPU_ROOM = 2 & MODE_SPRITE_ROOM = 3)
    // =================================================================
    a.switch_bank(2, 0x8000);

    // Mode 2: PPU Raster Split + Mirroring + Clip/Grayscale/Emphasis Lab
    a.label("ppu_mask_modes");
    a.data(&[0x1E, 0x18, 0x1F, 0x3E, 0x5E, 0x9E]);

    a.label("enter_ppu_room");
    a.lda_i(MODE_PPU_ROOM);
    a.sta_z(ZP_MODE);
    a.lda_i(0);
    a.sta_z(ZP_CAMERA_X_LO);
    a.sta_z(ZP_CAMERA_X_HI);
    a.sta_z(ZP_SCROLL_Y);
    a.sta_z(ZP_AUTO_SCROLL);
    a.sta_z(ZP_SPLIT_ENABLE);
    a.sta_z(ZP_PPU_MASK_IDX);
    a.sta_z(ZP_MIRROR_MODE);
    a.sta_z(ZP_IRQ_COUNT);
    a.sta_z(ZP_ROOM_SUBSTATE);
    a.sta_a(0xA000);
    a.lda_i(0x1E);
    a.sta_z(ZP_PPUMASK_SHADOW);
    a.jsr("clear_oam_shadow");

    a.load_pal_lbl("pal_title");
    a.lda_i(TILE_SKY);
    a.jsr("clear_nametables");

    // Solid Sprite-0 Hit anchor BG tile at Row 3, Col 3 ($2063 -> X=24, Y=24) & header Row 1
    a.set_ppu_addr(0x2022);
    a.draw_str_lbl("str_ppu_hdr");
    a.set_ppu_addr(0x2063);
    a.lda_i(TILE_SOLID_C1);
    a.sta_a(0x2007);
    a.set_ppu_addr(0x2462);
    a.draw_str_lbl("str_ppu_nt1");
    a.set_ppu_addr(0x2342);
    a.draw_str_lbl("str_ppu_back");

    a.draw_test_bars(0x2100, TILE_CHECKER_A, TILE_SOLID_C1, TILE_SOLID_C2);
    a.draw_test_bars(0x2500, TILE_CHECKER_B, TILE_SOLID_C3, TILE_SOLID_C2);

    // Distinct attributes across NT0 and NT1
    a.set_ppu_addr(0x23D0);
    a.ldx_i(32);
    a.stx_z(ZP_TMP0);
    a.label("ppu_a0_safe");
    a.lda_z(ZP_TMP0);
    a.and_i(0x03);
    a.tay();
    a.lda_ay_lbl("attr_quad_vals");
    a.sta_a(0x2007);
    a.dec_z(ZP_TMP0);
    a.bne("ppu_a0_safe");

    a.set_ppu_addr(0x27D0);
    a.ldx_i(32);
    a.stx_z(ZP_TMP0);
    a.label("ppu_a1_safe");
    a.lda_z(ZP_TMP0);
    a.eor_i(0xFF);
    a.and_i(0x03);
    a.tay();
    a.lda_ay_lbl("attr_quad_vals");
    a.sta_a(0x2007);
    a.dec_z(ZP_TMP0);
    a.bne("ppu_a1_safe");

    // Slot 0 box over solid BG tile at (24, 24) for Sprite-0 Hit verification
    a.set_oam_slot(0, 24, SPR_OAM_BOX, 0x02, 24);
    a.jsr("ppu_on");
    a.rts();

    a.label("update_ppu_room");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_SELECT);
    a.beq("ppu_r_start");
    a.jsr("sfx_blip");
    a.jmp("enter_title");

    // Start toggles $A000 Vertical (0) vs Horizontal (1) mirroring
    a.label("ppu_r_start");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_START);
    a.beq("ppu_r_b");
    a.lda_z(ZP_MIRROR_MODE);
    a.eor_i(0x01);
    a.sta_z(ZP_MIRROR_MODE);
    a.sta_a(0xA000);
    a.jsr("sfx_blip");

    // B cycles PPUMASK hardware modes ($1E, $18 left-8 clip, $1F grayscale, $3E/$5E/$9E emphasis)
    a.label("ppu_r_b");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_B);
    a.beq("ppu_r_a");
    a.inc_z(ZP_PPU_MASK_IDX);
    a.lda_z(ZP_PPU_MASK_IDX);
    a.cmp_i(6);
    a.bcc("ppu_mask_ok");
    a.lda_i(0);
    a.sta_z(ZP_PPU_MASK_IDX);
    a.label("ppu_mask_ok");
    a.tax();
    a.lda_ax_lbl("ppu_mask_modes");
    a.sta_z(ZP_PPUMASK_SHADOW);
    a.jsr("sfx_blip");

    // A toggles auto-scroll + Scanline 32 IRQ Raster Split
    a.label("ppu_r_a");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_A);
    a.beq("ppu_r_scroll");
    a.lda_z(ZP_AUTO_SCROLL);
    a.eor_i(0x01);
    a.sta_z(ZP_AUTO_SCROLL);
    a.sta_z(ZP_SPLIT_ENABLE);
    a.sta_z(ZP_ROOM_SUBSTATE);
    a.lda_i(32);
    a.sta_z(ZP_SPLIT_LINE);
    a.jsr("sfx_blip");

    a.label("ppu_r_scroll");
    a.lda_z(ZP_P1_BUTTONS);
    a.and_i(BTN_RIGHT);
    a.ora_z(ZP_AUTO_SCROLL);
    a.beq("ppu_r_left");
    a.lda_z(ZP_CAMERA_X_LO);
    a.clc();
    a.adc_i(2);
    a.sta_z(ZP_CAMERA_X_LO);
    a.bcc("ppu_r_y");
    a.lda_z(ZP_CAMERA_X_HI);
    a.eor_i(0x01);
    a.sta_z(ZP_CAMERA_X_HI);
    a.jmp("ppu_r_y");

    a.label("ppu_r_left");
    a.lda_z(ZP_P1_BUTTONS);
    a.and_i(BTN_LEFT);
    a.beq("ppu_r_y");
    a.lda_z(ZP_CAMERA_X_LO);
    a.sec();
    a.sbc_i(2);
    a.sta_z(ZP_CAMERA_X_LO);
    a.bcs("ppu_r_y");
    a.lda_z(ZP_CAMERA_X_HI);
    a.eor_i(0x01);
    a.sta_z(ZP_CAMERA_X_HI);

    a.label("ppu_r_y");
    a.lda_z(ZP_P1_BUTTONS);
    a.and_i(BTN_DOWN);
    a.beq("ppu_r_up");
    a.lda_z(ZP_SCROLL_Y);
    a.clc();
    a.adc_i(2);
    a.cmp_i(240);
    a.bcc("ppu_y_st");
    a.lda_i(0);
    a.label("ppu_y_st");
    a.sta_z(ZP_SCROLL_Y);
    a.label("ppu_r_up");
    a.lda_z(ZP_P1_BUTTONS);
    a.and_i(BTN_UP);
    a.beq("ppu_r_sync");
    a.lda_z(ZP_SCROLL_Y);
    a.sec();
    a.sbc_i(2);
    a.bcs("ppu_y_st2");
    a.lda_i(238);
    a.label("ppu_y_st2");
    a.sta_z(ZP_SCROLL_Y);

    a.label("ppu_r_sync");
    a.lda_z(ZP_CAMERA_X_LO);
    a.sta_z(ZP_SCROLL_X_LO);
    a.lda_z(ZP_CAMERA_X_HI);
    a.sta_z(ZP_SCROLL_X_HI);
    a.rts();

    // Mode 3: 64-Sprite OAM + 9-Sprite Overflow + BG Priority + 8x16 Lab
    a.label("enter_sprite_room");
    a.lda_i(MODE_SPRITE_ROOM);
    a.sta_z(ZP_MODE);
    a.lda_i(0);
    a.sta_z(ZP_SPRITE_FLIP);
    a.sta_z(ZP_SPR_MODE_FLAGS);
    a.sta_z(ZP_ROOM_SUBSTATE);
    a.lda_i(0x88);
    a.sta_z(ZP_PPU_CTRL);
    a.lda_i(0x1E);
    a.sta_z(ZP_PPUMASK_SHADOW);
    a.jsr("clear_oam_shadow");

    a.load_pal_lbl("pal_title");
    a.lda_i(TILE_SKY);
    a.jsr("clear_nametables");

    a.set_ppu_addr(0x2063);
    a.draw_str_lbl("str_spr_hdr");
    a.set_ppu_addr(0x2342);
    a.draw_str_lbl("str_spr_hint");

    // Solid Sprite-0 Hit anchor at Row 8, Col 3 ($2103 -> X=24, Y=64)
    a.set_ppu_addr(0x2103);
    a.lda_i(TILE_SOLID_C1);
    a.sta_a(0x2007);

    // Central BG pillar at cols 15..16, rows 6..23 for BG-behind-sprite priority check
    a.lda_i(0x04); // +32 vertical VRAM increment
    a.sta_a(0x2000);
    a.set_ppu_addr(0x20CF);
    a.ldx_i(18);
    a.lda_i(TILE_PILLAR);
    a.label("spr_pil0");
    a.sta_a(0x2007);
    a.dex();
    a.bne("spr_pil0");
    a.set_ppu_addr(0x20D0);
    a.ldx_i(18);
    a.label("spr_pil1");
    a.sta_a(0x2007);
    a.dex();
    a.bne("spr_pil1");
    a.lda_i(0x00);
    a.sta_a(0x2000);

    a.jsr("ppu_on");
    a.rts();

    a.label("update_sprite_room");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_SELECT);
    a.beq("spr_chk_a");
    a.lda_i(0x88);
    a.sta_z(ZP_PPU_CTRL);
    a.jsr("sfx_blip");
    a.jmp("enter_title");

    // A: toggle H+V flip (bit 0)
    a.label("spr_chk_a");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_A);
    a.beq("spr_chk_ovf");
    a.lda_z(ZP_SPRITE_FLIP);
    a.eor_i(0xC0);
    a.sta_z(ZP_SPRITE_FLIP);
    a.lda_z(ZP_SPR_MODE_FLAGS);
    a.eor_i(0x01);
    a.sta_z(ZP_SPR_MODE_FLAGS);
    a.jsr("sfx_blip");

    // Up/Down: toggle 9-sprite scanline overflow row at Y=64 (bit 1)
    a.label("spr_chk_ovf");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_UP | BTN_DOWN);
    a.beq("spr_chk_pri");
    a.lda_z(ZP_SPR_MODE_FLAGS);
    a.eor_i(0x02);
    a.sta_z(ZP_SPR_MODE_FLAGS);
    a.jsr("sfx_blip");

    // Left: toggle BG-behind-sprite priority attr 0x20 (bit 2)
    a.label("spr_chk_pri");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_LEFT);
    a.beq("spr_chk_8x16");
    a.lda_z(ZP_SPR_MODE_FLAGS);
    a.eor_i(0x04);
    a.sta_z(ZP_SPR_MODE_FLAGS);
    a.jsr("sfx_blip");

    // Right: toggle 8x16 sprite height PPUCTRL 0x20 (bit 3)
    a.label("spr_chk_8x16");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_RIGHT);
    a.beq("spr_fill64");
    a.lda_z(ZP_SPR_MODE_FLAGS);
    a.eor_i(0x08);
    a.sta_z(ZP_SPR_MODE_FLAGS);
    a.lda_z(ZP_PPU_CTRL);
    a.eor_i(0x20);
    a.sta_z(ZP_PPU_CTRL);
    a.sta_a(0x2000);
    a.jsr("sfx_blip");

    a.label("spr_fill64");
    a.lda_z(ZP_SPR_MODE_FLAGS);
    a.sta_z(ZP_ROOM_SUBSTATE);

    // Populate all 64 OAM sprites
    a.ldx_i(0);
    a.ldy_i(0);
    a.label("spr64_loop");
    // If slot < 9 AND overflow mode enabled -> Y = 64; else Y wave grid
    a.cpx_i(9);
    a.bcs("spr_normal_y");
    a.lda_z(ZP_SPR_MODE_FLAGS);
    a.and_i(0x02);
    a.beq("spr_normal_y");
    a.lda_i(64);
    a.jmp("spr_y_done");

    a.label("spr_normal_y");
    a.txa();
    a.lsr_a();
    a.lsr_a();
    a.lsr_a();
    a.asl_a();
    a.asl_a();
    a.asl_a();
    a.asl_a();
    a.clc();
    a.adc_i(64);
    a.sta_z(ZP_TMP0);
    a.cpx_i(0);
    a.beq("spr_no_wave_slot0");
    a.lda_z(ZP_FRAME_LO);
    a.lsr_a();
    a.lsr_a();
    a.clc();
    a.adc_z(ZP_TMP0);
    a.and_i(0x03);
    a.clc();
    a.adc_z(ZP_TMP0);
    a.jmp("spr_y_done");
    a.label("spr_no_wave_slot0");
    a.lda_z(ZP_TMP0);
    a.label("spr_y_done");
    a.sta_ay(0x0200);
    a.iny();

    // Tile: if 8x16 mode active use SPR_TALL_8X16_ODD, else cycle OAM box / hero / coin / enemy
    a.lda_z(ZP_SPR_MODE_FLAGS);
    a.and_i(0x08);
    a.beq("spr_8x8_tile");
    a.lda_i(SPR_TALL_8X16_ODD);
    a.jmp("spr_tile_wr");
    a.label("spr_8x8_tile");
    a.txa();
    a.and_i(0x03);
    a.beq("spr_tile_box");
    a.cmp_i(1);
    a.beq("spr_tile_hero");
    a.cmp_i(2);
    a.beq("spr_tile_coin");
    a.lda_i(SPR_ENEMY_0);
    a.jmp("spr_tile_wr");
    a.label("spr_tile_box");
    a.lda_i(SPR_OAM_BOX);
    a.jmp("spr_tile_wr");
    a.label("spr_tile_hero");
    a.lda_i(SPR_HERO_IDLE);
    a.jmp("spr_tile_wr");
    a.label("spr_tile_coin");
    a.lda_i(SPR_COIN_0);
    a.label("spr_tile_wr");
    a.sta_ay(0x0200);
    a.iny();

    // Attr = (col & 3) | flip | (bg_prio ? 0x20 : 0)
    a.txa();
    a.and_i(0x03);
    a.ora_z(ZP_SPRITE_FLIP);
    a.sta_z(ZP_TMP1);
    a.lda_z(ZP_SPR_MODE_FLAGS);
    a.and_i(0x04);
    a.beq("spr_attr_wr");
    a.lda_z(ZP_TMP1);
    a.ora_i(0x20);
    a.sta_z(ZP_TMP1);
    a.label("spr_attr_wr");
    a.lda_z(ZP_TMP1);
    a.sta_ay(0x0200);
    a.iny();

    // X = 24 + (col * 24) so col 0 starts at X=24 (hits BG tile at $2103!)
    a.txa();
    a.and_i(0x07);
    a.asl_a();
    a.asl_a();
    a.asl_a();
    a.sta_z(ZP_TMP0);
    a.asl_a();
    a.clc();
    a.adc_z(ZP_TMP0);
    a.clc();
    a.adc_i(24);
    a.sta_ay(0x0200);
    a.iny();

    a.inx();
    a.cpx_i(64);
    a.beq("spr64_done");
    a.jmp("spr64_loop");
    a.label("spr64_done");
    a.rts();

    // =================================================================
    // BANK 3 ($8000..=$9FFF, Active during MODE_APU_LAB=4, MODE_INPUT_SRAM_LAB=5, MODE_SYSTEM_SUITE=6)
    // =================================================================
    a.switch_bank(3, 0x8000);

    // -----------------------------------------------------------------
    // MODE 4: 5-CHANNEL APU + DMC DMA + FRAME IRQ LAB
    // -----------------------------------------------------------------
    a.label("enter_apu_lab");
    a.lda_i(MODE_APU_LAB);
    a.sta_z(ZP_MODE);
    a.lda_i(0);
    a.sta_z(ZP_APU_CURSOR);
    a.sta_z(ZP_ROOM_SUBSTATE);
    a.sta_z(ZP_NOISE_METALLIC);
    a.sta_z(ZP_APU_STATUS_LATCH);
    a.jsr("clear_oam_shadow");

    a.load_pal_lbl("pal_title");
    a.lda_i(TILE_SKY);
    a.jsr("clear_nametables");

    a.set_ppu_addr(0x2063);
    a.draw_str_lbl("str_apu_hdr");
    a.set_ppu_addr(0x2127);
    a.draw_str_lbl("str_apu_0");
    a.set_ppu_addr(0x2167);
    a.draw_str_lbl("str_apu_1");
    a.set_ppu_addr(0x21A7);
    a.draw_str_lbl("str_apu_2");
    a.set_ppu_addr(0x21E7);
    a.draw_str_lbl("str_apu_3");
    a.set_ppu_addr(0x2227);
    a.draw_str_lbl("str_apu_4");
    a.set_ppu_addr(0x2267);
    a.draw_str_lbl("str_apu_5");
    a.set_ppu_addr(0x2342);
    a.draw_str_lbl("str_apu_hint");

    a.jsr("ppu_on");
    a.rts();

    a.label("update_apu_lab");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_SELECT);
    a.beq("apu_chk_b");
    a.lda_i(0x40);
    a.sta_a(0x4017); // inhibit frame IRQ cleanly before leaving
    a.jsr("sfx_blip");
    a.jmp("enter_title");

    // B toggles Noise metallic short-mode bit 7 (0x80)
    a.label("apu_chk_b");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_B);
    a.beq("apu_nav_dn");
    a.lda_z(ZP_NOISE_METALLIC);
    a.eor_i(0x80);
    a.sta_z(ZP_NOISE_METALLIC);
    a.jsr("sfx_blip");

    a.label("apu_nav_dn");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_DOWN);
    a.beq("apu_nav_up");
    a.inc_z(ZP_APU_CURSOR);
    a.lda_z(ZP_APU_CURSOR);
    a.cmp_i(6);
    a.bcc("apu_nav_ok");
    a.lda_i(0);
    a.sta_z(ZP_APU_CURSOR);
    a.label("apu_nav_ok");
    a.sta_z(ZP_ROOM_SUBSTATE);

    a.label("apu_nav_up");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_UP);
    a.beq("apu_chk_play");
    a.lda_z(ZP_APU_CURSOR);
    a.bne("apu_up_dec");
    a.lda_i(6);
    a.label("apu_up_dec");
    a.sec();
    a.sbc_i(1);
    a.sta_z(ZP_APU_CURSOR);
    a.sta_z(ZP_ROOM_SUBSTATE);

    a.label("apu_chk_play");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_A | BTN_START);
    a.bne("apu_do_play");
    a.jmp("apu_draw_oam");
    a.label("apu_do_play");

    a.lda_z(ZP_APU_CURSOR);
    a.bne("apu_ch1");
    a.jsr("sfx_jump"); // Row 0: Pulse 1 sweep
    a.jmp("apu_sample_4015");

    a.label("apu_ch1");
    a.cmp_i(1);
    a.bne("apu_ch2");
    a.jsr("sfx_coin"); // Row 1: Pulse 2 decay
    a.jmp("apu_sample_4015");

    a.label("apu_ch2");
    a.cmp_i(2);
    a.bne("apu_ch3");
    a.lda_i(0xFF);
    a.sta_a(0x4008);
    a.lda_i(0xAB);
    a.sta_a(0x400A);
    a.lda_i(0x21);
    a.sta_a(0x400B);
    a.lda_i(0x16);
    a.sta_z(ZP_SFX_TIMER);
    a.inc_z(ZP_SFX_COUNT);
    a.jmp("apu_sample_4015");

    a.label("apu_ch3");
    a.cmp_i(3);
    a.bne("apu_ch4");
    a.lda_i(0x1F);
    a.sta_a(0x400C);
    a.lda_z(ZP_NOISE_METALLIC);
    a.ora_i(0x06);
    a.sta_a(0x400E);
    a.lda_i(0x38);
    a.sta_a(0x400F);
    a.lda_i(0x10);
    a.sta_z(ZP_SFX_TIMER);
    a.inc_z(ZP_SFX_COUNT);
    a.jmp("apu_sample_4015");

    a.label("apu_ch4");
    a.cmp_i(4);
    a.bne("apu_ch5");
    a.inc_z(ZP_SFX_COUNT);
    a.jsr("trigger_dmc_sample"); // Row 4: DMC DPCM sample DMA ($FC00)
    a.jmp("apu_sample_4015");

    a.label("apu_ch5");
    // Row 5: Full 5-channel chord + enable 4-step Frame Counter IRQ ($4017 = 0x00)
    a.jsr("sfx_coin");
    a.lda_i(0x5E);
    a.sta_a(0x4000);
    a.lda_i(0x00);
    a.sta_a(0x4001);
    a.lda_i(0xD5);
    a.sta_a(0x4002);
    a.lda_i(0x20);
    a.sta_a(0x4003);
    a.lda_i(0xFF);
    a.sta_a(0x4008);
    a.lda_i(0x55);
    a.sta_a(0x400A);
    a.lda_i(0x21);
    a.sta_a(0x400B);
    a.lda_i(0x18);
    a.sta_a(0x400C);
    a.lda_i(0x04);
    a.sta_a(0x400E);
    a.lda_i(0x18);
    a.sta_a(0x400F);
    a.jsr("trigger_dmc_sample");
    a.lda_i(0x00);
    a.sta_a(0x4017); // Enable 4-step Frame Counter IRQ (~29830 cycles -> caught by irq_handler into ZP_APU_STATUS_LATCH!)
    a.lda_i(0x18);
    a.sta_z(ZP_SFX_TIMER);

    a.label("apu_sample_4015");
    a.lda_a(0x4015);
    a.ora_z(ZP_APU_STATUS_LATCH);
    a.sta_z(ZP_APU_STATUS_LATCH);

    a.label("apu_draw_oam");
    a.lda_z(ZP_APU_CURSOR);
    a.asl_a();
    a.asl_a();
    a.asl_a();
    a.asl_a();
    a.clc();
    a.adc_i(71); // Row 9 * 8 - 1 = 71
    a.sta_a(0x0200);
    a.lda_i(SPR_CURSOR);
    a.sta_a(0x0201);
    a.lda_i(0x02);
    a.sta_a(0x0202);
    a.lda_i(44);
    a.sta_a(0x0203);
    a.rts();

    // -----------------------------------------------------------------
    // MODE 5: P1/P2 CONTROLLER + 8KB SRAM + GAME GENIE CHEAT PROBE LAB
    // -----------------------------------------------------------------
    a.label("enter_input_sram_lab");
    a.lda_i(MODE_INPUT_SRAM_LAB);
    a.sta_z(ZP_MODE);
    a.lda_i(0);
    a.sta_z(ZP_ROOM_SUBSTATE);
    a.jsr("clear_oam_shadow");

    a.load_pal_lbl("pal_title");
    a.lda_i(TILE_SKY);
    a.jsr("clear_nametables");

    a.set_ppu_addr(0x2064);
    a.draw_str_lbl("str_in_hdr");
    a.set_ppu_addr(0x2124);
    a.draw_str_lbl("str_in_btns");
    a.set_ppu_addr(0x2161);
    a.draw_str_lbl("str_in_p1");
    a.set_ppu_addr(0x21A1);
    a.draw_str_lbl("str_in_p2");
    a.set_ppu_addr(0x2204);
    a.draw_str_lbl("str_hi_prefix");
    a.set_ppu_addr(0x2244);
    a.draw_str_lbl("str_boots_line");
    a.lda_a(SRAM_BOOTS);
    a.jsr("draw_dec3");
    a.set_ppu_addr(0x2284);
    a.draw_str_lbl("str_cheat_line");
    a.set_ppu_addr(0x2342);
    a.draw_str_lbl("str_in_hint");

    a.jsr("ppu_on");
    a.rts();

    a.label("update_input_sram_lab");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_SELECT);
    a.beq("in_chk_a");
    a.jsr("sfx_blip");
    a.jmp("enter_title");

    a.label("in_chk_a");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_A | BTN_START);
    a.beq("in_draw_oam");
    a.inc_a(SRAM_HI_LO);
    a.lda_a(SRAM_HI_LO);
    a.sta_z(ZP_HIGH_SCORE_LO);
    a.eor_a(SRAM_HI_HI);
    a.eor_i(0x5A);
    a.sta_a(SRAM_CSUM);
    a.inc_z(ZP_ROOM_SUBSTATE);
    a.jsr("sfx_coin");

    a.label("in_draw_oam");
    a.jsr("clear_oam_shadow");
    a.ldy_i(0);

    // P1 8 buttons at Row 11 (Y=87)
    a.ldx_i(0);
    a.label("in_p1_loop");
    a.lda_z(ZP_P1_BUTTONS);
    a.and_ax_lbl("bit_masks_msb");
    a.beq("in_p1_off");
    a.lda_i(87);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(SPR_BTN_HL);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(0x02);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_ax_lbl("btn_oam_x");
    a.sta_ay(0x0200);
    a.iny();
    a.label("in_p1_off");
    a.inx();
    a.cpx_i(8);
    a.bne("in_p1_loop");

    // P2 8 buttons at Row 13 (Y=103)
    a.ldx_i(0);
    a.label("in_p2_loop");
    a.lda_z(ZP_P2_BUTTONS);
    a.and_ax_lbl("bit_masks_msb");
    a.beq("in_p2_off");
    a.lda_i(103);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(SPR_P2_SPARK);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(0x03);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_ax_lbl("btn_oam_x");
    a.sta_ay(0x0200);
    a.iny();
    a.label("in_p2_off");
    a.inx();
    a.cpx_i(8);
    a.bne("in_p2_loop");

    a.sty_z(ZP_OAM_IDX);
    // Live SRAM HI digits at Y=127, X=104
    a.lda_i(0x02);
    a.sta_z(ZP_TMP0);
    a.lda_i(104);
    a.sta_z(ZP_TMP1);
    a.lda_z(ZP_HIGH_SCORE_LO);
    a.jsr("oam_write_dec3");
    // Live CHEAT $FF00 probe value at Y=159, X=136
    a.lda_i(0x03);
    a.sta_z(ZP_TMP0);
    a.lda_i(136);
    a.sta_z(ZP_TMP1);
    a.lda_z(ZP_CHEAT_PROBE);
    a.jsr("oam_write_dec3");
    a.rts();

    // -----------------------------------------------------------------
    // MODE 6: AUTOMATED 8-SUBSYSTEM HARDWARE & MAPPER SUITE
    // -----------------------------------------------------------------
    a.label("enter_system_suite");
    a.sei(); // Mask interrupts cleanly during synchronous PRG/CHR/Mirroring checks
    a.lda_i(MODE_SYSTEM_SUITE);
    a.sta_z(ZP_MODE);
    a.lda_i(0);
    a.sta_z(ZP_SUITE_PASS_MASK);
    a.sta_z(ZP_ROOM_SUBSTATE);
    a.sta_z(ZP_IRQ_COUNT);
    a.sta_z(ZP_PPU_STATUS_LATCH);
    a.jsr("clear_oam_shadow");

    // ------------------------------------------------------------
    // Test 0 (Bit 0 = 0x01): CPU 6502 Official + Documented Unofficial Opcodes
    // ------------------------------------------------------------
    a.lda_i(0x50);
    a.clc();
    a.adc_i(0x50); // 0xA0 sets signed overflow V=1
    a.j_bvc("t0_fail");
    // LAX + SAX
    a.lda_i(0x3C);
    a.sta_z(ZP_OPCODE_SCRATCH);
    a.lax_z(ZP_OPCODE_SCRATCH); // A = X = 0x3C
    a.cpx_i(0x3C);
    a.j_bne("t0_fail");
    a.ldx_i(0x0F);
    a.sax_z(ZP_OPCODE_SCRATCH); // 0x3C & 0x0F = 0x0C -> ZP_OPCODE_SCRATCH
    a.lda_z(ZP_OPCODE_SCRATCH);
    a.cmp_i(0x0C);
    a.j_bne("t0_fail");
    // DCP ($0C -> $0B, A=$0B -> Z=1, C=1)
    a.lda_i(0x0B);
    a.dcp_z(ZP_OPCODE_SCRATCH);
    a.j_bne("t0_fail");
    // ISB ($0B -> $0C, A=0x10 - 0x0C (C=1) = 0x04)
    a.lda_i(0x10);
    a.sec();
    a.isb_z(ZP_OPCODE_SCRATCH);
    a.cmp_i(0x04);
    a.j_bne("t0_fail");
    // SLO ($0C -> $18, A = 0x04 | 0x18 = 0x1C)
    a.slo_z(ZP_OPCODE_SCRATCH);
    a.cmp_i(0x1C);
    a.j_bne("t0_fail");
    // RLA ($18 -> $30 with C=0, A = 0x1C & 0x30 = 0x10)
    a.clc();
    a.rla_z(ZP_OPCODE_SCRATCH);
    a.cmp_i(0x10);
    a.j_bne("t0_fail");
    // SRE ($30 -> $18, A = 0x10 ^ 0x18 = 0x08)
    a.sre_z(ZP_OPCODE_SCRATCH);
    a.cmp_i(0x08);
    a.j_bne("t0_fail");
    // RRA ($18 -> $0C with C=0, ADC 0x0C -> 0x14)
    a.clc();
    a.rra_z(ZP_OPCODE_SCRATCH);
    a.cmp_i(0x14);
    a.j_bne("t0_fail");
    // ANC (0x91 & 0xFF = 0x91 -> C=1)
    a.lda_i(0x91);
    a.anc_i(0xFF);
    a.j_bcc("t0_fail");
    // ALR ((0x84 & 0xFF) >> 1 = 0x42)
    a.lda_i(0x84);
    a.alr_i(0xFF);
    a.cmp_i(0x42);
    a.j_bne("t0_fail");
    // ARR (C=0, (0x80 >> 1) = 0x40 -> C=1)
    a.clc();
    a.lda_i(0x80);
    a.arr_i(0xFF);
    a.cmp_i(0x40);
    a.j_bne("t0_fail");
    // AXS ((0xFF & 0x55) - 0x05 -> X = 0x50)
    a.lda_i(0xFF);
    a.ldx_i(0x55);
    a.axs_i(0x05);
    a.cpx_i(0x50);
    a.j_bne("t0_fail");
    // Unofficial SBC $EB (0x50 - 0x10 = 0x40)
    a.sec();
    a.lda_i(0x50);
    a.sbc_unoff_i(0x10);
    a.cmp_i(0x40);
    a.j_bne("t0_fail");
    // 1/2/3-byte illegal NOPs + indirect (ZP,X) and (ZP),Y checks
    a.nop();
    a.nop2_i(0x42);
    a.nop3_a(0x6000);
    a.lda_i(0x5A);
    a.sta_z(ZP_OPCODE_SCRATCH);
    a.lda_i(ZP_OPCODE_SCRATCH);
    a.sta_z(ZP_IND_PTR_LO);
    a.lda_i(0x00);
    a.sta_z(ZP_IND_PTR_HI);
    a.ldx_i(0x00);
    a.lda_ix(ZP_IND_PTR_LO);
    a.cmp_i(0x5A);
    a.bne("t0_fail");
    a.ldy_i(0x00);
    a.lda_iy(ZP_IND_PTR_LO);
    a.cmp_i(0x5A);
    a.bne("t0_fail");
    // Bit 0 pass via ZP_SUITE_PASS_MASK |= 0x01
    a.lda_z(ZP_SUITE_PASS_MASK);
    a.ora_i(0x01);
    a.sta_z(ZP_SUITE_PASS_MASK);
    a.label("t0_fail");

    // ------------------------------------------------------------
    // Test 1 (Bit 1 = 0x02): 2KB RAM Mirroring & 8KB Battery PRG-RAM
    // ------------------------------------------------------------
    a.lda_i(0xA7);
    a.sta_a(0x01F0);
    a.cmp_a(0x09F0);
    a.j_bne("t1_fail");
    a.cmp_a(0x11F0);
    a.j_bne("t1_fail");
    a.cmp_a(0x19F0);
    a.j_bne("t1_fail");
    a.lda_i(0x5C);
    a.sta_a(0x19F0);
    a.cmp_a(0x01F0);
    a.j_bne("t1_fail");
    // Non-aliasing 8KB PRG-RAM banks ($6100, $6900, $7100, $7FF0)
    a.lda_i(0x61);
    a.sta_a(0x6100);
    a.lda_i(0x69);
    a.sta_a(0x6900);
    a.lda_i(0x71);
    a.sta_a(0x7100);
    a.lda_i(0x7F);
    a.sta_a(0x7FF0);
    a.lda_a(0x6100);
    a.cmp_i(0x61);
    a.bne("t1_fail");
    a.lda_a(0x6900);
    a.cmp_i(0x69);
    a.bne("t1_fail");
    a.lda_a(0x7100);
    a.cmp_i(0x71);
    a.bne("t1_fail");
    a.lda_a(0x7FF0);
    a.cmp_i(0x7F);
    a.bne("t1_fail");
    a.lda_a(SRAM_SIG0);
    a.cmp_i(b'O');
    a.bne("t1_fail");
    a.lda_z(ZP_SUITE_PASS_MASK);
    a.ora_i(0x02);
    a.sta_z(ZP_SUITE_PASS_MASK);
    a.label("t1_fail");

    // ------------------------------------------------------------
    // Test 2 (Bit 2 = 0x04): MMC3 PRG Bank Switching (Mode 0 + Mode 1)
    // ------------------------------------------------------------
    a.jsr("suite_test_prg_modes_bank7");
    a.bcs("t2_fail");
    a.lda_z(ZP_SUITE_PASS_MASK);
    a.ora_i(0x04);
    a.sta_z(ZP_SUITE_PASS_MASK);
    a.label("t2_fail");

    // ------------------------------------------------------------
    // Test 3 (Bit 3 = 0x08): MMC3 CHR Bank Switching + CHR Inversion ($8000 bit 7)
    // ------------------------------------------------------------
    a.mmc3_bank(0, CHR_SIG_BANK24);
    a.mmc3_bank(2, CHR_SIG_BANK26);
    a.set_ppu_addr(0x0000);
    a.lda_a(0x2007); // discard buffered byte
    a.lda_a(0x2007); // real $0000 byte
    a.cmp_i(CHR_SIG_BANK24_VAL);
    a.j_bne("t3_restore_fail");
    a.set_ppu_addr(0x1000);
    a.lda_a(0x2007);
    a.lda_a(0x2007); // real $1000 byte
    a.cmp_i(CHR_SIG_BANK26_VAL);
    a.j_bne("t3_restore_fail");
    // Flip chr_inversion = 1 (0x80) -> R2 now at $0000 and R0 at $1000!
    a.lda_i(0x80);
    a.sta_a(0x8000);
    a.set_ppu_addr(0x0000);
    a.lda_a(0x2007);
    a.lda_a(0x2007);
    a.cmp_i(CHR_SIG_BANK26_VAL);
    a.bne("t3_restore_fail");
    a.set_ppu_addr(0x1000);
    a.lda_a(0x2007);
    a.lda_a(0x2007);
    a.cmp_i(CHR_SIG_BANK24_VAL);
    a.bne("t3_restore_fail");
    a.lda_z(ZP_SUITE_PASS_MASK);
    a.ora_i(0x08);
    a.sta_z(ZP_SUITE_PASS_MASK);
    a.label("t3_restore_fail");
    a.mmc3_bank(0, 0);
    a.mmc3_bank(1, 2);
    a.mmc3_bank(2, 4);
    a.mmc3_bank(3, 5);
    a.mmc3_bank(4, 6);
    a.mmc3_bank(5, 7);

    // ------------------------------------------------------------
    // Test 4 (Bit 4 = 0x10): MMC3 Dynamic $A000 Vertical vs Horizontal Mirroring
    // ------------------------------------------------------------
    a.lda_i(0x00); // Vertical: $2000==$2800, $2400==$2C00
    a.sta_a(0xA000);
    a.set_ppu_addr(0x2000);
    a.lda_i(0x31);
    a.sta_a(0x2007);
    a.set_ppu_addr(0x2400);
    a.lda_i(0x32);
    a.sta_a(0x2007);
    a.set_ppu_addr(0x2800);
    a.lda_a(0x2007);
    a.lda_a(0x2007);
    a.cmp_i(0x31);
    a.j_bne("t4_fail");
    a.set_ppu_addr(0x2C00);
    a.lda_a(0x2007);
    a.lda_a(0x2007);
    a.cmp_i(0x32);
    a.j_bne("t4_fail");

    a.lda_i(0x01); // Horizontal: $2000==$2400, $2800==$2C00
    a.sta_a(0xA000);
    a.set_ppu_addr(0x2000);
    a.lda_i(0x41);
    a.sta_a(0x2007);
    a.set_ppu_addr(0x2800);
    a.lda_i(0x42);
    a.sta_a(0x2007);
    a.set_ppu_addr(0x2400);
    a.lda_a(0x2007);
    a.lda_a(0x2007);
    a.cmp_i(0x41);
    a.bne("t4_fail");
    a.set_ppu_addr(0x2C00);
    a.lda_a(0x2007);
    a.lda_a(0x2007);
    a.cmp_i(0x42);
    a.bne("t4_fail");
    a.lda_z(ZP_SUITE_PASS_MASK);
    a.ora_i(0x10);
    a.sta_z(ZP_SUITE_PASS_MASK);
    a.label("t4_fail");
    a.lda_i(0x00);
    a.sta_a(0xA000);

    // ------------------------------------------------------------
    // Build Clean Hardware Suite Dashboard UI + Sensor Bar + Start APU 5-Ch (Bit 7)
    // ------------------------------------------------------------
    a.load_pal_lbl("pal_title");
    a.lda_i(TILE_SKY);
    a.jsr("clear_nametables");

    // Top Header (Row 1, Col 3 = $2023)
    a.set_ppu_addr(0x2023);
    a.draw_str_lbl("str_suite_hdr");

    // 8 Suite rows at Rows 6, 8, 10, 12, 14, 16, 18, 20 (addr = $20C2 + row*64)
    for row in 0..8u16 {
        let addr = 0x20C2u16 + row * 64;
        a.set_ppu_addr(addr);
        a.draw_str_lbl(&format!("str_suite_{row}"));
    }

    // Bottom hint Row 24, Col 2 ($2302)
    a.set_ppu_addr(0x2302);
    a.draw_str_lbl("str_suite_hint");

    // Sensor BG solid tile at Row 26, Col 3 ($2343 -> X=24, Y=208) for live Sprite-0 Hit
    a.set_ppu_addr(0x2343);
    a.lda_i(TILE_SOLID_C1);
    a.sta_a(0x2007);

    // Place OAM slots 0..=8 at Y=208 (9 sprites on one scanline! Slot 0 at X=24 overlaps $2343 -> Sprite-0 Hit 0x40 + Overflow 0x20!)
    a.ldx_i(0);
    a.ldy_i(0);
    a.label("suite_oam_spr0");
    a.lda_i(208);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(SPR_OAM_BOX);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(0x02);
    a.sta_ay(0x0200);
    a.iny();
    a.txa();
    a.asl_a();
    a.asl_a();
    a.asl_a();
    a.asl_a(); // *16
    a.clc();
    a.adc_i(24);
    a.sta_ay(0x0200);
    a.iny();
    a.inx();
    a.cpx_i(9);
    a.bne("suite_oam_spr0");

    // Test 7 (Bit 7 = 0x80): Enable all 4 synth channels + 65-byte DMC sample -> verify $4015 & 0x1F == 0x1F!
    a.jsr("sfx_coin");
    a.lda_i(0x5E);
    a.sta_a(0x4000);
    a.lda_i(0x00);
    a.sta_a(0x4001);
    a.lda_i(0xD5);
    a.sta_a(0x4002);
    a.lda_i(0x20);
    a.sta_a(0x4003);
    a.lda_i(0xFF);
    a.sta_a(0x4008);
    a.lda_i(0x55);
    a.sta_a(0x400A);
    a.lda_i(0x21);
    a.sta_a(0x400B);
    a.lda_i(0x18);
    a.sta_a(0x400C);
    a.lda_i(0x04);
    a.sta_a(0x400E);
    a.lda_i(0x18);
    a.sta_a(0x400F);
    a.jsr("trigger_dmc_sample_silent");
    a.lda_a(0x4015);
    a.and_i(0x1F);
    a.sta_z(ZP_APU_STATUS_LATCH);
    a.cmp_i(0x1F);
    a.bne("t7_fail");
    a.lda_z(ZP_SUITE_PASS_MASK);
    a.ora_i(0x80);
    a.sta_z(ZP_SUITE_PASS_MASK);
    a.label("t7_fail");
    a.lda_i(0x14);
    a.sta_z(ZP_SFX_TIMER);

    // Arm Scanline 32 IRQ split for live Bit 6 verification
    a.lda_i(1);
    a.sta_z(ZP_SPLIT_ENABLE);
    a.lda_i(32);
    a.sta_z(ZP_SPLIT_LINE);
    a.lda_i(0x1E);
    a.sta_z(ZP_PPUMASK_SHADOW);

    a.jsr("ppu_on");
    a.cli(); // Re-enable CPU IRQs for live scanline counter test
    a.rts();

    a.label("update_system_suite");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_SELECT);
    a.beq("suite_chk_rerun");
    a.jsr("sfx_blip");
    a.jmp("enter_title");

    a.label("suite_chk_rerun");
    a.lda_z(ZP_P1_PRESSED);
    a.and_i(BTN_A | BTN_START);
    a.beq("suite_live_checks");
    a.jsr("sfx_blip");
    a.jsr("ppu_off");
    a.jmp("enter_system_suite");

    a.label("suite_live_checks");
    // Bit 5 (0x20): live frame PPU Sprite-0 Hit (0x40) + 9-sprite Overflow (0x20)
    a.lda_z(ZP_PPU_STATUS_LATCH);
    a.and_i(0x60);
    a.cmp_i(0x60);
    a.bne("suite_chk_irq");
    a.lda_z(ZP_SUITE_PASS_MASK);
    a.ora_i(0x20);
    a.sta_z(ZP_SUITE_PASS_MASK);

    // Bit 6 (0x40): live frame MMC3 Scanline IRQ counter active
    a.label("suite_chk_irq");
    a.lda_z(ZP_IRQ_COUNT);
    a.beq("suite_render_badges");
    a.lda_z(ZP_SUITE_PASS_MASK);
    a.ora_i(0x40);
    a.sta_z(ZP_SUITE_PASS_MASK);

    a.label("suite_render_badges");
    a.lda_z(ZP_SUITE_PASS_MASK);
    a.sta_z(ZP_ROOM_SUBSTATE);

    // Keep OAM slots 0..=8 at Y=208, render pass/fail checkmark sprites for rows 0..7 in slots 9..16 (at X=232),
    // and 3-digit ZP_SUITE_PASS_MASK ("255") in slots 17..19 at Row 24 (Y=191, X=104)
    a.lda_i(36);
    a.sta_z(ZP_OAM_IDX);
    a.ldx_i(0);
    a.label("suite_badge_loop");
    a.ldy_z(ZP_OAM_IDX);
    a.txa();
    a.asl_a();
    a.asl_a();
    a.asl_a();
    a.asl_a();
    a.clc();
    a.adc_i(47); // Row 6 * 8 - 1 = 47
    a.sta_ay(0x0200);
    a.iny();

    a.lda_z(ZP_SUITE_PASS_MASK);
    a.and_ax_lbl("bit_masks");
    a.beq("badge_is_fail");
    a.lda_i(SPR_PASS_BADGE);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(0x03); // green
    a.jmp("badge_attr_wr");
    a.label("badge_is_fail");
    a.lda_i(SPR_FAIL_BADGE);
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(0x01); // red
    a.label("badge_attr_wr");
    a.sta_ay(0x0200);
    a.iny();
    a.lda_i(228);
    a.sta_ay(0x0200);
    a.iny();
    a.sty_z(ZP_OAM_IDX);

    a.inx();
    a.cpx_i(8);
    a.bne("suite_badge_loop");

    // 3-digit pass mask summary ("255") at Y=191, X=104
    a.lda_i(0x02);
    a.sta_z(ZP_TMP0);
    a.lda_i(104);
    a.sta_z(ZP_TMP1);
    a.lda_z(ZP_SUITE_PASS_MASK);
    a.jsr("oam_write_dec3");
    a.rts();

    // =================================================================
    // Vectors & iNES Mapper 4 Cartridge Assembly
    // =================================================================
    a.set_vectors("nmi_handler", "reset", "irq_handler");
    let prg = a.resolve();
    let chr = build_chr_rom();

    // iNES 1.0 Header:
    // PRG = 4 * 16KB = 64KB (8 x 8KB MMC3 banks)
    // CHR = 4 * 8KB = 32KB (32 x 1KB MMC3 banks)
    // Flags 6 = 0x43: Mapper 4 lower nibble (4<<4), Battery SRAM (0x02), Vertical mirroring (0x01)
    let mut rom = Vec::with_capacity(16 + TEST_GAME_PRG_SIZE + TEST_GAME_CHR_SIZE);
    rom.extend_from_slice(&[
        0x4E, 0x45, 0x53, 0x1A, // "NES\x1A"
        4,    // 4 * 16KB PRG = 64KB
        4,    // 4 * 8KB CHR = 32KB
        0x43, // Flags 6: Mapper 4 low=4, Vertical mirroring + Battery SRAM
        0x00, // Flags 7: Mapper 4 high=0
        0, 0, 0, 0, 0, 0, 0, 0,
    ]);
    rom.extend_from_slice(&prg);
    rom.extend_from_slice(&chr);
    rom
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::Bus;
    use crate::cartridge::Cartridge;
    use crate::cpu::Cpu;

    #[test]
    fn test_game_rom_has_valid_mmc3_header_and_boots_to_title() {
        let rom = build_test_game_rom();
        assert_eq!(rom.len(), 16 + TEST_GAME_PRG_SIZE + TEST_GAME_CHR_SIZE);
        assert_eq!(&rom[0..4], b"NES\x1A");
        let cart = Cartridge::new(&rom).expect("valid iNES test cartridge");
        assert!(matches!(
            cart.mapper,
            crate::mapper::MapperEnum::Mapper004(_)
        ));
        assert!(cart.has_battery);
        let mut bus = Bus::new(cart);
        let mut cpu = Cpu::new();
        cpu.reset(&mut bus);

        for _ in 0..10 {
            loop {
                cpu.clock(&mut bus);
                bus.tick(1);
                if bus.ppu.frame_complete() {
                    break;
                }
            }
        }

        assert_eq!(bus.cpu_read(ZP_MODE as u16), MODE_TITLE);
        assert!(
            bus.cpu_read(ZP_FRAME_LO as u16) >= 6,
            "expected main loop frames >= 6, got {}",
            bus.cpu_read(ZP_FRAME_LO as u16)
        );
        assert!(
            bus.ppu.frame_data.iter().any(|&px| (px & 0x00FF_FFFF) != 0),
            "expected title screen PPU output to be non-black"
        );
        assert_eq!(bus.cpu_read(SRAM_SIG0), b'O');
        assert_eq!(bus.cpu_read(SRAM_SIG1), b'X');
        assert_eq!(bus.cpu_read(SRAM_SIG2), b'H');
        assert_eq!(bus.cpu_read(SRAM_SIG3), b'I');
        assert_eq!(bus.cpu_read(SRAM_BOOTS), 1);
    }
}
