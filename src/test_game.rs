use std::collections::HashMap;

pub const TEST_GAME_PROVENANCE: &str = "Generated OxideNES original playable test game cartridge (OXIDE RUNNER): 100% synthetic 6502 machine code and procedural geometric CHR tiles, zero external ROM assets.";
pub const TEST_GAME_TITLE: &str = "OXIDE RUNNER";
pub const TEST_GAME_VIRTUAL_PATH: &str = "builtin://oxide-runner";
pub const TEST_GAME_FILE_STEM: &str = "oxide_runner";

const PRG_BASE: u16 = 0x8000;
const PRG_SIZE: usize = 32 * 1024;
const CHR_SIZE: usize = 8 * 1024;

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

// Public telemetry contract ($0010..=$0024)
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

// Extended gameplay state ($0025..=$003F)
const ZP_HIGH_SCORE_HI: u8 = 0x25;
const ZP_ENEMY0_X_LO: u8 = 0x26;
const ZP_ENEMY0_X_HI: u8 = 0x27;
const ZP_ENEMY0_DIR: u8 = 0x28;
const ZP_ENEMY1_X_LO: u8 = 0x29;
const ZP_ENEMY1_X_HI: u8 = 0x2A;
const ZP_ENEMY1_DIR: u8 = 0x2B;
const ZP_WORLD_X_LO: u8 = 0x2C;
const ZP_WORLD_X_HI: u8 = 0x2D;
const ZP_REL_X_LO: u8 = 0x2E;
const ZP_OAM_IDX: u8 = 0x30;
const ZP_DIGITS_HUNDREDS: u8 = 0x31;
const ZP_DIGITS_TENS: u8 = 0x32;
const ZP_DIGITS_ONES: u8 = 0x33;
const ZP_PREV_PLAYER_Y: u8 = 0x34;
const ZP_AUTO_SCROLL: u8 = 0x35;
const ZP_SPRITE_FLIP: u8 = 0x36;
const ZP_APU_CURSOR: u8 = 0x37;
const ZP_MUSIC_ACTIVE: u8 = 0x38;

// Button bit masks in $0014 / $0015 (shifted left via LSR $4016 / ROL ZP)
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

// Battery SRAM ($6000..=$6007)
const SRAM_SIG0: u16 = 0x6000;
const SRAM_SIG1: u16 = 0x6001;
const SRAM_SIG2: u16 = 0x6002;
const SRAM_SIG3: u16 = 0x6003;
const SRAM_HI_LO: u16 = 0x6004;
const SRAM_HI_HI: u16 = 0x6005;
const SRAM_BOOTS: u16 = 0x6006;
const SRAM_CSUM: u16 = 0x6007;

// Tile IDs in Pattern Table 0 (Background)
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

// Sprite Tile IDs in Pattern Table 1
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
const SPR_DIGIT_BASE: u8 = 0x10; // '0'..'9' at 0x10..=0x19
const SPR_LETTER_P: u8 = 0x20; // 'P','A','U','S','E','D' at 0x20..=0x25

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
    offset: usize,
    label: String,
    kind: FixupKind,
}

struct Asm6502 {
    prg: Vec<u8>,
    labels: HashMap<String, u16>,
    fixups: Vec<Fixup>,
}

impl Asm6502 {
    fn new() -> Self {
        Self {
            prg: vec![0xFF; PRG_SIZE],
            labels: HashMap::new(),
            fixups: Vec::new(),
        }
    }

    fn emit_at(&mut self, addr: u16, pos: &mut usize, bytes: &[u8]) {
        for &b in bytes {
            assert!(*pos < 0x7FFA, "PRG overflowed vector table at {pos:#X}");
            self.prg[*pos] = b;
            *pos += 1;
        }
        let _ = addr;
    }

    fn cur_addr(&self, pos: usize) -> u16 {
        PRG_BASE + pos as u16
    }

    fn label(&mut self, name: &str, pos: usize) {
        let addr = self.cur_addr(pos);
        let prev = self.labels.insert(name.to_string(), addr);
        assert!(prev.is_none(), "duplicate label {name}");
    }

    fn b(&mut self, pos: &mut usize, op: u8) {
        self.emit_at(self.cur_addr(*pos), pos, &[op]);
    }

    fn b2(&mut self, pos: &mut usize, op: u8, imm: u8) {
        self.emit_at(self.cur_addr(*pos), pos, &[op, imm]);
    }

    fn abs(&mut self, pos: &mut usize, op: u8, addr: u16) {
        self.emit_at(
            self.cur_addr(*pos),
            pos,
            &[op, (addr & 0xFF) as u8, (addr >> 8) as u8],
        );
    }

    fn abs_lbl(&mut self, pos: &mut usize, op: u8, lbl: &str) {
        self.b(pos, op);
        self.fixups.push(Fixup {
            offset: *pos,
            label: lbl.to_string(),
            kind: FixupKind::Abs16,
        });
        *pos += 2;
    }

    fn rel_lbl(&mut self, pos: &mut usize, op: u8, lbl: &str) {
        self.b(pos, op);
        self.fixups.push(Fixup {
            offset: *pos,
            label: lbl.to_string(),
            kind: FixupKind::Rel8,
        });
        *pos += 1;
    }

    fn lo_lbl(&mut self, pos: &mut usize, op: u8, lbl: &str) {
        self.b(pos, op);
        self.fixups.push(Fixup {
            offset: *pos,
            label: lbl.to_string(),
            kind: FixupKind::LoByte,
        });
        *pos += 1;
    }

    fn hi_lbl(&mut self, pos: &mut usize, op: u8, lbl: &str) {
        self.b(pos, op);
        self.fixups.push(Fixup {
            offset: *pos,
            label: lbl.to_string(),
            kind: FixupKind::HiByte,
        });
        *pos += 1;
    }

    // Convenience instructions
    fn sei(&mut self, p: &mut usize) {
        self.b(p, 0x78);
    }
    fn cld(&mut self, p: &mut usize) {
        self.b(p, 0xD8);
    }
    fn clc(&mut self, p: &mut usize) {
        self.b(p, 0x18);
    }
    fn sec(&mut self, p: &mut usize) {
        self.b(p, 0x38);
    }
    fn rts(&mut self, p: &mut usize) {
        self.b(p, 0x60);
    }
    fn rti(&mut self, p: &mut usize) {
        self.b(p, 0x40);
    }
    fn pha(&mut self, p: &mut usize) {
        self.b(p, 0x48);
    }
    fn pla(&mut self, p: &mut usize) {
        self.b(p, 0x68);
    }
    fn txa(&mut self, p: &mut usize) {
        self.b(p, 0x8A);
    }
    fn tax(&mut self, p: &mut usize) {
        self.b(p, 0xAA);
    }
    fn tya(&mut self, p: &mut usize) {
        self.b(p, 0x98);
    }
    fn tay(&mut self, p: &mut usize) {
        self.b(p, 0xA8);
    }
    fn txs(&mut self, p: &mut usize) {
        self.b(p, 0x9A);
    }
    fn inx(&mut self, p: &mut usize) {
        self.b(p, 0xE8);
    }
    fn dex(&mut self, p: &mut usize) {
        self.b(p, 0xCA);
    }
    fn iny(&mut self, p: &mut usize) {
        self.b(p, 0xC8);
    }

    fn lda_i(&mut self, p: &mut usize, v: u8) {
        self.b2(p, 0xA9, v);
    }
    fn lda_lo(&mut self, p: &mut usize, lbl: &str) {
        self.lo_lbl(p, 0xA9, lbl);
    }
    fn lda_hi(&mut self, p: &mut usize, lbl: &str) {
        self.hi_lbl(p, 0xA9, lbl);
    }
    fn lda_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0xA5, z);
    }
    fn lda_a(&mut self, p: &mut usize, a: u16) {
        self.abs(p, 0xAD, a);
    }
    fn lda_ax_lbl(&mut self, p: &mut usize, lbl: &str) {
        self.abs_lbl(p, 0xBD, lbl);
    }
    fn lda_ay_lbl(&mut self, p: &mut usize, lbl: &str) {
        self.abs_lbl(p, 0xB9, lbl);
    }
    fn lda_iy(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0xB1, z);
    }
    fn ldx_i(&mut self, p: &mut usize, v: u8) {
        self.b2(p, 0xA2, v);
    }
    fn ldx_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0xA6, z);
    }
    fn ldy_i(&mut self, p: &mut usize, v: u8) {
        self.b2(p, 0xA0, v);
    }
    fn ldy_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0xA4, z);
    }

    fn sta_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0x85, z);
    }
    fn sta_a(&mut self, p: &mut usize, a: u16) {
        self.abs(p, 0x8D, a);
    }
    fn sta_ax(&mut self, p: &mut usize, a: u16) {
        self.abs(p, 0x9D, a);
    }
    fn sta_ay(&mut self, p: &mut usize, a: u16) {
        self.abs(p, 0x99, a);
    }
    fn stx_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0x86, z);
    }
    fn stx_a(&mut self, p: &mut usize, a: u16) {
        self.abs(p, 0x8E, a);
    }
    fn sty_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0x84, z);
    }

    fn adc_i(&mut self, p: &mut usize, v: u8) {
        self.b2(p, 0x69, v);
    }
    fn adc_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0x65, z);
    }
    fn sbc_i(&mut self, p: &mut usize, v: u8) {
        self.b2(p, 0xE9, v);
    }
    fn sbc_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0xE5, z);
    }
    fn and_i(&mut self, p: &mut usize, v: u8) {
        self.b2(p, 0x29, v);
    }
    fn and_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0x25, z);
    }
    fn ora_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0x05, z);
    }
    fn eor_i(&mut self, p: &mut usize, v: u8) {
        self.b2(p, 0x49, v);
    }
    fn eor_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0x45, z);
    }
    fn eor_a(&mut self, p: &mut usize, a: u16) {
        self.abs(p, 0x4D, a);
    }

    fn cmp_i(&mut self, p: &mut usize, v: u8) {
        self.b2(p, 0xC9, v);
    }
    fn cmp_a(&mut self, p: &mut usize, a: u16) {
        self.abs(p, 0xCD, a);
    }
    fn cmp_ax_lbl(&mut self, p: &mut usize, lbl: &str) {
        self.abs_lbl(p, 0xDD, lbl);
    }
    fn sbc_ax_lbl(&mut self, p: &mut usize, lbl: &str) {
        self.abs_lbl(p, 0xFD, lbl);
    }
    fn and_ax_lbl(&mut self, p: &mut usize, lbl: &str) {
        self.abs_lbl(p, 0x3D, lbl);
    }
    fn ora_ax_lbl(&mut self, p: &mut usize, lbl: &str) {
        self.abs_lbl(p, 0x1D, lbl);
    }
    fn cpx_i(&mut self, p: &mut usize, v: u8) {
        self.b2(p, 0xE0, v);
    }
    fn cpy_i(&mut self, p: &mut usize, v: u8) {
        self.b2(p, 0xC0, v);
    }

    fn bit_a(&mut self, p: &mut usize, a: u16) {
        self.abs(p, 0x2C, a);
    }
    fn inc_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0xE6, z);
    }
    fn inc_a(&mut self, p: &mut usize, a: u16) {
        self.abs(p, 0xEE, a);
    }
    fn dec_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0xC6, z);
    }

    fn asl_a(&mut self, p: &mut usize) {
        self.b(p, 0x0A);
    }
    fn lsr_a(&mut self, p: &mut usize) {
        self.b(p, 0x4A);
    }
    fn rol_z(&mut self, p: &mut usize, z: u8) {
        self.b2(p, 0x26, z);
    }

    fn bpl(&mut self, p: &mut usize, lbl: &str) {
        self.rel_lbl(p, 0x10, lbl);
    }
    fn bmi(&mut self, p: &mut usize, lbl: &str) {
        self.rel_lbl(p, 0x30, lbl);
    }
    fn bcc(&mut self, p: &mut usize, lbl: &str) {
        self.rel_lbl(p, 0x90, lbl);
    }
    fn bcs(&mut self, p: &mut usize, lbl: &str) {
        self.rel_lbl(p, 0xB0, lbl);
    }
    fn bne(&mut self, p: &mut usize, lbl: &str) {
        self.rel_lbl(p, 0xD0, lbl);
    }
    fn beq(&mut self, p: &mut usize, lbl: &str) {
        self.rel_lbl(p, 0xF0, lbl);
    }
    fn jmp(&mut self, p: &mut usize, lbl: &str) {
        self.abs_lbl(p, 0x4C, lbl);
    }
    fn jsr(&mut self, p: &mut usize, lbl: &str) {
        self.abs_lbl(p, 0x20, lbl);
    }

    fn data(&mut self, p: &mut usize, bytes: &[u8]) {
        self.emit_at(self.cur_addr(*p), p, bytes);
    }

    fn ascii(&mut self, p: &mut usize, text: &str) {
        self.data(p, text.as_bytes());
        self.data(p, &[0]);
    }

    fn set_vectors(&mut self, nmi_lbl: &str, reset_lbl: &str, irq_lbl: &str) {
        let nmi = self.labels[nmi_lbl];
        let reset = self.labels[reset_lbl];
        let irq = self.labels[irq_lbl];
        self.prg[0x7FFA] = (nmi & 0xFF) as u8;
        self.prg[0x7FFB] = (nmi >> 8) as u8;
        self.prg[0x7FFC] = (reset & 0xFF) as u8;
        self.prg[0x7FFD] = (reset >> 8) as u8;
        self.prg[0x7FFE] = (irq & 0xFF) as u8;
        self.prg[0x7FFF] = (irq >> 8) as u8;
    }

    fn resolve(mut self) -> Vec<u8> {
        for fix in &self.fixups {
            let target = *self
                .labels
                .get(&fix.label)
                .unwrap_or_else(|| panic!("unresolved 6502 label '{}'", fix.label));
            match fix.kind {
                FixupKind::Abs16 => {
                    self.prg[fix.offset] = (target & 0xFF) as u8;
                    self.prg[fix.offset + 1] = (target >> 8) as u8;
                }
                FixupKind::LoByte => {
                    self.prg[fix.offset] = (target & 0xFF) as u8;
                }
                FixupKind::HiByte => {
                    self.prg[fix.offset] = (target >> 8) as u8;
                }
                FixupKind::Rel8 => {
                    let from_pc = (PRG_BASE + fix.offset as u16 + 1) as i32;
                    let delta = target as i32 - from_pc;
                    assert!(
                        (-128..=127).contains(&delta),
                        "branch to '{}' out of range ({delta})",
                        fix.label
                    );
                    self.prg[fix.offset] = (delta as i8) as u8;
                }
            }
        }
        self.prg
    }
}

