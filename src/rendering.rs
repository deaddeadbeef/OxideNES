// Rendering pipeline: CRT filter, glass effects, and supporting helpers.
// Extracted from main.rs for modularity and benchmarking.

use serde::{Deserialize, Serialize};

// ── Screen geometry constants ────────────────────────────────────────────────
pub const SCREEN_W: usize = 900;
pub const SCREEN_H: usize = 675;
pub const SCREEN_X: usize = 96;
pub const SCREEN_Y: usize = 64;
/// Number of rows per processing chunk.
const PAR_ROWS: usize = 16;

// ── CRT mask mode ────────────────────────────────────────────────────────────
#[derive(Serialize, Deserialize, Clone, PartialEq, Default)]
pub enum CrtMaskMode {
    Off,
    ShadowMask,
    ApertureGrille,
    #[default]
    SlotMask,
}

fn default_glow_intensity() -> u8 {
    45
}

// ── CRT configuration ────────────────────────────────────────────────────────
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct CrtConfig {
    pub scanline_intensity: u8,
    pub phosphor_warmth: u8,
    pub vignette_strength: u8,
    pub blur_amount: u8,
    pub curvature_strength: u8,
    pub mask_mode: CrtMaskMode,
    pub mask_intensity: u8,
    pub brightness: i8,
    pub contrast: i8,
    #[serde(default = "default_glow_intensity")]
    pub glow_intensity: u8,
}

impl Default for CrtConfig {
    fn default() -> Self {
        Self {
            scanline_intensity: 40,
            phosphor_warmth: 30,
            vignette_strength: 20,
            blur_amount: 0,
            curvature_strength: 28,
            mask_mode: CrtMaskMode::SlotMask,
            mask_intensity: 50,
            brightness: 0,
            contrast: 0,
            glow_intensity: default_glow_intensity(),
        }
    }
}

// ── Performance overlay ──────────────────────────────────────────────────────
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PerfOverlayLevel {
    Off,
    Basic,
    Detailed,
}

impl PerfOverlayLevel {
    pub fn next(self) -> Self {
        match self {
            PerfOverlayLevel::Off => PerfOverlayLevel::Basic,
            PerfOverlayLevel::Basic => PerfOverlayLevel::Detailed,
            PerfOverlayLevel::Detailed => PerfOverlayLevel::Off,
        }
    }
}

#[derive(Default, Clone, Debug)]
pub struct PerfSnapshot {
    pub crt_us: u32,
    pub bloom_us: u32,
    pub composite_us: u32,
    pub glass_us: u32,
}

pub fn should_reset_fps_on_transition(prev: PerfOverlayLevel, next: PerfOverlayLevel) -> bool {
    prev == PerfOverlayLevel::Off && next != PerfOverlayLevel::Off
}

pub fn should_prime_detail_sampling(prev: PerfOverlayLevel, next: PerfOverlayLevel) -> bool {
    prev != PerfOverlayLevel::Detailed && next == PerfOverlayLevel::Detailed
}

// ── Gamma table ──────────────────────────────────────────────────────────────

/// Integer square root for const context
const fn isqrt_const(n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    let mut x = n;
    let mut y = x.div_ceil(2);
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// CRT gamma lookup table — precomputed for γ2.2 (inverse gamma for display)
pub const GAMMA_TABLE: [u8; 256] = {
    let mut table = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        let sq = isqrt_const(i as u32 * 255);
        let lin = i as u32;
        let val = (sq * 230 + lin * 26) / 256;
        table[i] = if val > 255 { 255 } else { val as u8 };
        i += 1;
    }
    table
};

// ── Inline helpers ───────────────────────────────────────────────────────────

#[inline(always)]
pub fn blend_bilinear_rgb(
    p00: u32,
    p10: u32,
    p01: u32,
    p11: u32,
    frac_x: u32,
    frac_y: u32,
) -> (u32, u32, u32) {
    let inv_fx = 256 - frac_x;
    let inv_fy = 256 - frac_y;

    let rb00 = p00 & 0x00FF00FF;
    let rb10 = p10 & 0x00FF00FF;
    let rb01 = p01 & 0x00FF00FF;
    let rb11 = p11 & 0x00FF00FF;

    let rb_top = ((rb00 * inv_fx + rb10 * frac_x) >> 8) & 0x00FF00FF;
    let rb_bot = ((rb01 * inv_fx + rb11 * frac_x) >> 8) & 0x00FF00FF;
    let rb = ((rb_top * inv_fy + rb_bot * frac_y) >> 8) & 0x00FF00FF;

    let g00 = (p00 >> 8) & 0xFF;
    let g10 = (p10 >> 8) & 0xFF;
    let g01 = (p01 >> 8) & 0xFF;
    let g11 = (p11 >> 8) & 0xFF;
    let g_top = g00 * inv_fx + g10 * frac_x;
    let g_bot = g01 * inv_fx + g11 * frac_x;
    let g = ((g_top * inv_fy + g_bot * frac_y) >> 16) & 0xFF;

    ((rb >> 16) & 0xFF, g, rb & 0xFF)
}

#[inline(always)]
pub fn apply_blur_3tap(
    r: u32,
    g: u32,
    b: u32,
    left: u32,
    right: u32,
    blur_center: u32,
    blur_side: u32,
) -> (u32, u32, u32) {
    let r =
        (r * blur_center + ((left >> 16) & 0xFF) * blur_side + ((right >> 16) & 0xFF) * blur_side)
            >> 8;
    let g =
        (g * blur_center + ((left >> 8) & 0xFF) * blur_side + ((right >> 8) & 0xFF) * blur_side)
            >> 8;
    let b = (b * blur_center + (left & 0xFF) * blur_side + (right & 0xFF) * blur_side) >> 8;
    (r, g, b)
}

#[allow(dead_code)]
#[inline(always)]
pub fn apply_scanline_vignette(r: u32, g: u32, b: u32, scan_mul: u32, vig: u32) -> (u32, u32, u32) {
    let combined = (scan_mul * vig) >> 8;
    (
        (r * combined) >> 8,
        (g * combined) >> 8,
        (b * combined) >> 8,
    )
}

#[inline(always)]
pub fn apply_mask(r: u32, g: u32, b: u32, mr: u16, mg: u16, mb: u16) -> (u32, u32, u32) {
    (
        (r * mr as u32) >> 8,
        (g * mg as u32) >> 8,
        (b * mb as u32) >> 8,
    )
}

#[inline(always)]
pub fn pack_rgb(r: u32, g: u32, b: u32) -> u32 {
    (r.min(255) << 16) | (g.min(255) << 8) | b.min(255)
}

#[inline(always)]
pub fn pack_rgb_unchecked(r: u32, g: u32, b: u32) -> u32 {
    (r << 16) | (g << 8) | b
}

#[inline(always)]
pub fn sq_dist(x1: usize, y1: usize, x2: usize, y2: usize) -> usize {
    let dx = x1.abs_diff(x2);
    let dy = y1.abs_diff(y2);
    dx * dx + dy * dy
}

#[inline]
fn build_gamma_lut(brightness: i32, contrast: i32) -> [u8; 256] {
    if brightness == 0 && contrast == 0 {
        return GAMMA_TABLE;
    }

    let mut lut = [0u8; 256];
    let con_scale = 256 + (contrast * 256 / 50);
    for i in 0..256 {
        let gamma_val = GAMMA_TABLE[i] as i32;
        let val = (((gamma_val - 128) * con_scale) >> 8) + 128 + brightness * 255 / 50;
        lut[i] = val.clamp(0, 255) as u8;
    }
    lut
}

#[inline]
fn build_phosphor_lut(phosphor_warmth: u32) -> [(u32, u32, u32); 256] {
    let pr_mul = 256 + (phosphor_warmth * 24 / 100);
    let pg_mul = 256 - (phosphor_warmth * 8 / 100);
    let pb_mul = 256 - (phosphor_warmth * 36 / 100);

    let mut lut = [(256u32, 256u32, 256u32); 256];
    if phosphor_warmth > 0 {
        let pr_delta = pr_mul as i32 - 256;
        let pg_delta = pg_mul as i32 - 256;
        let pb_delta = pb_mul as i32 - 256;
        for br in 0..256u32 {
            let bri = br as i32;
            lut[br as usize] = (
                (256 + ((pr_delta * bri) >> 8)) as u32,
                (256 + ((pg_delta * bri) >> 8)) as u32,
                (256 + ((pb_delta * bri) >> 8)) as u32,
            );
        }
    }
    lut
}

#[inline]
fn pack_phosphor_lut(phosphor_lut: &[(u32, u32, u32); 256]) -> [u64; 256] {
    let mut packed = [0u64; 256];
    for i in 0..256 {
        let (pr, pg, pb) = phosphor_lut[i];
        packed[i] = ((pr as u64) << 40) | ((pg as u64) << 20) | (pb as u64);
    }
    packed
}

#[inline(always)]
fn apply_packed_phosphor_sv(r: u32, g: u32, b: u32, packed_p: u64, sv: u32) -> (u32, u32, u32) {
    let psv = packed_p * (sv as u64);
    let mr_sv = ((psv >> 48) & 0xFFF) as u32;
    let mg_sv = ((psv >> 28) & 0xFFF) as u32;
    let mb_sv = ((psv >> 8) & 0xFFF) as u32;
    ((r * mr_sv) >> 8, (g * mg_sv) >> 8, (b * mb_sv) >> 8)
}

#[inline]
fn build_phosphor_lut_packed(phosphor_warmth: u32) -> [u64; 256] {
    pack_phosphor_lut(&build_phosphor_lut(phosphor_warmth))
}

/// Repeating row period across all CRT phosphor mask patterns (LCM of 1, 4, 6).
pub const MASK_TILE_ROWS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackedCrtCoord {
    pub src_offset: u16,
    pub frac_x: u8,
    pub frac_y: u8,
}

impl PackedCrtCoord {
    pub const INVALID: Self = Self {
        src_offset: u16::MAX,
        frac_x: 0,
        frac_y: 0,
    };
}

#[derive(Clone)]
pub struct PackedDistortionTable {
    pub coords: Vec<PackedCrtCoord>,
    pub row_spans: Vec<(u16, u16)>,
    pub has_interior_gaps: bool,
    pub is_flat: bool,
}

impl PackedDistortionTable {
    pub fn from_distortion_table(distortion_table: &[(u32, u32)]) -> Self {
        let total = SCREEN_W * SCREEN_H;
        if distortion_table.len() < total {
            return Self {
                coords: vec![PackedCrtCoord::INVALID; total],
                row_spans: vec![(0, 0); SCREEN_H],
                has_interior_gaps: false,
                is_flat: false,
            };
        }

        let mut coords = Vec::with_capacity(total);
        let mut row_spans = Vec::with_capacity(SCREEN_H);
        let mut has_interior_gaps = false;
        let mut looks_flat_exact = true;

        let first_row = &distortion_table[..SCREEN_W];
        for dst_y in 0..SCREEN_H {
            let row = &distortion_table[dst_y * SCREEN_W..(dst_y + 1) * SCREEN_W];
            let expected_y = row[0].1;
            let mut first_valid = usize::MAX;
            let mut last_valid = 0usize;

            for (dst_x, &(src_xf, src_yf)) in row.iter().enumerate() {
                if src_xf == 0xFFFFFFFF {
                    looks_flat_exact = false;
                    coords.push(PackedCrtCoord::INVALID);
                } else {
                    if looks_flat_exact && (src_xf != first_row[dst_x].0 || src_yf != expected_y) {
                        looks_flat_exact = false;
                    }
                    if first_valid == usize::MAX {
                        first_valid = dst_x;
                    }
                    last_valid = dst_x;
                    let src_x0 = (src_xf >> 8).min(255) as usize;
                    let src_y0 = (src_yf >> 8).min(239) as usize;
                    let frac_x = if src_x0 >= 255 {
                        0
                    } else {
                        (src_xf & 0xFF) as u8
                    };
                    let frac_y = if src_y0 >= 239 {
                        0
                    } else {
                        (src_yf & 0xFF) as u8
                    };
                    coords.push(PackedCrtCoord {
                        src_offset: (src_y0 * 256 + src_x0) as u16,
                        frac_x,
                        frac_y,
                    });
                }
            }

            if first_valid == usize::MAX {
                row_spans.push((0, 0));
            } else {
                for &(src_xf, _) in &row[first_valid..=last_valid] {
                    if src_xf == 0xFFFFFFFF {
                        has_interior_gaps = true;
                        break;
                    }
                }
                row_spans.push((first_valid as u16, (last_valid + 1) as u16));
            }
        }

        Self {
            coords,
            row_spans,
            has_interior_gaps,
            is_flat: !has_interior_gaps && looks_flat_exact,
        }
    }
}

