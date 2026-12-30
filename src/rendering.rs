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
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub enum CrtMaskMode {
    Off,
    ShadowMask,
    ApertureGrille,
    #[default]
    SlotMask,
    CoarseSlot,
    ArcadeDot,
}

impl CrtMaskMode {
    pub const ALL: [CrtMaskMode; 6] = [
        Self::Off,
        Self::ShadowMask,
        Self::ApertureGrille,
        Self::SlotMask,
        Self::CoarseSlot,
        Self::ArcadeDot,
    ];

    pub fn next(&self) -> Self {
        let idx = Self::ALL.iter().position(|m| m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()].clone()
    }

    pub fn prev(&self) -> Self {
        let idx = Self::ALL.iter().position(|m| m == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()].clone()
    }

    pub fn crt_settings_label(&self) -> &'static str {
        match self {
            Self::Off => "OFF",
            Self::ShadowMask => "SHADOW MASK",
            Self::ApertureGrille => "APERTURE GRILLE",
            Self::SlotMask => "SLOT MASK",
            Self::CoarseSlot => "COARSE 13IN",
            Self::ArcadeDot => "ARCADE DOT",
        }
    }
}

fn default_glow_intensity() -> u8 {
    45
}

// ── CRT signal mode ──────────────────────────────────────────────────────────
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum CrtSignalMode {
    RfChannel3,
    #[default]
    NtscComposite,
    SVideo,
    RgbPvm,
    VhsTape,
    ArcadeRgb,
    Bw1970sTv,
    GreenPhosphor,
    AmberPhosphor,
}

impl CrtSignalMode {
    pub const ALL: [CrtSignalMode; 9] = [
        Self::NtscComposite,
        Self::RfChannel3,
        Self::SVideo,
        Self::RgbPvm,
        Self::VhsTape,
        Self::ArcadeRgb,
        Self::Bw1970sTv,
        Self::GreenPhosphor,
        Self::AmberPhosphor,
    ];

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn is_monochrome(self) -> bool {
        matches!(
            self,
            Self::Bw1970sTv | Self::GreenPhosphor | Self::AmberPhosphor
        )
    }

    pub fn has_intrinsic_ca(self) -> bool {
        matches!(
            self,
            Self::NtscComposite | Self::RfChannel3 | Self::VhsTape | Self::ArcadeRgb
        )
    }

    pub fn crt_settings_label(self) -> &'static str {
        match self {
            Self::NtscComposite => "<AV COMPOSITE>",
            Self::RfChannel3 => "<RF CH.03 87>",
            Self::SVideo => "<S-VIDEO Y/C>",
            Self::RgbPvm => "<RGB STUDIO>",
            Self::VhsTape => "<VHS VCR DECK>",
            Self::ArcadeRgb => "<ARCADE RGB>",
            Self::Bw1970sTv => "<70S B&W TV>",
            Self::GreenPhosphor => "<GREEN P1 CRT>",
            Self::AmberPhosphor => "<AMBER P3 CRT>",
        }
    }
}

// ── CRT configuration ────────────────────────────────────────────────────────
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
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
    #[serde(default)]
    pub signal_mode: CrtSignalMode,
    #[serde(default)]
    pub afterglow: u8,
    #[serde(default)]
    pub rgb_fringe: u8,
    #[serde(default)]
    pub color_saturation: i8,
}