fn put_tile(chr: &mut [u8], tile_index: u8, rows: &[&str; 8]) {
    let base = tile_index as usize * 16;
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

fn write_2bpp_font_tile(chr: &mut [u8], tile_abs: usize, bitmap: [u8; 8], fg_plane_hi: bool) {
    let base = tile_abs * 16;
    for (r, &bits) in bitmap.iter().enumerate() {
        // Color 3 (lo=bits, hi=bits) or Color 2 (lo=0, hi=bits)
        chr[base + r] = bits;
        chr[base + 8 + r] = if fg_plane_hi { bits } else { 0 };
    }
}

fn build_chr_rom() -> Vec<u8> {
    let mut chr = vec![0u8; CHR_SIZE];

    // Pattern Table 0 ($0000..=$0FFF): Background tiles
    put_tile(
        &mut chr,
        TILE_GROUND_TOP,
        &[
            "33333333", "22222222", "22122212", "11111111", "33313331", "22212221", "22212221",
            "11111111",
        ],
    );
    put_tile(
        &mut chr,
        TILE_GROUND_BRICK,
        &[
            "22212221", "22212221", "22212221", "11111111", "12221222", "12221222", "12221222",
            "11111111",
        ],
    );
    put_tile(
        &mut chr,
        TILE_PLATFORM,
        &[
            "33333333", "22222222", "21322132", "21122112", "11111111", "........", "........",
            "........",
        ],
    );
    put_tile(
        &mut chr,
        TILE_CLOUD,
        &[
            "..3333..", ".333333.", "33333333", "33333333", "22222222", ".222222.", "........",
            "........",
        ],
    );
    put_tile(
        &mut chr,
        TILE_CHECKER_A,
        &[
            "11112222", "11112222", "11112222", "11112222", "22221111", "22221111", "22221111",
            "22221111",
        ],
    );
    put_tile(
        &mut chr,
        TILE_CHECKER_B,
        &[
            "33331111", "33331111", "33331111", "33331111", "11113333", "11113333", "11113333",
            "11113333",
        ],
    );
    put_tile(
        &mut chr,
        TILE_SOLID_C1,
        &[
            "11111111", "11111111", "11111111", "11111111", "11111111", "11111111", "11111111",
            "11111111",
        ],
    );
    put_tile(
        &mut chr,
        TILE_SOLID_C2,
        &[
            "22222222", "22222222", "22222222", "22222222", "22222222", "22222222", "22222222",
            "22222222",
        ],
    );
    put_tile(
        &mut chr,
        TILE_SOLID_C3,
        &[
            "33333333", "33333333", "33333333", "33333333", "33333333", "33333333", "33333333",
            "33333333",
        ],
    );
    put_tile(
        &mut chr,
        TILE_GOAL_POLE,
        &[
            "...23...", "...23...", "...23...", "...23...", "...23...", "...23...", "...23...",
            "...23...",
        ],
    );
    put_tile(
        &mut chr,
        TILE_GOAL_FLAG,
        &[
            "...33333", "...32223", "...3333.", "...23...", "...23...", "...23...", "...23...",
            "...23...",
        ],
    );
    put_tile(
        &mut chr,
        TILE_BORDER_H,
        &[
            "........", "22222222", "33333333", "........", "........", "33333333", "22222222",
            "........",
        ],
    );
    put_tile(
        &mut chr,
        TILE_BORDER_V,
        &[
            ".23..32.", ".23..32.", ".23..32.", ".23..32.", ".23..32.", ".23..32.", ".23..32.",
            ".23..32.",
        ],
    );
    put_tile(
        &mut chr,
        TILE_BORDER_CORNER,
        &[
            ".333333.", "32222223", "32333323", "323..323", "323..323", "32333323", "32222223",
            ".333333.",
        ],
    );
    put_tile(
        &mut chr,
        TILE_STAR,
        &[
            "...3....", "...3....", "..323...", "3323233.", "..323...", "...3....", "..3.3...",
            ".3...3..",
        ],
    );

    // ASCII font in Pattern Table 0 ($20..=$5F) rendered as Color 3
    for code in 0x20u8..=0x5Fu8 {
        write_2bpp_font_tile(&mut chr, code as usize, font_bitmap(code), true);
    }

    // Pattern Table 1 ($1000..=$1FFF): Sprites at tile_abs = 256 + tile
    let spr_off = 256usize;
    put_tile_abs(
        &mut chr,
        spr_off + SPR_CURSOR as usize,
        &[
            ".3......", ".33.....", ".323....", ".3223...", ".323....", ".33.....", ".3......",
            "........",
        ],
    );
    put_tile_abs(
        &mut chr,
        spr_off + SPR_HERO_IDLE as usize,
        &[
            "..2222..", ".233332.", ".231132.", "..2222..", ".122221.", ".123321.", "..2..2..",
            ".11..11.",
        ],
    );
    put_tile_abs(
        &mut chr,
        spr_off + SPR_HERO_RUN1 as usize,
        &[
            "..2222..", ".233332.", ".231132.", "..2222..", ".122221.", "..2332..", ".12...2.",
            ".1....11",
        ],
    );
    put_tile_abs(
        &mut chr,
        spr_off + SPR_HERO_RUN2 as usize,
        &[
            "..2222..", ".233332.", ".231132.", "..2222..", "..22221.", ".12332..", ".2..12..",
            "11...1..",
        ],
    );
    put_tile_abs(
        &mut chr,
        spr_off + SPR_HERO_JUMP as usize,
        &[
            "1.2222.1", "12333321", ".231132.", "..2222..", ".123321.", "..2..2..", ".1....1.",
            "........",
        ],
    );
    put_tile_abs(
        &mut chr,
        spr_off + SPR_COIN_0 as usize,
        &[
            "..2222..", ".233322.", "23322222", "23323222", "23323222", "23322222", ".222221.",
            "..1111..",
        ],
    );
    put_tile_abs(
        &mut chr,
        spr_off + SPR_COIN_1 as usize,
        &[
            "...22...", "..2332..", "..2322..", "..2322..", "..2322..", "..2222..", "..2212..",
            "...11...",
        ],
    );
    put_tile_abs(
        &mut chr,
        spr_off + SPR_ENEMY_0 as usize,
        &[
            "..1111..", ".122221.", "12311321", "12222221", "12233221", ".122221.", ".1.1.1..",
            "1......1",
        ],
    );
    put_tile_abs(
        &mut chr,
        spr_off + SPR_ENEMY_1 as usize,
        &[
            "..1111..", ".122221.", "12311321", "12222221", "12233221", ".122221.", "..1..1..",
            ".1....1.",
        ],
    );
    put_tile_abs(
        &mut chr,
        spr_off + SPR_HEART as usize,
        &[
            ".22..22.", "23222222", "23222222", "22222222", ".222222.", "..2222..", "...22...",
            "........",
        ],
    );
    put_tile_abs(
        &mut chr,
        spr_off + SPR_OAM_BOX as usize,
        &[
            "33333333", "32222223", "32333323", "32311323", "32311323", "32333323", "32222223",
            "33333333",
        ],
    );
    put_tile_abs(
        &mut chr,
        spr_off + SPR_BTN_HL as usize,
        &[
            "33333333", "3......3", "3.2222.3", "3.2332.3", "3.2332.3", "3.2222.3", "3......3",
            "33333333",
        ],
    );

    // HUD digit sprites '0'..'9' at sprite tiles 0x10..=0x19
    for d in 0u8..=9u8 {
        write_2bpp_font_tile(
            &mut chr,
            spr_off + SPR_DIGIT_BASE as usize + d as usize,
            font_bitmap(b'0' + d),
            true,
        );
    }

    // "PAUSED" sprite glyphs at 0x20..=0x25
    for (idx, ch) in b"PAUSED".iter().enumerate() {
        write_2bpp_font_tile(
            &mut chr,
            spr_off + SPR_LETTER_P as usize + idx,
            font_bitmap(*ch),
            true,
        );
    }

    chr
}

fn put_tile_abs(chr: &mut [u8], tile_abs: usize, rows: &[&str; 8]) {
    let base = tile_abs * 16;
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

pub fn build_test_game_rom() -> Vec<u8> {
    let mut a = Asm6502::new();
    let mut p = 0usize;

    // -----------------------------------------------------------------
    // Reset & Init
    // -----------------------------------------------------------------
    a.label("reset", p);
    a.sei(&mut p);
    a.cld(&mut p);
    a.ldx_i(&mut p, 0x40);
    a.stx_a(&mut p, 0x4017); // disable APU frame IRQ
    a.ldx_i(&mut p, 0xFF);
    a.txs(&mut p);
    a.inx(&mut p); // X = 0
    a.stx_a(&mut p, 0x2000);
    a.stx_a(&mut p, 0x2001);
    a.stx_a(&mut p, 0x4010);

    a.jsr(&mut p, "wait_vblank");

    // Clear ZP $00..$FF and RAM $0300..$07FF, set OAM $0200..$02FF to $F8
    a.ldx_i(&mut p, 0x00);
    a.label("clr_ram", p);
    a.lda_i(&mut p, 0x00);
    a.sta_ax(&mut p, 0x0000);
    a.sta_ax(&mut p, 0x0300);
    a.sta_ax(&mut p, 0x0400);
    a.sta_ax(&mut p, 0x0500);
    a.sta_ax(&mut p, 0x0600);
    a.sta_ax(&mut p, 0x0700);
    a.lda_i(&mut p, 0xF8);
    a.sta_ax(&mut p, 0x0200);
    a.inx(&mut p);
    a.bne(&mut p, "clr_ram");

    a.jsr(&mut p, "wait_vblank");

    // Enable APU channels (Pulse1, Pulse2, Triangle, Noise)
    a.lda_i(&mut p, 0x0F);
    a.sta_a(&mut p, 0x4015);

    // Check / Init Battery SRAM ("OXHI")
    a.jsr(&mut p, "init_sram");

    // Start in Title mode (mode = 0)
    a.lda_i(&mut p, MODE_TITLE);
    a.sta_z(&mut p, ZP_MODE);
    a.lda_i(&mut p, 0x00);
    a.sta_z(&mut p, ZP_MENU_CURSOR);
    a.jsr(&mut p, "enter_title");

    // -----------------------------------------------------------------
    // Main Frame Loop
    // -----------------------------------------------------------------
    a.label("main_loop", p);
    a.lda_i(&mut p, 0x00);
    a.sta_z(&mut p, ZP_NMI_READY);
    a.label("wait_nmi", p);
    a.lda_z(&mut p, ZP_NMI_READY);
    a.beq(&mut p, "wait_nmi");

    // Increment 16-bit frame counter ($0012..$0013)
    a.inc_z(&mut p, ZP_FRAME_LO);
    a.bne(&mut p, "frame_no_carry");
    a.inc_z(&mut p, ZP_FRAME_HI);
    a.label("frame_no_carry", p);

    // Poll Controller 1 -> $0014 (current) and $0015 (newly pressed)
    a.jsr(&mut p, "read_controller");

    // Auto-mute SFX envelope if timer expired
    a.lda_z(&mut p, ZP_SFX_TIMER);
    a.beq(&mut p, "no_sfx_tick");
    a.dec_z(&mut p, ZP_SFX_TIMER);
    a.bne(&mut p, "no_sfx_tick");
    a.lda_i(&mut p, 0x30);
    a.sta_a(&mut p, 0x4000);
    a.sta_a(&mut p, 0x4004);
    a.sta_a(&mut p, 0x400C);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x4008);
    a.label("no_sfx_tick", p);

    // Dispatch current mode handler
    a.lda_z(&mut p, ZP_MODE);
    a.cmp_i(&mut p, MODE_TITLE);
    a.bne(&mut p, "chk_m1");
    a.jsr(&mut p, "update_title");
    a.jmp(&mut p, "main_loop");

    a.label("chk_m1", p);
    a.cmp_i(&mut p, MODE_GAMEPLAY);
    a.bne(&mut p, "chk_m2");
    a.jsr(&mut p, "update_gameplay");
    a.jmp(&mut p, "main_loop");

    a.label("chk_m2", p);
    a.cmp_i(&mut p, MODE_PPU_ROOM);
    a.bne(&mut p, "chk_m3");
    a.jsr(&mut p, "update_ppu_room");
    a.jmp(&mut p, "main_loop");

    a.label("chk_m3", p);
    a.cmp_i(&mut p, MODE_SPRITE_ROOM);
    a.bne(&mut p, "chk_m4");
    a.jsr(&mut p, "update_sprite_room");
    a.jmp(&mut p, "main_loop");

    a.label("chk_m4", p);
    a.cmp_i(&mut p, MODE_APU_LAB);
    a.bne(&mut p, "chk_m5");
    a.jsr(&mut p, "update_apu_lab");
    a.jmp(&mut p, "main_loop");

    a.label("chk_m5", p);
    a.jsr(&mut p, "update_input_sram_lab");
    a.jmp(&mut p, "main_loop");

    // -----------------------------------------------------------------
    // NMI & IRQ
    // -----------------------------------------------------------------
    a.label("nmi_handler", p);
    a.pha(&mut p);
    a.txa(&mut p);
    a.pha(&mut p);
    a.tya(&mut p);
    a.pha(&mut p);

    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x2003);
    a.lda_i(&mut p, 0x02);
    a.sta_a(&mut p, 0x4014); // OAM DMA from $0200

    a.bit_a(&mut p, 0x2002);
    a.lda_z(&mut p, ZP_SCROLL_X_LO);
    a.sta_a(&mut p, 0x2005);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x2005);
    a.lda_z(&mut p, ZP_SCROLL_X_HI);
    a.and_i(&mut p, 0x01);
    a.ora_z(&mut p, ZP_PPU_CTRL);
    a.sta_a(&mut p, 0x2000);

    a.lda_i(&mut p, 0x01);
    a.sta_z(&mut p, ZP_NMI_READY);

    a.pla(&mut p);
    a.tay(&mut p);
    a.pla(&mut p);
    a.tax(&mut p);
    a.pla(&mut p);
    a.rti(&mut p);

    a.label("irq_handler", p);
    a.rti(&mut p);

    // -----------------------------------------------------------------
    // Hardware helpers
    // -----------------------------------------------------------------
    a.label("wait_vblank", p);
    a.bit_a(&mut p, 0x2002);
    a.bpl(&mut p, "wait_vblank");
    a.rts(&mut p);

    a.label("read_controller", p);
    a.lda_z(&mut p, ZP_P1_BUTTONS);
    a.sta_z(&mut p, ZP_PREV_BTN);
    a.lda_i(&mut p, 0x01);
    a.sta_a(&mut p, 0x4016);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x4016);
    a.ldx_i(&mut p, 0x08);
    a.label("read_pad_loop", p);
    a.lda_a(&mut p, 0x4016);
    a.lsr_a(&mut p);
    a.rol_z(&mut p, ZP_P1_BUTTONS);
    a.dex(&mut p);
    a.bne(&mut p, "read_pad_loop");
    // pressed = (~prev) & curr
    a.lda_z(&mut p, ZP_PREV_BTN);
    a.eor_i(&mut p, 0xFF);
    a.and_z(&mut p, ZP_P1_BUTTONS);
    a.sta_z(&mut p, ZP_P1_PRESSED);
    a.rts(&mut p);

    a.label("init_sram", p);
    a.lda_a(&mut p, SRAM_SIG0);
    a.cmp_i(&mut p, b'O');
    a.bne(&mut p, "sram_reset");
    a.lda_a(&mut p, SRAM_SIG1);
    a.cmp_i(&mut p, b'X');
    a.bne(&mut p, "sram_reset");
    a.lda_a(&mut p, SRAM_SIG2);
    a.cmp_i(&mut p, b'H');
    a.bne(&mut p, "sram_reset");
    a.lda_a(&mut p, SRAM_SIG3);
    a.cmp_i(&mut p, b'I');
    a.bne(&mut p, "sram_reset");
    // Validate checksum
    a.lda_a(&mut p, SRAM_HI_LO);
    a.eor_a(&mut p, SRAM_HI_HI);
    a.eor_i(&mut p, 0x5A);
    a.cmp_a(&mut p, SRAM_CSUM);
    a.beq(&mut p, "sram_valid");

    a.label("sram_reset", p);
    a.lda_i(&mut p, b'O');
    a.sta_a(&mut p, SRAM_SIG0);
    a.lda_i(&mut p, b'X');
    a.sta_a(&mut p, SRAM_SIG1);
    a.lda_i(&mut p, b'H');
    a.sta_a(&mut p, SRAM_SIG2);
    a.lda_i(&mut p, b'I');
    a.sta_a(&mut p, SRAM_SIG3);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, SRAM_HI_LO);
    a.sta_a(&mut p, SRAM_HI_HI);
    a.sta_a(&mut p, SRAM_BOOTS);
    a.lda_i(&mut p, 0x5A);
    a.sta_a(&mut p, SRAM_CSUM);

    a.label("sram_valid", p);
    a.inc_a(&mut p, SRAM_BOOTS);
    a.lda_a(&mut p, SRAM_HI_LO);
    a.sta_z(&mut p, ZP_HIGH_SCORE_LO);
    a.lda_a(&mut p, SRAM_HI_HI);
    a.sta_z(&mut p, ZP_HIGH_SCORE_HI);
    a.rts(&mut p);

    a.label("update_sram_highscore", p);
    // Compare 16-bit (ZP_SCORE_HI:ZP_SCORE_LO) vs (SRAM_HI_HI:SRAM_HI_LO)
    a.lda_z(&mut p, ZP_SCORE_HI);
    a.cmp_a(&mut p, SRAM_HI_HI);
    a.bcc(&mut p, "sram_hi_done");
    a.bne(&mut p, "sram_hi_store");
    a.lda_z(&mut p, ZP_SCORE_LO);
    a.cmp_a(&mut p, SRAM_HI_LO);
    a.bcc(&mut p, "sram_hi_done");
    a.beq(&mut p, "sram_hi_done");
    a.label("sram_hi_store", p);
    a.lda_z(&mut p, ZP_SCORE_LO);
    a.sta_a(&mut p, SRAM_HI_LO);
    a.sta_z(&mut p, ZP_HIGH_SCORE_LO);
    a.lda_z(&mut p, ZP_SCORE_HI);
    a.sta_a(&mut p, SRAM_HI_HI);
    a.sta_z(&mut p, ZP_HIGH_SCORE_HI);
    a.eor_z(&mut p, ZP_HIGH_SCORE_LO);
    // Recompute hi ^ lo ^ 0x5A
    a.lda_a(&mut p, SRAM_HI_LO);
    a.eor_a(&mut p, SRAM_HI_HI);
    a.eor_i(&mut p, 0x5A);
    a.sta_a(&mut p, SRAM_CSUM);
    a.label("sram_hi_done", p);
    a.rts(&mut p);

    a.label("clear_oam_shadow", p);
    a.ldx_i(&mut p, 0x00);
    a.lda_i(&mut p, 0xF8);
    a.label("clr_oam_loop", p);
    a.sta_ax(&mut p, 0x0200);
    a.inx(&mut p);
    a.inx(&mut p);
    a.inx(&mut p);
    a.inx(&mut p);
    a.bne(&mut p, "clr_oam_loop");
    a.rts(&mut p);

    a.label("ppu_off", p);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x2000);
    a.sta_a(&mut p, 0x2001);
    a.sta_z(&mut p, ZP_SCROLL_X_LO);
    a.sta_z(&mut p, ZP_SCROLL_X_HI);
    a.jsr(&mut p, "wait_vblank");
    a.rts(&mut p);

    a.label("ppu_on", p);
    a.jsr(&mut p, "wait_vblank");
    a.bit_a(&mut p, 0x2002);
    a.lda_z(&mut p, ZP_SCROLL_X_LO);
    a.sta_a(&mut p, 0x2005);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x2005);
    a.lda_i(&mut p, 0x88); // NMI enabled, sprites pattern table 1, BG pattern table 0
    a.sta_z(&mut p, ZP_PPU_CTRL);
    a.ora_z(&mut p, ZP_SCROLL_X_HI);
    a.sta_a(&mut p, 0x2000);
    a.lda_i(&mut p, 0x1E); // Show BG + sprites + left 8px
    a.sta_a(&mut p, 0x2001);
    a.rts(&mut p);

    // Clear both nametables ($2000..$27FF) to A (with attribute byte 0)
    a.label("clear_nametables", p);
    a.sta_z(&mut p, ZP_TMP0);
    a.bit_a(&mut p, 0x2002);
    a.lda_i(&mut p, 0x20);
    a.sta_a(&mut p, 0x2006);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x2006);
    a.ldy_i(&mut p, 0x08); // 8 pages = 2048 bytes ($2000..$27FF)
    a.ldx_i(&mut p, 0x00);
    a.lda_z(&mut p, ZP_TMP0);
    a.label("clr_nt_loop", p);
    a.sta_a(&mut p, 0x2007);
    a.inx(&mut p);
    a.bne(&mut p, "clr_nt_loop");
    a.dey_imm_loop(&mut p, "clr_nt_loop");
    // Zero attribute tables ($23C0..$23FF and $27C0..$27FF)
    a.lda_i(&mut p, 0x23);
    a.sta_a(&mut p, 0x2006);
    a.lda_i(&mut p, 0xC0);
    a.sta_a(&mut p, 0x2006);
    a.ldx_i(&mut p, 0x40);
    a.lda_i(&mut p, 0x00);
    a.label("clr_attr0", p);
    a.sta_a(&mut p, 0x2007);
    a.dex(&mut p);
    a.bne(&mut p, "clr_attr0");
    a.lda_i(&mut p, 0x27);
    a.sta_a(&mut p, 0x2006);
    a.lda_i(&mut p, 0xC0);
    a.sta_a(&mut p, 0x2006);
    a.ldx_i(&mut p, 0x40);
    a.label("clr_attr1", p);
    a.sta_a(&mut p, 0x2007);
    a.dex(&mut p);
    a.bne(&mut p, "clr_attr1");
    a.rts(&mut p);

    // Load 32-byte palette pointed to by (ZP_PTR_LO:ZP_PTR_HI)
    a.label("load_palette", p);
    a.bit_a(&mut p, 0x2002);
    a.lda_i(&mut p, 0x3F);
    a.sta_a(&mut p, 0x2006);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x2006);
    a.ldy_i(&mut p, 0x00);
    a.label("ld_pal_loop", p);
    a.lda_iy(&mut p, ZP_PTR_LO);
    a.sta_a(&mut p, 0x2007);
    a.iny(&mut p);
    a.cpy_i(&mut p, 32);
    a.bne(&mut p, "ld_pal_loop");
    a.rts(&mut p);

    // Draw null-terminated ASCII string at PPU address currently set in $2006
    // Pointer in ZP_PTR_LO:ZP_PTR_HI
    a.label("draw_str", p);
    a.ldy_i(&mut p, 0x00);
    a.label("draw_str_loop", p);
    a.lda_iy(&mut p, ZP_PTR_LO);
    a.beq(&mut p, "draw_str_done");
    a.sta_a(&mut p, 0x2007);
    a.iny(&mut p);
    a.bne(&mut p, "draw_str_loop");
    a.label("draw_str_done", p);
    a.rts(&mut p);

    // Convert byte in A (0..=255) into ZP_DIGITS_HUNDREDS, TENS, ONES (0..=9)
    a.label("byte_to_dec", p);
    a.ldx_i(&mut p, 0x00);
    a.stx_z(&mut p, ZP_DIGITS_HUNDREDS);
    a.stx_z(&mut p, ZP_DIGITS_TENS);
    a.label("b2d_100", p);
    a.cmp_i(&mut p, 100);
    a.bcc(&mut p, "b2d_10");
    a.sec(&mut p);
    a.sbc_i(&mut p, 100);
    a.inc_z(&mut p, ZP_DIGITS_HUNDREDS);
    a.jmp(&mut p, "b2d_100");
    a.label("b2d_10", p);
    a.cmp_i(&mut p, 10);
    a.bcc(&mut p, "b2d_1");
    a.sec(&mut p);
    a.sbc_i(&mut p, 10);
    a.inc_z(&mut p, ZP_DIGITS_TENS);
    a.jmp(&mut p, "b2d_10");
    a.label("b2d_1", p);
    a.sta_z(&mut p, ZP_DIGITS_ONES);
    a.rts(&mut p);

    // Print byte in A as 3 ASCII digits via $2007
    a.label("draw_dec3", p);
    a.jsr(&mut p, "byte_to_dec");
    a.lda_z(&mut p, ZP_DIGITS_HUNDREDS);
    a.clc(&mut p);
    a.adc_i(&mut p, b'0');
    a.sta_a(&mut p, 0x2007);
    a.lda_z(&mut p, ZP_DIGITS_TENS);
    a.clc(&mut p);
    a.adc_i(&mut p, b'0');
    a.sta_a(&mut p, 0x2007);
    a.lda_z(&mut p, ZP_DIGITS_ONES);
    a.clc(&mut p);
    a.adc_i(&mut p, b'0');
    a.sta_a(&mut p, 0x2007);
    a.rts(&mut p);

    // -----------------------------------------------------------------
    // SFX Triggers
    // -----------------------------------------------------------------
    a.label("sfx_blip", p);
    a.lda_i(&mut p, 0x9C); // 50% duty, constant vol 12
    a.sta_a(&mut p, 0x4000);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x4001);
    a.lda_i(&mut p, 0xA8);
    a.sta_a(&mut p, 0x4002);
    a.lda_i(&mut p, 0x10);
    a.sta_a(&mut p, 0x4003);
    a.lda_i(&mut p, 0x06);
    a.sta_z(&mut p, ZP_SFX_TIMER);
    a.inc_z(&mut p, ZP_SFX_COUNT);
    a.rts(&mut p);

    a.label("sfx_jump", p);
    a.lda_i(&mut p, 0x5E); // 25% duty, vol 14
    a.sta_a(&mut p, 0x4000);
    a.lda_i(&mut p, 0xC9); // sweep upward pitch
    a.sta_a(&mut p, 0x4001);
    a.lda_i(&mut p, 0x60);
    a.sta_a(&mut p, 0x4002);
    a.lda_i(&mut p, 0x21);
    a.sta_a(&mut p, 0x4003);
    a.lda_i(&mut p, 0x0E);
    a.sta_z(&mut p, ZP_SFX_TIMER);
    a.inc_z(&mut p, ZP_SFX_COUNT);
    a.rts(&mut p);

    a.label("sfx_coin", p);
    a.lda_i(&mut p, 0x9F); // 50% duty, vol 15
    a.sta_a(&mut p, 0x4004);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x4005);
    a.lda_i(&mut p, 0x54); // bright B5 tone
    a.sta_a(&mut p, 0x4006);
    a.lda_i(&mut p, 0x20);
    a.sta_a(&mut p, 0x4007);
    a.lda_i(&mut p, 0x12);
    a.sta_z(&mut p, ZP_SFX_TIMER);
    a.inc_z(&mut p, ZP_SFX_COUNT);
    a.rts(&mut p);

    a.label("sfx_hurt", p);
    a.lda_i(&mut p, 0x1F); // noise constant vol 15
    a.sta_a(&mut p, 0x400C);
    a.lda_i(&mut p, 0x0B); // crunchy period
    a.sta_a(&mut p, 0x400E);
    a.lda_i(&mut p, 0x38);
    a.sta_a(&mut p, 0x400F);
    a.lda_i(&mut p, 0x10);
    a.sta_z(&mut p, ZP_SFX_TIMER);
    a.inc_z(&mut p, ZP_SFX_COUNT);
    a.rts(&mut p);

    // -----------------------------------------------------------------
    // MODE 0: TITLE SCREEN
    // -----------------------------------------------------------------
    a.label("enter_title", p);
    a.jsr(&mut p, "ppu_off");
    a.lda_i(&mut p, MODE_TITLE);
    a.sta_z(&mut p, ZP_MODE);
    a.lda_i(&mut p, 0x00);
    a.sta_z(&mut p, ZP_PAUSED);
    a.sta_a(&mut p, 0x4008); // silence triangle if coming from gameplay
    a.jsr(&mut p, "clear_oam_shadow");

    a.lda_lo(&mut p, "pal_title");
    a.sta_z(&mut p, ZP_PTR_LO);
    a.lda_hi(&mut p, "pal_title");
    a.sta_z(&mut p, ZP_PTR_HI);
    a.jsr(&mut p, "load_palette");

    a.lda_i(&mut p, TILE_SKY);
    a.jsr(&mut p, "clear_nametables");

    // Decorative border box row 3..26, col 3..28
    a.jsr(&mut p, "draw_title_border");

    // Palette attributes for title banner rows 5..7 (palette 1 = gold) and footer row 24..25 (palette 2 = cyan)
    a.bit_a(&mut p, 0x2002);
    a.lda_i(&mut p, 0x23);
    a.sta_a(&mut p, 0x2006);
    a.lda_i(&mut p, 0xC8); // row 4-7 attrs
    a.sta_a(&mut p, 0x2006);
    a.ldx_i(&mut p, 8);
    a.lda_i(&mut p, 0x55); // palette 1
    a.label("t_attr1", p);
    a.sta_a(&mut p, 0x2007);
    a.dex(&mut p);
    a.bne(&mut p, "t_attr1");

    a.lda_i(&mut p, 0x23);
    a.sta_a(&mut p, 0x2006);
    a.lda_i(&mut p, 0xD0); // row 8-11 attrs (SRAM readout = palette 2)
    a.sta_a(&mut p, 0x2006);
    a.ldx_i(&mut p, 8);
    a.lda_i(&mut p, 0xAA);
    a.label("t_attr2", p);
    a.sta_a(&mut p, 0x2007);
    a.dex(&mut p);
    a.bne(&mut p, "t_attr2");

    // Draw title strings
    a.set_ppu_addr(&mut p, 0x20AA); // Row 5, Col 10
    a.draw_str_lbl(&mut p, "str_title_banner");
    a.set_ppu_addr(&mut p, 0x20E5); // Row 7, Col 5
    a.draw_str_lbl(&mut p, "str_title_sub");

    // SRAM stats line (Row 10, Col 5)
    a.set_ppu_addr(&mut p, 0x2145);
    a.draw_str_lbl(&mut p, "str_hi_prefix");
    a.lda_z(&mut p, ZP_HIGH_SCORE_LO);
    a.jsr(&mut p, "draw_dec3");
    a.draw_str_lbl(&mut p, "str_boot_prefix");
    a.lda_a(&mut p, SRAM_BOOTS);
    a.jsr(&mut p, "draw_dec3");

    // Menu options (Rows 14, 16, 18, 20, 22 at Col 7)
    a.set_ppu_addr(&mut p, 0x21C7);
    a.draw_str_lbl(&mut p, "str_menu_0");
    a.set_ppu_addr(&mut p, 0x2207);
    a.draw_str_lbl(&mut p, "str_menu_1");
    a.set_ppu_addr(&mut p, 0x2247);
    a.draw_str_lbl(&mut p, "str_menu_2");
    a.set_ppu_addr(&mut p, 0x2287);
    a.draw_str_lbl(&mut p, "str_menu_3");
    a.set_ppu_addr(&mut p, 0x22C7);
    a.draw_str_lbl(&mut p, "str_menu_4");

    // Footer hint Row 25, Col 4
    a.set_ppu_addr(&mut p, 0x2324);
    a.draw_str_lbl(&mut p, "str_title_hint");

    a.jsr(&mut p, "ppu_on");
    a.rts(&mut p);

    a.label("draw_title_border", p);
    // Top border Row 2, Col 2..29
    a.set_ppu_addr(&mut p, 0x2042);
    a.lda_i(&mut p, TILE_BORDER_CORNER);
    a.sta_a(&mut p, 0x2007);
    a.ldx_i(&mut p, 26);
    a.lda_i(&mut p, TILE_BORDER_H);
    a.label("tb_top", p);
    a.sta_a(&mut p, 0x2007);
    a.dex(&mut p);
    a.bne(&mut p, "tb_top");
    a.lda_i(&mut p, TILE_BORDER_CORNER);
    a.sta_a(&mut p, 0x2007);

    // Bottom border Row 27, Col 2..29
    a.set_ppu_addr(&mut p, 0x2362);
    a.lda_i(&mut p, TILE_BORDER_CORNER);
    a.sta_a(&mut p, 0x2007);
    a.ldx_i(&mut p, 26);
    a.lda_i(&mut p, TILE_BORDER_H);
    a.label("tb_bot", p);
    a.sta_a(&mut p, 0x2007);
    a.dex(&mut p);
    a.bne(&mut p, "tb_bot");
    a.lda_i(&mut p, TILE_BORDER_CORNER);
    a.sta_a(&mut p, 0x2007);

    // Stars on top row
    a.set_ppu_addr(&mut p, 0x20A6);
    a.lda_i(&mut p, TILE_STAR);
    a.sta_a(&mut p, 0x2007);
    a.set_ppu_addr(&mut p, 0x20B9);
    a.lda_i(&mut p, TILE_STAR);
    a.sta_a(&mut p, 0x2007);
    a.rts(&mut p);

    a.label("update_title", p);
    // Update cursor sprite in OAM slot 0 + decorative pulsing star sprites
    a.lda_z(&mut p, ZP_MENU_CURSOR);
    a.asl_a(&mut p);
    a.asl_a(&mut p);
    a.asl_a(&mut p);
    a.asl_a(&mut p); // * 16px per menu row
    a.clc(&mut p);
    a.adc_i(&mut p, 111); // Row 14 * 8 - 1 = 111
    a.sta_a(&mut p, 0x0200);
    a.lda_i(&mut p, SPR_CURSOR);
    a.sta_a(&mut p, 0x0201);
    a.lda_i(&mut p, 0x02); // Gold palette
    a.sta_a(&mut p, 0x0202);
    a.lda_i(&mut p, 44);
    a.sta_a(&mut p, 0x0203);

    // Decorative runner sprite near top right of title box
    a.lda_i(&mut p, 39);
    a.sta_a(&mut p, 0x0204);
    a.lda_z(&mut p, ZP_FRAME_LO);
    a.and_i(&mut p, 0x08);
    a.beq(&mut p, "title_hero_f0");
    a.lda_i(&mut p, SPR_HERO_RUN1);
    a.jmp(&mut p, "title_hero_set");
    a.label("title_hero_f0", p);
    a.lda_i(&mut p, SPR_HERO_RUN2);
    a.label("title_hero_set", p);
    a.sta_a(&mut p, 0x0205);
    a.lda_i(&mut p, 0x01);
    a.sta_a(&mut p, 0x0206);
    a.lda_i(&mut p, 212);
    a.sta_a(&mut p, 0x0207);

    // Navigation: Up / Down / Select
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_DOWN | BTN_SELECT);
    a.beq(&mut p, "title_chk_up");
    a.inc_z(&mut p, ZP_MENU_CURSOR);
    a.lda_z(&mut p, ZP_MENU_CURSOR);
    a.cmp_i(&mut p, 5);
    a.bcc(&mut p, "title_moved");
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_MENU_CURSOR);
    a.label("title_moved", p);
    a.jsr(&mut p, "sfx_blip");
    a.jmp(&mut p, "title_chk_go");

    a.label("title_chk_up", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_UP);
    a.beq(&mut p, "title_chk_go");
    a.lda_z(&mut p, ZP_MENU_CURSOR);
    a.bne(&mut p, "title_up_dec");
    a.lda_i(&mut p, 5);
    a.label("title_up_dec", p);
    a.sec(&mut p);
    a.sbc_i(&mut p, 1);
    a.sta_z(&mut p, ZP_MENU_CURSOR);
    a.jsr(&mut p, "sfx_blip");

    a.label("title_chk_go", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_START | BTN_A);
    a.beq(&mut p, "title_done");
    a.jsr(&mut p, "sfx_coin");
    a.lda_z(&mut p, ZP_MENU_CURSOR);
    a.bne(&mut p, "tgo1");
    a.jmp(&mut p, "enter_gameplay");
    a.label("tgo1", p);
    a.cmp_i(&mut p, 1);
    a.bne(&mut p, "tgo2");
    a.jmp(&mut p, "enter_ppu_room");
    a.label("tgo2", p);
    a.cmp_i(&mut p, 2);
    a.bne(&mut p, "tgo3");
    a.jmp(&mut p, "enter_sprite_room");
    a.label("tgo3", p);
    a.cmp_i(&mut p, 3);
    a.bne(&mut p, "tgo4");
    a.jmp(&mut p, "enter_apu_lab");
    a.label("tgo4", p);
    a.jmp(&mut p, "enter_input_sram_lab");

    a.label("title_done", p);
    a.rts(&mut p);

    // -----------------------------------------------------------------
    // MODE 1: PLAYABLE PLATFORMER STAGE
    // -----------------------------------------------------------------
    a.label("enter_gameplay", p);
    a.jsr(&mut p, "ppu_off");
    a.lda_i(&mut p, MODE_GAMEPLAY);
    a.sta_z(&mut p, ZP_MODE);
    a.lda_i(&mut p, 40);
    a.sta_z(&mut p, ZP_PLAYER_X);
    a.lda_i(&mut p, 176);
    a.sta_z(&mut p, ZP_PLAYER_Y);
    a.sta_z(&mut p, ZP_PREV_PLAYER_Y);
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_PLAYER_VY);
    a.sta_z(&mut p, ZP_CAMERA_X_LO);
    a.sta_z(&mut p, ZP_CAMERA_X_HI);
    a.sta_z(&mut p, ZP_SCORE_LO);
    a.sta_z(&mut p, ZP_SCORE_HI);
    a.sta_z(&mut p, ZP_COINS_COLLECTED);
    a.sta_z(&mut p, ZP_COIN_MASK);
    a.sta_z(&mut p, ZP_PAUSED);
    a.sta_z(&mut p, ZP_FACING);
    a.sta_z(&mut p, ZP_INVULN);
    a.sta_z(&mut p, ZP_ENEMY_INV_HIT);
    a.sta_z(&mut p, ZP_ENEMY0_X_HI);
    a.sta_z(&mut p, ZP_ENEMY0_DIR);
    a.sta_z(&mut p, ZP_ENEMY1_DIR);
    a.sta_z(&mut p, ZP_MUSIC_STEP);
    a.lda_i(&mut p, 1);
    a.sta_z(&mut p, ZP_PLAYER_ON_GROUND);
    a.sta_z(&mut p, ZP_ENEMY1_X_HI);
    a.sta_z(&mut p, ZP_MUSIC_ACTIVE);
    a.lda_i(&mut p, 3);
    a.sta_z(&mut p, ZP_LIVES);
    a.lda_i(&mut p, 152);
    a.sta_z(&mut p, ZP_ENEMY0_X_LO);
    a.lda_i(&mut p, 72); // world_x = 256 + 72 = 328
    a.sta_z(&mut p, ZP_ENEMY1_X_LO);

    a.jsr(&mut p, "clear_oam_shadow");

    a.lda_lo(&mut p, "pal_gameplay");
    a.sta_z(&mut p, ZP_PTR_LO);
    a.lda_hi(&mut p, "pal_gameplay");
    a.sta_z(&mut p, ZP_PTR_HI);
    a.jsr(&mut p, "load_palette");

    a.lda_i(&mut p, TILE_SKY);
    a.jsr(&mut p, "clear_nametables");

    // Build ground rows 23..29 in both NT0 ($2000) and NT1 ($2400)
    a.lda_i(&mut p, 0x22);
    a.ldx_i(&mut p, 0xE0); // row 23 of NT0 ($22E0)
    a.jsr(&mut p, "draw_stage_ground");
    a.lda_i(&mut p, 0x26);
    a.ldx_i(&mut p, 0xE0); // row 23 of NT1 ($26E0)
    a.jsr(&mut p, "draw_stage_ground");

    // Set attributes for ground rows (bottom 2 attribute rows = palette 1 brown/brick)
    a.set_ppu_addr(&mut p, 0x23F0);
    a.ldx_i(&mut p, 16);
    a.lda_i(&mut p, 0x55);
    a.label("gp_attr0", p);
    a.sta_a(&mut p, 0x2007);
    a.dex(&mut p);
    a.bne(&mut p, "gp_attr0");

    a.set_ppu_addr(&mut p, 0x27F0);
    a.ldx_i(&mut p, 16);
    a.label("gp_attr1", p);
    a.sta_a(&mut p, 0x2007);
    a.dex(&mut p);
    a.bne(&mut p, "gp_attr1");

    // Set green palette (palette 2 = 0xAA) on platform region rows 14..19
    a.set_ppu_addr(&mut p, 0x23E0);
    a.ldx_i(&mut p, 16);
    a.lda_i(&mut p, 0xAA);
    a.label("gp_pattr0", p);
    a.sta_a(&mut p, 0x2007);
    a.dex(&mut p);
    a.bne(&mut p, "gp_pattr0");

    a.set_ppu_addr(&mut p, 0x27E0);
    a.ldx_i(&mut p, 16);
    a.label("gp_pattr1", p);
    a.sta_a(&mut p, 0x2007);
    a.dex(&mut p);
    a.bne(&mut p, "gp_pattr1");

    // Draw Clouds (NT0 + NT1)
    a.draw_cloud(&mut p, 0x20C4); // Row 6, Col 4
    a.draw_cloud(&mut p, 0x2113); // Row 8, Col 19
    a.draw_cloud(&mut p, 0x24C6); // NT1 Row 6, Col 6
    a.draw_cloud(&mut p, 0x2516); // NT1 Row 8, Col 22

    // Draw Elevated Platforms matching collision table:
    // Plat 0: x=96..160 (col 12..19 NT0), y=144 (row 18 = $224C, len 8)
    a.draw_platform(&mut p, 0x224C, 8);
    // Plat 1: x=208..255 (col 26..31 NT0, len 6) + x=256..271 (col 0..1 NT1, len 2), y=128 (row 16 = $221A / $2600)
    a.draw_platform(&mut p, 0x221A, 6);
    a.draw_platform(&mut p, 0x2600, 2);
    // Plat 2: x=304..384 (col 6..15 NT1), y=144 (row 18 = $2646, len 10)
    a.draw_platform(&mut p, 0x2646, 10);
    // Plat 3: x=408..472 (col 19..26 NT1), y=120 (row 15 = $25F3, len 8)
    a.draw_platform(&mut p, 0x25F3, 8);

    // Goal flagpole on NT1 at col 29, rows 15..22 ($25FD + 32*r)
    a.set_ppu_addr(&mut p, 0x25FD);
    a.lda_i(&mut p, TILE_GOAL_FLAG);
    a.sta_a(&mut p, 0x2007);
    a.ldx_i(&mut p, 7);
    // Next row down: +32 in VRAM addr using ctrl+32 would disturb X loops!
    a.stx_z(&mut p, ZP_TMP0);
    a.lda_i(&mut p, 0x04); // VRAM +32 increment
    a.sta_a(&mut p, 0x2000);
    a.set_ppu_addr(&mut p, 0x261D);
    a.lda_i(&mut p, TILE_GOAL_POLE);
    a.label("pole_col_loop", p);
    a.sta_a(&mut p, 0x2007);
    a.dec_z(&mut p, ZP_TMP0);
    a.bne(&mut p, "pole_col_loop");
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x2000);

    a.jsr(&mut p, "ppu_on");
    a.rts(&mut p);

    // Subroutine: draw_stage_ground (A = hi PPU addr, X = lo PPU addr at row 23)
    a.label("draw_stage_ground", p);
    a.sta_z(&mut p, ZP_TMP0);
    a.bit_a(&mut p, 0x2002);
    a.lda_z(&mut p, ZP_TMP0);
    a.sta_a(&mut p, 0x2006);
    a.stx_a(&mut p, 0x2006);
    a.ldx_i(&mut p, 32);
    a.lda_i(&mut p, TILE_GROUND_TOP);
    a.label("gnd_top", p);
    a.sta_a(&mut p, 0x2007);
    a.dex(&mut p);
    a.bne(&mut p, "gnd_top");
    // Next 6 rows = 192 tiles brick
    a.ldx_i(&mut p, 192);
    a.lda_i(&mut p, TILE_GROUND_BRICK);
    a.label("gnd_brick", p);
    a.sta_a(&mut p, 0x2007);
    a.dex(&mut p);
    a.bne(&mut p, "gnd_brick");
    a.rts(&mut p);

    // -----------------------------------------------------------------
    // UPDATE GAMEPLAY
    // -----------------------------------------------------------------
    a.label("update_gameplay", p);
    // Select returns cleanly to Title screen
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_SELECT);
    a.beq(&mut p, "gp_chk_start");
    a.jsr(&mut p, "sfx_blip");
    a.jmp(&mut p, "enter_title");

    // Start toggles Pause ($0020)
    a.label("gp_chk_start", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_START);
    a.beq(&mut p, "gp_chk_paused");
    a.lda_z(&mut p, ZP_PAUSED);
    a.eor_i(&mut p, 0x01);
    a.sta_z(&mut p, ZP_PAUSED);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x4008); // mute triangle during pause
    a.jsr(&mut p, "sfx_blip");

    a.label("gp_chk_paused", p);
    a.lda_z(&mut p, ZP_PAUSED);
    a.beq(&mut p, "gp_active");
    a.jsr(&mut p, "render_gameplay_sprites");
    a.rts(&mut p);

    a.label("gp_active", p);
    a.inc_z(&mut p, ZP_ANIM_TICK);
    a.lda_z(&mut p, ZP_INVULN);
    a.beq(&mut p, "gp_no_inv");
    a.dec_z(&mut p, ZP_INVULN);
    a.label("gp_no_inv", p);

    // Subtle procedural triangle bassline music so active gameplay has clean NES music
    a.jsr(&mut p, "step_gameplay_music");

    // Horizontal speed: 3px if B held, else 2px
    a.lda_i(&mut p, 2);
    a.sta_z(&mut p, ZP_WALK_SPEED);
    a.lda_z(&mut p, ZP_P1_BUTTONS);
    a.and_i(&mut p, BTN_B);
    a.beq(&mut p, "gp_chk_right");
    a.lda_i(&mut p, 3);
    a.sta_z(&mut p, ZP_WALK_SPEED);

    // Move Right
    a.label("gp_chk_right", p);
    a.lda_z(&mut p, ZP_P1_BUTTONS);
    a.and_i(&mut p, BTN_RIGHT);
    a.beq(&mut p, "gp_chk_left");
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_FACING);
    // If camera_x_hi == 1 (camera == 256) OR player_x < 120, increment player_x (clamp 232)
    a.lda_z(&mut p, ZP_CAMERA_X_HI);
    a.bne(&mut p, "gp_move_px_right");
    a.lda_z(&mut p, ZP_PLAYER_X);
    a.cmp_i(&mut p, 120);
    a.bcs(&mut p, "gp_scroll_right");
    a.label("gp_move_px_right", p);
    a.lda_z(&mut p, ZP_PLAYER_X);
    a.clc(&mut p);
    a.adc_z(&mut p, ZP_WALK_SPEED);
    a.cmp_i(&mut p, 232);
    a.bcc(&mut p, "gp_store_px_r");
    a.lda_i(&mut p, 232);
    a.label("gp_store_px_r", p);
    a.sta_z(&mut p, ZP_PLAYER_X);
    a.jmp(&mut p, "gp_chk_jump");

    a.label("gp_scroll_right", p);
    a.lda_z(&mut p, ZP_CAMERA_X_LO);
    a.clc(&mut p);
    a.adc_z(&mut p, ZP_WALK_SPEED);
    a.sta_z(&mut p, ZP_CAMERA_X_LO);
    a.bcc(&mut p, "gp_chk_jump");
    a.lda_i(&mut p, 1);
    a.sta_z(&mut p, ZP_CAMERA_X_HI);
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_CAMERA_X_LO);
    a.jmp(&mut p, "gp_chk_jump");

    // Move Left
    a.label("gp_chk_left", p);
    a.lda_z(&mut p, ZP_P1_BUTTONS);
    a.and_i(&mut p, BTN_LEFT);
    a.beq(&mut p, "gp_chk_jump");
    a.lda_i(&mut p, 1);
    a.sta_z(&mut p, ZP_FACING);
    // If camera == 0 OR player_x > 112, decrement player_x (clamp 16)
    a.lda_z(&mut p, ZP_CAMERA_X_LO);
    a.ora_z(&mut p, ZP_CAMERA_X_HI);
    a.beq(&mut p, "gp_move_px_left");
    a.lda_z(&mut p, ZP_PLAYER_X);
    a.cmp_i(&mut p, 113);
    a.bcc(&mut p, "gp_scroll_left");
    a.label("gp_move_px_left", p);
    a.lda_z(&mut p, ZP_PLAYER_X);
    a.sec(&mut p);
    a.sbc_z(&mut p, ZP_WALK_SPEED);
    a.cmp_i(&mut p, 16);
    a.bcs(&mut p, "gp_store_px_l");
    a.lda_i(&mut p, 16);
    a.label("gp_store_px_l", p);
    a.sta_z(&mut p, ZP_PLAYER_X);
    a.jmp(&mut p, "gp_chk_jump");

    a.label("gp_scroll_left", p);
    a.lda_z(&mut p, ZP_CAMERA_X_LO);
    a.sec(&mut p);
    a.sbc_z(&mut p, ZP_WALK_SPEED);
    a.sta_z(&mut p, ZP_CAMERA_X_LO);
    a.bcs(&mut p, "gp_chk_jump");
    a.lda_z(&mut p, ZP_CAMERA_X_HI);
    a.beq(&mut p, "gp_clamp_cam0");
    a.dec_z(&mut p, ZP_CAMERA_X_HI);
    a.jmp(&mut p, "gp_chk_jump");
    a.label("gp_clamp_cam0", p);
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_CAMERA_X_LO);

    // Jump if on ground and A newly pressed
    a.label("gp_chk_jump", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_A);
    a.beq(&mut p, "gp_physics_y");
    a.lda_z(&mut p, ZP_PLAYER_ON_GROUND);
    a.beq(&mut p, "gp_physics_y");
    a.lda_i(&mut p, 0xFA); // -6 px/frame upward launch
    a.sta_z(&mut p, ZP_PLAYER_VY);
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_PLAYER_ON_GROUND);
    a.jsr(&mut p, "sfx_jump");

    // Vertical gravity & platform collisions
    a.label("gp_physics_y", p);
    a.lda_z(&mut p, ZP_PLAYER_Y);
    a.sta_z(&mut p, ZP_PREV_PLAYER_Y);
    a.clc(&mut p);
    a.adc_z(&mut p, ZP_PLAYER_VY);
    a.cmp_i(&mut p, 24);
    a.bcs(&mut p, "gp_py_ok_top");
    a.lda_i(&mut p, 24);
    a.label("gp_py_ok_top", p);
    a.sta_z(&mut p, ZP_PLAYER_Y);

    // Gravity every 2 frames: if (frame_lo & 1) == 0 && vy_signed < 4, vy += 1
    a.lda_z(&mut p, ZP_FRAME_LO);
    a.and_i(&mut p, 0x01);
    a.bne(&mut p, "gp_check_land");
    a.lda_z(&mut p, ZP_PLAYER_VY);
    a.bmi(&mut p, "gp_inc_vy");
    a.cmp_i(&mut p, 4);
    a.bcs(&mut p, "gp_check_land");
    a.label("gp_inc_vy", p);
    a.inc_z(&mut p, ZP_PLAYER_VY);

    // Compute world X of hero for platform/coin/enemy checks
    a.label("gp_check_land", p);
    a.lda_z(&mut p, ZP_CAMERA_X_LO);
    a.clc(&mut p);
    a.adc_z(&mut p, ZP_PLAYER_X);
    a.sta_z(&mut p, ZP_WORLD_X_LO);
    a.lda_z(&mut p, ZP_CAMERA_X_HI);
    a.adc_i(&mut p, 0);
    a.sta_z(&mut p, ZP_WORLD_X_HI);

    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_PLAYER_ON_GROUND);

    // Floor check: y >= 176
    a.lda_z(&mut p, ZP_PLAYER_Y);
    a.cmp_i(&mut p, 176);
    a.bcc(&mut p, "gp_chk_plats");
    a.lda_i(&mut p, 176);
    a.sta_z(&mut p, ZP_PLAYER_Y);
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_PLAYER_VY);
    a.lda_i(&mut p, 1);
    a.sta_z(&mut p, ZP_PLAYER_ON_GROUND);
    a.jmp(&mut p, "gp_update_enemies");

    // Check 4 elevated platforms when falling/level (ZP_PLAYER_VY >= 0, i.e., bit 7 clear)
    a.label("gp_chk_plats", p);
    a.lda_z(&mut p, ZP_PLAYER_VY);
    a.bmi(&mut p, "gp_update_enemies");

    a.ldx_i(&mut p, 0);
    a.label("gp_plat_loop", p);
    // Check world_x + 6 >= x0 and world_x + 2 <= x1
    // Compute player feet prev = prev_y + 8, curr = player_y + 8; compare against plat_top = plat_sprite_y + 8
    // Actually store top_y_sprite = plat_y - 8 (so hero feet touch platform when hero_y == plat_top_sprite_y)
    a.lda_z(&mut p, ZP_PREV_PLAYER_Y);
    a.cmp_ax_lbl(&mut p, "plat_hero_y");
    a.beq(&mut p, "gp_plat_chk_curr");
    a.bcs(&mut p, "gp_plat_next");
    a.label("gp_plat_chk_curr", p);
    a.lda_z(&mut p, ZP_PLAYER_Y);
    a.cmp_ax_lbl(&mut p, "plat_hero_y");
    a.bcc(&mut p, "gp_plat_next");
    // Within X? world_x >= plat_x0 && world_x <= plat_x1
    a.lda_z(&mut p, ZP_WORLD_X_HI);
    a.cmp_ax_lbl(&mut p, "plat_x0_hi");
    a.bcc(&mut p, "gp_plat_next");
    a.bne(&mut p, "gp_plat_chk_x1");
    a.lda_z(&mut p, ZP_WORLD_X_LO);
    a.cmp_ax_lbl(&mut p, "plat_x0_lo");
    a.bcc(&mut p, "gp_plat_next");
    a.label("gp_plat_chk_x1", p);
    a.lda_z(&mut p, ZP_WORLD_X_HI);
    a.cmp_ax_lbl(&mut p, "plat_x1_hi");
    a.bcc(&mut p, "gp_plat_land");
    a.bne(&mut p, "gp_plat_next");
    a.lda_z(&mut p, ZP_WORLD_X_LO);
    a.cmp_ax_lbl(&mut p, "plat_x1_lo");
    a.bcs(&mut p, "gp_plat_next");

    a.label("gp_plat_land", p);
    a.lda_ax_lbl(&mut p, "plat_hero_y");
    a.sta_z(&mut p, ZP_PLAYER_Y);
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_PLAYER_VY);
    a.lda_i(&mut p, 1);
    a.sta_z(&mut p, ZP_PLAYER_ON_GROUND);
    a.jmp(&mut p, "gp_update_enemies");

    a.label("gp_plat_next", p);
    a.inx(&mut p);
    a.cpx_i(&mut p, 4);
    a.bne(&mut p, "gp_plat_loop");

    // -----------------------------------------------------------------
    // Update Patrol Enemies, Coins, Score & Camera Scroll Mirror
    // -----------------------------------------------------------------
    a.label("gp_update_enemies", p);
    // Enemy 0 patrols [148..=212] in page 0
    a.lda_z(&mut p, ZP_FRAME_LO);
    a.and_i(&mut p, 0x01);
    a.bne(&mut p, "gp_check_coins");
    a.lda_z(&mut p, ZP_ENEMY0_DIR);
    a.bne(&mut p, "e0_left");
    a.inc_z(&mut p, ZP_ENEMY0_X_LO);
    a.lda_z(&mut p, ZP_ENEMY0_X_LO);
    a.cmp_i(&mut p, 212);
    a.bcc(&mut p, "e1_upd");
    a.lda_i(&mut p, 1);
    a.sta_z(&mut p, ZP_ENEMY0_DIR);
    a.jmp(&mut p, "e1_upd");
    a.label("e0_left", p);
    a.dec_z(&mut p, ZP_ENEMY0_X_LO);
    a.lda_z(&mut p, ZP_ENEMY0_X_LO);
    a.cmp_i(&mut p, 148);
    a.bcs(&mut p, "e1_upd");
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_ENEMY0_DIR);

    // Enemy 1 patrols [56..=120] in page 1 (world 312..376)
    a.label("e1_upd", p);
    a.lda_z(&mut p, ZP_ENEMY1_DIR);
    a.bne(&mut p, "e1_left");
    a.inc_z(&mut p, ZP_ENEMY1_X_LO);
    a.lda_z(&mut p, ZP_ENEMY1_X_LO);
    a.cmp_i(&mut p, 120);
    a.bcc(&mut p, "gp_check_coins");
    a.lda_i(&mut p, 1);
    a.sta_z(&mut p, ZP_ENEMY1_DIR);
    a.jmp(&mut p, "gp_check_coins");
    a.label("e1_left", p);
    a.dec_z(&mut p, ZP_ENEMY1_X_LO);
    a.lda_z(&mut p, ZP_ENEMY1_X_LO);
    a.cmp_i(&mut p, 56);
    a.bcs(&mut p, "gp_check_coins");
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_ENEMY1_DIR);

    // Check 8 Coins vs player world coords
    a.label("gp_check_coins", p);
    a.ldx_i(&mut p, 0);
    a.label("coin_chk_loop", p);
    a.lda_z(&mut p, ZP_COIN_MASK);
    a.and_ax_lbl(&mut p, "bit_masks");
    a.bne(&mut p, "coin_next");
    // |world_x - coin_x| < 10 and |player_y - coin_y| < 10
    a.lda_z(&mut p, ZP_WORLD_X_LO);
    a.sec(&mut p);
    a.sbc_ax_lbl(&mut p, "coin_x_lo");
    a.sta_z(&mut p, ZP_TMP0);
    a.lda_z(&mut p, ZP_WORLD_X_HI);
    a.sbc_ax_lbl(&mut p, "coin_x_hi");
    a.beq(&mut p, "coin_dx_pos");
    a.cmp_i(&mut p, 0xFF);
    a.bne(&mut p, "coin_next");
    // Negative small delta: check TMP0 >= 246 (-10)
    a.lda_z(&mut p, ZP_TMP0);
    a.cmp_i(&mut p, 246);
    a.bcc(&mut p, "coin_next");
    a.jmp(&mut p, "coin_chk_y");
    a.label("coin_dx_pos", p);
    a.lda_z(&mut p, ZP_TMP0);
    a.cmp_i(&mut p, 10);
    a.bcs(&mut p, "coin_next");

    a.label("coin_chk_y", p);
    a.lda_z(&mut p, ZP_PLAYER_Y);
    a.sec(&mut p);
    a.sbc_ax_lbl(&mut p, "coin_y");
    a.bcs(&mut p, "coin_dy_pos");
    a.eor_i(&mut p, 0xFF);
    a.clc(&mut p);
    a.adc_i(&mut p, 1);
    a.label("coin_dy_pos", p);
    a.cmp_i(&mut p, 10);
    a.bcs(&mut p, "coin_next");

    // Collect coin!
    a.lda_z(&mut p, ZP_COIN_MASK);
    a.ora_ax_lbl(&mut p, "bit_masks");
    a.sta_z(&mut p, ZP_COIN_MASK);
    a.inc_z(&mut p, ZP_COINS_COLLECTED);
    a.lda_z(&mut p, ZP_SCORE_LO);
    a.clc(&mut p);
    a.adc_i(&mut p, 10);
    a.sta_z(&mut p, ZP_SCORE_LO);
    a.bcc(&mut p, "coin_score_ok");
    a.inc_z(&mut p, ZP_SCORE_HI);
    a.label("coin_score_ok", p);
    a.stx_z(&mut p, ZP_TMP1);
    a.jsr(&mut p, "update_sram_highscore");
    a.jsr(&mut p, "sfx_coin");
    a.ldx_z(&mut p, ZP_TMP1);

    a.label("coin_next", p);
    a.inx(&mut p);
    a.cpx_i(&mut p, 8);
    a.bne(&mut p, "coin_chk_loop");

    // Enemy collision (only when invuln == 0)
    a.lda_z(&mut p, ZP_INVULN);
    a.bne(&mut p, "gp_sync_scroll");
    // Enemy 0 check (page 0, y = 176)
    a.lda_z(&mut p, ZP_WORLD_X_HI);
    a.bne(&mut p, "gp_chk_e1_hit");
    a.lda_z(&mut p, ZP_WORLD_X_LO);
    a.sec(&mut p);
    a.sbc_z(&mut p, ZP_ENEMY0_X_LO);
    a.bcs(&mut p, "e0_dx_abs");
    a.eor_i(&mut p, 0xFF);
    a.clc(&mut p);
    a.adc_i(&mut p, 1);
    a.label("e0_dx_abs", p);
    a.cmp_i(&mut p, 7);
    a.bcs(&mut p, "gp_chk_e1_hit");
    a.lda_z(&mut p, ZP_PLAYER_Y);
    a.cmp_i(&mut p, 170);
    a.bcc(&mut p, "gp_chk_e1_hit");
    a.jmp(&mut p, "gp_player_hurt");

    a.label("gp_chk_e1_hit", p);
    a.lda_z(&mut p, ZP_WORLD_X_HI);
    a.cmp_i(&mut p, 1);
    a.bne(&mut p, "gp_sync_scroll");
    a.lda_z(&mut p, ZP_WORLD_X_LO);
    a.sec(&mut p);
    a.sbc_z(&mut p, ZP_ENEMY1_X_LO);
    a.bcs(&mut p, "e1_dx_abs");
    a.eor_i(&mut p, 0xFF);
    a.clc(&mut p);
    a.adc_i(&mut p, 1);
    a.label("e1_dx_abs", p);
    a.cmp_i(&mut p, 7);
    a.bcs(&mut p, "gp_sync_scroll");
    a.lda_z(&mut p, ZP_PLAYER_Y);
    a.cmp_i(&mut p, 170);
    a.bcc(&mut p, "gp_sync_scroll");

    a.label("gp_player_hurt", p);
    a.lda_i(&mut p, 60);
    a.sta_z(&mut p, ZP_INVULN);
    a.inc_z(&mut p, ZP_ENEMY_INV_HIT);
    a.jsr(&mut p, "sfx_hurt");
    a.dec_z(&mut p, ZP_LIVES);
    a.bne(&mut p, "gp_sync_scroll");
    // Reset lives on wraparound so test loop continues cleanly
    a.lda_i(&mut p, 3);
    a.sta_z(&mut p, ZP_LIVES);
    a.lda_i(&mut p, 40);
    a.sta_z(&mut p, ZP_PLAYER_X);
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_CAMERA_X_LO);
    a.sta_z(&mut p, ZP_CAMERA_X_HI);

    a.label("gp_sync_scroll", p);
    a.lda_z(&mut p, ZP_CAMERA_X_LO);
    a.sta_z(&mut p, ZP_SCROLL_X_LO);
    a.lda_z(&mut p, ZP_CAMERA_X_HI);
    a.sta_z(&mut p, ZP_SCROLL_X_HI);
    a.jsr(&mut p, "render_gameplay_sprites");
    a.rts(&mut p);

    // Soft triangle bass loop during active gameplay
    a.label("step_gameplay_music", p);
    a.lda_z(&mut p, ZP_ANIM_TICK);
    a.and_i(&mut p, 0x0F);
    a.bne(&mut p, "music_done");
    a.lda_z(&mut p, ZP_MUSIC_STEP);
    a.and_i(&mut p, 0x07);
    a.tax(&mut p);
    a.lda_i(&mut p, 0x98);
    a.sta_a(&mut p, 0x4008);
    a.lda_ax_lbl(&mut p, "music_tri_lo");
    a.sta_a(&mut p, 0x400A);
    a.lda_ax_lbl(&mut p, "music_tri_hi");
    a.sta_a(&mut p, 0x400B);
    a.inc_z(&mut p, ZP_MUSIC_STEP);
    a.label("music_done", p);
    a.rts(&mut p);

    // Populate OAM shadow for HUD + Hero + Enemies + Visible Coins
    a.label("render_gameplay_sprites", p);
    a.jsr(&mut p, "clear_oam_shadow");

    // HUD scanline Y=15 -> 7 sprites max (slots 0..6 = offsets 0..24)
    // Slot 0: Heart
    a.set_oam_slot(&mut p, 0, 15, SPR_HEART, 0x01, 64);
    // Slot 1: Lives digit
    a.lda_z(&mut p, ZP_LIVES);
    a.clc(&mut p);
    a.adc_i(&mut p, SPR_DIGIT_BASE);
    a.sta_a(&mut p, 0x0205);
    a.lda_i(&mut p, 15);
    a.sta_a(&mut p, 0x0204);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x0206);
    a.lda_i(&mut p, 74);
    a.sta_a(&mut p, 0x0207);

    // Slot 2: Coin icon
    a.set_oam_slot(&mut p, 2, 15, SPR_COIN_0, 0x02, 108);
    // Slot 3: Coin count digit
    a.lda_z(&mut p, ZP_COINS_COLLECTED);
    a.clc(&mut p);
    a.adc_i(&mut p, SPR_DIGIT_BASE);
    a.sta_a(&mut p, 0x020D);
    a.lda_i(&mut p, 15);
    a.sta_a(&mut p, 0x020C);
    a.lda_i(&mut p, 0x02);
    a.sta_a(&mut p, 0x020E);
    a.lda_i(&mut p, 118);
    a.sta_a(&mut p, 0x020F);

    // Slots 4, 5, 6: Score digits (score_lo clamped or decimal)
    a.lda_z(&mut p, ZP_SCORE_LO);
    a.jsr(&mut p, "byte_to_dec");
    a.lda_i(&mut p, 15);
    a.sta_a(&mut p, 0x0210);
    a.sta_a(&mut p, 0x0214);
    a.sta_a(&mut p, 0x0218);
    a.lda_z(&mut p, ZP_DIGITS_HUNDREDS);
    a.clc(&mut p);
    a.adc_i(&mut p, SPR_DIGIT_BASE);
    a.sta_a(&mut p, 0x0211);
    a.lda_z(&mut p, ZP_DIGITS_TENS);
    a.clc(&mut p);
    a.adc_i(&mut p, SPR_DIGIT_BASE);
    a.sta_a(&mut p, 0x0215);
    a.lda_z(&mut p, ZP_DIGITS_ONES);
    a.clc(&mut p);
    a.adc_i(&mut p, SPR_DIGIT_BASE);
    a.sta_a(&mut p, 0x0219);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x0212);
    a.sta_a(&mut p, 0x0216);
    a.sta_a(&mut p, 0x021A);
    a.lda_i(&mut p, 184);
    a.sta_a(&mut p, 0x0213);
    a.lda_i(&mut p, 192);
    a.sta_a(&mut p, 0x0217);
    a.lda_i(&mut p, 200);
    a.sta_a(&mut p, 0x021B);

    // Slot 7: Player Hero sprite
    a.lda_z(&mut p, ZP_INVULN);
    a.and_i(&mut p, 0x04);
    a.bne(&mut p, "skip_hero_draw");
    a.lda_z(&mut p, ZP_PLAYER_Y);
    a.sec(&mut p);
    a.sbc_i(&mut p, 1);
    a.sta_a(&mut p, 0x021C);
    // Pick hero tile: jump vs walk vs idle
    a.lda_z(&mut p, ZP_PLAYER_ON_GROUND);
    a.bne(&mut p, "hero_tile_ground");
    a.lda_i(&mut p, SPR_HERO_JUMP);
    a.jmp(&mut p, "hero_tile_set");
    a.label("hero_tile_ground", p);
    a.lda_z(&mut p, ZP_P1_BUTTONS);
    a.and_i(&mut p, BTN_LEFT | BTN_RIGHT);
    a.beq(&mut p, "hero_tile_idle");
    a.lda_z(&mut p, ZP_ANIM_TICK);
    a.and_i(&mut p, 0x08);
    a.beq(&mut p, "hero_tile_r1");
    a.lda_i(&mut p, SPR_HERO_RUN2);
    a.jmp(&mut p, "hero_tile_set");
    a.label("hero_tile_r1", p);
    a.lda_i(&mut p, SPR_HERO_RUN1);
    a.jmp(&mut p, "hero_tile_set");
    a.label("hero_tile_idle", p);
    a.lda_i(&mut p, SPR_HERO_IDLE);
    a.label("hero_tile_set", p);
    a.sta_a(&mut p, 0x021D);
    // Attr: facing bit -> horizontal flip (0x40) | palette 0
    a.lda_z(&mut p, ZP_FACING);
    a.beq(&mut p, "hero_face_r");
    a.lda_i(&mut p, 0x40);
    a.jmp(&mut p, "hero_attr_set");
    a.label("hero_face_r", p);
    a.lda_i(&mut p, 0x00);
    a.label("hero_attr_set", p);
    a.sta_a(&mut p, 0x021E);
    a.lda_z(&mut p, ZP_PLAYER_X);
    a.sta_a(&mut p, 0x021F);

    a.label("skip_hero_draw", p);
    a.lda_i(&mut p, 32); // next OAM offset = slot 8
    a.sta_z(&mut p, ZP_OAM_IDX);

    // Draw Enemy 0 & Enemy 1 if in camera [0..248]
    a.lda_z(&mut p, ZP_ENEMY0_X_LO);
    a.sec(&mut p);
    a.sbc_z(&mut p, ZP_CAMERA_X_LO);
    a.sta_z(&mut p, ZP_REL_X_LO);
    a.lda_z(&mut p, ZP_ENEMY0_X_HI);
    a.sbc_z(&mut p, ZP_CAMERA_X_HI);
    a.bne(&mut p, "draw_e1");
    a.lda_z(&mut p, ZP_REL_X_LO);
    a.cmp_i(&mut p, 248);
    a.bcs(&mut p, "draw_e1");
    a.ldy_z(&mut p, ZP_OAM_IDX);
    a.lda_i(&mut p, 175);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_z(&mut p, ZP_ANIM_TICK);
    a.and_i(&mut p, 0x08);
    a.beq(&mut p, "e0_t0");
    a.lda_i(&mut p, SPR_ENEMY_1);
    a.jmp(&mut p, "e0_ts");
    a.label("e0_t0", p);
    a.lda_i(&mut p, SPR_ENEMY_0);
    a.label("e0_ts", p);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_i(&mut p, 0x03);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_z(&mut p, ZP_REL_X_LO);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.sty_z(&mut p, ZP_OAM_IDX);

    a.label("draw_e1", p);
    a.lda_z(&mut p, ZP_ENEMY1_X_LO);
    a.sec(&mut p);
    a.sbc_z(&mut p, ZP_CAMERA_X_LO);
    a.sta_z(&mut p, ZP_REL_X_LO);
    a.lda_z(&mut p, ZP_ENEMY1_X_HI);
    a.sbc_z(&mut p, ZP_CAMERA_X_HI);
    a.bne(&mut p, "draw_coins");
    a.lda_z(&mut p, ZP_REL_X_LO);
    a.cmp_i(&mut p, 248);
    a.bcs(&mut p, "draw_coins");
    a.ldy_z(&mut p, ZP_OAM_IDX);
    a.lda_i(&mut p, 175);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_i(&mut p, SPR_ENEMY_0);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_i(&mut p, 0x03);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_z(&mut p, ZP_REL_X_LO);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.sty_z(&mut p, ZP_OAM_IDX);

    // Draw visible uncollected Coins
    a.label("draw_coins", p);
    a.ldx_i(&mut p, 0);
    a.label("dc_loop", p);
    a.lda_z(&mut p, ZP_COIN_MASK);
    a.and_ax_lbl(&mut p, "bit_masks");
    a.bne(&mut p, "dc_next");
    a.lda_ax_lbl(&mut p, "coin_x_lo");
    a.sec(&mut p);
    a.sbc_z(&mut p, ZP_CAMERA_X_LO);
    a.sta_z(&mut p, ZP_REL_X_LO);
    a.lda_ax_lbl(&mut p, "coin_x_hi");
    a.sbc_z(&mut p, ZP_CAMERA_X_HI);
    a.bne(&mut p, "dc_next");
    a.lda_z(&mut p, ZP_REL_X_LO);
    a.cmp_i(&mut p, 248);
    a.bcs(&mut p, "dc_next");

    a.ldy_z(&mut p, ZP_OAM_IDX);
    a.lda_ax_lbl(&mut p, "coin_y");
    a.sec(&mut p);
    a.sbc_i(&mut p, 1);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_z(&mut p, ZP_ANIM_TICK);
    a.and_i(&mut p, 0x08);
    a.beq(&mut p, "dc_t0");
    a.lda_i(&mut p, SPR_COIN_1);
    a.jmp(&mut p, "dc_ts");
    a.label("dc_t0", p);
    a.lda_i(&mut p, SPR_COIN_0);
    a.label("dc_ts", p);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_i(&mut p, 0x02);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_z(&mut p, ZP_REL_X_LO);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.sty_z(&mut p, ZP_OAM_IDX);

    a.label("dc_next", p);
    a.inx(&mut p);
    a.cpx_i(&mut p, 8);
    a.bne(&mut p, "dc_loop");

    // Draw "PAUSED" sprites if paused
    a.lda_z(&mut p, ZP_PAUSED);
    a.beq(&mut p, "gp_oam_done");
    a.ldx_i(&mut p, 0);
    a.ldy_z(&mut p, ZP_OAM_IDX);
    a.label("pause_spr_loop", p);
    a.lda_i(&mut p, 112);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.txa(&mut p);
    a.clc(&mut p);
    a.adc_i(&mut p, SPR_LETTER_P);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_i(&mut p, 0x02);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.txa(&mut p);
    a.asl_a(&mut p);
    a.asl_a(&mut p);
    a.asl_a(&mut p);
    a.clc(&mut p);
    a.adc_i(&mut p, 104);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.inx(&mut p);
    a.cpx_i(&mut p, 6);
    a.bne(&mut p, "pause_spr_loop");

    a.label("gp_oam_done", p);
    a.rts(&mut p);

    // -----------------------------------------------------------------
    // MODE 2: PPU SCROLL + PALETTE TEST ROOM
    // -----------------------------------------------------------------
    a.label("enter_ppu_room", p);
    a.jsr(&mut p, "ppu_off");
    a.lda_i(&mut p, MODE_PPU_ROOM);
    a.sta_z(&mut p, ZP_MODE);
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_CAMERA_X_LO);
    a.sta_z(&mut p, ZP_CAMERA_X_HI);
    a.sta_z(&mut p, ZP_AUTO_SCROLL);
    a.sta_z(&mut p, ZP_ROOM_SUBSTATE);
    a.jsr(&mut p, "clear_oam_shadow");

    a.lda_lo(&mut p, "pal_title");
    a.sta_z(&mut p, ZP_PTR_LO);
    a.lda_hi(&mut p, "pal_title");
    a.sta_z(&mut p, ZP_PTR_HI);
    a.jsr(&mut p, "load_palette");

    a.lda_i(&mut p, TILE_SKY);
    a.jsr(&mut p, "clear_nametables");

    // Draw labels & checkerboard swatch stripes across NT0 + NT1
    a.set_ppu_addr(&mut p, 0x2062);
    a.draw_str_lbl(&mut p, "str_ppu_hdr");
    a.set_ppu_addr(&mut p, 0x2462);
    a.draw_str_lbl(&mut p, "str_ppu_nt1");
    a.set_ppu_addr(&mut p, 0x2342);
    a.draw_str_lbl(&mut p, "str_room_back");

    // 4-band color test bars + checkerboard across rows 8..22 on NT0 ($2100) and NT1 ($2500)
    a.draw_test_bars(&mut p, 0x2100, TILE_CHECKER_A, TILE_SOLID_C1, TILE_SOLID_C2);
    a.draw_test_bars(&mut p, 0x2500, TILE_CHECKER_B, TILE_SOLID_C3, TILE_SOLID_C2);

    // Distinct attribute blocks across NT0 ($23C0) and NT1 ($27C0)
    a.set_ppu_addr(&mut p, 0x23D0);
    a.ldx_i(&mut p, 32);
    a.stx_z(&mut p, ZP_TMP0);
    a.label("ppu_a0_safe", p);
    a.lda_z(&mut p, ZP_TMP0);
    a.and_i(&mut p, 0x03);
    a.tay(&mut p);
    a.lda_ay_lbl(&mut p, "attr_quad_vals");
    a.sta_a(&mut p, 0x2007);
    a.dec_z(&mut p, ZP_TMP0);
    a.bne(&mut p, "ppu_a0_safe");

    a.set_ppu_addr(&mut p, 0x27D0);
    a.ldx_i(&mut p, 32);
    a.stx_z(&mut p, ZP_TMP0);
    a.label("ppu_a1_safe", p);
    a.lda_z(&mut p, ZP_TMP0);
    a.eor_i(&mut p, 0xFF);
    a.and_i(&mut p, 0x03);
    a.tay(&mut p);
    a.lda_ay_lbl(&mut p, "attr_quad_vals");
    a.sta_a(&mut p, 0x2007);
    a.dec_z(&mut p, ZP_TMP0);
    a.bne(&mut p, "ppu_a1_safe");

    a.jsr(&mut p, "ppu_on");
    a.rts(&mut p);

    a.label("update_ppu_room", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_SELECT | BTN_B);
    a.beq(&mut p, "ppu_r_a");
    a.jsr(&mut p, "sfx_blip");
    a.jmp(&mut p, "enter_title");

    a.label("ppu_r_a", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_A);
    a.beq(&mut p, "ppu_r_scroll");
    a.lda_z(&mut p, ZP_AUTO_SCROLL);
    a.eor_i(&mut p, 0x01);
    a.sta_z(&mut p, ZP_AUTO_SCROLL);
    a.sta_z(&mut p, ZP_ROOM_SUBSTATE);
    a.jsr(&mut p, "sfx_blip");

    a.label("ppu_r_scroll", p);
    a.lda_z(&mut p, ZP_P1_BUTTONS);
    a.and_i(&mut p, BTN_RIGHT);
    a.ora_z(&mut p, ZP_AUTO_SCROLL);
    a.beq(&mut p, "ppu_r_left");
    a.lda_z(&mut p, ZP_CAMERA_X_LO);
    a.clc(&mut p);
    a.adc_i(&mut p, 2);
    a.sta_z(&mut p, ZP_CAMERA_X_LO);
    a.bcc(&mut p, "ppu_r_sync");
    a.lda_z(&mut p, ZP_CAMERA_X_HI);
    a.eor_i(&mut p, 0x01);
    a.sta_z(&mut p, ZP_CAMERA_X_HI);
    a.jmp(&mut p, "ppu_r_sync");

    a.label("ppu_r_left", p);
    a.lda_z(&mut p, ZP_P1_BUTTONS);
    a.and_i(&mut p, BTN_LEFT);
    a.beq(&mut p, "ppu_r_sync");
    a.lda_z(&mut p, ZP_CAMERA_X_LO);
    a.sec(&mut p);
    a.sbc_i(&mut p, 2);
    a.sta_z(&mut p, ZP_CAMERA_X_LO);
    a.bcs(&mut p, "ppu_r_sync");
    a.lda_z(&mut p, ZP_CAMERA_X_HI);
    a.eor_i(&mut p, 0x01);
    a.sta_z(&mut p, ZP_CAMERA_X_HI);

    a.label("ppu_r_sync", p);
    a.lda_z(&mut p, ZP_CAMERA_X_LO);
    a.sta_z(&mut p, ZP_SCROLL_X_LO);
    a.lda_z(&mut p, ZP_CAMERA_X_HI);
    a.sta_z(&mut p, ZP_SCROLL_X_HI);
    a.rts(&mut p);

    // -----------------------------------------------------------------
    // MODE 3: 64-SPRITE OAM STRESS ROOM
    // -----------------------------------------------------------------
    a.label("enter_sprite_room", p);
    a.jsr(&mut p, "ppu_off");
    a.lda_i(&mut p, MODE_SPRITE_ROOM);
    a.sta_z(&mut p, ZP_MODE);
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_SPRITE_FLIP);
    a.sta_z(&mut p, ZP_ROOM_SUBSTATE);
    a.jsr(&mut p, "clear_oam_shadow");

    a.lda_lo(&mut p, "pal_title");
    a.sta_z(&mut p, ZP_PTR_LO);
    a.lda_hi(&mut p, "pal_title");
    a.sta_z(&mut p, ZP_PTR_HI);
    a.jsr(&mut p, "load_palette");

    a.lda_i(&mut p, TILE_SKY);
    a.jsr(&mut p, "clear_nametables");

    a.set_ppu_addr(&mut p, 0x2063);
    a.draw_str_lbl(&mut p, "str_spr_hdr");
    a.set_ppu_addr(&mut p, 0x2342);
    a.draw_str_lbl(&mut p, "str_spr_hint");
    a.jsr(&mut p, "ppu_on");
    a.rts(&mut p);

    a.label("update_sprite_room", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_SELECT | BTN_B);
    a.beq(&mut p, "spr_chk_a");
    a.jsr(&mut p, "sfx_blip");
    a.jmp(&mut p, "enter_title");

    a.label("spr_chk_a", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_A);
    a.beq(&mut p, "spr_fill64");
    a.lda_z(&mut p, ZP_SPRITE_FLIP);
    a.eor_i(&mut p, 0xC0); // toggle H+V flip bits
    a.sta_z(&mut p, ZP_SPRITE_FLIP);
    a.sta_z(&mut p, ZP_ROOM_SUBSTATE);
    a.jsr(&mut p, "sfx_blip");

    // Populate ALL 64 OAM sprites (8x8 wave grid)
    a.label("spr_fill64", p);
    a.ldx_i(&mut p, 0);
    a.ldy_i(&mut p, 0);
    a.label("spr64_loop", p);
    // row = x >> 3 (0..7), col = x & 7 (0..7)
    a.txa(&mut p);
    a.lsr_a(&mut p);
    a.lsr_a(&mut p);
    a.lsr_a(&mut p);
    a.asl_a(&mut p);
    a.asl_a(&mut p);
    a.asl_a(&mut p);
    a.asl_a(&mut p); // row * 16
    a.clc(&mut p);
    a.adc_i(&mut p, 56);
    a.sta_z(&mut p, ZP_TMP0);
    // Small wave offset using (frame >> 2) + col
    a.lda_z(&mut p, ZP_FRAME_LO);
    a.lsr_a(&mut p);
    a.lsr_a(&mut p);
    a.clc(&mut p);
    a.adc_z(&mut p, ZP_TMP0);
    a.and_i(&mut p, 0x03);
    a.clc(&mut p);
    a.adc_z(&mut p, ZP_TMP0);
    a.sta_ay(&mut p, 0x0200); // Y
    a.iny(&mut p);

    // Alternating tiles (Hero, Coin, Enemy, OAM Box)
    a.txa(&mut p);
    a.and_i(&mut p, 0x03);
    a.sta_z(&mut p, ZP_TMP1);
    a.lda_z(&mut p, ZP_TMP1);
    a.beq(&mut p, "spr_tile_box");
    a.cmp_i(&mut p, 1);
    a.beq(&mut p, "spr_tile_hero");
    a.cmp_i(&mut p, 2);
    a.beq(&mut p, "spr_tile_coin");
    a.lda_i(&mut p, SPR_ENEMY_0);
    a.jmp(&mut p, "spr_tile_wr");
    a.label("spr_tile_box", p);
    a.lda_i(&mut p, SPR_OAM_BOX);
    a.jmp(&mut p, "spr_tile_wr");
    a.label("spr_tile_hero", p);
    a.lda_i(&mut p, SPR_HERO_IDLE);
    a.jmp(&mut p, "spr_tile_wr");
    a.label("spr_tile_coin", p);
    a.lda_i(&mut p, SPR_COIN_0);
    a.label("spr_tile_wr", p);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);

    // Attr: (col & 3) | flip flags
    a.txa(&mut p);
    a.and_i(&mut p, 0x03);
    a.ora_z(&mut p, ZP_SPRITE_FLIP);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);

    // X = 32 + (col * 24)  [col*16 + col*8]
    a.txa(&mut p);
    a.and_i(&mut p, 0x07);
    a.asl_a(&mut p);
    a.asl_a(&mut p);
    a.asl_a(&mut p); // col * 8
    a.sta_z(&mut p, ZP_TMP0);
    a.asl_a(&mut p); // col * 16
    a.clc(&mut p);
    a.adc_z(&mut p, ZP_TMP0); // col * 24
    a.clc(&mut p);
    a.adc_i(&mut p, 36);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);

    a.inx(&mut p);
    a.cpx_i(&mut p, 64);
    a.beq(&mut p, "spr64_done");
    a.jmp(&mut p, "spr64_loop");
    a.label("spr64_done", p);
    a.rts(&mut p);

    // -----------------------------------------------------------------
    // MODE 4: APU SOUND LAB
    // -----------------------------------------------------------------
    a.label("enter_apu_lab", p);
    a.jsr(&mut p, "ppu_off");
    a.lda_i(&mut p, MODE_APU_LAB);
    a.sta_z(&mut p, ZP_MODE);
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_APU_CURSOR);
    a.sta_z(&mut p, ZP_ROOM_SUBSTATE);
    a.jsr(&mut p, "clear_oam_shadow");

    a.lda_lo(&mut p, "pal_title");
    a.sta_z(&mut p, ZP_PTR_LO);
    a.lda_hi(&mut p, "pal_title");
    a.sta_z(&mut p, ZP_PTR_HI);
    a.jsr(&mut p, "load_palette");

    a.lda_i(&mut p, TILE_SKY);
    a.jsr(&mut p, "clear_nametables");

    a.set_ppu_addr(&mut p, 0x2065);
    a.draw_str_lbl(&mut p, "str_apu_hdr");
    a.set_ppu_addr(&mut p, 0x2147);
    a.draw_str_lbl(&mut p, "str_apu_0");
    a.set_ppu_addr(&mut p, 0x2187);
    a.draw_str_lbl(&mut p, "str_apu_1");
    a.set_ppu_addr(&mut p, 0x21C7);
    a.draw_str_lbl(&mut p, "str_apu_2");
    a.set_ppu_addr(&mut p, 0x2207);
    a.draw_str_lbl(&mut p, "str_apu_3");
    a.set_ppu_addr(&mut p, 0x2247);
    a.draw_str_lbl(&mut p, "str_apu_4");
    a.set_ppu_addr(&mut p, 0x2342);
    a.draw_str_lbl(&mut p, "str_apu_hint");

    a.jsr(&mut p, "ppu_on");
    a.rts(&mut p);

    a.label("update_apu_lab", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_SELECT | BTN_B);
    a.beq(&mut p, "apu_nav_dn");
    a.jsr(&mut p, "sfx_blip");
    a.jmp(&mut p, "enter_title");

    a.label("apu_nav_dn", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_DOWN);
    a.beq(&mut p, "apu_nav_up");
    a.inc_z(&mut p, ZP_APU_CURSOR);
    a.lda_z(&mut p, ZP_APU_CURSOR);
    a.cmp_i(&mut p, 5);
    a.bcc(&mut p, "apu_nav_ok");
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_APU_CURSOR);
    a.label("apu_nav_ok", p);
    a.sta_z(&mut p, ZP_ROOM_SUBSTATE);

    a.label("apu_nav_up", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_UP);
    a.beq(&mut p, "apu_chk_play");
    a.lda_z(&mut p, ZP_APU_CURSOR);
    a.bne(&mut p, "apu_up_dec");
    a.lda_i(&mut p, 5);
    a.label("apu_up_dec", p);
    a.sec(&mut p);
    a.sbc_i(&mut p, 1);
    a.sta_z(&mut p, ZP_APU_CURSOR);
    a.sta_z(&mut p, ZP_ROOM_SUBSTATE);

    a.label("apu_chk_play", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_A | BTN_START);
    a.beq(&mut p, "apu_draw_oam");
    a.lda_z(&mut p, ZP_APU_CURSOR);
    a.bne(&mut p, "apu_ch1");
    a.jsr(&mut p, "sfx_jump");
    a.jmp(&mut p, "apu_draw_oam");
    a.label("apu_ch1", p);
    a.cmp_i(&mut p, 1);
    a.bne(&mut p, "apu_ch2");
    a.jsr(&mut p, "sfx_coin");
    a.jmp(&mut p, "apu_draw_oam");
    a.label("apu_ch2", p);
    a.cmp_i(&mut p, 2);
    a.bne(&mut p, "apu_ch3");
    // Triangle note
    a.lda_i(&mut p, 0xFF);
    a.sta_a(&mut p, 0x4008);
    a.lda_i(&mut p, 0xAB);
    a.sta_a(&mut p, 0x400A);
    a.lda_i(&mut p, 0x21);
    a.sta_a(&mut p, 0x400B);
    a.lda_i(&mut p, 0x16);
    a.sta_z(&mut p, ZP_SFX_TIMER);
    a.inc_z(&mut p, ZP_SFX_COUNT);
    a.jmp(&mut p, "apu_draw_oam");
    a.label("apu_ch3", p);
    a.cmp_i(&mut p, 3);
    a.bne(&mut p, "apu_ch4");
    a.jsr(&mut p, "sfx_hurt");
    a.jmp(&mut p, "apu_draw_oam");
    a.label("apu_ch4", p);
    // Full chord
    a.jsr(&mut p, "sfx_coin");
    a.lda_i(&mut p, 0x5E);
    a.sta_a(&mut p, 0x4000);
    a.lda_i(&mut p, 0x00);
    a.sta_a(&mut p, 0x4001);
    a.lda_i(&mut p, 0xD5);
    a.sta_a(&mut p, 0x4002);
    a.lda_i(&mut p, 0x20);
    a.sta_a(&mut p, 0x4003);
    a.lda_i(&mut p, 0xFF);
    a.sta_a(&mut p, 0x4008);
    a.lda_i(&mut p, 0x55);
    a.sta_a(&mut p, 0x400A);
    a.lda_i(&mut p, 0x21);
    a.sta_a(&mut p, 0x400B);

    a.label("apu_draw_oam", p);
    a.lda_z(&mut p, ZP_APU_CURSOR);
    a.asl_a(&mut p);
    a.asl_a(&mut p);
    a.asl_a(&mut p);
    a.asl_a(&mut p);
    a.clc(&mut p);
    a.adc_i(&mut p, 79); // Row 10 * 8 - 1 = 79
    a.sta_a(&mut p, 0x0200);
    a.lda_i(&mut p, SPR_CURSOR);
    a.sta_a(&mut p, 0x0201);
    a.lda_i(&mut p, 0x02);
    a.sta_a(&mut p, 0x0202);
    a.lda_i(&mut p, 44);
    a.sta_a(&mut p, 0x0203);
    a.rts(&mut p);

    // -----------------------------------------------------------------
    // MODE 5: CONTROLLER + SRAM LAB
    // -----------------------------------------------------------------
    a.label("enter_input_sram_lab", p);
    a.jsr(&mut p, "ppu_off");
    a.lda_i(&mut p, MODE_INPUT_SRAM_LAB);
    a.sta_z(&mut p, ZP_MODE);
    a.lda_i(&mut p, 0);
    a.sta_z(&mut p, ZP_ROOM_SUBSTATE);
    a.jsr(&mut p, "clear_oam_shadow");

    a.lda_lo(&mut p, "pal_title");
    a.sta_z(&mut p, ZP_PTR_LO);
    a.lda_hi(&mut p, "pal_title");
    a.sta_z(&mut p, ZP_PTR_HI);
    a.jsr(&mut p, "load_palette");

    a.lda_i(&mut p, TILE_SKY);
    a.jsr(&mut p, "clear_nametables");

    a.set_ppu_addr(&mut p, 0x2064);
    a.draw_str_lbl(&mut p, "str_in_hdr");
    a.set_ppu_addr(&mut p, 0x2144);
    a.draw_str_lbl(&mut p, "str_in_btns");
    a.set_ppu_addr(&mut p, 0x2204);
    a.draw_str_lbl(&mut p, "str_hi_prefix");
    a.set_ppu_addr(&mut p, 0x2244);
    a.draw_str_lbl(&mut p, "str_boots_line");
    a.lda_a(&mut p, SRAM_BOOTS);
    a.jsr(&mut p, "draw_dec3");
    a.set_ppu_addr(&mut p, 0x2342);
    a.draw_str_lbl(&mut p, "str_in_hint");

    a.jsr(&mut p, "ppu_on");
    a.rts(&mut p);

    a.label("update_input_sram_lab", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_SELECT);
    a.beq(&mut p, "in_chk_a");
    a.jsr(&mut p, "sfx_blip");
    a.jmp(&mut p, "enter_title");

    // Pressing Start increments SRAM HI score & writes checksum (allows SRAM persistence test!)
    a.label("in_chk_a", p);
    a.lda_z(&mut p, ZP_P1_PRESSED);
    a.and_i(&mut p, BTN_A | BTN_START);
    a.beq(&mut p, "in_draw_oam");
    a.inc_a(&mut p, SRAM_HI_LO);
    a.lda_a(&mut p, SRAM_HI_LO);
    a.sta_z(&mut p, ZP_HIGH_SCORE_LO);
    a.eor_a(&mut p, SRAM_HI_HI);
    a.eor_i(&mut p, 0x5A);
    a.sta_a(&mut p, SRAM_CSUM);
    a.inc_z(&mut p, ZP_ROOM_SUBSTATE);
    a.jsr(&mut p, "sfx_coin");

    // Render 8 button indicator sprites at row 12 (Y=95) + 3 live high-score digit sprites at Y=127
    a.label("in_draw_oam", p);
    a.jsr(&mut p, "clear_oam_shadow");
    a.ldx_i(&mut p, 0);
    a.ldy_i(&mut p, 0);
    a.label("in_btn_loop", p);
    a.lda_z(&mut p, ZP_P1_BUTTONS);
    a.and_ax_lbl(&mut p, "bit_masks_msb");
    a.beq(&mut p, "in_btn_off");
    a.lda_i(&mut p, 95);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_i(&mut p, SPR_BTN_HL);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_i(&mut p, 0x02);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_ax_lbl(&mut p, "btn_oam_x");
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.label("in_btn_off", p);
    a.inx(&mut p);
    a.cpx_i(&mut p, 8);
    a.bne(&mut p, "in_btn_loop");

    // Live SRAM HI digits via OAM at Y=127, X=104..120 (right after "SRAM HI: ")
    a.sty_z(&mut p, ZP_OAM_IDX);
    a.lda_z(&mut p, ZP_HIGH_SCORE_LO);
    a.jsr(&mut p, "byte_to_dec");
    a.ldy_z(&mut p, ZP_OAM_IDX);
    a.lda_i(&mut p, 127);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_z(&mut p, ZP_DIGITS_HUNDREDS);
    a.clc(&mut p);
    a.adc_i(&mut p, SPR_DIGIT_BASE);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_i(&mut p, 0x02);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_i(&mut p, 104);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);

    a.lda_i(&mut p, 127);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_z(&mut p, ZP_DIGITS_TENS);
    a.clc(&mut p);
    a.adc_i(&mut p, SPR_DIGIT_BASE);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_i(&mut p, 0x02);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_i(&mut p, 112);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);

    a.lda_i(&mut p, 127);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_z(&mut p, ZP_DIGITS_ONES);
    a.clc(&mut p);
    a.adc_i(&mut p, SPR_DIGIT_BASE);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_i(&mut p, 0x02);
    a.sta_ay(&mut p, 0x0200);
    a.iny(&mut p);
    a.lda_i(&mut p, 120);
    a.sta_ay(&mut p, 0x0200);
    a.rts(&mut p);

    // -----------------------------------------------------------------
    // Read-Only Tables & Strings
    // -----------------------------------------------------------------
    a.label("pal_title", p);
    a.data(
        &mut p,
        &[
            // BG Palettes 0..3
            0x0F, 0x01, 0x21, 0x30, // P0: deep black, navy, cyan, crisp white
            0x0F, 0x07, 0x27, 0x37, // P1: black, brown, gold, cream
            0x0F, 0x1A, 0x2A, 0x30, // P2: black, green, mint, white
            0x0F, 0x06, 0x16, 0x36, // P3: black, burgundy, coral, rose
            // Sprite Palettes 0..3
            0x0F, 0x02, 0x21, 0x30, // S0: Hero cyan/white
            0x0F, 0x06, 0x16, 0x30, // S1: Red/Heart
            0x0F, 0x17, 0x27, 0x37, // S2: Gold Cursor/Coin
            0x0F, 0x0A, 0x1A, 0x30, // S3: Green Drone
        ],
    );

    a.label("pal_gameplay", p);
    a.data(
        &mut p,
        &[
            // BG Palettes 0..3
            0x21, 0x11, 0x2C, 0x30, // P0: Cobalt Sky, Blue Accent, Aqua, White Cloud
            0x21, 0x07, 0x17, 0x27, // P1: Brick Ground
            0x21, 0x0A, 0x1A, 0x2A, // P2: Green Platforms & Goal
            0x21, 0x0F, 0x27, 0x30, // P3: HUD Contrast
            // Sprite Palettes 0..3
            0x21, 0x0F, 0x12, 0x30, // S0: Hero
            0x21, 0x0F, 0x16, 0x36, // S1: Heart Red
            0x21, 0x07, 0x27, 0x37, // S2: Gold Coin
            0x21, 0x0F, 0x24, 0x34, // S3: Magenta Patrol Enemy
        ],
    );

    // 4 Platforms: [x0_lo, x0_hi, x1_lo, x1_hi, hero_y]
    // Hero stands with feet on platform row when hero_y == plat_top - 8
    a.label("plat_x0_lo", p);
    a.data(&mut p, &[90, 202, 42, 146]); // 90, 202, 298 (42+256), 402 (146+256)
    a.label("plat_x0_hi", p);
    a.data(&mut p, &[0, 0, 1, 1]);
    a.label("plat_x1_lo", p);
    a.data(&mut p, &[160, 16, 128, 216]); // 160, 272 (16+256), 384 (128+256), 472 (216+256)
    a.label("plat_x1_hi", p);
    a.data(&mut p, &[0, 1, 1, 1]);
    a.label("plat_hero_y", p);
    a.data(&mut p, &[136, 120, 136, 112]); // rows 18 (144-8), 16 (128-8), 18 (144-8), 15 (120-8)

    // 8 Coins across the stage (Coin 0 right in starting walking path!)
    a.label("coin_x_lo", p);
    a.data(&mut p, &[88, 128, 224, 248, 64, 96, 176, 196]); // 88, 128, 224, 248, 320, 352, 432, 452
    a.label("coin_x_hi", p);
    a.data(&mut p, &[0, 0, 0, 0, 1, 1, 1, 1]);
    a.label("coin_y", p);
    a.data(&mut p, &[174, 134, 118, 118, 134, 134, 110, 110]);

    a.label("bit_masks", p);
    a.data(&mut p, &[0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80]);

    a.label("bit_masks_msb", p);
    a.data(&mut p, &[0x80, 0x40, 0x20, 0x10, 0x08, 0x04, 0x02, 0x01]);

    a.label("btn_oam_x", p);
    a.data(&mut p, &[32, 56, 80, 112, 144, 168, 192, 216]);

    a.label("attr_quad_vals", p);
    a.data(&mut p, &[0x00, 0x55, 0xAA, 0xFF]);

    a.label("music_tri_lo", p);
    a.data(&mut p, &[0x55, 0x3F, 0x1F, 0x3F, 0xFD, 0x3F, 0x1F, 0xAA]);
    a.label("music_tri_hi", p);
    a.data(&mut p, &[0x11, 0x11, 0x11, 0x11, 0x10, 0x11, 0x11, 0x11]);

    // Strings
    a.label("str_title_banner", p);
    a.ascii(&mut p, "OXIDE RUNNER");
    a.label("str_title_sub", p);
    a.ascii(&mut p, "SYNTHETIC NES TEST CART");
    a.label("str_hi_prefix", p);
    a.ascii(&mut p, "SRAM HI: ");
    a.label("str_boot_prefix", p);
    a.ascii(&mut p, "  BOOTS: ");
    a.label("str_menu_0", p);
    a.ascii(&mut p, "PLAY STAGE");
    a.label("str_menu_1", p);
    a.ascii(&mut p, "PPU SCROLL + PALETTE");
    a.label("str_menu_2", p);
    a.ascii(&mut p, "64-SPRITE OAM STRESS");
    a.label("str_menu_3", p);
    a.ascii(&mut p, "APU SOUND LAB");
    a.label("str_menu_4", p);
    a.ascii(&mut p, "INPUT + SRAM LAB");
    a.label("str_title_hint", p);
    a.ascii(&mut p, "UP/DN:MOVE  A/START:GO");
    a.label("str_stage_hud", p);
    a.ascii(&mut p, "LIFE     COIN       SCORE");
    a.label("str_ppu_hdr", p);
    a.ascii(&mut p, "PPU SCROLL + PALETTE [NT0]");
    a.label("str_ppu_nt1", p);
    a.ascii(&mut p, "NAMETABLE 1 [$2400] SEAM");
    a.label("str_room_back", p);
    a.ascii(&mut p, "L/R:SCROLL A:AUTO SEL:BACK");
    a.label("str_spr_hdr", p);
    a.ascii(&mut p, "64-SPRITE OAM STRESS [8X8]");
    a.label("str_spr_hint", p);
    a.ascii(&mut p, "A:FLIP ALL 64  SEL:BACK");
    a.label("str_apu_hdr", p);
    a.ascii(&mut p, "APU 4-CHANNEL SOUND LAB");
    a.label("str_apu_0", p);
    a.ascii(&mut p, "PULSE 1  [25% SWEEP]");
    a.label("str_apu_1", p);
    a.ascii(&mut p, "PULSE 2  [50% CHIME]");
    a.label("str_apu_2", p);
    a.ascii(&mut p, "TRIANGLE [BASS NOTE]");
    a.label("str_apu_3", p);
    a.ascii(&mut p, "NOISE    [PERCUSSION]");
    a.label("str_apu_4", p);
    a.ascii(&mut p, "FULL CHORD MIX");
    a.label("str_apu_hint", p);
    a.ascii(&mut p, "UP/DN:SEL A:PLAY SEL:BACK");
    a.label("str_in_hdr", p);
    a.ascii(&mut p, "CONTROLLER + BATTERY SRAM");
    a.label("str_in_btns", p);
    a.ascii(&mut p, "A  B  SEL STA UP DN LT RT");
    a.label("str_boots_line", p);
    a.ascii(&mut p, "BOOTS: ");
    a.label("str_in_hint", p);
    a.ascii(&mut p, "HOLD BUTTONS  A:+HI SEL:BK");

    a.set_vectors("nmi_handler", "reset", "irq_handler");
    let prg = a.resolve();
    let chr = build_chr_rom();

    // Assemble iNES 1.0 cartridge: Mapper 0 (32K PRG + 8K CHR), Vertical mirroring + Battery SRAM
    let mut rom = Vec::with_capacity(16 + PRG_SIZE + CHR_SIZE);
    rom.extend_from_slice(&[
        0x4E, 0x45, 0x53, 0x1A, // "NES\x1A"
        2,    // 2 * 16KB PRG = 32KB
        1,    // 1 * 8KB CHR = 8KB
        0x03, // Flags 6: Mapper 0 low=0, Vertical mirroring (bit 0=1), Battery SRAM (bit 1=1)
        0x00, // Flags 7: Mapper 0 high=0
        0, 0, 0, 0, 0, 0, 0, 0,
    ]);
    rom.extend_from_slice(&prg);
    rom.extend_from_slice(&chr);
    rom
}