/// Copies a 256x240 framebuffer into a 256x241+1 padded buffer so bilinear CRT taps
/// never need per-pixel Y/X boundary clamps.
#[inline]
pub fn fill_padded_crt_input(input: &[u32], padded: &mut Vec<u32>) {
    const BASE_LEN: usize = 256 * 240;
    const PADDED_LEN: usize = 256 * 241 + 1;
    if padded.len() != PADDED_LEN {
        padded.resize(PADDED_LEN, 0);
    }
    let copy_len = input.len().min(BASE_LEN);
    padded[..copy_len].copy_from_slice(&input[..copy_len]);
    if copy_len == BASE_LEN {
        let last_row = &input[256 * 239..BASE_LEN];
        padded[BASE_LEN..BASE_LEN + 256].copy_from_slice(last_row);
        padded[BASE_LEN + 256] = last_row[255];
    }
}

#[inline]
fn distortion_table_looks_flat(distortion_table: &[(u32, u32)]) -> bool {
    if distortion_table.len() < SCREEN_W * SCREEN_H {
        return false;
    }

    let top_left = unsafe { *distortion_table.get_unchecked(0) };
    if top_left.0 == 0xFFFFFFFF {
        return false;
    }

    let top_mid = unsafe { *distortion_table.get_unchecked(SCREEN_W / 2) };
    let mid_left = unsafe { *distortion_table.get_unchecked((SCREEN_H / 2) * SCREEN_W) };
    let bottom_left = unsafe { *distortion_table.get_unchecked((SCREEN_H - 1) * SCREEN_W) };
    let bottom_mid =
        unsafe { *distortion_table.get_unchecked((SCREEN_H - 1) * SCREEN_W + SCREEN_W / 2) };

    top_mid.1 == top_left.1 && mid_left.0 == top_left.0 && bottom_mid.1 == bottom_left.1
}

#[inline(always)]
fn scale_flat_source_row(
    input: &[u32],
    x_map: &[(u32, u32)],
    src_y: usize,
    row_rb: &mut [u32; SCREEN_W],
    row_g: &mut [u32; SCREEN_W],
) {
    let base_offset = src_y * 256;

    for dst_x in 0..SCREEN_W {
        let src_xf = unsafe { x_map.get_unchecked(dst_x).0 };
        let src_x0 = (src_xf >> 8) as usize;
        let src_x1 = if src_x0 < 255 { src_x0 + 1 } else { 255 };
        let frac_x = if src_x0 >= 255 { 0 } else { src_xf & 0xFF };

        let p0 = unsafe { *input.get_unchecked(base_offset + src_x0) };
        if frac_x == 0 {
            unsafe {
                *row_rb.get_unchecked_mut(dst_x) = p0 & 0x00FF00FF;
                *row_g.get_unchecked_mut(dst_x) = ((p0 >> 8) & 0xFF) << 8;
            }
        } else {
            let p1 = unsafe { *input.get_unchecked(base_offset + src_x1) };
            let inv_fx = 256 - frac_x;
            let rb = (((p0 & 0x00FF00FF) * inv_fx + (p1 & 0x00FF00FF) * frac_x) >> 8) & 0x00FF00FF;
            let g = ((p0 >> 8) & 0xFF) * inv_fx + ((p1 >> 8) & 0xFF) * frac_x;
            unsafe {
                *row_rb.get_unchecked_mut(dst_x) = rb;
                *row_g.get_unchecked_mut(dst_x) = g;
            }
        }
    }
}

#[inline(always)]
fn blend_flat_rows_rgb(
    top_rb: u32,
    bot_rb: u32,
    top_g: u32,
    bot_g: u32,
    frac_y: u32,
) -> (u32, u32, u32) {
    if frac_y == 0 {
        return ((top_rb >> 16) & 0xFF, (top_g >> 8) & 0xFF, top_rb & 0xFF);
    }

    let inv_fy = 256 - frac_y;
    let rb = ((top_rb * inv_fy + bot_rb * frac_y) >> 8) & 0x00FF00FF;
    let g = ((top_g * inv_fy + bot_g * frac_y) >> 16) & 0xFF;
    ((rb >> 16) & 0xFF, g, rb & 0xFF)
}

// ── Phosphor bloom ───────────────────────────────────────────────────────────

#[inline]
pub fn apply_phosphor_bloom(buffer: &mut [u32], width: usize, height: usize, bloom_strength: u32) {
    if bloom_strength == 0 || width == 0 || height == 0 {
        return;
    }

    let threshold: u32 = 180;
    let bleed = (bloom_strength * 16 / 100).min(15);
    if bleed == 0 {
        return;
    }

    for y in 0..height {
        let row_start = y * width;
        let row = &mut buffer[row_start..row_start + width];

        // A pixel can only trigger brightness > 180 (r + g + b >= 546) if at least
        // two channels have bit 0x80 set. Skip the entire row when none exist.
        let mut bright_mask = 0u32;
        for &px in row.iter() {
            let m = px & 0x0080_8080;
            bright_mask |= m & m.wrapping_sub(1);
        }
        if bright_mask == 0 {
            continue;
        }

        let mut carry_r: u32 = 0;
        let mut carry_g: u32 = 0;
        let mut carry_b: u32 = 0;

        for x in 0..width {
            let pixel = unsafe { *row.get_unchecked(x) };
            let carry_any = carry_r | carry_g | carry_b;
            if carry_any == 0 {
                let m = pixel & 0x0080_8080;
                if (m & m.wrapping_sub(1)) == 0 {
                    continue;
                }
            }

            let r = (pixel >> 16) & 0xFF;
            let g = (pixel >> 8) & 0xFF;
            let b = pixel & 0xFF;

            if carry_any != 0 {
                let nr = (r + carry_r).min(255);
                let ng = (g + carry_g).min(255);
                let nb = (b + carry_b).min(255);
                unsafe {
                    *row.get_unchecked_mut(x) = (nr << 16) | (ng << 8) | nb;
                }
                carry_r >>= 1;
                carry_g >>= 1;
                carry_b >>= 1;
            }

            let brightness = ((r + g + b) * 85) >> 8;
            if brightness > threshold {
                let excess = brightness - threshold;
                carry_r = (r * excess * bleed) >> 16;
                carry_g = (g * excess * bleed) >> 16;
                carry_b = (b * excess * bleed) >> 16;
            }
        }

        carry_r = 0;
        carry_g = 0;
        carry_b = 0;

        for x in (0..width).rev() {
            let pixel = unsafe { *row.get_unchecked(x) };
            let carry_any = carry_r | carry_g | carry_b;
            if carry_any == 0 {
                let m = pixel & 0x0080_8080;
                if (m & m.wrapping_sub(1)) == 0 {
                    continue;
                }
            }

            let r = (pixel >> 16) & 0xFF;
            let g = (pixel >> 8) & 0xFF;
            let b = pixel & 0xFF;

            if carry_any != 0 {
                let nr = (r + carry_r).min(255);
                let ng = (g + carry_g).min(255);
                let nb = (b + carry_b).min(255);
                unsafe {
                    *row.get_unchecked_mut(x) = (nr << 16) | (ng << 8) | nb;
                }
                carry_r >>= 2;
                carry_g >>= 2;
                carry_b >>= 2;
            }

            let brightness = ((r + g + b) * 85) >> 8;
            if brightness > threshold {
                let excess = brightness - threshold;
                carry_r = (r * excess * bleed) >> 16;
                carry_g = (g * excess * bleed) >> 16;
                carry_b = (b * excess * bleed) >> 16;
            }
        }
    }
}

// ── Scanline glow ────────────────────────────────────────────────────────────

#[inline]
pub fn apply_scanline_glow(buffer: &mut [u32], width: usize, height: usize, glow_strength: u32) {
    if glow_strength == 0 || height < 8 {
        return;
    }

    let blend = (glow_strength * 64 / 100).min(64);
    if blend == 0 {
        return;
    }

    let inv = 256 - blend;

    for y in (3..height).step_by(4) {
        let above = y - 1;
        let below = if y + 1 < height { y + 1 } else { y };

        let row = y * width;
        let above_row = above * width;
        let below_row = below * width;

        for x in 0..width {
            let idx = row + x;
            let pixel = unsafe { *buffer.get_unchecked(idx) };
            let r = (pixel >> 16) & 0xFF;
            let g = (pixel >> 8) & 0xFF;
            let b = pixel & 0xFF;

            let pa = unsafe { *buffer.get_unchecked(above_row + x) };
            let pb = unsafe { *buffer.get_unchecked(below_row + x) };

            let avg_r = (((pa >> 16) & 0xFF) + ((pb >> 16) & 0xFF)) >> 1;
            let avg_g = (((pa >> 8) & 0xFF) + ((pb >> 8) & 0xFF)) >> 1;
            let avg_b = ((pa & 0xFF) + (pb & 0xFF)) >> 1;

            let nr = (r * inv + avg_r * blend) >> 8;
            let ng = (g * inv + avg_g * blend) >> 8;
            let nb = (b * inv + avg_b * blend) >> 8;

            unsafe {
                *buffer.get_unchecked_mut(idx) = (nr << 16) | (ng << 8) | nb;
            }
        }
    }
}

// ── CRT filter dispatcher ────────────────────────────────────────────────────

#[allow(clippy::too_many_arguments)]
pub fn crt_filter(
    input: &[u32],
    output: &mut Vec<u32>,
    sv_table: &[u8],
    distortion_table: &[(u32, u32)],
    crt_cfg: &CrtConfig,
    mask_table: &[(u16, u16, u16)],
    brightness: i32,
    contrast: i32,
) {
    let blur_side = (25u32 * crt_cfg.blur_amount as u32) / 40;
    let blur_center = 256 - blur_side * 2;
    let use_blur = blur_side > 0;

    if !use_blur && distortion_table_looks_flat(distortion_table) {
        crt_filter_flat(
            input,
            output,
            sv_table,
            distortion_table,
            crt_cfg,
            mask_table,
            brightness,
            contrast,
        );
        return;
    }

    output.resize(SCREEN_W * SCREEN_H, 0);

    let gamma_lut = build_gamma_lut(brightness, contrast);
    let phosphor_lut = build_phosphor_lut(crt_cfg.phosphor_warmth as u32);
    let use_mask = crt_cfg.mask_mode != CrtMaskMode::Off;

    if use_mask && use_blur {
        crt_filter_full(
            input,
            output,
            sv_table,
            distortion_table,
            &phosphor_lut,
            blur_center,
            blur_side,
            mask_table,
            &gamma_lut,
        );
    } else if use_mask {
        crt_filter_masked(
            input,
            output,
            sv_table,
            distortion_table,
            &phosphor_lut,
            mask_table,
            &gamma_lut,
        );
    } else if use_blur {
        crt_filter_blurred(
            input,
            output,
            sv_table,
            distortion_table,
            &phosphor_lut,
            blur_center,
            blur_side,
            &gamma_lut,
        );
    } else {
        crt_filter_basic(
            input,
            output,
            sv_table,
            distortion_table,
            &phosphor_lut,
            &gamma_lut,
        );
    }
}