impl Default for CrtConfig {
    fn default() -> Self {
        Self {
            scanline_intensity: 55,
            phosphor_warmth: 35,
            vignette_strength: 22,
            blur_amount: 0,
            curvature_strength: 28,
            mask_mode: CrtMaskMode::SlotMask,
            mask_intensity: 65,
            brightness: 0,
            contrast: 0,
            glow_intensity: default_glow_intensity(),
            signal_mode: CrtSignalMode::NtscComposite,
            afterglow: 0,
            rgb_fringe: 0,
            color_saturation: 0,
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

    let fx_i = frac_x as i32;
    let fy_i = frac_y as i32;
    let g00 = ((p00 >> 8) & 0xFF) as i32;
    let g10 = ((p10 >> 8) & 0xFF) as i32;
    let g01 = ((p01 >> 8) & 0xFF) as i32;
    let g11 = ((p11 >> 8) & 0xFF) as i32;
    let g_top = (g00 << 8) + (g10 - g00) * fx_i;
    let g_bot = (g01 << 8) + (g11 - g01) * fx_i;
    let g = (((g_top << 8) + (g_bot - g_top) * fy_i) >> 16) as u32;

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

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BakedSignalCoord {
    pub off512: u32,
    pub hfx: u8,
    pub fy_s: u8,
    pub scan_y: u8,
    pub fx256: u8,
}

impl BakedSignalCoord {
    pub const INVALID: Self = Self {
        off512: u32::MAX,
        hfx: 0,
        fy_s: 0,
        scan_y: 0,
        fx256: 0,
    };
}

#[derive(Clone)]
pub struct PackedDistortionTable {
    pub coords: Vec<PackedCrtCoord>,
    pub baked_signal: Vec<BakedSignalCoord>,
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
                baked_signal: vec![BakedSignalCoord::INVALID; total],
                row_spans: vec![(0, 0); SCREEN_H],
                has_interior_gaps: false,
                is_flat: false,
            };
        }

        let mut coords = Vec::with_capacity(total);
        let mut baked_signal = Vec::with_capacity(total);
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
                    baked_signal.push(BakedSignalCoord::INVALID);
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
                    let src_offset = (src_y0 * 256 + src_x0) as u16;
                    coords.push(PackedCrtCoord {
                        src_offset,
                        frac_x,
                        frac_y,
                    });
                    baked_signal.push(BakedSignalCoord {
                        off512: ((src_offset as u32) << 1) | ((frac_x >> 7) as u32),
                        hfx: ((frac_x as u32) << 1) as u8,
                        fy_s: SCURVE_U8[frac_y as usize],
                        scan_y: frac_y >> 2,
                        fx256: frac_x,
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
            baked_signal,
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

#[inline(always)]
fn can_birth_carry(px: u32, bleed_le_8: bool) -> bool {
    if bleed_le_8 {
        // bleed <= 8 requires excess >= 33 (r + g + b >= 642 -> all 3 channels >= 132 >= 128).
        (px & 0x0080_8080) == 0x0080_8080
    } else {
        // bleed in 9..=15 requires excess >= 18 (r + g + b >= 597 -> all >= 87 >= 64 and >=2 >= 128).
        if (((px >> 1) | px) & 0x0040_4040) != 0x0040_4040 {
            return false;
        }
        let m = px & 0x0080_8080;
        (m & m.wrapping_sub(1)) != 0
    }
}

#[cfg(test)]
fn apply_phosphor_bloom_scalar(
    buffer: &mut [u32],
    width: usize,
    height: usize,
    bloom_strength: u32,
) {
    apply_phosphor_bloom_body(buffer, width, height, bloom_strength);
}

#[cfg(not(test))]
#[inline(always)]
fn apply_phosphor_bloom_scalar(
    buffer: &mut [u32],
    width: usize,
    height: usize,
    bloom_strength: u32,
) {
    apply_phosphor_bloom_body(buffer, width, height, bloom_strength);
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,bmi2")]
unsafe fn apply_phosphor_bloom_avx2(
    buffer: &mut [u32],
    width: usize,
    height: usize,
    bloom_strength: u32,
) {
    apply_phosphor_bloom_body(buffer, width, height, bloom_strength);
}

#[inline]
pub fn apply_phosphor_bloom(buffer: &mut [u32], width: usize, height: usize, bloom_strength: u32) {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2")
            && std::arch::is_x86_feature_detected!("bmi2")
        {
            unsafe {
                apply_phosphor_bloom_avx2(buffer, width, height, bloom_strength);
            }
            return;
        }
    }
    apply_phosphor_bloom_scalar(buffer, width, height, bloom_strength);
}

#[inline(always)]
fn apply_phosphor_bloom_body(buffer: &mut [u32], width: usize, height: usize, bloom_strength: u32) {
    if bloom_strength == 0 || width == 0 || height == 0 {
        return;
    }

    let threshold: u32 = 180;
    let bleed = (bloom_strength * 16 / 100).min(15);
    // Max possible numerator is 255 * (254 - 180) * 3 = 56,610 < 65,536, so carry is always 0.
    if bleed <= 3 {
        return;
    }
    let bleed_le_8 = bleed <= 8;

    for y in 0..height {
        let row_start = y * width;
        let row = &mut buffer[row_start..row_start + width];

        // Bound both passes to [x_first..x_last] plus exact carry decay tails
        // (max carry is 4, dying in <=3 forward / <=2 reverse steps).
        let Some(x_first) = row.iter().position(|&px| can_birth_carry(px, bleed_le_8)) else {
            continue;
        };
        let x_last = x_first
            + row[x_first..]
                .iter()
                .rposition(|&px| can_birth_carry(px, bleed_le_8))
                .unwrap_or(0);
        let fwd_end = (x_last + 8).min(width);
        let rev_start = x_first.saturating_sub(4);

        let mut carry_r: u32 = 0;
        let mut carry_g: u32 = 0;
        let mut carry_b: u32 = 0;

        for x in x_first..fwd_end {
            let pixel = unsafe { *row.get_unchecked(x) };
            let carry_any = carry_r | carry_g | carry_b;
            if carry_any == 0 && !can_birth_carry(pixel, bleed_le_8) {
                continue;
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

        for x in (rev_start..=x_last).rev() {
            let pixel = unsafe { *row.get_unchecked(x) };
            let carry_any = carry_r | carry_g | carry_b;
            if carry_any == 0 && !can_birth_carry(pixel, bleed_le_8) {
                continue;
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

// ── Hardware-ratio 512x240 analog signal synthesis & curved 240p CRT pass ────

/// Half-dot horizontal resolution: 2x NES dot clock = 3x NTSC colorburst (3.579545 MHz).
pub const ANALOG_W: usize = 512;
pub const ANALOG_PADDED_LEN: usize = ANALOG_W * 241 + 1;

/// Exact 3-sample-per-colorburst quadrature carriers scaled by 1024.
const NTSC_COS: [i32; 3] = [1024, -512, -512];
const NTSC_SIN: [i32; 3] = [0, 887, -887];

/// Pre-expanded 2x quadrature carrier rows eliminating `% 3` from inner demodulation loops.
const COS2_PHASE: [[i32; ANALOG_W]; 3] = {
    let mut rows = [[0i32; ANALOG_W]; 3];
    let mut p = 0usize;
    while p < 3 {
        let mut hx = 0usize;
        while hx < ANALOG_W {
            rows[p][hx] = 2 * NTSC_COS[(hx + p) % 3];
            hx += 1;
        }
        p += 1;
    }
    rows
};

const SIN2_PHASE: [[i32; ANALOG_W]; 3] = {
    let mut rows = [[0i32; ANALOG_W]; 3];
    let mut p = 0usize;
    while p < 3 {
        let mut hx = 0usize;
        while hx < ANALOG_W {
            rows[p][hx] = 2 * NTSC_SIN[(hx + p) % 3];
            hx += 1;
        }
        p += 1;
    }
    rows
};

/// Raised-cosine inter-scanline gap curve (`0` at scanline centers, `256` at gap midpoint).
const GAP_SIN2: [u16; 256] = {
    let mut table = [0u16; 256];
    let mut fy = 0usize;
    while fy < 256 {
        let folded = if fy <= 128 { fy } else { 255 - fy } as u32;
        let u = folded * 2;
        let gap = (u * u * (768 - 2 * u)) >> 16;
        table[fy] = if gap > 256 { 256 } else { gap as u16 };
        fy += 1;
    }
    table
};

/// Cubic Hermite S-curve LUT keeping scanline cores tighter across curved 240p rows.
const SCURVE_U8: [u8; 256] = {
    let mut table = [0u8; 256];
    let mut f = 0usize;
    while f < 256 {
        let u = f as u32;
        let v = (u * u * (768 - 2 * u)) >> 16;
        table[f] = if v > 255 { 255 } else { v as u8 };
        f += 1;
    }
    table
};

/// Highlight mask-bloom lift LUT (zero for midtones/sky blue, progressive lift above luma 184).
const MASK_LIFT_LUT: [u16; 256] = {
    let mut table = [0u16; 256];
    let mut luma = 185usize;
    while luma < 256 {
        let lift = (((luma as u32 - 184) * 156) / 71) as u16;
        table[luma] = if lift > 156 { 156 } else { lift };
        luma += 1;
    }
    table
};

/// Natural consumer-CRT tone curve preserving deep shadow toe and sky saturation
/// while compensating mid/high luminance for scanline and phosphor mask energy loss.
pub const ANALOG_GAMMA_TABLE: [u8; 256] = {
    let mut table = [0u8; 256];
    let mut i = 1usize;
    while i < 256 {
        let u = i as u32;
        let toe = (u * u * (765 - 2 * u)) / (255 * 255);
        let sq = isqrt_const(u * 255);
        let val = ((22 * toe + 34 * sq + 44 * u) * 109) / 10_000;
        table[i] = if val > 255 { 255 } else { val as u8 };
        i += 1;
    }
    table
};

#[inline]
fn build_analog_gamma_lut(brightness: i32, contrast: i32) -> [u8; 256] {
    if brightness == 0 && contrast == 0 {
        return ANALOG_GAMMA_TABLE;
    }

    let mut lut = [0u8; 256];
    let con_scale = 256 + (contrast * 256 / 50);
    for i in 0..256 {
        let gamma_val = ANALOG_GAMMA_TABLE[i] as i32;
        let val = (((gamma_val - 128) * con_scale) >> 8) + 128 + brightness * 255 / 50;
        lut[i] = val.clamp(0, 255) as u8;
    }
    lut
}

/// Quadratic highlight phosphor warmth so bright whites stay warm without muting midtone blues.
#[inline]
fn build_analog_phosphor_lut_packed(phosphor_warmth: u32) -> [u64; 256] {
    let mut lut = [(256u32, 256u32, 256u32); 256];
    if phosphor_warmth > 0 {
        let pr_delta = (phosphor_warmth * 22 / 100) as i32;
        let pg_delta = -((phosphor_warmth * 6 / 100) as i32);
        let pb_delta = -((phosphor_warmth * 28 / 100) as i32);
        for br in 0..256u32 {
            let w_eff = ((br * br) >> 8) as i32;
            lut[br as usize] = (
                (256 + ((pr_delta * w_eff) >> 8)) as u32,
                (256 + ((pg_delta * w_eff) >> 8)) as u32,
                (256 + ((pb_delta * w_eff) >> 8)) as u32,
            );
        }
    }
    pack_phosphor_lut(&lut)
}

#[inline]
fn build_scanline_bloom_lut(effective_si: u32) -> [[u16; 64]; 64] {
    let mut lut = [[256u16; 64]; 64];
    if effective_si == 0 {
        return lut;
    }
    let base_depth = (effective_si * 170) / 100;
    let core_coeff = effective_si * 40;
    for (fy_bin, row) in lut.iter_mut().enumerate() {
        let fy = fy_bin * 4 + 2;
        let gap = GAP_SIN2[fy] as u32;
        let core_boost = (core_coeff * (256 - gap)) >> 16;
        let base_peak = 256 + core_boost;
        for (luma_bin, cell) in row.iter_mut().enumerate() {
            let luma = (luma_bin * 4 + 2) as u32;
            let beam_open = (luma * luma * 184) >> 16;
            let gap_depth = (base_depth * (256 - beam_open)) >> 8;
            *cell = base_peak.saturating_sub((gap_depth * gap) >> 8) as u16;
        }
    }
    lut
}

/// Fast deterministic integer hash returning a centered RF noise sample in `-amp..=amp`.
#[inline(always)]
fn rf_snow_sample(x: u32, y: u32, frame_phase: u32, amp: i32) -> i32 {
    let mut h = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263))
        .wrapping_add(frame_phase.wrapping_mul(2_246_822_519));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    let centered = (h & 0xFFFF) as i32 - 32_768;
    (centered * amp) >> 15
}

/// Exact Q10 YIQ-to-RGB reconstruction with bit-shifts (zero integer divisions).
#[inline(always)]
fn yiq_to_packed_rgb_sat<const APPLY_SAT: bool>(y: i32, i: i32, q: i32, sat_q8: i32) -> u32 {
    let i_c = i.clamp(-225_000, 225_000);
    let q_c = q.clamp(-225_000, 225_000);
    let mut r = ((y + ((979 * i_c + 636 * q_c) >> 10) + 512) >> 10).clamp(0, 255);
    let mut g = ((y + ((-279 * i_c - 663 * q_c) >> 10) + 512) >> 10).clamp(0, 255);
    let mut b = ((y + ((-1133 * i_c + 1744 * q_c) >> 10) + 512) >> 10).clamp(0, 255);
    if APPLY_SAT {
        let li = (r * 77 + g * 150 + b * 29) >> 8;
        r = (li + (((r - li) * sat_q8) >> 8)).clamp(0, 255);
        g = (li + (((g - li) * sat_q8) >> 8)).clamp(0, 255);
        b = (li + (((b - li) * sat_q8) >> 8)).clamp(0, 255);
    }
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

#[inline(always)]
fn apply_sat_packed<const APPLY_SAT: bool>(px: u32, sat_q8: i32) -> u32 {
    if !APPLY_SAT {
        return px;
    }
    let r = ((px >> 16) & 0xFF) as i32;
    let g = ((px >> 8) & 0xFF) as i32;
    let b = (px & 0xFF) as i32;
    let li = (r * 77 + g * 150 + b * 29) >> 8;
    let nr = (li + (((r - li) * sat_q8) >> 8)).clamp(0, 255) as u32;
    let ng = (li + (((g - li) * sat_q8) >> 8)).clamp(0, 255) as u32;
    let nb = (li + (((b - li) * sat_q8) >> 8)).clamp(0, 255) as u32;
    (nr << 16) | (ng << 8) | nb
}

/// Exact Q10 RGB-to-YIQ transform (306 + 601 + 117 = 1024 for exact grayscale unity).
#[inline(always)]
fn rgb_to_yiq(pixel: u32) -> (i32, i32, i32) {
    let r = ((pixel >> 16) & 0xFF) as i32;
    let g = ((pixel >> 8) & 0xFF) as i32;
    let b = (pixel & 0xFF) as i32;
    let y = 306 * r + 601 * g + 117 * b;
    let i = 610 * r - 281 * g - 329 * b;
    let q = 216 * r - 536 * g + 320 * b;
    (y, i, q)
}

/// Fast O(1)-per-sample 2-pass running-sum triangle low-pass filter (radius <= 8).
#[inline(always)]
fn box_filter_2pass_512<const RADIUS: usize, const GAIN_Q8: i32>(
    src: &[i32; ANALOG_W],
    out: &mut [i32; ANALOG_W],
) {
    debug_assert!(RADIUS <= 8);
    let w = 2 * RADIUS + 1;
    let tmp_len = ANALOG_W + 2 * RADIUS;
    let mut tmp = [0i32; ANALOG_W + 16];
    let s0 = src[0];
    let s_last = src[ANALOG_W - 1];

    let mut sum: i32 = s0 * w as i32;
    tmp[0] = sum;
    for t in 1..=2 * RADIUS {
        sum += src[t] - s0;
        tmp[t] = sum;
    }
    for t in (2 * RADIUS + 1)..ANALOG_W {
        sum += src[t] - src[t - w];
        tmp[t] = sum;
    }
    for t in ANALOG_W..tmp_len {
        sum += s_last - src[t - w];
        tmp[t] = sum;
    }

    let w2 = (w * w) as i64;
    let mul_shift_q20 = (GAIN_Q8 as i64 * ((1i64 << 20) / w2) + 128) >> 8;
    let mut sum2: i32 = 0;
    for &v in &tmp[..w] {
        sum2 += v;
    }
    out[0] = ((sum2 as i64 * mul_shift_q20) >> 20) as i32;
    for hx in 1..ANALOG_W {
        sum2 += tmp[hx + 2 * RADIUS] - tmp[hx - 1];
        out[hx] = ((sum2 as i64 * mul_shift_q20) >> 20) as i32;
    }
}

#[inline(always)]
fn modulate_ntsc_row(
    input: &[u32],
    row_y: usize,
    mode: CrtSignalMode,
    frame_phase: u32,
    is_menu: bool,
    y_in_out: &mut [i32; ANALOG_W],
    comp_out: &mut [i32; ANALOG_W],
) {
    let row_base = row_y * 256;
    let phase_idx = (row_y * 2 + (frame_phase as usize) * 2) % 3;
    let cos_row = &COS2_PHASE[phase_idx];
    let sin_row = &SIN2_PHASE[phase_idx];
    for x in 0..256usize {
        let px = unsafe { *input.get_unchecked(row_base + x) };
        let (y_in, i_in, q_in) = rgb_to_yiq(px);
        let hx = x << 1;
        y_in_out[hx] = y_in;
        y_in_out[hx + 1] = y_in;
        // COS2_PHASE/SIN2_PHASE are 2x carrier tables; shift >> 11 matches unit carrier amplitude.
        comp_out[hx] = y_in + ((i_in * cos_row[hx] + q_in * sin_row[hx]) >> 11);
        comp_out[hx + 1] = y_in + ((i_in * cos_row[hx + 1] + q_in * sin_row[hx + 1]) >> 11);
    }

    if mode == CrtSignalMode::RfChannel3 {
        let snow_amp = if is_menu { 1_640 } else { 5_320 };
        let ghost_mul: i32 = if is_menu { 28 } else { 57 };
        let c0 = comp_out[0];
        for x in (0..256usize).rev() {
            let hx = x << 1;
            let snow = rf_snow_sample(x as u32, row_y as u32, frame_phase, snow_amp);
            let src0 = if hx >= 6 { comp_out[hx - 6] } else { c0 };
            let src1 = if hx + 1 >= 6 { comp_out[hx - 5] } else { c0 };
            let g0 = ((src0 - 65_536) * ghost_mul) >> 10;
            let g1 = ((src1 - 65_536) * ghost_mul) >> 10;
            comp_out[hx + 1] = comp_out[hx + 1] + g1 + (snow >> 1) + 4_100;
            comp_out[hx] = comp_out[hx] + g0 + snow + 4_100;
        }
    }
}

const P1_GREEN_PHOSPHOR_LUT: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut y = 1usize;
    while y < 256 {
        let yu = y as u32;
        let hi = yu.saturating_sub(176);
        let r = ((yu * 18) >> 8) + ((hi * hi * 115) >> 13);
        let g = ((yu * 248) >> 8) + ((yu * yu * 14) >> 16);
        let b = ((yu * 24) >> 8) + ((hi * hi * 135) >> 13);
        let rc = if r > 255 { 255 } else { r };
        let gc = if g > 255 { 255 } else { g };
        let bc = if b > 255 { 255 } else { b };
        table[y] = (rc << 16) | (gc << 8) | bc;
        y += 1;
    }
    table
};

const P3_AMBER_PHOSPHOR_LUT: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut y = 1usize;
    while y < 256 {
        let yu = y as u32;
        let hi = yu.saturating_sub(180);
        let r = (yu * 255) >> 8;
        let g = ((yu * 158) >> 8) + ((yu * yu * 58) >> 16);
        let b = ((yu * 10) >> 8) + ((hi * hi * 130) >> 13);
        let rc = if r > 255 { 255 } else { r };
        let gc = if g > 255 { 255 } else { g };
        let bc = if b > 255 { 255 } else { b };
        table[y] = (rc << 16) | (gc << 8) | bc;
        y += 1;
    }
    table
};

/// Synthesizes a 512x240 (+1 padding row and corner pixel) analog signal buffer
/// modeling S-Video, NTSC Composite, RF Ch.03, VHS tape, Arcade RGB, 1970s B&W,
/// and monochrome P1 green / P3 amber CRT monitors.
pub fn synthesize_analog_ntsc_512x240(
    input: &[u32],
    padded_512: &mut Vec<u32>,
    mode: CrtSignalMode,
    frame_phase: u32,
    is_menu: bool,
) {
    synthesize_analog_ntsc_512x240_with_sat::<false>(
        input,
        padded_512,
        mode,
        frame_phase,
        is_menu,
        256,
    );
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn synthesize_composite_or_rf_512<const IS_RF: bool, const IS_MENU: bool, const APPLY_SAT: bool>(
    input: &[u32],
    padded_512: &mut [u32],
    mode: CrtSignalMode,
    frame_phase: u32,
    sat_q8: i32,
) {
    let mut comp_rows = [[0i32; ANALOG_W]; 3];
    let mut y_in_rows = [[0i32; ANALOG_W]; 3];
    let mut y_notch = [0i32; ANALOG_W];
    let mut y_sep = [0i32; ANALOG_W];
    let mut y_peaked = [0i32; ANALOG_W];
    let mut i_demod = [0i32; ANALOG_W];
    let mut q_demod = [0i32; ANALOG_W];
    let mut i_filt = [0i32; ANALOG_W];
    let mut q_filt = [0i32; ANALOG_W];
    let mut i_lp = [0i32; ANALOG_W];
    let mut q_lp = [0i32; ANALOG_W];

    let mut ri_prev = 0usize;
    let mut ri_curr = 1usize;
    let mut ri_next = 2usize;

    modulate_ntsc_row(
        input,
        0,
        mode,
        frame_phase,
        IS_MENU,
        &mut y_in_rows[ri_curr],
        &mut comp_rows[ri_curr],
    );
    modulate_ntsc_row(
        input,
        1,
        mode,
        frame_phase,
        IS_MENU,
        &mut y_in_rows[ri_next],
        &mut comp_rows[ri_next],
    );

    let peak_mul: i32 = if IS_MENU {
        43
    } else if IS_RF {
        85
    } else {
        102
    };

    for row_y in 0..240usize {
        let phase_idx = (row_y * 2 + (frame_phase as usize) * 2) % 3;
        let cos2_row = &COS2_PHASE[phase_idx];
        let sin2_row = &SIN2_PHASE[phase_idx];
        let prev_c = &comp_rows[ri_prev];
        let curr_c = &comp_rows[ri_curr];
        let next_c = &comp_rows[ri_next];
        let y_prev = &y_in_rows[ri_prev];
        let y_curr = &y_in_rows[ri_curr];
        let y_next = &y_in_rows[ri_next];

        let use_comb = !IS_RF && row_y > 0 && row_y < 239;

        // 1. Cycle-canceling 3-sample notch + optional 3-line phase-aligned comb (Composite)
        y_notch[0] = (curr_c[0] + curr_c[0] + curr_c[1]) / 3;
        for hx in 1..(ANALOG_W - 1) {
            let yn = (curr_c[hx - 1] + curr_c[hx] + curr_c[hx + 1]) / 3;
            y_notch[hx] = yn;
        }
        y_notch[ANALOG_W - 1] =
            (curr_c[ANALOG_W - 2] + curr_c[ANALOG_W - 1] + curr_c[ANALOG_W - 1]) / 3;

        if use_comb {
            for hx in 0..ANALOG_W {
                let yn = y_notch[hx];
                let dp = (y_prev[hx] - y_curr[hx]).abs();
                let dn = (y_next[hx] - y_curr[hx]).abs();
                let mut yd = if dp < 22_528 && dn < 22_528 {
                    let y_comb3 = (prev_c[hx] + curr_c[hx] + next_c[hx]) / 3;
                    (yn * 184 + y_comb3 * 72) >> 8
                } else {
                    yn
                };
                if IS_MENU {
                    yd = (yd * 90 + y_curr[hx] * 166) >> 8;
                }
                y_sep[hx] = yd;
            }
        } else if IS_MENU {
            for hx in 0..ANALOG_W {
                y_sep[hx] = (y_notch[hx] * 90 + y_curr[hx] * 166) >> 8;
            }
        } else {
            y_sep.copy_from_slice(&y_notch);
        }

        // 2. Mild RF tuner bandwidth rolloff + consumer jungle-IC horizontal sharpness peaking
        for hx in 0..2usize {
            let y_base = if IS_RF {
                (y_sep[hx.saturating_sub(2)]
                    + 2 * y_sep[hx.saturating_sub(1)]
                    + 2 * y_sep[hx]
                    + 2 * y_sep[hx + 1]
                    + y_sep[hx + 2])
                    >> 3
            } else {
                y_sep[hx]
            };
            let yl2 = y_sep[hx.saturating_sub(2)];
            let yr2 = y_sep[hx + 2];
            let peaking = ((2 * y_sep[hx] - yl2 - yr2) * peak_mul) >> 10;
            y_peaked[hx] = (y_base + peaking).clamp(0, 276_480);
        }
        for hx in 2..(ANALOG_W - 2) {
            let y0 = y_sep[hx];
            let yl2 = y_sep[hx - 2];
            let yr2 = y_sep[hx + 2];
            let y_base = if IS_RF {
                (yl2 + 2 * y_sep[hx - 1] + 2 * y0 + 2 * y_sep[hx + 1] + yr2) >> 3
            } else {
                y0
            };
            let peaking = ((2 * y0 - yl2 - yr2) * peak_mul) >> 10;
            y_peaked[hx] = (y_base + peaking).clamp(0, 276_480);
        }
        for hx in (ANALOG_W - 2)..ANALOG_W {
            let y_base = if IS_RF {
                (y_sep[hx - 2]
                    + 2 * y_sep[hx - 1]
                    + 2 * y_sep[hx]
                    + 2 * y_sep[(hx + 1).min(ANALOG_W - 1)]
                    + y_sep[(hx + 2).min(ANALOG_W - 1)])
                    >> 3
            } else {
                y_sep[hx]
            };
            let yl2 = y_sep[hx - 2];
            let yr2 = y_sep[(hx + 2).min(ANALOG_W - 1)];
            let peaking = ((2 * y_sep[hx] - yl2 - yr2) * peak_mul) >> 10;
            y_peaked[hx] = (y_base + peaking).clamp(0, 276_480);
        }

        // 3. Quadrature chroma demodulation from notch residual (zero `% 3`)
        for hx in 0..ANALOG_W {
            let mut res = curr_c[hx] - y_notch[hx];
            if IS_MENU {
                res = (res * 102) >> 8;
            }
            i_demod[hx] = (res * cos2_row[hx]) >> 10;
            q_demod[hx] = (res * sin2_row[hx]) >> 10;
        }

        // 3-sample cycle-canceling carrier trap (exact unity gain on flat colors)
        i_filt[0] = (i_demod[0] + i_demod[0] + i_demod[1]) / 3;
        q_filt[0] = (q_demod[0] + q_demod[0] + q_demod[1]) / 3;
        for hx in 1..(ANALOG_W - 1) {
            i_filt[hx] = (i_demod[hx - 1] + i_demod[hx] + i_demod[hx + 1]) / 3;
            q_filt[hx] = (q_demod[hx - 1] + q_demod[hx] + q_demod[hx + 1]) / 3;
        }
        i_filt[ANALOG_W - 1] =
            (i_demod[ANALOG_W - 2] + i_demod[ANALOG_W - 1] + i_demod[ANALOG_W - 1]) / 3;
        q_filt[ANALOG_W - 1] =
            (q_demod[ANALOG_W - 2] + q_demod[ANALOG_W - 1] + q_demod[ANALOG_W - 1]) / 3;

        // 4. Asymmetric I/Q chroma low-pass bleed + Q10 YIQ -> RGB reconstruction
        let out_base = row_y * ANALOG_W;
        if IS_RF {
            box_filter_2pass_512::<2, 269>(&i_filt, &mut i_lp);
            box_filter_2pass_512::<4, 269>(&q_filt, &mut q_lp);
            for hx in 0..ANALOG_W {
                unsafe {
                    *padded_512.get_unchecked_mut(out_base + hx) = yiq_to_packed_rgb_sat::<APPLY_SAT>(
                        y_peaked[hx],
                        i_lp[hx] + 2_250,
                        q_lp[hx],
                        sat_q8,
                    );
                }
            }
        } else {
            box_filter_2pass_512::<2, 276>(&i_filt, &mut i_lp);
            box_filter_2pass_512::<3, 276>(&q_filt, &mut q_lp);
            for hx in 0..ANALOG_W {
                unsafe {
                    *padded_512.get_unchecked_mut(out_base + hx) = yiq_to_packed_rgb_sat::<APPLY_SAT>(
                        y_peaked[hx],
                        i_lp[hx],
                        q_lp[hx],
                        sat_q8,
                    );
                }
            }
        }

        // Rotate 3-row ring indices instead of copying 512-element arrays.
        let old_prev = ri_prev;
        ri_prev = ri_curr;
        ri_curr = ri_next;
        ri_next = old_prev;
        if row_y + 2 < 240 {
            modulate_ntsc_row(
                input,
                row_y + 2,
                mode,
                frame_phase,
                IS_MENU,
                &mut y_in_rows[ri_next],
                &mut comp_rows[ri_next],
            );
        }
    }
}

#[inline(always)]
fn synthesize_analog_ntsc_512x240_with_sat<const APPLY_SAT: bool>(
    input: &[u32],
    padded_512: &mut Vec<u32>,
    mode: CrtSignalMode,
    frame_phase: u32,
    is_menu: bool,
    sat_q8: i32,
) {
    if input.len() < 256 * 240 || mode == CrtSignalMode::RgbPvm {
        return;
    }
    if padded_512.len() != ANALOG_PADDED_LEN {
        padded_512.resize(ANALOG_PADDED_LEN, 0);
    }

    if mode == CrtSignalMode::SVideo {
        let mut y_buf = [0i32; ANALOG_W];
        let mut i_buf = [0i32; ANALOG_W];
        let mut q_buf = [0i32; ANALOG_W];
        let mut i_lp = [0i32; ANALOG_W];
        let mut q_lp = [0i32; ANALOG_W];
        for row_y in 0..240usize {
            let row_base = row_y * 256;
            for x in 0..256usize {
                let px = unsafe { *input.get_unchecked(row_base + x) };
                let (y, i, q) = rgb_to_yiq(px);
                let hx = x << 1;
                y_buf[hx] = y;
                y_buf[hx + 1] = y;
                i_buf[hx] = i;
                i_buf[hx + 1] = i;
                q_buf[hx] = q;
                q_buf[hx + 1] = q;
            }
            box_filter_2pass_512::<1, 256>(&i_buf, &mut i_lp);
            box_filter_2pass_512::<1, 256>(&q_buf, &mut q_lp);
            let out_base = row_y * ANALOG_W;
            for hx in 0..ANALOG_W {
                let ym1 = y_buf[hx.saturating_sub(1)];
                let y0 = y_buf[hx];
                let yp1 = y_buf[(hx + 1).min(ANALOG_W - 1)];
                let y_f = if is_menu {
                    (ym1 + 14 * y0 + yp1) >> 4
                } else {
                    (ym1 + 6 * y0 + yp1) >> 3
                };
                unsafe {
                    *padded_512.get_unchecked_mut(out_base + hx) =
                        yiq_to_packed_rgb_sat::<APPLY_SAT>(y_f, i_lp[hx], q_lp[hx], sat_q8);
                }
            }
        }
    } else if mode == CrtSignalMode::ArcadeRgb {
        let mut r_buf = [0i32; ANALOG_W];
        let mut g_buf = [0i32; ANALOG_W];
        let mut b_buf = [0i32; ANALOG_W];
        for row_y in 0..240usize {
            let row_base = row_y * 256;
            for x in 0..256usize {
                let px = unsafe { *input.get_unchecked(row_base + x) };
                let r = ((px >> 16) & 0xFF) as i32;
                let g = ((px >> 8) & 0xFF) as i32;
                let b = (px & 0xFF) as i32;
                let hx = x << 1;
                r_buf[hx] = r;
                r_buf[hx + 1] = r;
                g_buf[hx] = g;
                g_buf[hx + 1] = g;
                b_buf[hx] = b;
                b_buf[hx + 1] = b;
            }
            let out_base = row_y * ANALOG_W;
            for hx in 0..ANALOG_W {
                let hm1 = hx.saturating_sub(1);
                let hp1 = (hx + 1).min(ANALOG_W - 1);
                let (rf, gf, bf) = if is_menu {
                    (
                        (r_buf[hm1] + 14 * r_buf[hx] + r_buf[hp1]) >> 4,
                        (g_buf[hm1] + 14 * g_buf[hx] + g_buf[hp1]) >> 4,
                        (b_buf[hm1] + 14 * b_buf[hx] + b_buf[hp1]) >> 4,
                    )
                } else {
                    (
                        (r_buf[hm1] + 6 * r_buf[hx] + r_buf[hp1]) >> 3,
                        (g_buf[hm1] + 6 * g_buf[hx] + g_buf[hp1]) >> 3,
                        (b_buf[hm1] + 6 * b_buf[hx] + b_buf[hp1]) >> 3,
                    )
                };
                // Coin-op high-voltage RGB drive: vivid primary punch (+14%) and subtle warm red highlight lift.
                let luma = (rf * 77 + gf * 150 + bf * 29) >> 8;
                let arcade_sat_q8 = 292i32;
                let mut r_out = luma + (((rf - luma) * arcade_sat_q8) >> 8);
                let g_out = luma + (((gf - luma) * arcade_sat_q8) >> 8);
                let b_out = luma + (((bf - luma) * arcade_sat_q8) >> 8);
                r_out += (r_out * 8) >> 8;
                let px = pack_rgb_unchecked(
                    r_out.clamp(0, 255) as u32,
                    g_out.clamp(0, 255) as u32,
                    b_out.clamp(0, 255) as u32,
                );
                unsafe {
                    *padded_512.get_unchecked_mut(out_base + hx) =
                        apply_sat_packed::<APPLY_SAT>(px, sat_q8);
                }
            }
        }
    } else if mode == CrtSignalMode::VhsTape {
        let mut y_buf = [0i32; ANALOG_W];
        let mut i_buf = [0i32; ANALOG_W];
        let mut q_buf = [0i32; ANALOG_W];
        let mut y_shifted = [0i32; ANALOG_W];
        let mut i_shifted = [0i32; ANALOG_W];
        let mut q_shifted = [0i32; ANALOG_W];
        let mut y_lp = [0i32; ANALOG_W];
        let mut i_lp = [0i32; ANALOG_W];
        let mut q_lp = [0i32; ANALOG_W];
        let grain_amp = if is_menu { 350 } else { 1_300 };
        let ring_mul = if is_menu { 44 } else { 124 };
        let chroma_delay = if is_menu { 1usize } else { 3usize };
        for row_y in 0..240usize {
            let row_base = row_y * 256;
            for x in 0..256usize {
                let px = unsafe { *input.get_unchecked(row_base + x) };
                let (y, i, q) = rgb_to_yiq(px);
                let grain = rf_snow_sample(x as u32, row_y as u32, frame_phase, grain_amp);
                let hx = x << 1;
                y_buf[hx] = y + grain;
                y_buf[hx + 1] = y + (grain >> 1);
                i_buf[hx] = i;
                i_buf[hx + 1] = i;
                q_buf[hx] = q;
                q_buf[hx + 1] = q;
            }
            let (y_src, i_src, q_src) = if !is_menu && row_y >= 235 {
                let skew = ((row_y - 234) + ((frame_phase as usize) & 1)).min(5);
                for hx in 0..ANALOG_W {
                    let src_x = hx.saturating_sub(skew);
                    y_shifted[hx] = y_buf[src_x];
                    i_shifted[hx] = i_buf[src_x];
                    q_shifted[hx] = q_buf[src_x];
                }
                (&y_shifted, &i_shifted, &q_shifted)
            } else {
                (&y_buf, &i_buf, &q_buf)
            };
            for hx in 0..2 {
                y_lp[hx] = (y_src[hx.saturating_sub(2)]
                    + 2 * y_src[hx.saturating_sub(1)]
                    + 2 * y_src[hx]
                    + 2 * y_src[hx + 1]
                    + y_src[hx + 2])
                    >> 3;
            }
            for hx in 2..(ANALOG_W - 2) {
                y_lp[hx] = (y_src[hx - 2]
                    + 2 * y_src[hx - 1]
                    + 2 * y_src[hx]
                    + 2 * y_src[hx + 1]
                    + y_src[hx + 2])
                    >> 3;
            }
            for hx in (ANALOG_W - 2)..ANALOG_W {
                y_lp[hx] = (y_src[hx - 2]
                    + 2 * y_src[hx - 1]
                    + 2 * y_src[hx]
                    + 2 * y_src[(hx + 1).min(ANALOG_W - 1)]
                    + y_src[(hx + 2).min(ANALOG_W - 1)])
                    >> 3;
            }
            box_filter_2pass_512::<5, 272>(i_src, &mut i_lp);
            box_filter_2pass_512::<6, 272>(q_src, &mut q_lp);
            let out_base = row_y * ANALOG_W;
            for hx in 0..ANALOG_W {
                let ring = ((2 * y_lp[hx]
                    - y_lp[hx.saturating_sub(3)]
                    - y_lp[(hx + 3).min(ANALOG_W - 1)])
                    * ring_mul)
                    >> 10;
                let y_out = (y_lp[hx] + ring).clamp(0, 276_480);
                let chx = hx.saturating_sub(chroma_delay);
                unsafe {
                    *padded_512.get_unchecked_mut(out_base + hx) =
                        yiq_to_packed_rgb_sat::<APPLY_SAT>(y_out, i_lp[chx], q_lp[chx], sat_q8);
                }
            }
        }
    } else if matches!(
        mode,
        CrtSignalMode::GreenPhosphor | CrtSignalMode::AmberPhosphor
    ) {
        let lut = if mode == CrtSignalMode::GreenPhosphor {
            &P1_GREEN_PHOSPHOR_LUT
        } else {
            &P3_AMBER_PHOSPHOR_LUT
        };
        let mut y_buf = [0i32; ANALOG_W];
        for row_y in 0..240usize {
            let row_base = row_y * 256;
            for x in 0..256usize {
                let px = unsafe { *input.get_unchecked(row_base + x) };
                let (y, _, _) = rgb_to_yiq(px);
                let hx = x << 1;
                y_buf[hx] = y;
                y_buf[hx + 1] = y;
            }
            let out_base = row_y * ANALOG_W;
            for hx in 0..ANALOG_W {
                let ym1 = y_buf[hx.saturating_sub(1)];
                let y0 = y_buf[hx];
                let yp1 = y_buf[(hx + 1).min(ANALOG_W - 1)];
                let y_f = if is_menu {
                    (ym1 + 14 * y0 + yp1) >> 4
                } else {
                    (ym1 + 6 * y0 + yp1) >> 3
                };
                let y8 = (y_f >> 10).clamp(0, 255) as usize;
                unsafe {
                    *padded_512.get_unchecked_mut(out_base + hx) =
                        apply_sat_packed::<APPLY_SAT>(lut[y8], sat_q8);
                }
            }
        }
    } else if mode == CrtSignalMode::Bw1970sTv {
        let mut y_in_row = [0i32; ANALOG_W];
        let mut comp_row = [0i32; ANALOG_W];
        let mut y_det = [0i32; ANALOG_W];
        let peak_mul: i32 = if is_menu { 36 } else { 76 };
        for row_y in 0..240usize {
            modulate_ntsc_row(
                input,
                row_y,
                CrtSignalMode::RfChannel3,
                frame_phase,
                is_menu,
                &mut y_in_row,
                &mut comp_row,
            );
            for hx in 0..ANALOG_W {
                let cm1 = comp_row[hx.saturating_sub(1)];
                let c0 = comp_row[hx];
                let cp1 = comp_row[(hx + 1).min(ANALOG_W - 1)];
                let yn = (cm1 + c0 + cp1) / 3;
                let yd = if is_menu {
                    (yn * 230 + c0 * 26) >> 8
                } else {
                    (yn * 204 + c0 * 52) >> 8
                };
                y_det[hx] = (yd - 2_400).clamp(0, 261_120);
            }
            let out_base = row_y * ANALOG_W;
            for hx in 0..ANALOG_W {
                let yl2 = y_det[hx.saturating_sub(2)];
                let yr2 = y_det[(hx + 2).min(ANALOG_W - 1)];
                let peaking = ((2 * y_det[hx] - yl2 - yr2) * peak_mul) >> 10;
                let y_p = (y_det[hx] + peaking).clamp(0, 261_120);
                let y8 = (y_p >> 10).clamp(0, 255) as u32;
                // P4 cool-silver monochrome CRT phosphor.
                let r = (y8 * 244) >> 8;
                let g = (y8 * 251) >> 8;
                let b = ((y8 * 266) >> 8).min(255);
                unsafe {
                    *padded_512.get_unchecked_mut(out_base + hx) =
                        apply_sat_packed::<APPLY_SAT>(pack_rgb_unchecked(r, g, b), sat_q8);
                }
            }
        }
    } else if mode == CrtSignalMode::RfChannel3 {
        if is_menu {
            synthesize_composite_or_rf_512::<true, true, APPLY_SAT>(
                input,
                padded_512,
                mode,
                frame_phase,
                sat_q8,
            );
        } else {
            synthesize_composite_or_rf_512::<true, false, APPLY_SAT>(
                input,
                padded_512,
                mode,
                frame_phase,
                sat_q8,
            );
        }
    } else if is_menu {
        synthesize_composite_or_rf_512::<false, true, APPLY_SAT>(
            input,
            padded_512,
            mode,
            frame_phase,
            sat_q8,
        );
    } else {
        synthesize_composite_or_rf_512::<false, false, APPLY_SAT>(
            input,
            padded_512,
            mode,
            frame_phase,
            sat_q8,
        );
    }

    // Populate bottom duplicate row and trailing corner pixel for branchless bilinear taps.
    let base_len = ANALOG_W * 240;
    let last_start = ANALOG_W * 239;
    let (src_part, dst_part) = padded_512.split_at_mut(base_len);
    let last_row = &src_part[last_start..base_len];
    dst_part[..ANALOG_W].copy_from_slice(last_row);
    dst_part[ANALOG_W] = last_row[ANALOG_W - 1];
}

#[inline]
fn apply_saturation_in_place(buf: &mut [u32], sat_q8: i32) {
    if sat_q8 == 256 {
        return;
    }
    for px in buf.iter_mut() {
        *px = apply_sat_packed::<true>(*px, sat_q8);
    }
}

#[inline]
fn apply_blur_3tap_512_in_place(buf: &mut [u32], blur_center: u32, blur_side: u32) {
    if blur_side == 0 || buf.len() < ANALOG_W * 241 {
        return;
    }
    let mut row_src = [0u32; ANALOG_W];
    for row_y in 0..240usize {
        let base = row_y * ANALOG_W;
        row_src.copy_from_slice(&buf[base..base + ANALOG_W]);
        for hx in 2..(ANALOG_W - 2) {
            let c = row_src[hx];
            let (rr, gg, bb) = apply_blur_3tap(
                (c >> 16) & 0xFF,
                (c >> 8) & 0xFF,
                c & 0xFF,
                row_src[hx - 2],
                row_src[hx + 2],
                blur_center,
                blur_side,
            );
            buf[base + hx] = pack_rgb_unchecked(rr, gg, bb);
        }
    }
    let base_len = ANALOG_W * 240;
    let last_start = ANALOG_W * 239;
    let (src_part, dst_part) = buf.split_at_mut(base_len);
    let last_row = &src_part[last_start..base_len];
    dst_part[..ANALOG_W].copy_from_slice(last_row);
    if dst_part.len() > ANALOG_W {
        dst_part[ANALOG_W] = last_row[ANALOG_W - 1];
    }
}

#[inline]
fn build_gamma_lut_1024(gamma_lut: &[u8; 256]) -> [u8; 1024] {
    let mut lut = [gamma_lut[255]; 1024];
    lut[..256].copy_from_slice(gamma_lut);
    lut
}

const SWAR_LIFT_ONES: u64 = (1u64 << 48) | (1u64 << 28) | (1u64 << 8);

#[inline(always)]
fn pack_mask_u64(mr: u16, mg: u16, mb: u16) -> u64 {
    ((mr as u64) << 40) | ((mg as u64) << 20) | (mb as u64)
}

#[inline(always)]
fn apply_swar_mask_lift(r: u32, g: u32, b: u32, packed_mask: u64, lift: u32) -> (u32, u32, u32) {
    let inv = 256 - lift;
    let lifted = packed_mask * (inv as u64) + (lift as u64) * SWAR_LIFT_ONES;
    let mr = ((lifted >> 48) & 0x1FF) as u32;
    let mg = ((lifted >> 28) & 0x1FF) as u32;
    let mb = ((lifted >> 8) & 0x1FF) as u32;
    ((r * mr) >> 8, (g * mg) >> 8, (b * mb) >> 8)
}

#[inline(always)]
fn scale_flat_source_row_signal_512(
    src_buf: &[u32],
    x_coords: &[PackedCrtCoord],
    src_y: usize,
    row_rb: &mut [u32; SCREEN_W],
    row_g: &mut [u32; SCREEN_W],
) {
    let base_offset = src_y * ANALOG_W;
    for dst_x in 0..SCREEN_W {
        let coord = unsafe { *x_coords.get_unchecked(dst_x) };
        let hx0 = (((coord.src_offset & 0xFF) as usize) << 1) | ((coord.frac_x >> 7) as usize);
        let hfx = ((coord.frac_x as u32) << 1) & 0xFF;
        let p0 = unsafe { *src_buf.get_unchecked(base_offset + hx0) };
        if hfx == 0 {
            unsafe {
                *row_rb.get_unchecked_mut(dst_x) = p0 & 0x00FF00FF;
                *row_g.get_unchecked_mut(dst_x) = ((p0 >> 8) & 0xFF) << 8;
            }
        } else {
            let p1 = unsafe { *src_buf.get_unchecked(base_offset + hx0 + 1) };
            let inv_fx = 256 - hfx;
            let rb = (((p0 & 0x00FF00FF) * inv_fx + (p1 & 0x00FF00FF) * hfx) >> 8) & 0x00FF00FF;
            let g = ((p0 >> 8) & 0xFF) * inv_fx + ((p1 >> 8) & 0xFF) * hfx;
            unsafe {
                *row_rb.get_unchecked_mut(dst_x) = rb;
                *row_g.get_unchecked_mut(dst_x) = g;
            }
        }
    }
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn crt_filter_signal_flat<const USE_ANALOG_512: bool, const USE_MASK: bool>(
    src_buf: &[u32],
    output: &mut [u32],
    vignette_table: &[u16],
    packed_dt: &PackedDistortionTable,
    packed_phosphor: &[u64; 256],
    scan_lut: &[[u16; 64]; 64],
    mask_tile: &[(u16, u16, u16)],
    gamma_lut_1024: &[u8; 1024],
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
        let fy_raw = row_coord.frac_y;
        let fy_s = unsafe { *SCURVE_U8.get_unchecked(fy_raw as usize) } as u32;
        let scan_row = unsafe { scan_lut.get_unchecked((fy_raw >> 2) as usize) };

        if top_src != src_y0 {
            if bottom_src == src_y0 {
                let old_top_src = top_src;
                std::mem::swap(&mut top_rb, &mut bottom_rb);
                std::mem::swap(&mut top_g, &mut bottom_g);
                top_src = src_y0;
                bottom_src = old_top_src;
            } else {
                if USE_ANALOG_512 {
                    scale_flat_source_row_signal_512(
                        src_buf,
                        x_coords,
                        src_y0,
                        &mut top_rb,
                        &mut top_g,
                    );
                } else {
                    scale_flat_source_row_packed(
                        src_buf,
                        x_coords,
                        src_y0,
                        &mut top_rb,
                        &mut top_g,
                    );
                }
                top_src = src_y0;
            }
        }

        if bottom_src != src_y1 {
            if USE_ANALOG_512 {
                scale_flat_source_row_signal_512(
                    src_buf,
                    x_coords,
                    src_y1,
                    &mut bottom_rb,
                    &mut bottom_g,
                );
            } else {
                scale_flat_source_row_packed(
                    src_buf,
                    x_coords,
                    src_y1,
                    &mut bottom_rb,
                    &mut bottom_g,
                );
            }
            bottom_src = src_y1;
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

        let output_row = &mut output[dst_row..dst_row + SCREEN_W];
        let vig_row = &vignette_table[dst_row..dst_row + SCREEN_W];
        for dst_x in 0..SCREEN_W {
            let (mut r, mut g, mut b) = blend_flat_rows_rgb(
                unsafe { *top_rb.get_unchecked(dst_x) },
                unsafe { *bottom_rb.get_unchecked(dst_x) },
                unsafe { *top_g.get_unchecked(dst_x) },
                unsafe { *bottom_g.get_unchecked(dst_x) },
                fy_s,
            );
            let luma = (r * 77 + g * 150 + b * 29) >> 8;
            let scan_mul = unsafe { *scan_row.get_unchecked((luma >> 2) as usize) } as u32;
            let vig = unsafe { *vig_row.get_unchecked(dst_x) } as u32;
            let sv = (scan_mul * vig) >> 8;
            let packed_p = unsafe { *packed_phosphor.get_unchecked(luma as usize) };
            (r, g, b) = apply_packed_phosphor_sv(r, g, b, packed_p, sv);

            if USE_MASK {
                let (mr_raw, mg_raw, mb_raw) =
                    unsafe { *mask_tile.get_unchecked(mask_row_offset + dst_x) };
                if luma <= 184 {
                    (r, g, b) = apply_mask(r, g, b, mr_raw, mg_raw, mb_raw);
                } else {
                    let lift = unsafe { *MASK_LIFT_LUT.get_unchecked(luma as usize) } as u32;
                    let packed_m = pack_mask_u64(mr_raw, mg_raw, mb_raw);
                    (r, g, b) = apply_swar_mask_lift(r, g, b, packed_m, lift);
                }
            }

            let gr = unsafe { *gamma_lut_1024.get_unchecked((r & 1023) as usize) } as u32;
            let gg = unsafe { *gamma_lut_1024.get_unchecked((g & 1023) as usize) } as u32;
            let gb = unsafe { *gamma_lut_1024.get_unchecked((b & 1023) as usize) } as u32;
            unsafe {
                *output_row.get_unchecked_mut(dst_x) = pack_rgb_unchecked(gr, gg, gb);
            }
        }
    }
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn crt_filter_signal_inner<
    const USE_ANALOG_512: bool,
    const USE_MASK: bool,
    const USE_BLUR: bool,
>(
    src_buf: &[u32],
    output: &mut [u32],
    vignette_table: &[u16],
    packed_dt: &PackedDistortionTable,
    packed_phosphor: &[u64; 256],
    scan_lut: &[[u16; 64]; 64],
    blur_center: u32,
    blur_side: u32,
    mask_tile: &[(u16, u16, u16)],
    gamma_lut_1024: &[u8; 1024],
) {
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

                let out_slice = &mut chunk_output[out_row..out_row + SCREEN_W];
                if !has_interior_gaps {
                    for dst_x in x_start..x_end {
                        let table_idx = dst_row + dst_x;
                        let bcoord = unsafe { *packed_dt.baked_signal.get_unchecked(table_idx) };
                        let fy_s = bcoord.fy_s as u32;

                        let (mut r, mut g, mut b) = if USE_ANALOG_512 {
                            let off = bcoord.off512 as usize;
                            let p00 = unsafe { *src_buf.get_unchecked(off) };
                            let p10 = unsafe { *src_buf.get_unchecked(off + 1) };
                            let p01 = unsafe { *src_buf.get_unchecked(off + ANALOG_W) };
                            let p11 = unsafe { *src_buf.get_unchecked(off + ANALOG_W + 1) };
                            let (mut rr, mut gg, mut bb) =
                                blend_bilinear_rgb(p00, p10, p01, p11, bcoord.hfx as u32, fy_s);
                            if USE_BLUR {
                                let hx0 = off & 511;
                                if hx0 > 1 && hx0 < ANALOG_W - 2 {
                                    let left = unsafe { *src_buf.get_unchecked(off - 2) };
                                    let right = unsafe { *src_buf.get_unchecked(off + 2) };
                                    (rr, gg, bb) = apply_blur_3tap(
                                        rr,
                                        gg,
                                        bb,
                                        left,
                                        right,
                                        blur_center,
                                        blur_side,
                                    );
                                }
                            }
                            (rr, gg, bb)
                        } else {
                            let off = (bcoord.off512 >> 1) as usize;
                            let p00 = unsafe { *src_buf.get_unchecked(off) };
                            let p10 = unsafe { *src_buf.get_unchecked(off + 1) };
                            let p01 = unsafe { *src_buf.get_unchecked(off + 256) };
                            let p11 = unsafe { *src_buf.get_unchecked(off + 257) };
                            let (mut rr, mut gg, mut bb) =
                                blend_bilinear_rgb(p00, p10, p01, p11, bcoord.fx256 as u32, fy_s);
                            if USE_BLUR {
                                let src_x0 = off & 0xFF;
                                if src_x0 > 0 && src_x0 < 255 {
                                    let left = unsafe { *src_buf.get_unchecked(off - 1) };
                                    (rr, gg, bb) = apply_blur_3tap(
                                        rr,
                                        gg,
                                        bb,
                                        left,
                                        p10,
                                        blur_center,
                                        blur_side,
                                    );
                                }
                            }
                            (rr, gg, bb)
                        };

                        let luma = (r * 77 + g * 150 + b * 29) >> 8;
                        let scan_mul = unsafe {
                            *scan_lut
                                .get_unchecked(bcoord.scan_y as usize)
                                .get_unchecked((luma >> 2) as usize)
                        } as u32;
                        let vig = unsafe { *vignette_table.get_unchecked(table_idx) } as u32;
                        let sv = (scan_mul * vig) >> 8;
                        let packed_p = unsafe { *packed_phosphor.get_unchecked(luma as usize) };
                        (r, g, b) = apply_packed_phosphor_sv(r, g, b, packed_p, sv);

                        if USE_MASK {
                            let (mr_raw, mg_raw, mb_raw) =
                                unsafe { *mask_tile.get_unchecked(mask_row_offset + dst_x) };
                            if luma <= 184 {
                                (r, g, b) = apply_mask(r, g, b, mr_raw, mg_raw, mb_raw);
                            } else {
                                let lift =
                                    unsafe { *MASK_LIFT_LUT.get_unchecked(luma as usize) } as u32;
                                let packed_m = pack_mask_u64(mr_raw, mg_raw, mb_raw);
                                (r, g, b) = apply_swar_mask_lift(r, g, b, packed_m, lift);
                            }
                        }

                        let gr =
                            unsafe { *gamma_lut_1024.get_unchecked((r & 1023) as usize) } as u32;
                        let gg =
                            unsafe { *gamma_lut_1024.get_unchecked((g & 1023) as usize) } as u32;
                        let gb =
                            unsafe { *gamma_lut_1024.get_unchecked((b & 1023) as usize) } as u32;
                        unsafe {
                            *out_slice.get_unchecked_mut(dst_x) = pack_rgb_unchecked(gr, gg, gb);
                        }
                    }
                } else {
                    for dst_x in x_start..x_end {
                        let table_idx = dst_row + dst_x;
                        let bcoord = unsafe { *packed_dt.baked_signal.get_unchecked(table_idx) };
                        if bcoord.off512 == u32::MAX {
                            unsafe {
                                *out_slice.get_unchecked_mut(dst_x) = 0;
                            }
                            continue;
                        }

                        let fy_s = bcoord.fy_s as u32;

                        let (mut r, mut g, mut b) = if USE_ANALOG_512 {
                            let off = bcoord.off512 as usize;
                            let p00 = unsafe { *src_buf.get_unchecked(off) };
                            let p10 = unsafe { *src_buf.get_unchecked(off + 1) };
                            let p01 = unsafe { *src_buf.get_unchecked(off + ANALOG_W) };
                            let p11 = unsafe { *src_buf.get_unchecked(off + ANALOG_W + 1) };
                            let (mut rr, mut gg, mut bb) =
                                blend_bilinear_rgb(p00, p10, p01, p11, bcoord.hfx as u32, fy_s);
                            if USE_BLUR {
                                let hx0 = off & 511;
                                if hx0 > 1 && hx0 < ANALOG_W - 2 {
                                    let left = unsafe { *src_buf.get_unchecked(off - 2) };
                                    let right = unsafe { *src_buf.get_unchecked(off + 2) };
                                    (rr, gg, bb) = apply_blur_3tap(
                                        rr,
                                        gg,
                                        bb,
                                        left,
                                        right,
                                        blur_center,
                                        blur_side,
                                    );
                                }
                            }
                            (rr, gg, bb)
                        } else {
                            let off = (bcoord.off512 >> 1) as usize;
                            let p00 = unsafe { *src_buf.get_unchecked(off) };
                            let p10 = unsafe { *src_buf.get_unchecked(off + 1) };
                            let p01 = unsafe { *src_buf.get_unchecked(off + 256) };
                            let p11 = unsafe { *src_buf.get_unchecked(off + 257) };
                            let (mut rr, mut gg, mut bb) =
                                blend_bilinear_rgb(p00, p10, p01, p11, bcoord.fx256 as u32, fy_s);
                            if USE_BLUR {
                                let src_x0 = off & 0xFF;
                                if src_x0 > 0 && src_x0 < 255 {
                                    let left = unsafe { *src_buf.get_unchecked(off - 1) };
                                    (rr, gg, bb) = apply_blur_3tap(
                                        rr,
                                        gg,
                                        bb,
                                        left,
                                        p10,
                                        blur_center,
                                        blur_side,
                                    );
                                }
                            }
                            (rr, gg, bb)
                        };

                        let luma = (r * 77 + g * 150 + b * 29) >> 8;
                        let scan_mul = unsafe {
                            *scan_lut
                                .get_unchecked(bcoord.scan_y as usize)
                                .get_unchecked((luma >> 2) as usize)
                        } as u32;
                        let vig = unsafe { *vignette_table.get_unchecked(table_idx) } as u32;
                        let sv = (scan_mul * vig) >> 8;
                        let packed_p = unsafe { *packed_phosphor.get_unchecked(luma as usize) };
                        (r, g, b) = apply_packed_phosphor_sv(r, g, b, packed_p, sv);

                        if USE_MASK {
                            let (mr_raw, mg_raw, mb_raw) =
                                unsafe { *mask_tile.get_unchecked(mask_row_offset + dst_x) };
                            if luma <= 184 {
                                (r, g, b) = apply_mask(r, g, b, mr_raw, mg_raw, mb_raw);
                            } else {
                                let lift =
                                    unsafe { *MASK_LIFT_LUT.get_unchecked(luma as usize) } as u32;
                                let packed_m = pack_mask_u64(mr_raw, mg_raw, mb_raw);
                                (r, g, b) = apply_swar_mask_lift(r, g, b, packed_m, lift);
                            }
                        }

                        let gr =
                            unsafe { *gamma_lut_1024.get_unchecked((r & 1023) as usize) } as u32;
                        let gg =
                            unsafe { *gamma_lut_1024.get_unchecked((g & 1023) as usize) } as u32;
                        let gb =
                            unsafe { *gamma_lut_1024.get_unchecked((b & 1023) as usize) } as u32;
                        unsafe {
                            *out_slice.get_unchecked_mut(dst_x) = pack_rgb_unchecked(gr, gg, gb);
                        }
                    }
                }
            }
        });
}

#[allow(clippy::too_many_arguments)]
#[cfg(test)]
fn crt_filter_signal_packed_scalar(
    input: &[u32],
    padded_input_256: &mut Vec<u32>,
    analog_padded_512: &mut Vec<u32>,
    output: &mut Vec<u32>,
    vignette_table: &[u16],
    packed_dt: &PackedDistortionTable,
    crt_cfg: &CrtConfig,
    mask_tile: &[(u16, u16, u16)],
    frame_phase: u32,
    is_menu: bool,
) {
    crt_filter_signal_packed_body(
        input,
        padded_input_256,
        analog_padded_512,
        output,
        vignette_table,
        packed_dt,
        crt_cfg,
        mask_tile,
        frame_phase,
        is_menu,
    );
}

#[cfg(not(test))]
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn crt_filter_signal_packed_scalar(
    input: &[u32],
    padded_input_256: &mut Vec<u32>,
    analog_padded_512: &mut Vec<u32>,
    output: &mut Vec<u32>,
    vignette_table: &[u16],
    packed_dt: &PackedDistortionTable,
    crt_cfg: &CrtConfig,
    mask_tile: &[(u16, u16, u16)],
    frame_phase: u32,
    is_menu: bool,
) {
    crt_filter_signal_packed_body(
        input,
        padded_input_256,
        analog_padded_512,
        output,
        vignette_table,
        packed_dt,
        crt_cfg,
        mask_tile,
        frame_phase,
        is_menu,
    );
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,bmi2")]
#[allow(clippy::too_many_arguments)]
unsafe fn crt_filter_signal_packed_avx2(
    input: &[u32],
    padded_input_256: &mut Vec<u32>,
    analog_padded_512: &mut Vec<u32>,
    output: &mut Vec<u32>,
    vignette_table: &[u16],
    packed_dt: &PackedDistortionTable,
    crt_cfg: &CrtConfig,
    mask_tile: &[(u16, u16, u16)],
    frame_phase: u32,
    is_menu: bool,
) {
    crt_filter_signal_packed_body(
        input,
        padded_input_256,
        analog_padded_512,
        output,
        vignette_table,
        packed_dt,
        crt_cfg,
        mask_tile,
        frame_phase,
        is_menu,
    );
}

/// Signal-aware CRT filter with hardware-ratio 512x240 analog NTSC/RF/S-Video/VHS/
/// Arcade RGB/monochrome synthesis, curved 240p beam-blooming scanlines, and highlight mask bloom.
#[allow(clippy::too_many_arguments)]
pub fn crt_filter_signal_packed(
    input: &[u32],
    padded_input_256: &mut Vec<u32>,
    analog_padded_512: &mut Vec<u32>,
    output: &mut Vec<u32>,
    vignette_table: &[u16],
    packed_dt: &PackedDistortionTable,
    crt_cfg: &CrtConfig,
    mask_tile: &[(u16, u16, u16)],
    frame_phase: u32,
    is_menu: bool,
) {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2")
            && std::arch::is_x86_feature_detected!("bmi2")
        {
            unsafe {
                crt_filter_signal_packed_avx2(
                    input,
                    padded_input_256,
                    analog_padded_512,
                    output,
                    vignette_table,
                    packed_dt,
                    crt_cfg,
                    mask_tile,
                    frame_phase,
                    is_menu,
                );
            }
            return;
        }
    }
    crt_filter_signal_packed_scalar(
        input,
        padded_input_256,
        analog_padded_512,
        output,
        vignette_table,
        packed_dt,
        crt_cfg,
        mask_tile,
        frame_phase,
        is_menu,
    );
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn crt_filter_signal_packed_body(
    input: &[u32],
    padded_input_256: &mut Vec<u32>,
    analog_padded_512: &mut Vec<u32>,
    output: &mut Vec<u32>,
    vignette_table: &[u16],
    packed_dt: &PackedDistortionTable,
    crt_cfg: &CrtConfig,
    mask_tile: &[(u16, u16, u16)],
    frame_phase: u32,
    is_menu: bool,
) {
    output.resize(SCREEN_W * SCREEN_H, 0);
    if input.len() < 256 * 240
        || vignette_table.len() < SCREEN_W * SCREEN_H
        || packed_dt.coords.len() < SCREEN_W * SCREEN_H
        || packed_dt.baked_signal.len() < SCREEN_W * SCREEN_H
        || packed_dt.row_spans.len() < SCREEN_H
    {
        return;
    }

    let blur_side = (25u32 * crt_cfg.blur_amount as u32) / 40;
    let blur_center = 256 - blur_side * 2;
    let use_blur = blur_side > 0;
    let is_mono = crt_cfg.signal_mode.is_monochrome();
    let use_mask = !is_mono
        && crt_cfg.mask_mode != CrtMaskMode::Off
        && mask_tile.len() >= SCREEN_W * MASK_TILE_ROWS;

    let effective_warmth = if is_mono {
        0
    } else {
        let warmth_bonus = match crt_cfg.signal_mode {
            CrtSignalMode::RfChannel3 => 10,
            CrtSignalMode::VhsTape => 8,
            CrtSignalMode::NtscComposite => 4,
            CrtSignalMode::ArcadeRgb => 3,
            CrtSignalMode::SVideo
            | CrtSignalMode::RgbPvm
            | CrtSignalMode::Bw1970sTv
            | CrtSignalMode::GreenPhosphor
            | CrtSignalMode::AmberPhosphor => 0,
        };
        (crt_cfg.phosphor_warmth as u32 + warmth_bonus).min(100)
    };
    let sat_q8: i32 = if is_mono || crt_cfg.color_saturation == 0 {
        256
    } else {
        (256 + (crt_cfg.color_saturation.clamp(-50, 50) as i32 * 256) / 50).max(0)
    };
    let si = (crt_cfg.scanline_intensity as u32).min(100);
    let effective_si = if is_menu { (si * 68) / 100 } else { si };
    let brightness = crt_cfg.brightness as i32;
    let contrast = crt_cfg.contrast as i32;

    struct CachedSignalLuts {
        gamma_key: Option<(i32, i32)>,
        gamma_lut_1024: [u8; 1024],
        warmth_key: Option<u32>,
        packed_phosphor: [u64; 256],
        scan_key: Option<u32>,
        scan_lut: [[u16; 64]; 64],
    }

    impl CachedSignalLuts {
        const fn new() -> Self {
            Self {
                gamma_key: None,
                gamma_lut_1024: [0u8; 1024],
                warmth_key: None,
                packed_phosphor: [0u64; 256],
                scan_key: None,
                scan_lut: [[0u16; 64]; 64],
            }
        }
    }

    thread_local! {
        static SIGNAL_LUT_CACHE: std::cell::RefCell<[CachedSignalLuts; 2]> =
            const { std::cell::RefCell::new([CachedSignalLuts::new(), CachedSignalLuts::new()]) };
    }

    let slot_idx = usize::from(is_menu);
    SIGNAL_LUT_CACHE.with(|cache| {
        let mut slots = cache.borrow_mut();
        let slot = &mut slots[slot_idx];
        if slot.gamma_key != Some((brightness, contrast)) {
            let gamma_lut = build_analog_gamma_lut(brightness, contrast);
            slot.gamma_lut_1024 = build_gamma_lut_1024(&gamma_lut);
            slot.gamma_key = Some((brightness, contrast));
        }
        if slot.warmth_key != Some(effective_warmth) {
            slot.packed_phosphor = build_analog_phosphor_lut_packed(effective_warmth);
            slot.warmth_key = Some(effective_warmth);
        }
        if slot.scan_key != Some(effective_si) {
            slot.scan_lut = build_scanline_bloom_lut(effective_si);
            slot.scan_key = Some(effective_si);
        }
        let gamma_lut_1024 = &slot.gamma_lut_1024;
        let packed_phosphor = &slot.packed_phosphor;
        let scan_lut = &slot.scan_lut;

        if crt_cfg.signal_mode == CrtSignalMode::RgbPvm {
            fill_padded_crt_input(input, padded_input_256);
            apply_saturation_in_place(padded_input_256, sat_q8);
            if !use_blur && packed_dt.is_flat {
                if use_mask {
                    crt_filter_signal_flat::<false, true>(
                        padded_input_256,
                        output,
                        vignette_table,
                        packed_dt,
                        packed_phosphor,
                        scan_lut,
                        mask_tile,
                        gamma_lut_1024,
                    );
                } else {
                    crt_filter_signal_flat::<false, false>(
                        padded_input_256,
                        output,
                        vignette_table,
                        packed_dt,
                        packed_phosphor,
                        scan_lut,
                        mask_tile,
                        gamma_lut_1024,
                    );
                }
                return;
            }
            match (use_mask, use_blur) {
                (true, true) => crt_filter_signal_inner::<false, true, true>(
                    padded_input_256,
                    output,
                    vignette_table,
                    packed_dt,
                    packed_phosphor,
                    scan_lut,
                    blur_center,
                    blur_side,
                    mask_tile,
                    gamma_lut_1024,
                ),
                (true, false) => crt_filter_signal_inner::<false, true, false>(
                    padded_input_256,
                    output,
                    vignette_table,
                    packed_dt,
                    packed_phosphor,
                    scan_lut,
                    blur_center,
                    blur_side,
                    mask_tile,
                    gamma_lut_1024,
                ),
                (false, true) => crt_filter_signal_inner::<false, false, true>(
                    padded_input_256,
                    output,
                    vignette_table,
                    packed_dt,
                    packed_phosphor,
                    scan_lut,
                    blur_center,
                    blur_side,
                    mask_tile,
                    gamma_lut_1024,
                ),
                (false, false) => crt_filter_signal_inner::<false, false, false>(
                    padded_input_256,
                    output,
                    vignette_table,
                    packed_dt,
                    packed_phosphor,
                    scan_lut,
                    blur_center,
                    blur_side,
                    mask_tile,
                    gamma_lut_1024,
                ),
            }
        } else {
            if sat_q8 == 256 {
                synthesize_analog_ntsc_512x240_with_sat::<false>(
                    input,
                    analog_padded_512,
                    crt_cfg.signal_mode,
                    frame_phase,
                    is_menu,
                    256,
                );
            } else {
                synthesize_analog_ntsc_512x240_with_sat::<true>(
                    input,
                    analog_padded_512,
                    crt_cfg.signal_mode,
                    frame_phase,
                    is_menu,
                    sat_q8,
                );
            }
            if use_blur {
                apply_blur_3tap_512_in_place(analog_padded_512, blur_center, blur_side);
            } else if packed_dt.is_flat {
                if use_mask {
                    crt_filter_signal_flat::<true, true>(
                        analog_padded_512,
                        output,
                        vignette_table,
                        packed_dt,
                        packed_phosphor,
                        scan_lut,
                        mask_tile,
                        gamma_lut_1024,
                    );
                } else {
                    crt_filter_signal_flat::<true, false>(
                        analog_padded_512,
                        output,
                        vignette_table,
                        packed_dt,
                        packed_phosphor,
                        scan_lut,
                        mask_tile,
                        gamma_lut_1024,
                    );
                }
                return;
            }
            if use_mask {
                crt_filter_signal_inner::<true, true, false>(
                    analog_padded_512,
                    output,
                    vignette_table,
                    packed_dt,
                    packed_phosphor,
                    scan_lut,
                    blur_center,
                    blur_side,
                    mask_tile,
                    gamma_lut_1024,
                );
            } else {
                crt_filter_signal_inner::<true, false, false>(
                    analog_padded_512,
                    output,
                    vignette_table,
                    packed_dt,
                    packed_phosphor,
                    scan_lut,
                    blur_center,
                    blur_side,
                    mask_tile,
                    gamma_lut_1024,
                );
            }
        }
    });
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
    afterglow_256: Vec<u32>,
    afterglow_primed: bool,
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
            afterglow_256: vec![0u32; 256 * 240],
            afterglow_primed: false,
        }
    }

    pub fn reset_afterglow(&mut self) {
        self.afterglow_primed = false;
    }
}

/// Applies per-pixel exponential phosphor persistence decay on the 256x240 source
/// frame before CRT signal synthesis so moving bright vectors and sprites leave smooth trails.
pub fn apply_phosphor_afterglow_256x240<'a>(
    source: &'a [u32],
    scratch: &'a mut CrtGlowScratch,
    afterglow: u8,
    is_menu: bool,
) -> &'a [u32] {
    const FRAME_LEN: usize = 256 * 240;
    if is_menu || afterglow == 0 || source.len() < FRAME_LEN {
        scratch.afterglow_primed = false;
        return source;
    }
    if scratch.afterglow_256.len() != FRAME_LEN {
        scratch.afterglow_256.resize(FRAME_LEN, 0);
        scratch.afterglow_primed = false;
    }
    if !scratch.afterglow_primed {
        for (dst, &src) in scratch.afterglow_256.iter_mut().zip(&source[..FRAME_LEN]) {
            *dst = src & 0x00FF_FFFF;
        }
        scratch.afterglow_primed = true;
        return &scratch.afterglow_256;
    }
    let decay_q8 = (96 + (afterglow.min(100) as u32 * 144) / 100).min(240);
    for (dst, &src) in scratch.afterglow_256.iter_mut().zip(&source[..FRAME_LEN]) {
        let curr = src & 0x00FF_FFFF;
        let prev = *dst;
        if prev == 0 || prev == curr {
            *dst = curr;
            continue;
        }
        let dr = (((prev >> 16) & 0xFF) * decay_q8) >> 8;
        let dg = (((prev >> 8) & 0xFF) * decay_q8) >> 8;
        let db = ((prev & 0xFF) * decay_q8) >> 8;
        let nr = ((curr >> 16) & 0xFF).max(dr);
        let ng = ((curr >> 8) & 0xFF).max(dg);
        let nb = (curr & 0xFF).max(db);
        *dst = (nr << 16) | (ng << 8) | nb;
    }
    &scratch.afterglow_256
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
#[cfg(test)]
fn apply_crt_halation_glow_scalar(
    buffer: &mut [u32],
    scratch: &mut CrtGlowScratch,
    glow_intensity: u8,
) {
    apply_crt_halation_glow_body(buffer, scratch, glow_intensity);
}

#[cfg(not(test))]
#[inline(always)]
fn apply_crt_halation_glow_scalar(
    buffer: &mut [u32],
    scratch: &mut CrtGlowScratch,
    glow_intensity: u8,
) {
    apply_crt_halation_glow_body(buffer, scratch, glow_intensity);
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,bmi2")]
unsafe fn apply_crt_halation_glow_avx2(
    buffer: &mut [u32],
    scratch: &mut CrtGlowScratch,
    glow_intensity: u8,
) {
    apply_crt_halation_glow_body(buffer, scratch, glow_intensity);
}

pub fn apply_crt_halation_glow(
    buffer: &mut [u32],
    scratch: &mut CrtGlowScratch,
    glow_intensity: u8,
) {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2")
            && std::arch::is_x86_feature_detected!("bmi2")
        {
            unsafe {
                apply_crt_halation_glow_avx2(buffer, scratch, glow_intensity);
            }
            return;
        }
    }
    apply_crt_halation_glow_scalar(buffer, scratch, glow_intensity);
}

#[inline(always)]
fn apply_crt_halation_glow_body(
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

    let full_tiles = SCREEN_W / GLOW_CELL;
    for py in 0..SCREEN_H {
        let ty = py >> 3;
        let wy1 = (py & 7) as u32;
        let wy0 = 8 - wy1;
        let g_row0 = ty * GLOW_COLS;
        let g_row1 = (ty + 1) * GLOW_COLS;
        let row_off = py * SCREEN_W;

        let sample_col = |gx: usize| -> (u32, u32, u32) {
            let i0 = g_row0 + gx;
            let i1 = g_row1 + gx;
            unsafe {
                let c0r = *scratch.down_r.get_unchecked(i0) as u32;
                let c1r = *scratch.down_r.get_unchecked(i1) as u32;
                let c0g = *scratch.down_g.get_unchecked(i0) as u32;
                let c1g = *scratch.down_g.get_unchecked(i1) as u32;
                let c0b = *scratch.down_b.get_unchecked(i0) as u32;
                let c1b = *scratch.down_b.get_unchecked(i1) as u32;
                (
                    (((c0r * wy0 + c1r * wy1) >> 3) * gain) >> 8,
                    (((c0g * wy0 + c1g * wy1) >> 3) * gain) >> 8,
                    (((c0b * wy0 + c1b * wy1) >> 3) * gain) >> 8,
                )
            }
        };

        let (mut lr0, mut lg0, mut lb0) = sample_col(0);
        let row_buf = &mut buffer[row_off..row_off + SCREEN_W];
        let (tiles, rem) = row_buf.as_chunks_mut::<GLOW_CELL>();
        for (tx, tile) in tiles.iter_mut().enumerate() {
            let (lr1, lg1, lb1) = sample_col(tx + 1);
            if (lr0 | lr1 | lg0 | lg1 | lb0 | lb1) != 0 {
                for (dx, px_slot) in tile.iter_mut().enumerate() {
                    let wx1 = dx as u32;
                    let wx0 = 8 - wx1;
                    let gr = (lr0 * wx0 + lr1 * wx1) >> 3;
                    let gg = (lg0 * wx0 + lg1 * wx1) >> 3;
                    let gb = (lb0 * wx0 + lb1 * wx1) >> 3;
                    let px = *px_slot;
                    let r = (px >> 16) & 0xFF;
                    let g = (px >> 8) & 0xFF;
                    let b = px & 0xFF;

                    let nr = (r + ((gr * (256 - ((r * 192) >> 8))) >> 8)).min(255);
                    let ng = (g + ((gg * (256 - ((g * 192) >> 8))) >> 8)).min(255);
                    let nb = (b + ((gb * (256 - ((b * 192) >> 8))) >> 8)).min(255);

                    *px_slot = (px & 0xFF00_0000) | (nr << 16) | (ng << 8) | nb;
                }
            }
            lr0 = lr1;
            lg0 = lg1;
            lb0 = lb1;
        }
        if !rem.is_empty() {
            let (lr1, lg1, lb1) = sample_col(full_tiles + 1);
            if (lr0 | lr1 | lg0 | lg1 | lb0 | lb1) != 0 {
                for (dx, px_slot) in rem.iter_mut().enumerate() {
                    let wx1 = dx as u32;
                    let wx0 = 8 - wx1;
                    let gr = (lr0 * wx0 + lr1 * wx1) >> 3;
                    let gg = (lg0 * wx0 + lg1 * wx1) >> 3;
                    let gb = (lb0 * wx0 + lb1 * wx1) >> 3;
                    let px = *px_slot;
                    let r = (px >> 16) & 0xFF;
                    let g = (px >> 8) & 0xFF;
                    let b = px & 0xFF;

                    let nr = (r + ((gr * (256 - ((r * 192) >> 8))) >> 8)).min(255);
                    let ng = (g + ((gg * (256 - ((g * 192) >> 8))) >> 8)).min(255);
                    let nb = (b + ((gb * (256 - ((b * 192) >> 8))) >> 8)).min(255);

                    *px_slot = (px & 0xFF00_0000) | (nr << 16) | (ng << 8) | nb;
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
                    CrtMaskMode::CoarseSlot => {
                        let base = match (x / 2) % 3 {
                            0 => (255, 180, 180),
                            1 => (180, 255, 180),
                            _ => (180, 180, 255),
                        };
                        if (y + ((x / 6) & 1) * 3).is_multiple_of(6) {
                            (180, 180, 180)
                        } else {
                            base
                        }
                    }
                    CrtMaskMode::ArcadeDot => {
                        let col_shift = ((y / 2) & 1) * 3;
                        match ((x + col_shift) / 2) % 3 {
                            0 => (255, 180, 180),
                            1 => (180, 255, 180),
                            _ => (180, 180, 255),
                        }
                    }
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

            for mode in CrtMaskMode::ALL {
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
                        signal_mode: CrtSignalMode::RgbPvm,
                        ..CrtConfig::default()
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
                            CrtMaskMode::CoarseSlot => "coarse_slot",
                            CrtMaskMode::ArcadeDot => "arcade_dot",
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

    #[test]
    fn crt_signal_mode_cycles_and_round_trips_serde() {
        let mut mode = CrtSignalMode::NtscComposite;
        for expected in CrtSignalMode::ALL {
            assert_eq!(mode, expected);
            assert!(expected.crt_settings_label().len() <= 14);
            let json = serde_json::to_string(&expected).expect("serialize mode");
            let decoded: CrtSignalMode = serde_json::from_str(&json).expect("deserialize mode");
            assert_eq!(decoded, expected);
            mode = mode.next();
        }
        assert_eq!(mode, CrtSignalMode::NtscComposite);
        for expected in CrtSignalMode::ALL.into_iter().rev() {
            mode = mode.prev();
            assert_eq!(mode, expected);
        }
    }

    #[test]
    fn synthesize_analog_ntsc_preserves_flat_color_and_models_mode_differences() {
        // Flat mid-sky blue should stay uniform in S-Video and NtscComposite.
        let sky = 0x0064_94ECu32;
        let flat = vec![sky; 256 * 240];
        let mut out_sv = Vec::new();
        let mut out_comp = Vec::new();
        let mut out_rf = Vec::new();
        synthesize_analog_ntsc_512x240(&flat, &mut out_sv, CrtSignalMode::SVideo, 0, false);
        synthesize_analog_ntsc_512x240(
            &flat,
            &mut out_comp,
            CrtSignalMode::NtscComposite,
            0,
            false,
        );
        synthesize_analog_ntsc_512x240(&flat, &mut out_rf, CrtSignalMode::RfChannel3, 0, false);

        assert_eq!(out_sv.len(), ANALOG_PADDED_LEN);
        assert_eq!(out_comp.len(), ANALOG_PADDED_LEN);
        assert_eq!(out_rf.len(), ANALOG_PADDED_LEN);

        let center_sv = out_sv[120 * ANALOG_W + 256];
        let center_comp = out_comp[120 * ANALOG_W + 256];
        let ch_diff = |a: u32, b: u32| -> i32 {
            let dr = (((a >> 16) & 0xFF) as i32 - ((b >> 16) & 0xFF) as i32).abs();
            let dg = (((a >> 8) & 0xFF) as i32 - ((b >> 8) & 0xFF) as i32).abs();
            let db = ((a & 0xFF) as i32 - (b & 0xFF) as i32).abs();
            dr.max(dg).max(db)
        };
        assert!(
            ch_diff(center_sv, sky) <= 4,
            "S-Video flat sky drifted: {center_sv:#08x} vs {sky:#08x}"
        );
        assert!(
            ch_diff(center_comp, sky) <= 18,
            "Composite flat sky drifted too far: {center_comp:#08x} vs {sky:#08x}"
        );

        // Outer rows 0 and 239 fall back to 1D notch so duplicated boundary rows never leak carrier into luma.
        let red_frame = vec![0x00FF_0000u32; 256 * 240];
        let mut red_p0 = Vec::new();
        let mut red_p1 = Vec::new();
        synthesize_analog_ntsc_512x240(
            &red_frame,
            &mut red_p0,
            CrtSignalMode::NtscComposite,
            0,
            false,
        );
        synthesize_analog_ntsc_512x240(
            &red_frame,
            &mut red_p1,
            CrtSignalMode::NtscComposite,
            1,
            false,
        );
        for row in [0usize, 239usize] {
            let p0 = red_p0[row * ANALOG_W + 256];
            let p1 = red_p1[row * ANALOG_W + 256];
            let mid = red_p0[120 * ANALOG_W + 256];
            assert!(
                ch_diff(p0, mid) <= 2 && ch_diff(p1, mid) <= 2,
                "boundary row {row} leaked carrier: p0={p0:#08x}, p1={p1:#08x}, mid={mid:#08x}"
            );
        }

        // Checkerboard / high-contrast vertical stripes produce distinct cross-color in Composite/RF.
        let mut stripes = vec![0u32; 256 * 240];
        for y in 0..240 {
            for x in 0..256 {
                stripes[y * 256 + x] = if ((x + y) & 1) == 0 {
                    0x00E0_E0E0
                } else {
                    0x0010_1010
                };
            }
        }
        synthesize_analog_ntsc_512x240(&stripes, &mut out_sv, CrtSignalMode::SVideo, 0, false);
        synthesize_analog_ntsc_512x240(
            &stripes,
            &mut out_comp,
            CrtSignalMode::NtscComposite,
            0,
            false,
        );
        synthesize_analog_ntsc_512x240(&stripes, &mut out_rf, CrtSignalMode::RfChannel3, 0, false);

        let chroma_spread = |px: u32| -> i32 {
            let r = ((px >> 16) & 0xFF) as i32;
            let g = ((px >> 8) & 0xFF) as i32;
            let b = (px & 0xFF) as i32;
            r.max(g).max(b) - r.min(g).min(b)
        };
        let sv_max_chroma = (100..220)
            .map(|hx| chroma_spread(out_sv[120 * ANALOG_W + hx]))
            .max()
            .unwrap_or(0);
        let comp_max_chroma = (100..220)
            .map(|hx| chroma_spread(out_comp[120 * ANALOG_W + hx]))
            .max()
            .unwrap_or(0);
        let rf_max_chroma = (100..220)
            .map(|hx| chroma_spread(out_rf[120 * ANALOG_W + hx]))
            .max()
            .unwrap_or(0);
        assert!(
            sv_max_chroma <= 2,
            "S-Video must stay free of cross-color artifacts (got {sv_max_chroma})"
        );
        assert!(
            comp_max_chroma > 15,
            "NtscComposite must show subcarrier cross-color on 1px checkerboard (got {comp_max_chroma})"
        );
        assert!(
            rf_max_chroma > 15,
            "RfChannel3 must show subcarrier cross-color on 1px checkerboard (got {rf_max_chroma})"
        );
        assert_ne!(
            &out_comp[120 * ANALOG_W + 100..120 * ANALOG_W + 180],
            &out_rf[120 * ANALOG_W + 100..120 * ANALOG_W + 180],
            "RfChannel3 and NtscComposite must differ visibly"
        );

        // VhsTape: bottom head-switch skew during gameplay vs steady in menu.
        let mut edge = vec![0u32; 256 * 240];
        for y in 0..240 {
            for x in 128..256 {
                edge[y * 256 + x] = 0x00F0_8020;
            }
        }
        let mut out_vhs_game = Vec::new();
        let mut out_vhs_menu = Vec::new();
        synthesize_analog_ntsc_512x240(&edge, &mut out_vhs_game, CrtSignalMode::VhsTape, 0, false);
        synthesize_analog_ntsc_512x240(&edge, &mut out_vhs_menu, CrtSignalMode::VhsTape, 0, true);
        assert_ne!(
            &out_vhs_game[238 * ANALOG_W + 250..238 * ANALOG_W + 266],
            &out_vhs_menu[238 * ANALOG_W + 250..238 * ANALOG_W + 266],
            "VhsTape gameplay must apply bottom head-switching skew"
        );

        // ArcadeRgb: boosts vivid saturation relative to S-Video on colored regions.
        let mut out_arc = Vec::new();
        synthesize_analog_ntsc_512x240(&flat, &mut out_arc, CrtSignalMode::ArcadeRgb, 0, false);
        let arc_spread = chroma_spread(out_arc[120 * ANALOG_W + 256]);
        let sv_spread = chroma_spread(out_sv[120 * ANALOG_W + 256]);
        assert!(
            arc_spread > sv_spread,
            "ArcadeRgb should punch chroma above S-Video ({arc_spread} vs {sv_spread})"
        );

        // Monochrome modes: pure black stays zero; B&W is P4 cool-silver; P1 green is G-dominant; P3 amber is R>G>B.
        let mut black_and_mid = vec![0u32; 256 * 240];
        for y in 100..140 {
            for x in 100..160 {
                black_and_mid[y * 256 + x] = 0x00B0_B0B0;
            }
        }
        let mut out_bw = Vec::new();
        let mut out_g = Vec::new();
        let mut out_a = Vec::new();
        synthesize_analog_ntsc_512x240(
            &black_and_mid,
            &mut out_bw,
            CrtSignalMode::Bw1970sTv,
            0,
            false,
        );
        synthesize_analog_ntsc_512x240(
            &black_and_mid,
            &mut out_g,
            CrtSignalMode::GreenPhosphor,
            0,
            false,
        );
        synthesize_analog_ntsc_512x240(
            &black_and_mid,
            &mut out_a,
            CrtSignalMode::AmberPhosphor,
            0,
            false,
        );
        assert_eq!(out_g[10 * ANALOG_W + 10], 0);
        assert_eq!(out_a[10 * ANALOG_W + 10], 0);
        let rgb = |px: u32| ((px >> 16) & 0xFF, (px >> 8) & 0xFF, px & 0xFF);
        let (br, bg, bb) = rgb(out_bw[120 * ANALOG_W + 260]);
        assert!(
            bb >= bg && bg >= br && br > 100,
            "expected P4 cool-silver ({br},{bg},{bb})"
        );
        let (gr, gg, gb) = rgb(out_g[120 * ANALOG_W + 260]);
        assert!(
            gg > gr * 4 && gg > gb * 4,
            "expected P1 green dominance ({gr},{gg},{gb})"
        );
        let (ar, ag, ab) = rgb(out_a[120 * ANALOG_W + 260]);
        assert!(
            ar > ag && ag > ab * 4,
            "expected P3 amber dominance ({ar},{ag},{ab})"
        );
    }

    #[test]
    fn phosphor_afterglow_persists_trails_in_gameplay_and_resets_in_menu() {
        let mut scratch = CrtGlowScratch::new();
        let mut frame_a = vec![0u32; 256 * 240];
        let frame_b = vec![0u32; 256 * 240];
        frame_a[120 * 256 + 128] = 0x00FF_8040;

        let p1 = apply_phosphor_afterglow_256x240(&frame_a, &mut scratch, 60, false);
        assert_eq!(p1[120 * 256 + 128], 0x00FF_8040);
        assert_eq!(p1[10 * 256 + 10], 0);

        let p2 = apply_phosphor_afterglow_256x240(&frame_b, &mut scratch, 60, false);
        let trail = p2[120 * 256 + 128];
        let tr = (trail >> 16) & 0xFF;
        assert!(
            tr > 100 && tr < 255,
            "expected decaying phosphor trail after moving to black, got {trail:#08x}"
        );
        assert_eq!(p2[10 * 256 + 10], 0);

        // Menu mode and afterglow=0 bypass persistence and reset priming cleanly.
        let pm = apply_phosphor_afterglow_256x240(&frame_b, &mut scratch, 60, true);
        assert_eq!(pm[120 * 256 + 128], 0);
        assert!(!scratch.afterglow_primed);
        let p0 = apply_phosphor_afterglow_256x240(&frame_a, &mut scratch, 0, false);
        assert_eq!(p0[120 * 256 + 128], 0x00FF_8040);
        assert!(!scratch.afterglow_primed);
    }

    #[test]
    fn color_saturation_and_monochrome_mask_suppression_work() {
        let input = vec![0x0030_90F0u32; 256 * 240];
        let mut padded_256 = Vec::new();
        let mut padded_512 = Vec::new();
        let vignette = vec![256u16; SCREEN_W * SCREEN_H];
        let dt = build_test_distortion_table(false);
        let packed_dt = PackedDistortionTable::from_distortion_table(&dt);
        let (_full_mask, mask_tile) = build_test_mask_and_tile(&CrtMaskMode::ApertureGrille, 90);

        let mut out_gray = Vec::new();
        let mut out_vivid = Vec::new();
        let mut out_mono = Vec::new();
        let base_cfg = CrtConfig {
            scanline_intensity: 0,
            phosphor_warmth: 0,
            vignette_strength: 0,
            blur_amount: 0,
            curvature_strength: 0,
            mask_mode: CrtMaskMode::Off,
            mask_intensity: 0,
            brightness: 0,
            contrast: 0,
            glow_intensity: 0,
            signal_mode: CrtSignalMode::RgbPvm,
            afterglow: 0,
            rgb_fringe: 0,
            color_saturation: -50,
        };
        crt_filter_signal_packed(
            &input,
            &mut padded_256,
            &mut padded_512,
            &mut out_gray,
            &vignette,
            &packed_dt,
            &base_cfg,
            &mask_tile,
            0,
            false,
        );
        let mut vivid_cfg = base_cfg.clone();
        vivid_cfg.color_saturation = 40;
        crt_filter_signal_packed(
            &input,
            &mut padded_256,
            &mut padded_512,
            &mut out_vivid,
            &vignette,
            &packed_dt,
            &vivid_cfg,
            &mask_tile,
            0,
            false,
        );
        let spread = |px: u32| -> i32 {
            let r = ((px >> 16) & 0xFF) as i32;
            let g = ((px >> 8) & 0xFF) as i32;
            let b = (px & 0xFF) as i32;
            r.max(g).max(b) - r.min(g).min(b)
        };
        assert_eq!(spread(out_gray[300 * SCREEN_W + 450]), 0);
        assert!(spread(out_vivid[300 * SCREEN_W + 450]) > 140);

        // Monochrome modes must suppress RGB aperture-grille mask striping across adjacent columns.
        let mono_cfg = CrtConfig {
            mask_mode: CrtMaskMode::ApertureGrille,
            mask_intensity: 90,
            signal_mode: CrtSignalMode::GreenPhosphor,
            color_saturation: -50,
            ..base_cfg
        };
        crt_filter_signal_packed(
            &input,
            &mut padded_256,
            &mut padded_512,
            &mut out_mono,
            &vignette,
            &packed_dt,
            &mono_cfg,
            &mask_tile,
            0,
            false,
        );
        let c0 = out_mono[300 * SCREEN_W + 450];
        let c1 = out_mono[300 * SCREEN_W + 451];
        let c2 = out_mono[300 * SCREEN_W + 452];
        assert_eq!(c0, c1);
        assert_eq!(c1, c2);
        assert!(((c0 >> 8) & 0xFF) > ((c0 >> 16) & 0xFF) * 3);
    }

    #[test]
    fn crt_filter_signal_packed_blooms_bright_scanlines_and_respects_zero_scanlines() {
        let mut mid = vec![0x0050_5050u32; 256 * 240];
        let white = vec![0x00FF_FFFFu32; 256 * 240];
        let mut padded_256 = Vec::new();
        let mut padded_512 = Vec::new();
        let mut out_mid = Vec::new();
        let mut out_white = Vec::new();
        let mut out_zero = Vec::new();
        let vignette = vec![256u16; SCREEN_W * SCREEN_H];
        let dt = build_test_distortion_table(false);
        let packed_dt = PackedDistortionTable::from_distortion_table(&dt);
        let mask_tile = vec![(256u16, 256u16, 256u16); SCREEN_W * MASK_TILE_ROWS];

        let cfg = CrtConfig {
            scanline_intensity: 75,
            phosphor_warmth: 0,
            vignette_strength: 0,
            blur_amount: 0,
            curvature_strength: 0,
            mask_mode: CrtMaskMode::Off,
            mask_intensity: 0,
            brightness: 0,
            contrast: 0,
            glow_intensity: 0,
            signal_mode: CrtSignalMode::RgbPvm,
            afterglow: 0,
            rgb_fringe: 0,
            color_saturation: 0,
        };
        crt_filter_signal_packed(
            &mid,
            &mut padded_256,
            &mut padded_512,
            &mut out_mid,
            &vignette,
            &packed_dt,
            &cfg,
            &mask_tile,
            0,
            false,
        );
        crt_filter_signal_packed(
            &white,
            &mut padded_256,
            &mut padded_512,
            &mut out_white,
            &vignette,
            &packed_dt,
            &cfg,
            &mask_tile,
            0,
            false,
        );

        let row_range = |buf: &[u32]| -> (f64, f64) {
            let mut min_l = f64::MAX;
            let mut max_l = 0.0f64;
            for y in 200..220 {
                let l = (buf[y * SCREEN_W + 450] & 0xFF) as f64;
                min_l = min_l.min(l);
                max_l = max_l.max(l);
            }
            (min_l, max_l)
        };
        let (mid_min, mid_max) = row_range(&out_mid);
        let (white_min, white_max) = row_range(&out_white);
        let mid_ratio = mid_min / mid_max.max(1.0);
        let white_ratio = white_min / white_max.max(1.0);
        assert!(
            mid_ratio < 0.85,
            "midtone scanlines must have distinct dark gaps (ratio={mid_ratio:.3})"
        );
        assert!(
            white_ratio > mid_ratio + 0.08,
            "bright white beams must bloom vertically to close scanline gaps (white={white_ratio:.3}, mid={mid_ratio:.3})"
        );

        let mut cfg_zero = cfg;
        cfg_zero.scanline_intensity = 0;
        mid.fill(0x0080_8080);
        crt_filter_signal_packed(
            &mid,
            &mut padded_256,
            &mut padded_512,
            &mut out_zero,
            &vignette,
            &packed_dt,
            &cfg_zero,
            &mask_tile,
            0,
            false,
        );
        let (z_min, z_max) = row_range(&out_zero);
        assert!(
            (z_max - z_min).abs() < 1.0,
            "scanline_intensity=0 must leave uniform rows ({z_min}..{z_max})"
        );
    }

    #[test]
    fn optimized_signal_fast_paths_match_reference_bit_exact() {
        // 1. SWAR mask lift matches per-channel formula for all lift values and corner masks.
        for mr in [0u16, 127, 255, 256] {
            for mg in [0u16, 160, 256] {
                for mb in [0u16, 180, 256] {
                    let packed = pack_mask_u64(mr, mg, mb);
                    for lift in 0u32..=156 {
                        let (r, g, b) = (255u32, 193u32, 87u32);
                        let inv = 256 - lift;
                        let lift_256 = lift << 8;
                        let exp = (
                            (r * ((mr as u32 * inv + lift_256) >> 8)) >> 8,
                            (g * ((mg as u32 * inv + lift_256) >> 8)) >> 8,
                            (b * ((mb as u32 * inv + lift_256) >> 8)) >> 8,
                        );
                        assert_eq!(apply_swar_mask_lift(r, g, b, packed, lift), exp);
                    }
                }
            }
        }

        // 2. Fused saturation matches separate apply_saturation_in_place across all signal modes.
        let input = synthetic_frame();
        let mut fused = Vec::new();
        let mut separate = Vec::new();
        let sat_q8 = 340i32;
        for mode in CrtSignalMode::ALL {
            if mode == CrtSignalMode::RgbPvm {
                continue;
            }
            for is_menu in [false, true] {
                synthesize_analog_ntsc_512x240_with_sat::<true>(
                    &input, &mut fused, mode, 1, is_menu, sat_q8,
                );
                synthesize_analog_ntsc_512x240(&input, &mut separate, mode, 1, is_menu);
                apply_saturation_in_place(&mut separate, sat_q8);
                assert_eq!(
                    fused, separate,
                    "fused saturation mismatch for mode={mode:?} is_menu={is_menu}"
                );
            }
        }

        // 3. Flat separable signal path matches curved inner loop bit-for-bit.
        let dt_flat = build_test_distortion_table(false);
        let packed_flat = PackedDistortionTable::from_distortion_table(&dt_flat);
        assert!(packed_flat.is_flat);
        let vignette = Vec::from_iter((0..SCREEN_W * SCREEN_H).map(|i| 180 + (i % 77) as u16));
        let (_, mask_tile) = build_test_mask_and_tile(&CrtMaskMode::SlotMask, 65);
        let gamma_lut_1024 = build_gamma_lut_1024(&build_analog_gamma_lut(4, -6));
        let packed_phosphor = build_analog_phosphor_lut_packed(35);
        let scan_lut = build_scanline_bloom_lut(60);
        let mut padded_256 = Vec::new();
        fill_padded_crt_input(&input, &mut padded_256);
        let mut analog_512 = Vec::new();
        synthesize_analog_ntsc_512x240(
            &input,
            &mut analog_512,
            CrtSignalMode::NtscComposite,
            2,
            false,
        );

        let mut out_flat = vec![0u32; SCREEN_W * SCREEN_H];
        let mut out_inner = vec![0u32; SCREEN_W * SCREEN_H];
        for use_mask in [false, true] {
            if use_mask {
                crt_filter_signal_flat::<false, true>(
                    &padded_256,
                    &mut out_flat,
                    &vignette,
                    &packed_flat,
                    &packed_phosphor,
                    &scan_lut,
                    &mask_tile,
                    &gamma_lut_1024,
                );
                crt_filter_signal_inner::<false, true, false>(
                    &padded_256,
                    &mut out_inner,
                    &vignette,
                    &packed_flat,
                    &packed_phosphor,
                    &scan_lut,
                    256,
                    0,
                    &mask_tile,
                    &gamma_lut_1024,
                );
            } else {
                crt_filter_signal_flat::<false, false>(
                    &padded_256,
                    &mut out_flat,
                    &vignette,
                    &packed_flat,
                    &packed_phosphor,
                    &scan_lut,
                    &mask_tile,
                    &gamma_lut_1024,
                );
                crt_filter_signal_inner::<false, false, false>(
                    &padded_256,
                    &mut out_inner,
                    &vignette,
                    &packed_flat,
                    &packed_phosphor,
                    &scan_lut,
                    256,
                    0,
                    &mask_tile,
                    &gamma_lut_1024,
                );
            }
            assert_eq!(out_flat, out_inner, "flat 256 mismatch mask={use_mask}");

            if use_mask {
                crt_filter_signal_flat::<true, true>(
                    &analog_512,
                    &mut out_flat,
                    &vignette,
                    &packed_flat,
                    &packed_phosphor,
                    &scan_lut,
                    &mask_tile,
                    &gamma_lut_1024,
                );
                crt_filter_signal_inner::<true, true, false>(
                    &analog_512,
                    &mut out_inner,
                    &vignette,
                    &packed_flat,
                    &packed_phosphor,
                    &scan_lut,
                    256,
                    0,
                    &mask_tile,
                    &gamma_lut_1024,
                );
            } else {
                crt_filter_signal_flat::<true, false>(
                    &analog_512,
                    &mut out_flat,
                    &vignette,
                    &packed_flat,
                    &packed_phosphor,
                    &scan_lut,
                    &mask_tile,
                    &gamma_lut_1024,
                );
                crt_filter_signal_inner::<true, false, false>(
                    &analog_512,
                    &mut out_inner,
                    &vignette,
                    &packed_flat,
                    &packed_phosphor,
                    &scan_lut,
                    256,
                    0,
                    &mask_tile,
                    &gamma_lut_1024,
                );
            }
            assert_eq!(out_flat, out_inner, "flat 512 mismatch mask={use_mask}");
        }

        // 4. Optimized box_filter_2pass_512 matches reference padded computation.
        let mut src = [0i32; ANALOG_W];
        for (idx, v) in src.iter_mut().enumerate() {
            *v = ((idx as i32 * 97) % 10_000) - 5_000;
        }
        let mut out_fast = [0i32; ANALOG_W];
        box_filter_2pass_512::<6, 272>(&src, &mut out_fast);
        let mut pad = [0i32; ANALOG_W + 32];
        pad[..16].fill(src[0]);
        pad[16..16 + ANALOG_W].copy_from_slice(&src);
        pad[16 + ANALOG_W..].fill(src[ANALOG_W - 1]);
        let mut tmp = [0i32; ANALOG_W + 32];
        for idx in 10..(16 + ANALOG_W + 6) {
            tmp[idx] = pad[idx - 6..=idx + 6].iter().sum();
        }
        let mul_q20 = (272i64 * ((1i64 << 20) / (13 * 13)) + 128) >> 8;
        for hx in 0..ANALOG_W {
            let s2: i32 = tmp[16 + hx - 6..=16 + hx + 6].iter().sum();
            let exp = ((s2 as i64 * mul_q20) >> 20) as i32;
            assert_eq!(out_fast[hx], exp, "box filter mismatch at hx={hx}");
        }
    }

    #[test]
    fn phase2_bilinear_curved_bloom_halation_match_reference_bit_exact() {
        // 1. 3-mul signed green bilinear interpolation matches original 6-mul unsigned formula.
        for g00 in [0u32, 1, 127, 128, 255] {
            for g10 in [0u32, 63, 200, 255] {
                for g01 in [0u32, 17, 190, 255] {
                    for g11 in [0u32, 128, 240, 255] {
                        for fx in [0u32, 1, 127, 128, 255, 256] {
                            for fy in [0u32, 1, 127, 128, 255, 256] {
                                let p00 = (0x33u32 << 16) | (g00 << 8) | 0xAA;
                                let p10 = (0xCCu32 << 16) | (g10 << 8) | 0x11;
                                let p01 = (0x55u32 << 16) | (g01 << 8) | 0xEE;
                                let p11 = (0xF0u32 << 16) | (g11 << 8) | 0x05;
                                let (_, got_g, _) = blend_bilinear_rgb(p00, p10, p01, p11, fx, fy);
                                let g_top = g00 * (256 - fx) + g10 * fx;
                                let g_bot = g01 * (256 - fx) + g11 * fx;
                                let exp_g = ((g_top * (256 - fy) + g_bot * fy) >> 16) & 0xFF;
                                assert_eq!(
                                    got_g, exp_g,
                                    "bilinear green mismatch g=({g00},{g10},{g01},{g11}) f=({fx},{fy})"
                                );
                            }
                        }
                    }
                }
            }
        }

        // 2. Curved BakedSignalCoord + luma<=184 fast mask matches unbaked reference bit-for-bit.
        let input = synthetic_frame();
        let dt_curved = build_test_distortion_table(true);
        let packed_curved = PackedDistortionTable::from_distortion_table(&dt_curved);
        let vignette = Vec::from_iter((0..SCREEN_W * SCREEN_H).map(|i| 170 + (i % 86) as u16));
        let gamma_lut = build_analog_gamma_lut(0, 8);
        let gamma_lut_1024 = build_gamma_lut_1024(&gamma_lut);
        let packed_phosphor = build_analog_phosphor_lut_packed(45);
        let scan_lut = build_scanline_bloom_lut(55);
        let mut padded_256 = Vec::new();
        fill_padded_crt_input(&input, &mut padded_256);
        let mut analog_512 = Vec::new();
        synthesize_analog_ntsc_512x240(
            &input,
            &mut analog_512,
            CrtSignalMode::RfChannel3,
            3,
            false,
        );

        for mode in CrtMaskMode::ALL {
            let (_, mask_tile) = build_test_mask_and_tile(&mode, 70);
            let use_mask = mode != CrtMaskMode::Off;
            let mut got_512 = vec![0u32; SCREEN_W * SCREEN_H];
            if use_mask {
                crt_filter_signal_inner::<true, true, false>(
                    &analog_512,
                    &mut got_512,
                    &vignette,
                    &packed_curved,
                    &packed_phosphor,
                    &scan_lut,
                    256,
                    0,
                    &mask_tile,
                    &gamma_lut_1024,
                );
            } else {
                crt_filter_signal_inner::<true, false, false>(
                    &analog_512,
                    &mut got_512,
                    &vignette,
                    &packed_curved,
                    &packed_phosphor,
                    &scan_lut,
                    256,
                    0,
                    &mask_tile,
                    &gamma_lut_1024,
                );
            }
            for dst_y in 0..SCREEN_H {
                for dst_x in 0..SCREEN_W {
                    let idx = dst_y * SCREEN_W + dst_x;
                    let coord = packed_curved.coords[idx];
                    let exp = if coord.src_offset == u16::MAX {
                        0u32
                    } else {
                        let fy_s = SCURVE_U8[coord.frac_y as usize] as u32;
                        let off =
                            ((coord.src_offset as usize) << 1) | ((coord.frac_x >> 7) as usize);
                        let hfx = ((coord.frac_x as u32) << 1) & 0xFF;
                        let (mut r, mut g, mut b) = blend_bilinear_rgb(
                            analog_512[off],
                            analog_512[off + 1],
                            analog_512[off + ANALOG_W],
                            analog_512[off + ANALOG_W + 1],
                            hfx,
                            fy_s,
                        );
                        let luma = ((r * 77 + g * 150 + b * 29) >> 8).min(255);
                        let scan_mul =
                            scan_lut[(coord.frac_y >> 2) as usize][(luma >> 2) as usize] as u32;
                        let sv = (scan_mul * vignette[idx] as u32) >> 8;
                        (r, g, b) =
                            apply_packed_phosphor_sv(r, g, b, packed_phosphor[luma as usize], sv);
                        if use_mask {
                            let (mr, mg, mb) =
                                mask_tile[(dst_y % MASK_TILE_ROWS) * SCREEN_W + dst_x];
                            let lift = MASK_LIFT_LUT[luma as usize] as u32;
                            (r, g, b) =
                                apply_swar_mask_lift(r, g, b, pack_mask_u64(mr, mg, mb), lift);
                        }
                        let gr = gamma_lut_1024[(r & 1023) as usize] as u32;
                        let gg = gamma_lut_1024[(g & 1023) as usize] as u32;
                        let gb = gamma_lut_1024[(b & 1023) as usize] as u32;
                        pack_rgb_unchecked(gr, gg, gb)
                    };
                    assert_eq!(
                        got_512[idx], exp,
                        "curved signal mismatch mode={mode:?} at ({dst_x},{dst_y})"
                    );
                }
            }
        }

        // 3. apply_phosphor_bloom exact pre-filter matches unskipped naive 2-pass reference.
        let bloom_w = 256usize;
        let bloom_h = 8usize;
        let mut bloom_src = vec![0u32; bloom_w * bloom_h];
        for x in 0..bloom_w {
            // Row 0: NES sky blue 0x5C94FC (tests 2-channel 0x80 false positives)
            bloom_src[x] = 0x005C_94FC;
            // Row 1: sweep around luma threshold 180..255
            let v = (180 + (x % 76)) as u32;
            bloom_src[bloom_w + x] = (v << 16) | (v << 8) | v;
            // Row 2: bright white pixels feeding into midtone carry-reset pixels
            bloom_src[2 * bloom_w + x] = match x % 7 {
                0 => 0x00FF_FFFF,
                1 => 0x00C0_C0C0,
                2 => 0x0080_FFFF,
                3 => 0x00FF_C050,
                4 => 0x0056_FFFF,
                _ => 0x0010_2030,
            };
            // Row 3: high-bleed boundary pixels (channels near 64..128)
            bloom_src[3 * bloom_w + x] = match x % 5 {
                0 => 0x0057_FFFF,
                1 => 0x0040_FFFE,
                2 => 0x00FF_55FF,
                3 => 0x00FE_FE80,
                _ => 0x00C8_C8C8,
            };
            // Row 4..7: deterministic pseudo-random stress mix
            for row in 4..bloom_h {
                let s = ((row * 131 + x * 97) & 0xFF) as u32;
                let r = s.wrapping_add(120) & 0xFF;
                let g = (s.wrapping_mul(3)).wrapping_add(80) & 0xFF;
                let b = (s.wrapping_mul(5)).wrapping_add(40) & 0xFF;
                bloom_src[row * bloom_w + x] = (r << 16) | (g << 8) | b;
            }
        }
        let naive_bloom = |buf: &mut [u32], width: usize, height: usize, strength: u32| {
            if strength == 0 {
                return;
            }
            let bleed = (strength * 16 / 100).min(15);
            if bleed == 0 {
                return;
            }
            for y in 0..height {
                let row = &mut buf[y * width..(y + 1) * width];
                let (mut cr, mut cg, mut cb) = (0u32, 0u32, 0u32);
                for slot in row.iter_mut() {
                    let px = *slot;
                    let (r, g, b) = ((px >> 16) & 0xFF, (px >> 8) & 0xFF, px & 0xFF);
                    if (cr | cg | cb) != 0 {
                        *slot = ((r + cr).min(255) << 16)
                            | ((g + cg).min(255) << 8)
                            | (b + cb).min(255);
                        cr >>= 1;
                        cg >>= 1;
                        cb >>= 1;
                    }
                    let br = ((r + g + b) * 85) >> 8;
                    if br > 180 {
                        let ex = br - 180;
                        cr = (r * ex * bleed) >> 16;
                        cg = (g * ex * bleed) >> 16;
                        cb = (b * ex * bleed) >> 16;
                    }
                }
                cr = 0;
                cg = 0;
                cb = 0;
                for slot in row.iter_mut().rev() {
                    let px = *slot;
                    let (r, g, b) = ((px >> 16) & 0xFF, (px >> 8) & 0xFF, px & 0xFF);
                    if (cr | cg | cb) != 0 {
                        *slot = ((r + cr).min(255) << 16)
                            | ((g + cg).min(255) << 8)
                            | (b + cb).min(255);
                        cr >>= 2;
                        cg >>= 2;
                        cb >>= 2;
                    }
                    let br = ((r + g + b) * 85) >> 8;
                    if br > 180 {
                        let ex = br - 180;
                        cr = (r * ex * bleed) >> 16;
                        cg = (g * ex * bleed) >> 16;
                        cb = (b * ex * bleed) >> 16;
                    }
                }
            }
        };
        for strength in [0u32, 15, 24, 25, 35, 45, 55, 56, 70, 100] {
            let mut got = bloom_src.clone();
            let mut exp = bloom_src.clone();
            apply_phosphor_bloom(&mut got, bloom_w, bloom_h, strength);
            naive_bloom(&mut exp, bloom_w, bloom_h, strength);
            assert_eq!(got, exp, "phosphor bloom mismatch at strength={strength}");
        }

        // 4. Halation branchless tile upsample preserves top alpha byte and matches reference math.
        let mut hal_buf = vec![0xAA00_0000u32; SCREEN_W * SCREEN_H];
        hal_buf[200 * SCREEN_W + 300] = 0xAAFF_FFFF;
        hal_buf[201 * SCREEN_W + 301] = 0xAAFF_E0C0;
        hal_buf[400 * SCREEN_W + 898] = 0xAAFF_FFFF; // exercises 4-pixel tail tile
        let mut hal_got = hal_buf.clone();
        let mut scratch = CrtGlowScratch::new();
        apply_crt_halation_glow(&mut hal_got, &mut scratch, 60);
        assert!(
            hal_got.iter().all(|&px| (px & 0xFF00_0000) == 0xAA00_0000),
            "halation glow must preserve top alpha byte"
        );
        // Recompute expected upsample independently using the blurred scratch grid.
        let base_gain = (60u32 * 115) / 100;
        let mut total_peak = 0u32;
        let mut ref_scratch = CrtGlowScratch::new();
        for gy in 0..GLOW_ROWS {
            let py0 = (gy * GLOW_CELL + 1).min(SCREEN_H - 1) * SCREEN_W;
            let py1 = (gy * GLOW_CELL + 5).min(SCREEN_H - 1) * SCREEN_W;
            for gx in 0..GLOW_COLS {
                let xb = gx * GLOW_CELL;
                let xs = [
                    (xb + 1).min(SCREEN_W - 1),
                    (xb + 3).min(SCREEN_W - 1),
                    (xb + 5).min(SCREEN_W - 1),
                    (xb + 7).min(SCREEN_W - 1),
                ];
                let (mut sr_s, mut sg_s, mut sb_s) = (0u32, 0u32, 0u32);
                let (mut mr, mut mg, mut mb) = (0u32, 0u32, 0u32);
                for py in [py0, py1] {
                    for x in xs {
                        let p = hal_buf[py + x];
                        let (r, g, b) = ((p >> 16) & 0xFF, (p >> 8) & 0xFF, p & 0xFF);
                        sr_s += r;
                        sg_s += g;
                        sb_s += b;
                        mr = mr.max(r);
                        mg = mg.max(g);
                        mb = mb.max(b);
                    }
                }
                let sr = (mr * 3 + (sr_s >> 3)) >> 2;
                let sg = (mg * 3 + (sg_s >> 3)) >> 2;
                let sb = (mb * 3 + (sb_s >> 3)) >> 2;
                let peak = sr.max(sg).max(sb);
                let idx = gy * GLOW_COLS + gx;
                if peak > 36 {
                    let ks = ((peak - 36) * 256 / (255 - 36)).min(256);
                    let wr = ((sr * ks * 266) >> 16) as u16;
                    let wg = ((sg * ks * 256) >> 16) as u16;
                    let wb = ((sb * ks * 270) >> 16) as u16;
                    ref_scratch.down_r[idx] = wr;
                    ref_scratch.down_g[idx] = wg;
                    ref_scratch.down_b[idx] = wb;
                    total_peak += (wr.max(wg).max(wb) as u32).min(256);
                }
            }
        }
        for _ in 0..2 {
            blur_glow_pass_2d(
                &mut ref_scratch.down_r,
                &mut ref_scratch.down_g,
                &mut ref_scratch.down_b,
                &mut ref_scratch.tmp_r,
                &mut ref_scratch.tmp_g,
                &mut ref_scratch.tmp_b,
            );
        }
        let gain =
            (base_gain * 112 / (48 + (total_peak / (GLOW_LEN as u32)).min(256))).clamp(1, 220);
        let mut hal_exp = hal_buf.clone();
        for py in 0..SCREEN_H {
            let ty = py >> 3;
            let wy1 = (py & 7) as u32;
            let wy0 = 8 - wy1;
            for px_x in 0..SCREEN_W {
                let tx = px_x >> 3;
                let wx1 = (px_x & 7) as u32;
                let wx0 = 8 - wx1;
                let samp = |gx: usize| {
                    let i0 = ty * GLOW_COLS + gx;
                    let i1 = (ty + 1) * GLOW_COLS + gx;
                    (
                        (((ref_scratch.down_r[i0] as u32 * wy0
                            + ref_scratch.down_r[i1] as u32 * wy1)
                            >> 3)
                            * gain)
                            >> 8,
                        (((ref_scratch.down_g[i0] as u32 * wy0
                            + ref_scratch.down_g[i1] as u32 * wy1)
                            >> 3)
                            * gain)
                            >> 8,
                        (((ref_scratch.down_b[i0] as u32 * wy0
                            + ref_scratch.down_b[i1] as u32 * wy1)
                            >> 3)
                            * gain)
                            >> 8,
                    )
                };
                let (l0r, l0g, l0b) = samp(tx);
                let (l1r, l1g, l1b) = samp(tx + 1);
                let gr = (l0r * wx0 + l1r * wx1) >> 3;
                let gg = (l0g * wx0 + l1g * wx1) >> 3;
                let gb = (l0b * wx0 + l1b * wx1) >> 3;
                let px = hal_exp[py * SCREEN_W + px_x];
                if (gr | gg | gb) != 0 {
                    let (r, g, b) = ((px >> 16) & 0xFF, (px >> 8) & 0xFF, px & 0xFF);
                    let nr = (r + ((gr * (256 - ((r * 192) >> 8))) >> 8)).min(255);
                    let ng = (g + ((gg * (256 - ((g * 192) >> 8))) >> 8)).min(255);
                    let nb = (b + ((gb * (256 - ((b * 192) >> 8))) >> 8)).min(255);
                    hal_exp[py * SCREEN_W + px_x] =
                        (px & 0xFF00_0000) | (nr << 16) | (ng << 8) | nb;
                }
            }
        }
        assert_eq!(hal_got, hal_exp, "halation branchless upsample mismatch");
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn avx2_rendering_paths_match_scalar_bit_exact() {
        if !(std::arch::is_x86_feature_detected!("avx2")
            && std::arch::is_x86_feature_detected!("bmi2"))
        {
            return;
        }
        let input = synthetic_frame();
        let dt_curved = build_test_distortion_table(true);
        let packed_curved = PackedDistortionTable::from_distortion_table(&dt_curved);
        let vignette = Vec::from_iter((0..SCREEN_W * SCREEN_H).map(|i| 175 + (i % 81) as u16));
        let (_, mask_tile) = build_test_mask_and_tile(&CrtMaskMode::SlotMask, 65);
        let mut p256_s = Vec::new();
        let mut p512_s = Vec::new();
        let mut out_s = Vec::new();
        let mut p256_a = Vec::new();
        let mut p512_a = Vec::new();
        let mut out_a = Vec::new();
        for mode in [
            CrtSignalMode::NtscComposite,
            CrtSignalMode::RfChannel3,
            CrtSignalMode::VhsTape,
            CrtSignalMode::RgbPvm,
        ] {
            let cfg = CrtConfig {
                signal_mode: mode,
                color_saturation: 12,
                ..CrtConfig::default()
            };
            crt_filter_signal_packed_scalar(
                &input,
                &mut p256_s,
                &mut p512_s,
                &mut out_s,
                &vignette,
                &packed_curved,
                &cfg,
                &mask_tile,
                2,
                false,
            );
            unsafe {
                crt_filter_signal_packed_avx2(
                    &input,
                    &mut p256_a,
                    &mut p512_a,
                    &mut out_a,
                    &vignette,
                    &packed_curved,
                    &cfg,
                    &mask_tile,
                    2,
                    false,
                );
            }
            assert_eq!(out_a, out_s, "CRT signal AVX2 mismatch for {mode:?}");
        }

        let mut bl_s = out_s.clone();
        let mut bl_a = out_a.clone();
        apply_phosphor_bloom_scalar(&mut bl_s, SCREEN_W, SCREEN_H, 60);
        unsafe {
            apply_phosphor_bloom_avx2(&mut bl_a, SCREEN_W, SCREEN_H, 60);
        }
        assert_eq!(bl_a, bl_s, "bloom AVX2 mismatch");

        let mut sc_s = CrtGlowScratch::new();
        let mut sc_a = CrtGlowScratch::new();
        apply_crt_halation_glow_scalar(&mut bl_s, &mut sc_s, 65);
        unsafe {
            apply_crt_halation_glow_avx2(&mut bl_a, &mut sc_a, 65);
        }
        assert_eq!(bl_a, bl_s, "halation AVX2 mismatch");
    }

    #[test]
    fn crt_filter_signal_packed_lut_cache_matches_across_param_changes() {
        let mut input = vec![0u32; 256 * 240];
        for y in 0..240usize {
            for x in 0..256usize {
                let r = ((x * 5 + y * 3) & 0xFF) as u32;
                let g = ((x * 7 + y * 11) & 0xFF) as u32;
                let b = ((x * 13 + y * 2) & 0xFF) as u32;
                input[y * 256 + x] = (r << 16) | (g << 8) | b;
            }
        }
        let dt = build_test_distortion_table(true);
        let packed_curved = PackedDistortionTable::from_distortion_table(&dt);
        let vignette = Vec::from_iter((0..SCREEN_W * SCREEN_H).map(|i| 175 + (i % 81) as u16));
        let (_, mask_tile) = build_test_mask_and_tile(&CrtMaskMode::SlotMask, 65);
        let mut p256 = Vec::new();
        let mut p512 = Vec::new();
        let mut out_a = Vec::new();
        let mut out_b = Vec::new();

        let configs = [
            (
                CrtConfig {
                    signal_mode: CrtSignalMode::NtscComposite,
                    brightness: 0,
                    contrast: 0,
                    phosphor_warmth: 0,
                    scanline_intensity: 35,
                    ..CrtConfig::default()
                },
                false,
            ),
            (
                CrtConfig {
                    signal_mode: CrtSignalMode::RfChannel3,
                    brightness: 15,
                    contrast: -10,
                    phosphor_warmth: 22,
                    scanline_intensity: 75,
                    ..CrtConfig::default()
                },
                true,
            ),
            (
                CrtConfig {
                    signal_mode: CrtSignalMode::RgbPvm,
                    brightness: -12,
                    contrast: 25,
                    phosphor_warmth: 5,
                    scanline_intensity: 15,
                    ..CrtConfig::default()
                },
                false,
            ),
            (
                CrtConfig {
                    signal_mode: CrtSignalMode::GreenPhosphor,
                    brightness: 8,
                    contrast: 10,
                    phosphor_warmth: 40,
                    scanline_intensity: 50,
                    ..CrtConfig::default()
                },
                true,
            ),
        ];

        let mut expected = Vec::with_capacity(configs.len());
        for (cfg, is_menu) in &configs {
            crt_filter_signal_packed_scalar(
                &input,
                &mut p256,
                &mut p512,
                &mut out_a,
                &vignette,
                &packed_curved,
                cfg,
                &mask_tile,
                1,
                *is_menu,
            );
            expected.push(out_a.clone());
        }

        // Toggle back and forth across configs and menu slots via public entry point
        for (idx, (cfg, is_menu)) in configs.iter().enumerate().rev() {
            crt_filter_signal_packed(
                &input,
                &mut p256,
                &mut p512,
                &mut out_b,
                &vignette,
                &packed_curved,
                cfg,
                &mask_tile,
                1,
                *is_menu,
            );
            assert_eq!(out_b, expected[idx], "cache mismatch on reverse pass {idx}");
        }
        // Repeat identical config twice to exercise warm cache hit path
        for (idx, (cfg, is_menu)) in configs.iter().enumerate() {
            crt_filter_signal_packed(
                &input,
                &mut p256,
                &mut p512,
                &mut out_b,
                &vignette,
                &packed_curved,
                cfg,
                &mask_tile,
                1,
                *is_menu,
            );
            assert_eq!(out_b, expected[idx], "cache mismatch on hit pass {idx}");
        }
    }
}