// Local helper extension methods for cleaner assembly generation
impl Asm6502 {
    fn dey_imm_loop(&mut self, p: &mut usize, lbl: &str) {
        self.b(p, 0x88); // DEY
        self.bne(p, lbl);
    }

    fn set_ppu_addr(&mut self, p: &mut usize, addr: u16) {
        self.bit_a(p, 0x2002);
        self.lda_i(p, (addr >> 8) as u8);
        self.sta_a(p, 0x2006);
        self.lda_i(p, (addr & 0xFF) as u8);
        self.sta_a(p, 0x2006);
    }

    fn draw_str_lbl(&mut self, p: &mut usize, str_lbl: &str) {
        self.lda_lo(p, str_lbl);
        self.sta_z(p, ZP_PTR_LO);
        self.lda_hi(p, str_lbl);
        self.sta_z(p, ZP_PTR_HI);
        self.jsr(p, "draw_str");
    }

    fn set_oam_slot(&mut self, p: &mut usize, slot: u8, y: u8, tile: u8, attr: u8, x: u8) {
        let base = 0x0200u16 + (slot as u16) * 4;
        self.lda_i(p, y);
        self.sta_a(p, base);
        self.lda_i(p, tile);
        self.sta_a(p, base + 1);
        self.lda_i(p, attr);
        self.sta_a(p, base + 2);
        self.lda_i(p, x);
        self.sta_a(p, base + 3);
    }