/// CRT filter fast path for the flat scaler table used when barrel distortion is off.
/// The flat table is separable: source X depends only on destination X, and source Y
/// depends only on destination Y. Keeping that invariant out of the inner loop avoids
/// one geometry-table load and the invalid-pixel branch per output pixel.
#[allow(clippy::too_many_arguments)]
pub fn crt_filter_flat(
    input: &[u32],
    output: &mut Vec<u32>,
    sv_table: &[u8],
    flat_distortion_table: &[(u32, u32)],
    crt_cfg: &CrtConfig,
    mask_table: &[(u16, u16, u16)],
    brightness: i32,
    contrast: i32,
) {
    let blur_side = (25u32 * crt_cfg.blur_amount as u32) / 40;
    if blur_side > 0 {
        crt_filter(
            input,
            output,
            sv_table,
            flat_distortion_table,
            crt_cfg,
            mask_table,
            brightness,
            contrast,
        );
        return;
    }

    output.resize(SCREEN_W * SCREEN_H, 0);

    let gamma_lut = build_gamma_lut(brightness, contrast);
    let phosphor_lut = build_phosphor_lut(crt_cfg.phosphor_warmth as u32);

    if crt_cfg.mask_mode != CrtMaskMode::Off {
        crt_filter_flat_masked(
            input,
            output,
            sv_table,
            flat_distortion_table,
            &phosphor_lut,
            mask_table,
            &gamma_lut,
        );
    } else {
        crt_filter_flat_basic(
            input,
            output,
            sv_table,
            flat_distortion_table,
            &phosphor_lut,
            &gamma_lut,
        );
    }
}

// ── Specialized CRT filter paths ─────────────────────────────────────────────

#[inline(always)]
#[allow(clippy::too_many_arguments, clippy::ptr_arg)]
pub fn crt_filter_flat_masked(
    input: &[u32],
    output: &mut Vec<u32>,
    sv_table: &[u8],
    flat_distortion_table: &[(u32, u32)],
    phosphor_lut: &[(u32, u32, u32); 256],
    mask_table: &[(u16, u16, u16)],
    gamma_lut: &[u8; 256],
) {
    debug_assert!(flat_distortion_table.len() >= SCREEN_W * SCREEN_H);
    let packed_phosphor = pack_phosphor_lut(phosphor_lut);
    let x_map = &flat_distortion_table[..SCREEN_W];
    let mut top_rb = [0u32; SCREEN_W];
    let mut bottom_rb = [0u32; SCREEN_W];
    let mut top_g = [0u32; SCREEN_W];
    let mut bottom_g = [0u32; SCREEN_W];
    let mut top_src = usize::MAX;
    let mut bottom_src = usize::MAX;

    for dst_y in 0..SCREEN_H {
        let dst_row = dst_y * SCREEN_W;
        let src_yf = unsafe { flat_distortion_table.get_unchecked(dst_row).1 };
        let src_y0 = (src_yf >> 8) as usize;
        let src_y1 = if src_y0 < 239 { src_y0 + 1 } else { 239 };
        let frac_y = if src_y0 >= 239 { 0 } else { src_yf & 0xFF };

        if top_src != src_y0 {
            if bottom_src == src_y0 {
                let old_top_src = top_src;
                std::mem::swap(&mut top_rb, &mut bottom_rb);
                std::mem::swap(&mut top_g, &mut bottom_g);
                top_src = src_y0;
                bottom_src = old_top_src;
            } else {
                scale_flat_source_row(input, x_map, src_y0, &mut top_rb, &mut top_g);
                top_src = src_y0;
            }
        }

        if bottom_src != src_y1 {
            scale_flat_source_row(input, x_map, src_y1, &mut bottom_rb, &mut bottom_g);
            bottom_src = src_y1;
        }

        let output_row = &mut output[dst_row..dst_row + SCREEN_W];
        for dst_x in 0..SCREEN_W {
            let table_idx = dst_row + dst_x;
            let (mut r, mut g, mut b) = blend_flat_rows_rgb(
                unsafe { *top_rb.get_unchecked(dst_x) },
                unsafe { *bottom_rb.get_unchecked(dst_x) },
                unsafe { *top_g.get_unchecked(dst_x) },
                unsafe { *bottom_g.get_unchecked(dst_x) },
                frac_y,
            );

            let brightness = ((r + g + b) * 85) >> 8;
            let packed_p = unsafe { *packed_phosphor.get_unchecked(brightness as usize) };
            let sv = unsafe { *sv_table.get_unchecked(table_idx) as u32 };
            (r, g, b) = apply_packed_phosphor_sv(r, g, b, packed_p, sv);

            let (mr, mg, mb) = unsafe { *mask_table.get_unchecked(table_idx) };
            (r, g, b) = apply_mask(r, g, b, mr, mg, mb);

            r = unsafe { *gamma_lut.get_unchecked(r.min(255) as usize) } as u32;
            g = unsafe { *gamma_lut.get_unchecked(g.min(255) as usize) } as u32;
            b = unsafe { *gamma_lut.get_unchecked(b.min(255) as usize) } as u32;
            unsafe {
                *output_row.get_unchecked_mut(dst_x) = pack_rgb_unchecked(r, g, b);
            }
        }
    }
}

#[inline(always)]
#[allow(clippy::too_many_arguments, clippy::ptr_arg)]
pub fn crt_filter_flat_basic(
    input: &[u32],
    output: &mut Vec<u32>,
    sv_table: &[u8],
    flat_distortion_table: &[(u32, u32)],
    phosphor_lut: &[(u32, u32, u32); 256],
    gamma_lut: &[u8; 256],
) {
    debug_assert!(flat_distortion_table.len() >= SCREEN_W * SCREEN_H);
    let packed_phosphor = pack_phosphor_lut(phosphor_lut);
    let x_map = &flat_distortion_table[..SCREEN_W];
    let mut top_rb = [0u32; SCREEN_W];
    let mut bottom_rb = [0u32; SCREEN_W];
    let mut top_g = [0u32; SCREEN_W];
    let mut bottom_g = [0u32; SCREEN_W];
    let mut top_src = usize::MAX;
    let mut bottom_src = usize::MAX;

    for dst_y in 0..SCREEN_H {
        let dst_row = dst_y * SCREEN_W;
        let src_yf = unsafe { flat_distortion_table.get_unchecked(dst_row).1 };
        let src_y0 = (src_yf >> 8) as usize;
        let src_y1 = if src_y0 < 239 { src_y0 + 1 } else { 239 };
        let frac_y = if src_y0 >= 239 { 0 } else { src_yf & 0xFF };

        if top_src != src_y0 {
            if bottom_src == src_y0 {
                let old_top_src = top_src;
                std::mem::swap(&mut top_rb, &mut bottom_rb);
                std::mem::swap(&mut top_g, &mut bottom_g);
                top_src = src_y0;
                bottom_src = old_top_src;
            } else {
                scale_flat_source_row(input, x_map, src_y0, &mut top_rb, &mut top_g);
                top_src = src_y0;
            }
        }

        if bottom_src != src_y1 {
            scale_flat_source_row(input, x_map, src_y1, &mut bottom_rb, &mut bottom_g);
            bottom_src = src_y1;
        }

        let output_row = &mut output[dst_row..dst_row + SCREEN_W];
        for dst_x in 0..SCREEN_W {
            let table_idx = dst_row + dst_x;
            let (mut r, mut g, mut b) = blend_flat_rows_rgb(
                unsafe { *top_rb.get_unchecked(dst_x) },
                unsafe { *bottom_rb.get_unchecked(dst_x) },
                unsafe { *top_g.get_unchecked(dst_x) },
                unsafe { *bottom_g.get_unchecked(dst_x) },
                frac_y,
            );

            let brightness = ((r + g + b) * 85) >> 8;
            let packed_p = unsafe { *packed_phosphor.get_unchecked(brightness as usize) };
            let sv = unsafe { *sv_table.get_unchecked(table_idx) as u32 };
            (r, g, b) = apply_packed_phosphor_sv(r, g, b, packed_p, sv);

            r = unsafe { *gamma_lut.get_unchecked(r.min(255) as usize) } as u32;
            g = unsafe { *gamma_lut.get_unchecked(g.min(255) as usize) } as u32;
            b = unsafe { *gamma_lut.get_unchecked(b.min(255) as usize) } as u32;
            unsafe {
                *output_row.get_unchecked_mut(dst_x) = pack_rgb_unchecked(r, g, b);
            }
        }
    }
}

#[inline(always)]
fn trim_row_invalid_margins(distortion_row: &[(u32, u32)], out_row: &mut [u32]) -> (usize, usize) {
    let mut x_start = 0usize;
    while x_start < SCREEN_W && unsafe { distortion_row.get_unchecked(x_start).0 } == 0xFFFFFFFF {
        x_start += 1;
    }
    if x_start > 0 {
        out_row[..x_start].fill(0);
    }
    if x_start == SCREEN_W {
        return (SCREEN_W, SCREEN_W);
    }
    let mut x_end = SCREEN_W;
    while x_end > x_start && unsafe { distortion_row.get_unchecked(x_end - 1).0 } == 0xFFFFFFFF {
        x_end -= 1;
    }
    if x_end < SCREEN_W {
        out_row[x_end..SCREEN_W].fill(0);
    }
    (x_start, x_end)
}