    fn draw_platform(&mut self, p: &mut usize, ppu_addr: u16, len: u8) {
        self.set_ppu_addr(p, ppu_addr);
        self.ldx_i(p, len);
        self.lda_i(p, TILE_PLATFORM);
        let lbl = format!("plat_fill_{ppu_addr:04x}");
        self.label(&lbl, *p);
        self.sta_a(p, 0x2007);
        self.dex(p);
        self.bne(p, &lbl);
    }

    fn draw_cloud(&mut self, p: &mut usize, ppu_addr: u16) {
        self.set_ppu_addr(p, ppu_addr);
        self.lda_i(p, TILE_CLOUD);
        self.sta_a(p, 0x2007);
        self.sta_a(p, 0x2007);
        self.sta_a(p, 0x2007);
    }

    fn draw_test_bars(&mut self, p: &mut usize, nt_base: u16, t0: u8, t1: u8, t2: u8) {
        for (band_idx, tile) in [t0, t1, t2, t0].iter().enumerate() {
            let addr = nt_base + ((band_idx as u16) * 3) * 32;
            self.set_ppu_addr(p, addr);
            self.ldx_i(p, 64); // 2 full rows
            self.lda_i(p, *tile);
            let lbl = format!("tbar_{nt_base:04x}_{band_idx}");
            self.label(&lbl, *p);
            self.sta_a(p, 0x2007);
            self.dex(p);
            self.bne(p, &lbl);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::Bus;
    use crate::cartridge::Cartridge;
    use crate::cpu::Cpu;

    #[test]
    fn test_game_rom_has_valid_ines_header_and_boots_to_title() {
        let rom = build_test_game_rom();
        assert_eq!(rom.len(), 16 + PRG_SIZE + CHR_SIZE);
        assert_eq!(&rom[0..4], b"NES\x1A");
        let cart = Cartridge::new(&rom).expect("valid iNES test cartridge");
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