#[inline(always)]
#[allow(clippy::too_many_arguments, clippy::ptr_arg)]
pub fn crt_filter_full(
    input: &[u32],
    output: &mut Vec<u32>,
    sv_table: &[u8],
    distortion_table: &[(u32, u32)],
    phosphor_lut: &[(u32, u32, u32); 256],
    blur_center: u32,
    blur_side: u32,
    mask_table: &[(u16, u16, u16)],
    gamma_lut: &[u8; 256],
) {
    let packed_phosphor = pack_phosphor_lut(phosphor_lut);
    output
        .chunks_mut(SCREEN_W * PAR_ROWS)
        .enumerate()
        .for_each(|(chunk_idx, chunk_output)| {
            let base_y = chunk_idx * PAR_ROWS;
            let rows_in_chunk = chunk_output.len() / SCREEN_W;

            for local_y in 0..rows_in_chunk {
                let dst_y = base_y + local_y;
                let dst_row = dst_y * SCREEN_W;
                let out_row = local_y * SCREEN_W;
                let (x_start, x_end) = trim_row_invalid_margins(
                    &distortion_table[dst_row..dst_row + SCREEN_W],
                    &mut chunk_output[out_row..out_row + SCREEN_W],
                );

                for dst_x in x_start..x_end {
                    let table_idx = dst_row + dst_x;
                    let (src_xf, src_yf) = unsafe { *distortion_table.get_unchecked(table_idx) };

                    if src_xf == 0xFFFFFFFF {
                        unsafe {
                            *chunk_output.get_unchecked_mut(out_row + dst_x) = 0;
                        }
                        continue;
                    }

                    let src_x0 = (src_xf >> 8) as usize;
                    let src_y0 = (src_yf >> 8) as usize;
                    let src_x1 = (src_x0 + 1).min(255);
                    let src_y1 = (src_y0 + 1).min(239);
                    let frac_x = if src_x0 >= 255 { 0 } else { src_xf & 0xFF };
                    let frac_y = if src_y0 >= 239 { 0 } else { src_yf & 0xFF };

                    let base_offset = src_y0 * 256;
                    let y1_offset = src_y1 * 256;
                    let p00 = unsafe { *input.get_unchecked(base_offset + src_x0) };
                    let p10 = unsafe { *input.get_unchecked(base_offset + src_x1) };
                    let p01 = unsafe { *input.get_unchecked(y1_offset + src_x0) };
                    let p11 = unsafe { *input.get_unchecked(y1_offset + src_x1) };

                    let (mut r, mut g, mut b) =
                        blend_bilinear_rgb(p00, p10, p01, p11, frac_x, frac_y);

                    if src_x0 > 0 && src_x0 < 255 {
                        let left = unsafe { *input.get_unchecked(base_offset + src_x0 - 1) };
                        (r, g, b) = apply_blur_3tap(r, g, b, left, p10, blur_center, blur_side);
                    }

                    let brightness = ((r + g + b) * 85) >> 8;
                    let packed_p = unsafe { *packed_phosphor.get_unchecked(brightness as usize) };
                    let sv = unsafe { *sv_table.get_unchecked(table_idx) as u32 };
                    (r, g, b) = apply_packed_phosphor_sv(r, g, b, packed_p, sv);

                    let (mr, mg, mb) = unsafe { *mask_table.get_unchecked(table_idx) };
                    (r, g, b) = apply_mask(r, g, b, mr, mg, mb);

                    r = unsafe { *gamma_lut.get_unchecked(r.min(255) as usize) } as u32;
                    g = unsafe { *gamma_lut.get_unchecked(g.min(255) as usize) } as u32;
                    b = unsafe { *gamma_lut.get_unchecked(b.min(255) as usize) } as u32;
                    unsafe {
                        *chunk_output.get_unchecked_mut(out_row + dst_x) =
                            pack_rgb_unchecked(r, g, b);
                    }
                }
            }
        });
}

#[inline(always)]
#[allow(clippy::too_many_arguments, clippy::ptr_arg)]
pub fn crt_filter_masked(
    input: &[u32],
    output: &mut Vec<u32>,
    sv_table: &[u8],
    distortion_table: &[(u32, u32)],
    phosphor_lut: &[(u32, u32, u32); 256],
    mask_table: &[(u16, u16, u16)],
    gamma_lut: &[u8; 256],
) {
    let packed_phosphor = pack_phosphor_lut(phosphor_lut);
    output
        .chunks_mut(SCREEN_W * PAR_ROWS)
        .enumerate()
        .for_each(|(chunk_idx, chunk_output)| {
            let base_y = chunk_idx * PAR_ROWS;
            let rows_in_chunk = chunk_output.len() / SCREEN_W;

            for local_y in 0..rows_in_chunk {
                let dst_y = base_y + local_y;
                let dst_row = dst_y * SCREEN_W;
                let out_row = local_y * SCREEN_W;
                let (x_start, x_end) = trim_row_invalid_margins(
                    &distortion_table[dst_row..dst_row + SCREEN_W],
                    &mut chunk_output[out_row..out_row + SCREEN_W],
                );

                for dst_x in x_start..x_end {
                    let table_idx = dst_row + dst_x;
                    let (src_xf, src_yf) = unsafe { *distortion_table.get_unchecked(table_idx) };

                    if src_xf == 0xFFFFFFFF {
                        unsafe {
                            *chunk_output.get_unchecked_mut(out_row + dst_x) = 0;
                        }
                        continue;
                    }

                    let src_x0 = (src_xf >> 8) as usize;
                    let src_y0 = (src_yf >> 8) as usize;
                    let src_x1 = (src_x0 + 1).min(255);
                    let src_y1 = (src_y0 + 1).min(239);
                    let frac_x = if src_x0 >= 255 { 0 } else { src_xf & 0xFF };
                    let frac_y = if src_y0 >= 239 { 0 } else { src_yf & 0xFF };

                    let base_offset = src_y0 * 256;
                    let y1_offset = src_y1 * 256;
                    let p00 = unsafe { *input.get_unchecked(base_offset + src_x0) };
                    let p10 = unsafe { *input.get_unchecked(base_offset + src_x1) };
                    let p01 = unsafe { *input.get_unchecked(y1_offset + src_x0) };
                    let p11 = unsafe { *input.get_unchecked(y1_offset + src_x1) };

                    let (mut r, mut g, mut b) =
                        blend_bilinear_rgb(p00, p10, p01, p11, frac_x, frac_y);

                    let brightness = ((r + g + b) * 85) >> 8;
                    let packed_p = unsafe { *packed_phosphor.get_unchecked(brightness as usize) };
                    let sv = unsafe { *sv_table.get_unchecked(table_idx) as u32 };
                    (r, g, b) = apply_packed_phosphor_sv(r, g, b, packed_p, sv);

                    let (mr, mg, mb) = unsafe { *mask_table.get_unchecked(table_idx) };
                    (r, g, b) = apply_mask(r, g, b, mr, mg, mb);

                    r = unsafe { *gamma_lut.get_unchecked(r.min(255) as usize) } as u32;
                    g = unsafe { *gamma_lut.get_unchecked(g.min(255) as usize) } as u32;
                    b = unsafe { *gamma_lut.get_unchecked(b.min(255) as usize) } as u32;
                    unsafe {
                        *chunk_output.get_unchecked_mut(out_row + dst_x) =
                            pack_rgb_unchecked(r, g, b);
                    }
                }
            }
        });
}

#[inline(always)]
#[allow(clippy::too_many_arguments, clippy::ptr_arg)]
pub fn crt_filter_blurred(
    input: &[u32],
    output: &mut Vec<u32>,
    sv_table: &[u8],
    distortion_table: &[(u32, u32)],
    phosphor_lut: &[(u32, u32, u32); 256],
    blur_center: u32,
    blur_side: u32,
    gamma_lut: &[u8; 256],
) {
    let packed_phosphor = pack_phosphor_lut(phosphor_lut);
    output
        .chunks_mut(SCREEN_W * PAR_ROWS)
        .enumerate()
        .for_each(|(chunk_idx, chunk_output)| {
            let base_y = chunk_idx * PAR_ROWS;
            let rows_in_chunk = chunk_output.len() / SCREEN_W;

            for local_y in 0..rows_in_chunk {
                let dst_y = base_y + local_y;
                let dst_row = dst_y * SCREEN_W;
                let out_row = local_y * SCREEN_W;
                let (x_start, x_end) = trim_row_invalid_margins(
                    &distortion_table[dst_row..dst_row + SCREEN_W],
                    &mut chunk_output[out_row..out_row + SCREEN_W],
                );

                for dst_x in x_start..x_end {
                    let table_idx = dst_row + dst_x;
                    let (src_xf, src_yf) = unsafe { *distortion_table.get_unchecked(table_idx) };

                    if src_xf == 0xFFFFFFFF {
                        unsafe {
                            *chunk_output.get_unchecked_mut(out_row + dst_x) = 0;
                        }
                        continue;
                    }

                    let src_x0 = (src_xf >> 8) as usize;
                    let src_y0 = (src_yf >> 8) as usize;
                    let src_x1 = (src_x0 + 1).min(255);
                    let src_y1 = (src_y0 + 1).min(239);
                    let frac_x = if src_x0 >= 255 { 0 } else { src_xf & 0xFF };
                    let frac_y = if src_y0 >= 239 { 0 } else { src_yf & 0xFF };

                    let base_offset = src_y0 * 256;
                    let y1_offset = src_y1 * 256;
                    let p00 = unsafe { *input.get_unchecked(base_offset + src_x0) };
                    let p10 = unsafe { *input.get_unchecked(base_offset + src_x1) };
                    let p01 = unsafe { *input.get_unchecked(y1_offset + src_x0) };
                    let p11 = unsafe { *input.get_unchecked(y1_offset + src_x1) };

                    let (mut r, mut g, mut b) =
                        blend_bilinear_rgb(p00, p10, p01, p11, frac_x, frac_y);

                    if src_x0 > 0 && src_x0 < 255 {
                        let left = unsafe { *input.get_unchecked(base_offset + src_x0 - 1) };
                        (r, g, b) = apply_blur_3tap(r, g, b, left, p10, blur_center, blur_side);
                    }

                    let brightness = ((r + g + b) * 85) >> 8;
                    let packed_p = unsafe { *packed_phosphor.get_unchecked(brightness as usize) };
                    let sv = unsafe { *sv_table.get_unchecked(table_idx) as u32 };
                    (r, g, b) = apply_packed_phosphor_sv(r, g, b, packed_p, sv);

                    r = unsafe { *gamma_lut.get_unchecked(r.min(255) as usize) } as u32;
                    g = unsafe { *gamma_lut.get_unchecked(g.min(255) as usize) } as u32;
                    b = unsafe { *gamma_lut.get_unchecked(b.min(255) as usize) } as u32;
                    unsafe {
                        *chunk_output.get_unchecked_mut(out_row + dst_x) =
                            pack_rgb_unchecked(r, g, b);
                    }
                }
            }
        });
}

#[inline(always)]
#[allow(clippy::too_many_arguments, clippy::ptr_arg)]
pub fn crt_filter_basic(
    input: &[u32],
    output: &mut Vec<u32>,
    sv_table: &[u8],
    distortion_table: &[(u32, u32)],
    phosphor_lut: &[(u32, u32, u32); 256],
    gamma_lut: &[u8; 256],
) {
    let packed_phosphor = pack_phosphor_lut(phosphor_lut);
    output
        .chunks_mut(SCREEN_W * PAR_ROWS)
        .enumerate()
        .for_each(|(chunk_idx, chunk_output)| {
            let base_y = chunk_idx * PAR_ROWS;
            let rows_in_chunk = chunk_output.len() / SCREEN_W;

            for local_y in 0..rows_in_chunk {
                let dst_y = base_y + local_y;
                let dst_row = dst_y * SCREEN_W;
                let out_row = local_y * SCREEN_W;
                let (x_start, x_end) = trim_row_invalid_margins(
                    &distortion_table[dst_row..dst_row + SCREEN_W],
                    &mut chunk_output[out_row..out_row + SCREEN_W],
                );

                for dst_x in x_start..x_end {
                    let table_idx = dst_row + dst_x;
                    let (src_xf, src_yf) = unsafe { *distortion_table.get_unchecked(table_idx) };

                    if src_xf == 0xFFFFFFFF {
                        unsafe {
                            *chunk_output.get_unchecked_mut(out_row + dst_x) = 0;
                        }
                        continue;
                    }

                    let src_x0 = (src_xf >> 8) as usize;
                    let src_y0 = (src_yf >> 8) as usize;
                    let src_x1 = (src_x0 + 1).min(255);
                    let src_y1 = (src_y0 + 1).min(239);
                    let frac_x = if src_x0 >= 255 { 0 } else { src_xf & 0xFF };
                    let frac_y = if src_y0 >= 239 { 0 } else { src_yf & 0xFF };

                    let base_offset = src_y0 * 256;
                    let y1_offset = src_y1 * 256;
                    let p00 = unsafe { *input.get_unchecked(base_offset + src_x0) };
                    let p10 = unsafe { *input.get_unchecked(base_offset + src_x1) };
                    let p01 = unsafe { *input.get_unchecked(y1_offset + src_x0) };
                    let p11 = unsafe { *input.get_unchecked(y1_offset + src_x1) };

                    let (mut r, mut g, mut b) =
                        blend_bilinear_rgb(p00, p10, p01, p11, frac_x, frac_y);

                    let brightness = ((r + g + b) * 85) >> 8;
                    let packed_p = unsafe { *packed_phosphor.get_unchecked(brightness as usize) };
                    let sv = unsafe { *sv_table.get_unchecked(table_idx) as u32 };
                    (r, g, b) = apply_packed_phosphor_sv(r, g, b, packed_p, sv);

                    r = unsafe { *gamma_lut.get_unchecked(r.min(255) as usize) } as u32;
                    g = unsafe { *gamma_lut.get_unchecked(g.min(255) as usize) } as u32;
                    b = unsafe { *gamma_lut.get_unchecked(b.min(255) as usize) } as u32;
                    unsafe {
                        *chunk_output.get_unchecked_mut(out_row + dst_x) =
                            pack_rgb_unchecked(r, g, b);
                    }
                }
            }
        });
}

#[inline(always)]
fn scale_flat_source_row_packed(
    input: &[u32],
    x_coords: &[PackedCrtCoord],
    src_y: usize,
    row_rb: &mut [u32; SCREEN_W],
    row_g: &mut [u32; SCREEN_W],
) {
    let base_offset = src_y * 256;

    for dst_x in 0..SCREEN_W {
        let coord = unsafe { *x_coords.get_unchecked(dst_x) };
        let src_x0 = (coord.src_offset & 0xFF) as usize;
        let src_x1 = if src_x0 < 255 { src_x0 + 1 } else { 255 };
        let frac_x = coord.frac_x as u32;

        let p0 = unsafe { *input.get_unchecked(base_offset + src_x0) };
        if frac_x == 0 {
            unsafe {
                *row_rb.get_unchecked_mut(dst_x) = p0 & 0x00FF00FF;
                *row_g.get_unchecked_mut(dst_x) = ((p0 >> 8) & 0xFF) << 8;
            }
        } else {
            let p1 = unsafe { *input.get_unchecked(base_offset + src_x1) };
            let inv_fx = 256 - frac_x;
            let rb = (((p0 & 0x00FF00FF) * inv_fx + (p1 & 0x00FF00FF) * frac_x) >> 8) & 0x00FF00FF;
            let g = ((p0 >> 8) & 0xFF) * inv_fx + ((p1 >> 8) & 0xFF) * frac_x;
            unsafe {
                *row_rb.get_unchecked_mut(dst_x) = rb;
                *row_g.get_unchecked_mut(dst_x) = g;
            }
        }
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn crt_filter_packed_flat<const USE_MASK: bool>(
    input: &[u32],
    output: &mut [u32],
    sv_table: &[u8],
    packed_dt: &PackedDistortionTable,
    packed_phosphor: &[u64; 256],
    mask_tile: &[(u16, u16, u16)],
    gamma_lut: &[u8; 256],
) {
    let x_coords = &packed_dt.coords[..SCREEN_W];
    let full_mask = mask_tile.len() >= SCREEN_W * SCREEN_H;
    let mut top_rb = [0u32; SCREEN_W];
    let mut bottom_rb = [0u32; SCREEN_W];
    let mut top_g = [0u32; SCREEN_W];
    let mut bottom_g = [0u32; SCREEN_W];
    let mut top_src = usize::MAX;
    let mut bottom_src = usize::MAX;

    for dst_y in 0..SCREEN_H {
        let dst_row = dst_y * SCREEN_W;
        let row_coord = unsafe { *packed_dt.coords.get_unchecked(dst_row) };
        let src_y0 = (row_coord.src_offset >> 8) as usize;
        let src_y1 = if src_y0 < 239 { src_y0 + 1 } else { 239 };
        let frac_y = row_coord.frac_y as u32;

        if top_src != src_y0 {
            if bottom_src == src_y0 {
                let old_top_src = top_src;
                std::mem::swap(&mut top_rb, &mut bottom_rb);
                std::mem::swap(&mut top_g, &mut bottom_g);
                top_src = src_y0;
                bottom_src = old_top_src;
            } else {
                scale_flat_source_row_packed(input, x_coords, src_y0, &mut top_rb, &mut top_g);
                top_src = src_y0;
            }
        }

        if bottom_src != src_y1 {
            scale_flat_source_row_packed(input, x_coords, src_y1, &mut bottom_rb, &mut bottom_g);
            bottom_src = src_y1;
        }

        let mask_row_offset = if full_mask {
            dst_row
        } else {
            (dst_y % MASK_TILE_ROWS) * SCREEN_W
        };
        let output_row = &mut output[dst_row..dst_row + SCREEN_W];
        for dst_x in 0..SCREEN_W {
            let table_idx = dst_row + dst_x;
            let (mut r, mut g, mut b) = blend_flat_rows_rgb(
                unsafe { *top_rb.get_unchecked(dst_x) },
                unsafe { *bottom_rb.get_unchecked(dst_x) },
                unsafe { *top_g.get_unchecked(dst_x) },
                unsafe { *bottom_g.get_unchecked(dst_x) },
                frac_y,
            );

            let brightness = ((r + g + b) * 85) >> 8;
            let packed_p = unsafe { *packed_phosphor.get_unchecked(brightness as usize) };
            let sv = unsafe { *sv_table.get_unchecked(table_idx) as u32 };
            (r, g, b) = apply_packed_phosphor_sv(r, g, b, packed_p, sv);

            if USE_MASK {
                let (mr, mg, mb) = unsafe { *mask_tile.get_unchecked(mask_row_offset + dst_x) };
                (r, g, b) = apply_mask(r, g, b, mr, mg, mb);
            }

            r = unsafe { *gamma_lut.get_unchecked(r.min(255) as usize) } as u32;
            g = unsafe { *gamma_lut.get_unchecked(g.min(255) as usize) } as u32;
            b = unsafe { *gamma_lut.get_unchecked(b.min(255) as usize) } as u32;
            unsafe {
                *output_row.get_unchecked_mut(dst_x) = pack_rgb_unchecked(r, g, b);
            }
        }
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn crt_filter_packed_curved<const USE_MASK: bool, const USE_BLUR: bool>(
    padded_input: &[u32],
    output: &mut [u32],
    sv_table: &[u8],
    packed_dt: &PackedDistortionTable,
    packed_phosphor: &[u64; 256],
    blur_center: u32,
    blur_side: u32,
    mask_tile: &[(u16, u16, u16)],
    gamma_lut: &[u8; 256],
) {
    debug_assert!(padded_input.len() > 256 * 241);
    let has_interior_gaps = packed_dt.has_interior_gaps;
    let full_mask = mask_tile.len() >= SCREEN_W * SCREEN_H;

    output
        .chunks_mut(SCREEN_W * PAR_ROWS)
        .enumerate()
        .for_each(|(chunk_idx, chunk_output)| {
            let base_y = chunk_idx * PAR_ROWS;
            let rows_in_chunk = chunk_output.len() / SCREEN_W;

            for local_y in 0..rows_in_chunk {
                let dst_y = base_y + local_y;
                let dst_row = dst_y * SCREEN_W;
                let out_row = local_y * SCREEN_W;
                let (span_start, span_end) = unsafe { *packed_dt.row_spans.get_unchecked(dst_y) };
                let x_start = span_start as usize;
                let x_end = span_end as usize;

                if x_start > 0 {
                    chunk_output[out_row..out_row + x_start].fill(0);
                }
                if x_end < SCREEN_W {
                    chunk_output[out_row + x_end..out_row + SCREEN_W].fill(0);
                }
                if x_start >= x_end {
                    continue;
                }

                let mask_row_offset = if USE_MASK {
                    if full_mask {
                        dst_row
                    } else {
                        (dst_y % MASK_TILE_ROWS) * SCREEN_W
                    }
                } else {
                    0
                };

                for dst_x in x_start..x_end {
                    let table_idx = dst_row + dst_x;
                    let coord = unsafe { *packed_dt.coords.get_unchecked(table_idx) };
                    if has_interior_gaps && coord.src_offset == u16::MAX {
                        unsafe {
                            *chunk_output.get_unchecked_mut(out_row + dst_x) = 0;
                        }
                        continue;
                    }

                    let off = coord.src_offset as usize;
                    let p00 = unsafe { *padded_input.get_unchecked(off) };
                    let p10 = unsafe { *padded_input.get_unchecked(off + 1) };
                    let p01 = unsafe { *padded_input.get_unchecked(off + 256) };
                    let p11 = unsafe { *padded_input.get_unchecked(off + 257) };

                    let (mut r, mut g, mut b) = blend_bilinear_rgb(
                        p00,
                        p10,
                        p01,
                        p11,
                        coord.frac_x as u32,
                        coord.frac_y as u32,
                    );

                    if USE_BLUR {
                        let src_x0 = off & 0xFF;
                        if src_x0 > 0 && src_x0 < 255 {
                            let left = unsafe { *padded_input.get_unchecked(off - 1) };
                            (r, g, b) = apply_blur_3tap(r, g, b, left, p10, blur_center, blur_side);
                        }
                    }

                    let brightness = ((r + g + b) * 85) >> 8;
                    let packed_p = unsafe { *packed_phosphor.get_unchecked(brightness as usize) };
                    let sv = unsafe { *sv_table.get_unchecked(table_idx) as u32 };
                    (r, g, b) = apply_packed_phosphor_sv(r, g, b, packed_p, sv);

                    if USE_MASK {
                        let (mr, mg, mb) =
                            unsafe { *mask_tile.get_unchecked(mask_row_offset + dst_x) };
                        (r, g, b) = apply_mask(r, g, b, mr, mg, mb);
                    }

                    r = unsafe { *gamma_lut.get_unchecked(r.min(255) as usize) } as u32;
                    g = unsafe { *gamma_lut.get_unchecked(g.min(255) as usize) } as u32;
                    b = unsafe { *gamma_lut.get_unchecked(b.min(255) as usize) } as u32;
                    unsafe {
                        *chunk_output.get_unchecked_mut(out_row + dst_x) =
                            pack_rgb_unchecked(r, g, b);
                    }
                }
            }
        });
}

#[allow(clippy::too_many_arguments)]
pub fn crt_filter_packed(
    input: &[u32],
    padded_input: &mut Vec<u32>,
    output: &mut Vec<u32>,
    sv_table: &[u8],
    packed_dt: &PackedDistortionTable,
    crt_cfg: &CrtConfig,
    mask_tile: &[(u16, u16, u16)],
    brightness: i32,
    contrast: i32,
) {
    output.resize(SCREEN_W * SCREEN_H, 0);
    if input.len() < 256 * 240
        || sv_table.len() < SCREEN_W * SCREEN_H
        || packed_dt.coords.len() < SCREEN_W * SCREEN_H
        || packed_dt.row_spans.len() < SCREEN_H
    {
        return;
    }

    let blur_side = (25u32 * crt_cfg.blur_amount as u32) / 40;
    let blur_center = 256 - blur_side * 2;
    let use_blur = blur_side > 0;
    let use_mask =
        crt_cfg.mask_mode != CrtMaskMode::Off && mask_tile.len() >= SCREEN_W * MASK_TILE_ROWS;

    let gamma_lut = build_gamma_lut(brightness, contrast);
    let packed_phosphor = build_phosphor_lut_packed(crt_cfg.phosphor_warmth as u32);

    if !use_blur && packed_dt.is_flat {
        if use_mask {
            crt_filter_packed_flat::<true>(
                input,
                output,
                sv_table,
                packed_dt,
                &packed_phosphor,
                mask_tile,
                &gamma_lut,
            );
        } else {
            crt_filter_packed_flat::<false>(
                input,
                output,
                sv_table,
                packed_dt,
                &packed_phosphor,
                mask_tile,
                &gamma_lut,
            );
        }
        return;
    }

    fill_padded_crt_input(input, padded_input);
    match (use_mask, use_blur) {
        (true, true) => crt_filter_packed_curved::<true, true>(
            padded_input,
            output,
            sv_table,
            packed_dt,
            &packed_phosphor,
            blur_center,
            blur_side,
            mask_tile,
            &gamma_lut,
        ),
        (true, false) => crt_filter_packed_curved::<true, false>(
            padded_input,
            output,
            sv_table,
            packed_dt,
            &packed_phosphor,
            blur_center,
            blur_side,
            mask_tile,
            &gamma_lut,
        ),
        (false, true) => crt_filter_packed_curved::<false, true>(
            padded_input,
            output,
            sv_table,
            packed_dt,
            &packed_phosphor,
            blur_center,
            blur_side,
            mask_tile,
            &gamma_lut,
        ),
        (false, false) => crt_filter_packed_curved::<false, false>(
            padded_input,
            output,
            sv_table,
            packed_dt,
            &packed_phosphor,
            blur_center,
            blur_side,
            mask_tile,
            &gamma_lut,
        ),
    }
}

// ── Combined gamma + brightness + contrast pass ──────────────────────────────

#[allow(dead_code)]
#[inline]
pub fn apply_gamma_brightness_contrast(
    buffer: &mut [u32],
    len: usize,
    brightness: i32,
    contrast: i32,
) {
    if brightness == 0 && contrast == 0 {
        return;
    }
    let mut lut = [0u8; 256];
    let con_scale = 256 + (contrast * 256 / 50);

    for i in 0..256 {
        let gamma_val = GAMMA_TABLE[i] as i32;
        let val = (((gamma_val - 128) * con_scale) >> 8) + 128 + brightness * 255 / 50;
        lut[i] = val.clamp(0, 255) as u8;
    }

    for i in 0..len {
        let pixel = unsafe { *buffer.get_unchecked(i) };
        let r = lut[((pixel >> 16) & 0xFF) as usize] as u32;
        let g = lut[((pixel >> 8) & 0xFF) as usize] as u32;
        let b = lut[(pixel & 0xFF) as usize] as u32;
        unsafe {
            *buffer.get_unchecked_mut(i) = (r << 16) | (g << 8) | b;
        }
    }
}

// ── Simple scaler ────────────────────────────────────────────────────────────

pub fn scale_simple(input: &[u32], output: &mut Vec<u32>) {
    scale_simple_cropped(input, output, false);
}

pub fn scale_simple_cropped(input: &[u32], output: &mut Vec<u32>, crop_left_8: bool) {
    output.resize(SCREEN_W * SCREEN_H, 0);
    for y in 0..SCREEN_H {
        let src_y = y * 240 / SCREEN_H;
        for x in 0..SCREEN_W {
            let src_x = if crop_left_8 {
                8 + x * 248 / SCREEN_W
            } else {
                x * 256 / SCREEN_W
            };
            output[y * SCREEN_W + x] = input[src_y * 256 + src_x.min(255)];
        }
    }
}

// ── CRT Screen Halation Glow ──────────────────────────────────────────────────

const GLOW_CELL: usize = 8;
const GLOW_COLS: usize = SCREEN_W.div_ceil(GLOW_CELL) + 1; // 114
const GLOW_ROWS: usize = SCREEN_H.div_ceil(GLOW_CELL) + 1; // 86
const GLOW_LEN: usize = GLOW_COLS * GLOW_ROWS;

pub struct CrtGlowScratch {
    down_r: Vec<u16>,
    down_g: Vec<u16>,
    down_b: Vec<u16>,
    tmp_r: Vec<u16>,
    tmp_g: Vec<u16>,
    tmp_b: Vec<u16>,
}

impl Default for CrtGlowScratch {
    fn default() -> Self {
        Self::new()
    }
}

impl CrtGlowScratch {
    pub fn new() -> Self {
        Self {
            down_r: vec![0u16; GLOW_LEN],
            down_g: vec![0u16; GLOW_LEN],
            down_b: vec![0u16; GLOW_LEN],
            tmp_r: vec![0u16; GLOW_LEN],
            tmp_g: vec![0u16; GLOW_LEN],
            tmp_b: vec![0u16; GLOW_LEN],
        }
    }
}

#[inline(always)]
fn blur_glow_pass_2d(
    src_r: &mut [u16],
    src_g: &mut [u16],
    src_b: &mut [u16],
    tmp_r: &mut [u16],
    tmp_g: &mut [u16],
    tmp_b: &mut [u16],
) {
    // Horizontal 5-tap [1, 4, 6, 4, 1] / 16
    for gy in 0..GLOW_ROWS {
        let row = gy * GLOW_COLS;
        for gx in 0..GLOW_COLS {
            let xm2 = gx.saturating_sub(2);
            let xm1 = gx.saturating_sub(1);
            let xp1 = (gx + 1).min(GLOW_COLS - 1);
            let xp2 = (gx + 2).min(GLOW_COLS - 1);
            let idx = row + gx;
            unsafe {
                *tmp_r.get_unchecked_mut(idx) = ((*src_r.get_unchecked(row + xm2) as u32
                    + *src_r.get_unchecked(row + xm1) as u32 * 4
                    + *src_r.get_unchecked(idx) as u32 * 6
                    + *src_r.get_unchecked(row + xp1) as u32 * 4
                    + *src_r.get_unchecked(row + xp2) as u32)
                    >> 4) as u16;
                *tmp_g.get_unchecked_mut(idx) = ((*src_g.get_unchecked(row + xm2) as u32
                    + *src_g.get_unchecked(row + xm1) as u32 * 4
                    + *src_g.get_unchecked(idx) as u32 * 6
                    + *src_g.get_unchecked(row + xp1) as u32 * 4
                    + *src_g.get_unchecked(row + xp2) as u32)
                    >> 4) as u16;
                *tmp_b.get_unchecked_mut(idx) = ((*src_b.get_unchecked(row + xm2) as u32
                    + *src_b.get_unchecked(row + xm1) as u32 * 4
                    + *src_b.get_unchecked(idx) as u32 * 6
                    + *src_b.get_unchecked(row + xp1) as u32 * 4
                    + *src_b.get_unchecked(row + xp2) as u32)
                    >> 4) as u16;
            }
        }
    }

    // Vertical 5-tap [1, 4, 6, 4, 1] / 16
    for gy in 0..GLOW_ROWS {
        let ym2 = gy.saturating_sub(2) * GLOW_COLS;
        let ym1 = gy.saturating_sub(1) * GLOW_COLS;
        let y0 = gy * GLOW_COLS;
        let yp1 = (gy + 1).min(GLOW_ROWS - 1) * GLOW_COLS;
        let yp2 = (gy + 2).min(GLOW_ROWS - 1) * GLOW_COLS;
        for gx in 0..GLOW_COLS {
            let idx = y0 + gx;
            unsafe {
                *src_r.get_unchecked_mut(idx) = ((*tmp_r.get_unchecked(ym2 + gx) as u32
                    + *tmp_r.get_unchecked(ym1 + gx) as u32 * 4
                    + *tmp_r.get_unchecked(idx) as u32 * 6
                    + *tmp_r.get_unchecked(yp1 + gx) as u32 * 4
                    + *tmp_r.get_unchecked(yp2 + gx) as u32)
                    >> 4) as u16;
                *src_g.get_unchecked_mut(idx) = ((*tmp_g.get_unchecked(ym2 + gx) as u32
                    + *tmp_g.get_unchecked(ym1 + gx) as u32 * 4
                    + *tmp_g.get_unchecked(idx) as u32 * 6
                    + *tmp_g.get_unchecked(yp1 + gx) as u32 * 4
                    + *tmp_g.get_unchecked(yp2 + gx) as u32)
                    >> 4) as u16;
                *src_b.get_unchecked_mut(idx) = ((*tmp_b.get_unchecked(ym2 + gx) as u32
                    + *tmp_b.get_unchecked(ym1 + gx) as u32 * 4
                    + *tmp_b.get_unchecked(idx) as u32 * 6
                    + *tmp_b.get_unchecked(yp1 + gx) as u32 * 4
                    + *tmp_b.get_unchecked(yp2 + gx) as u32)
                    >> 4) as u16;
            }
        }
    }
}

/// Soft-knee 2D CRT phosphor glass halation pass.
/// Downsamples scanline-safe phosphor samples onto an 8x8 coarse grid, blurs twice
/// with a 5-tap Gaussian kernel (~28px radius halo), and blends back via inverse
/// luminance headroom so dark backgrounds stay pitch black and bright pixels glow.
pub fn apply_crt_halation_glow(
    buffer: &mut [u32],
    scratch: &mut CrtGlowScratch,
    glow_intensity: u8,
) {
    if glow_intensity == 0 || buffer.len() < SCREEN_W * SCREEN_H {
        return;
    }

    const KNEE: u32 = 36;
    let mut any_lit = 0u32;
    let mut total_peak = 0u32;

    for gy in 0..GLOW_ROWS {
        let py0 = (gy * GLOW_CELL + 1).min(SCREEN_H - 1) * SCREEN_W;
        let py1 = (gy * GLOW_CELL + 5).min(SCREEN_H - 1) * SCREEN_W;
        let g_row = gy * GLOW_COLS;
        for gx in 0..GLOW_COLS {
            let x_base = gx * GLOW_CELL;
            let px0 = (x_base + 1).min(SCREEN_W - 1);
            let px1 = (x_base + 3).min(SCREEN_W - 1);
            let px2 = (x_base + 5).min(SCREEN_W - 1);
            let px3 = (x_base + 7).min(SCREEN_W - 1);
            let samples = unsafe {
                [
                    *buffer.get_unchecked(py0 + px0),
                    *buffer.get_unchecked(py0 + px1),
                    *buffer.get_unchecked(py0 + px2),
                    *buffer.get_unchecked(py0 + px3),
                    *buffer.get_unchecked(py1 + px0),
                    *buffer.get_unchecked(py1 + px1),
                    *buffer.get_unchecked(py1 + px2),
                    *buffer.get_unchecked(py1 + px3),
                ]
            };

            let (mut sum_r, mut sum_g, mut sum_b) = (0u32, 0u32, 0u32);
            let (mut max_r, mut max_g, mut max_b) = (0u32, 0u32, 0u32);
            for p in samples {
                let r = (p >> 16) & 0xFF;
                let g = (p >> 8) & 0xFF;
                let b = p & 0xFF;
                sum_r += r;
                sum_g += g;
                sum_b += b;
                if r > max_r {
                    max_r = r;
                }
                if g > max_g {
                    max_g = g;
                }
                if b > max_b {
                    max_b = b;
                }
            }

            let mean_r = sum_r >> 3;
            let mean_g = sum_g >> 3;
            let mean_b = sum_b >> 3;
            let sr = (max_r * 3 + mean_r) >> 2;
            let sg = (max_g * 3 + mean_g) >> 2;
            let sb = (max_b * 3 + mean_b) >> 2;

            let peak = sr.max(sg).max(sb);
            let idx = g_row + gx;
            if peak <= KNEE {
                scratch.down_r[idx] = 0;
                scratch.down_g[idx] = 0;
                scratch.down_b[idx] = 0;
            } else {
                let knee_scale = ((peak - KNEE) * 256 / (255 - KNEE)).min(256);
                let wr = ((sr * knee_scale * 266) >> 16) as u16;
                let wg = ((sg * knee_scale * 256) >> 16) as u16;
                let wb = ((sb * knee_scale * 270) >> 16) as u16;
                scratch.down_r[idx] = wr;
                scratch.down_g[idx] = wg;
                scratch.down_b[idx] = wb;
                total_peak += (wr.max(wg).max(wb) as u32).min(256);
                any_lit |= (wr | wg | wb) as u32;
            }
        }
    }

    if any_lit == 0 {
        return;
    }

    blur_glow_pass_2d(
        &mut scratch.down_r,
        &mut scratch.down_g,
        &mut scratch.down_b,
        &mut scratch.tmp_r,
        &mut scratch.tmp_g,
        &mut scratch.tmp_b,
    );
    blur_glow_pass_2d(
        &mut scratch.down_r,
        &mut scratch.down_g,
        &mut scratch.down_b,
        &mut scratch.tmp_r,
        &mut scratch.tmp_g,
        &mut scratch.tmp_b,
    );

    let base_gain = ((glow_intensity as u32).min(100) * 115) / 100;
    if base_gain == 0 {
        return;
    }
    let mean_fill = (total_peak / (GLOW_LEN as u32)).min(256);
    let norm_num = 112u32;
    let gain = (base_gain * norm_num / (48 + mean_fill)).clamp(1, 220);

    let tile_cols = SCREEN_W.div_ceil(GLOW_CELL);
    for py in 0..SCREEN_H {
        let ty = py >> 3;
        let wy1 = (py & 7) as u32;
        let wy0 = 8 - wy1;
        let g_row0 = ty * GLOW_COLS;
        let g_row1 = (ty + 1) * GLOW_COLS;
        let row_off = py * SCREEN_W;

        for tx in 0..tile_cols {
            let i00 = g_row0 + tx;
            let i10 = i00 + 1;
            let i01 = g_row1 + tx;
            let i11 = i01 + 1;

            let (lr0, lr1, lg0, lg1, lb0, lb1) = unsafe {
                let c00r = *scratch.down_r.get_unchecked(i00) as u32;
                let c01r = *scratch.down_r.get_unchecked(i01) as u32;
                let c10r = *scratch.down_r.get_unchecked(i10) as u32;
                let c11r = *scratch.down_r.get_unchecked(i11) as u32;
                let c00g = *scratch.down_g.get_unchecked(i00) as u32;
                let c01g = *scratch.down_g.get_unchecked(i01) as u32;
                let c10g = *scratch.down_g.get_unchecked(i10) as u32;
                let c11g = *scratch.down_g.get_unchecked(i11) as u32;
                let c00b = *scratch.down_b.get_unchecked(i00) as u32;
                let c01b = *scratch.down_b.get_unchecked(i01) as u32;
                let c10b = *scratch.down_b.get_unchecked(i10) as u32;
                let c11b = *scratch.down_b.get_unchecked(i11) as u32;
                (
                    (((c00r * wy0 + c01r * wy1) >> 3) * gain) >> 8,
                    (((c10r * wy0 + c11r * wy1) >> 3) * gain) >> 8,
                    (((c00g * wy0 + c01g * wy1) >> 3) * gain) >> 8,
                    (((c10g * wy0 + c11g * wy1) >> 3) * gain) >> 8,
                    (((c00b * wy0 + c01b * wy1) >> 3) * gain) >> 8,
                    (((c10b * wy0 + c11b * wy1) >> 3) * gain) >> 8,
                )
            };

            if (lr0 | lr1 | lg0 | lg1 | lb0 | lb1) == 0 {
                continue;
            }

            let x_base = tx * GLOW_CELL;
            let span_w = (SCREEN_W - x_base).min(GLOW_CELL);
            for dx in 0..span_w {
                let wx1 = dx as u32;
                let wx0 = 8 - wx1;
                let gr = (lr0 * wx0 + lr1 * wx1) >> 3;
                let gg = (lg0 * wx0 + lg1 * wx1) >> 3;
                let gb = (lb0 * wx0 + lb1 * wx1) >> 3;
                if (gr | gg | gb) == 0 {
                    continue;
                }
                let px = unsafe { *buffer.get_unchecked(row_off + x_base + dx) };
                let r = (px >> 16) & 0xFF;
                let g = (px >> 8) & 0xFF;
                let b = px & 0xFF;

                let nr = (r + ((gr * (256 - ((r * 192) >> 8))) >> 8)).min(255);
                let ng = (g + ((gg * (256 - ((g * 192) >> 8))) >> 8)).min(255);
                let nb = (b + ((gb * (256 - ((b * 192) >> 8))) >> 8)).min(255);

                unsafe {
                    *buffer.get_unchecked_mut(row_off + x_base + dx) = (nr << 16) | (ng << 8) | nb;
                }
            }
        }
    }
}

// ── Glass inner loop ─────────────────────────────────────────────────────────

#[inline(always)]
fn glass_row_x_bounds(
    y: usize,
    glare_row: usize,
    thickness_table: &[u16],
    corner_x_max: usize,
    corner_y_max: usize,
    corner_r: usize,
    corner_r_sq: usize,
) -> (usize, usize) {
    let in_top = y < corner_r;
    let in_bottom = y >= corner_y_max;
    let mut x_start = 0usize;
    let mut x_end = SCREEN_W;

    if in_top || in_bottom {
        let cy = if in_top {
            corner_r
        } else {
            SCREEN_H - 1 - corner_r
        };
        while x_start < corner_r && sq_dist(x_start, y, corner_r, cy) > corner_r_sq {
            x_start += 1;
        }
        let cx_right = SCREEN_W - 1 - corner_r;
        while x_end > corner_x_max && sq_dist(x_end - 1, y, cx_right, cy) > corner_r_sq {
            x_end -= 1;
        }
    }

    while x_start < x_end
        && unsafe { *thickness_table.get_unchecked(glare_row + x_start) } == u16::MAX
    {
        x_start += 1;
    }
    while x_end > x_start
        && unsafe { *thickness_table.get_unchecked(glare_row + x_end - 1) } == u16::MAX
    {
        x_end -= 1;
    }

    (x_start, x_end)
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
pub fn glass_inner_loop(
    buffer: &mut [u32],
    ghost_source: &[u32],
    glare_table: &[u8],
    thickness_table: &[u16],
    ghost_alpha_table: &[u8],
    window_width: usize,
    intensity_factor: u32,
    tint_strength: u32,
    do_ghost: bool,
    corner_x_max: usize,
    corner_y_max: usize,
    ghost_shift_x: usize,
    ghost_shift_y: usize,
    ghost_h: usize,
    ghost_w: usize,
    ghost_stride: usize,
) {
    const CORNER_R: usize = 18;
    const CORNER_R_SQ: usize = CORNER_R * CORNER_R;

    let buf_start = SCREEN_Y * window_width;
    let buf_end = (SCREEN_Y + SCREEN_H) * window_width;
    let apply_tint = tint_strength > 1;
    buffer[buf_start..buf_end]
        .chunks_mut(window_width * PAR_ROWS)
        .enumerate()
        .for_each(|(chunk_idx, chunk_buf)| {
            let base_y = chunk_idx * PAR_ROWS;
            let rows_in_chunk = chunk_buf.len() / window_width;

            for local_y in 0..rows_in_chunk {
                let y = base_y + local_y;
                let glare_row = y * SCREEN_W;
                let (x_start, x_end) = glass_row_x_bounds(
                    y,
                    glare_row,
                    thickness_table,
                    corner_x_max,
                    corner_y_max,
                    CORNER_R,
                    CORNER_R_SQ,
                );
                if x_start >= x_end {
                    continue;
                }

                let ghost_src_row = if do_ghost && y < ghost_h {
                    Some((y + ghost_shift_y) * ghost_stride)
                } else {
                    None
                };

                let dst_row_offset = local_y * window_width + SCREEN_X;
                for x in x_start..x_end {
                    let glare_idx = glare_row + x;
                    let raw_thickness = unsafe { *thickness_table.get_unchecked(glare_idx) };
                    if raw_thickness == u16::MAX {
                        continue;
                    }
                    let glare_base = unsafe { *glare_table.get_unchecked(glare_idx) as u32 };

                    let buf_idx = dst_row_offset + x;
                    let pixel = unsafe { *chunk_buf.get_unchecked(buf_idx) };
                    let mut r = (pixel >> 16) & 0xFF;
                    let mut g = (pixel >> 8) & 0xFF;
                    let mut b = pixel & 0xFF;

                    let grey = ((r + g + b) * 171) >> 9;

                    if apply_tint {
                        let thickness = 256 + raw_thickness as u32;
                        let tint = (tint_strength * thickness) >> 8;

                        r += (grey.saturating_sub(r) * tint * 205) >> 13;
                        g += (grey.saturating_sub(g) * tint * 182) >> 13;
                        b = b.saturating_sub((tint * 171) >> 9);
                    }

                    let dark_mask = 224_u32.saturating_sub(grey);
                    let glare = (glare_base * intensity_factor * dark_mask * dark_mask) >> 22;
                    r = (r + glare).min(255);
                    g = (g + glare + ((glare * 4) >> 7)).min(255);
                    b = (b + glare + ((glare * 11) >> 7)).min(255);

                    if let Some(src_row) = ghost_src_row {
                        if x < ghost_w {
                            let local_alpha =
                                unsafe { *ghost_alpha_table.get_unchecked(glare_idx) } as u32;
                            if local_alpha > 0 {
                                let src_idx = src_row + x + ghost_shift_x;
                                let ghost_pixel = unsafe { *ghost_source.get_unchecked(src_idx) };
                                let inv_alpha = 256 - local_alpha;
                                r = ((r * inv_alpha + ((ghost_pixel >> 16) & 0xFF) * local_alpha)
                                    >> 8)
                                    .min(255);
                                g = ((g * inv_alpha + ((ghost_pixel >> 8) & 0xFF) * local_alpha)
                                    >> 8)
                                    .min(255);
                                b = ((b * inv_alpha + (ghost_pixel & 0xFF) * local_alpha) >> 8)
                                    .min(255);
                            }
                        }
                    }

                    unsafe {
                        *chunk_buf.get_unchecked_mut(buf_idx) = (r << 16) | (g << 8) | b;
                    }
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_frame() -> Vec<u32> {
        let mut frame = vec![0u32; 256 * 240];
        for y in 0..240 {
            for x in 0..256 {
                let r = ((x * 3 + y * 5) & 0xFF) as u32;
                let g = ((x * 7 + y * 2) & 0xFF) as u32;
                let b = ((x * 11 + y * 13) & 0xFF) as u32;
                frame[y * 256 + x] = (r << 16) | (g << 8) | b;
            }
        }
        frame
    }

    fn build_test_distortion_table(curved: bool) -> Vec<(u32, u32)> {
        let mut table = Vec::with_capacity(SCREEN_W * SCREEN_H);
        for dst_y in 0..SCREEN_H {
            for dst_x in 0..SCREEN_W {
                if curved
                    && (!(12..SCREEN_W - 12).contains(&dst_x)
                        || !(10..SCREEN_H - 10).contains(&dst_y))
                {
                    table.push((0xFFFFFFFF, 0xFFFFFFFF));
                    continue;
                }
                let nx = dst_x as f64 / SCREEN_W as f64;
                let ny = dst_y as f64 / SCREEN_H as f64;
                let sx = if curved {
                    (nx + (nx - 0.5) * 0.04 * (ny - 0.5).powi(2)).clamp(0.0, 0.999) * 255.0
                } else {
                    nx * 255.0
                };
                let sy = if curved {
                    (ny + (ny - 0.5) * 0.04 * (nx - 0.5).powi(2)).clamp(0.0, 0.999) * 239.0
                } else {
                    ny * 239.0
                };
                table.push(((sx * 256.0) as u32, (sy * 256.0) as u32));
            }
        }
        table
    }

    type MaskPair = (Vec<(u16, u16, u16)>, Vec<(u16, u16, u16)>);

    fn build_test_mask_and_tile(mode: &CrtMaskMode, intensity: u8) -> MaskPair {
        let inv = 100 - intensity as u32;
        let bake = |v: u8| ((255 * inv + v as u32 * intensity as u32) / 100).min(256) as u16;
        let mut full = vec![(256u16, 256u16, 256u16); SCREEN_W * SCREEN_H];
        let mut tile = vec![(256u16, 256u16, 256u16); SCREEN_W * MASK_TILE_ROWS];
        for y in 0..SCREEN_H {
            for x in 0..SCREEN_W {
                let rgb = match mode {
                    CrtMaskMode::Off => (255, 255, 255),
                    CrtMaskMode::ShadowMask => match (y % 2, (x + ((y / 2) % 2)) % 3) {
                        (0, 0) => (255, 180, 180),
                        (0, 1) => (180, 255, 180),
                        (0, 2) => (180, 180, 255),
                        (1, 0) => (220, 160, 160),
                        (1, 1) => (160, 220, 160),
                        _ => (160, 160, 220),
                    },
                    CrtMaskMode::ApertureGrille => match x % 3 {
                        0 => (255, 180, 180),
                        1 => (180, 255, 180),
                        _ => (180, 180, 255),
                    },
                    CrtMaskMode::SlotMask => match y % 3 {
                        0 | 1 => match (x + if (y / 3) % 2 == 0 { 0 } else { 2 }) % 6 {
                            0 | 1 => (255, 180, 180),
                            2 | 3 => (180, 255, 180),
                            _ => (180, 180, 255),
                        },
                        _ => (160, 160, 160),
                    },
                };
                let entry = (bake(rgb.0), bake(rgb.1), bake(rgb.2));
                full[y * SCREEN_W + x] = entry;
                if y < MASK_TILE_ROWS {
                    tile[y * SCREEN_W + x] = entry;
                }
            }
        }
        (full, tile)
    }

    #[test]
    fn crt_filter_packed_matches_reference_crt_filter() {
        let input = synthetic_frame();
        let mut sv_table = Vec::with_capacity(SCREEN_W * SCREEN_H);
        for i in 0..SCREEN_W * SCREEN_H {
            sv_table.push(180 + ((i % 76) as u8));
        }
        let mut padded_input = Vec::new();
        let mut ref_out = Vec::new();
        let mut packed_out = Vec::new();

        for curved in [false, true] {
            let dt = build_test_distortion_table(curved);
            let packed_dt = PackedDistortionTable::from_distortion_table(&dt);
            assert_eq!(packed_dt.is_flat, !curved);

            for mode in [
                CrtMaskMode::Off,
                CrtMaskMode::ShadowMask,
                CrtMaskMode::ApertureGrille,
                CrtMaskMode::SlotMask,
            ] {
                let (mask_full, mask_tile) = build_test_mask_and_tile(&mode, 50);
                for blur_amount in [0u8, 25u8] {
                    let cfg = CrtConfig {
                        scanline_intensity: 40,
                        phosphor_warmth: 45,
                        vignette_strength: 25,
                        blur_amount,
                        curvature_strength: if curved { 28 } else { 0 },
                        mask_mode: mode.clone(),
                        mask_intensity: 50,
                        brightness: 5,
                        contrast: -5,
                        glow_intensity: 45,
                    };
                    crt_filter(
                        &input,
                        &mut ref_out,
                        &sv_table,
                        &dt,
                        &cfg,
                        &mask_full,
                        cfg.brightness as i32,
                        cfg.contrast as i32,
                    );
                    crt_filter_packed(
                        &input,
                        &mut padded_input,
                        &mut packed_out,
                        &sv_table,
                        &packed_dt,
                        &cfg,
                        &mask_tile,
                        cfg.brightness as i32,
                        cfg.contrast as i32,
                    );
                    assert_eq!(
                        packed_out,
                        ref_out,
                        "mismatch for curved={curved} mode={} blur={blur_amount}",
                        match mode {
                            CrtMaskMode::Off => "off",
                            CrtMaskMode::ShadowMask => "shadow",
                            CrtMaskMode::ApertureGrille => "aperture",
                            CrtMaskMode::SlotMask => "slot",
                        }
                    );
                }
            }
        }
    }

    fn reference_bloom(buffer: &mut [u32], width: usize, height: usize, bloom_strength: u32) {
        if bloom_strength == 0 {
            return;
        }
        let threshold = 180u32;
        let bleed = (bloom_strength * 16 / 100).min(15);
        if bleed == 0 {
            return;
        }
        for y in 0..height {
            let row = y * width;
            let (mut cr, mut cg, mut cb) = (0u32, 0u32, 0u32);
            for x in 0..width {
                let idx = row + x;
                let px = buffer[idx];
                let (r, g, b) = ((px >> 16) & 0xFF, (px >> 8) & 0xFF, px & 0xFF);
                if cr | cg | cb != 0 {
                    buffer[idx] =
                        ((r + cr).min(255) << 16) | ((g + cg).min(255) << 8) | (b + cb).min(255);
                    cr >>= 1;
                    cg >>= 1;
                    cb >>= 1;
                }
                let br = ((r + g + b) * 85) >> 8;
                if br > threshold {
                    let ex = br - threshold;
                    cr = (r * ex * bleed) >> 16;
                    cg = (g * ex * bleed) >> 16;
                    cb = (b * ex * bleed) >> 16;
                }
            }
            cr = 0;
            cg = 0;
            cb = 0;
            for x in (0..width).rev() {
                let idx = row + x;
                let px = buffer[idx];
                let (r, g, b) = ((px >> 16) & 0xFF, (px >> 8) & 0xFF, px & 0xFF);
                if cr | cg | cb != 0 {
                    buffer[idx] =
                        ((r + cr).min(255) << 16) | ((g + cg).min(255) << 8) | (b + cb).min(255);
                    cr >>= 2;
                    cg >>= 2;
                    cb >>= 2;
                }
                let br = ((r + g + b) * 85) >> 8;
                if br > threshold {
                    let ex = br - threshold;
                    cr = (r * ex * bleed) >> 16;
                    cg = (g * ex * bleed) >> 16;
                    cb = (b * ex * bleed) >> 16;
                }
            }
        }
    }

    #[test]
    fn apply_phosphor_bloom_fast_skip_matches_reference() {
        let w = 64;
        let h = 6;
        let mut orig = vec![0u32; w * h];
        for x in 0..w {
            orig[w + x] = 0x00FF_7F7F;
            orig[2 * w + x] = if x == 20 { 0x00FF_FFFF } else { 0x0010_2030 };
            orig[3 * w + x] = if x == 30 { 0x00F0_C075 } else { 0x0008_0808 };
            orig[4 * w + x] = 0x00EE_EEFF;
        }
        let mut fast = orig.clone();
        let mut reference = orig;
        apply_phosphor_bloom(&mut fast, w, h, 80);
        reference_bloom(&mut reference, w, h, 80);
        assert_eq!(fast, reference);
    }

    #[test]
    fn apply_crt_halation_glow_expands_bright_pixels_and_preserves_black() {
        let mut scratch = CrtGlowScratch::new();

        // All-black screen stays strictly black even at full glow.
        let mut black = vec![0u32; SCREEN_W * SCREEN_H];
        apply_crt_halation_glow(&mut black, &mut scratch, 100);
        assert!(black.iter().all(|&p| p == 0));

        // Bright white patch in center creates a soft non-zero halo in adjacent dark pixels,
        // and intensity 0 leaves buffer untouched.
        let mut lit = vec![0u32; SCREEN_W * SCREEN_H];
        for y in 300..340 {
            for x in 420..460 {
                lit[y * SCREEN_W + x] = 0x00FF_FFFF;
            }
        }
        let mut zero_glow = lit.clone();
        apply_crt_halation_glow(&mut zero_glow, &mut scratch, 0);
        assert_eq!(zero_glow, lit);

        apply_crt_halation_glow(&mut lit, &mut scratch, 45);
        let halo_neighbor = lit[320 * SCREEN_W + 412];
        assert_ne!(halo_neighbor, 0, "expected halation glow near bright patch");
        let far_corner = lit[8 * SCREEN_W + 8];
        assert_eq!(
            far_corner, 0,
            "expected distant dark corner to stay pure black"
        );
    }

    #[test]
    fn apply_crt_halation_glow_lights_thin_wireframes_and_normalizes_dense_fill() {
        let mut scratch = CrtGlowScratch::new();

        // 1px vertical bright wireframe line on pure black (including odd column x=421)
        // must reliably emit phosphor halation into adjacent dark pixels.
        let mut wireframe = vec![0u32; SCREEN_W * SCREEN_H];
        for y in 200..440 {
            wireframe[y * SCREEN_W + 421] = 0x0058_D8FF;
        }
        apply_crt_halation_glow(&mut wireframe, &mut scratch, 45);
        let wire_halo = wireframe[320 * SCREEN_W + 416];
        assert_ne!(
            wire_halo, 0,
            "expected 1px wireframe on dark background to emit visible halation glow"
        );

        // Compare per-pixel halo delta next to an identical dark cutout inside a sparse scene
        // versus a dense full-screen bright sky scene: inverse fill normalization must prevent
        // the dense sky scene from dumping disproportionately higher halation gain.
        let mut sparse = vec![0u32; SCREEN_W * SCREEN_H];
        for y in 280..360 {
            for x in 420..500 {
                sparse[y * SCREEN_W + x] = 0x00D8_ECFF;
            }
        }
        apply_crt_halation_glow(&mut sparse, &mut scratch, 60);
        let sparse_halo_b = sparse[320 * SCREEN_W + 414] & 0xFF;
        assert!(sparse_halo_b > 0);

        let mut dense = vec![0x00D8_ECFFu32; SCREEN_W * SCREEN_H];
        // Carve a dark pocket (x=340..420, y=280..360) so pixel (414, 320) sits 6px left of
        // the exact same bright right edge (x=420..500) while 95% of the frame is bright sky.
        for y in 280..360 {
            for x in 340..420 {
                dense[y * SCREEN_W + x] = 0;
            }
        }
        apply_crt_halation_glow(&mut dense, &mut scratch, 60);
        let dense_halo_b = dense[320 * SCREEN_W + 414] & 0xFF;
        assert!(dense_halo_b > 0);
        assert!(
            dense_halo_b <= sparse_halo_b,
            "expected dense bright fill halo ({dense_halo_b}) to be normalized <= sparse scene halo ({sparse_halo_b})"
        );
    }
}
