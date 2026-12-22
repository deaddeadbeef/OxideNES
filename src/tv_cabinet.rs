use crate::config::TvCabinetTheme;
use crate::rendering::{SCREEN_H, SCREEN_W, SCREEN_X, SCREEN_Y};
use crc32fast::Hasher;
use flate2::read::ZlibDecoder;
use std::io::Read;
use std::sync::OnceLock;

pub const WINDOW_WIDTH: usize = SCREEN_W + SCREEN_X * 2; // 1092
pub const WINDOW_HEIGHT: usize = 880;
pub const TUBE_BOW_X: f32 = 0.032;
pub const TUBE_BOW_Y: f32 = 0.036;
pub const TUBE_RADIAL_BULGE: f32 = 0.008;
pub const TUBE_CORNER_R_UV: f32 = 0.064;

const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

const CABINET_PNG_1A: &[u8] = include_bytes!("../assets/tv_cabinets/1a_charcoal_xbr.png");
const CABINET_PNG_1B: &[u8] = include_bytes!("../assets/tv_cabinets/1b_titanium_hifi.png");
const CABINET_PNG_2A: &[u8] = include_bytes!("../assets/tv_cabinets/2a_walnut_silver.png");
const CABINET_PNG_2B: &[u8] = include_bytes!("../assets/tv_cabinets/2b_rosewood_brass.png");
const CABINET_PNG_3A: &[u8] = include_bytes!("../assets/tv_cabinets/3a_stereo91_wings.png");
const CABINET_PNG_3B: &[u8] = include_bytes!("../assets/tv_cabinets/3b_anthracite_visor.png");

static DECODED_CABINETS: [OnceLock<Vec<u32>>; 6] = [
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
    OnceLock::new(),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PixelRect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

impl PixelRect {
    #[inline]
    pub const fn new(x: usize, y: usize, w: usize, h: usize) -> Self {
        Self { x, y, w, h }
    }

    #[inline]
    pub const fn x2(self) -> usize {
        self.x + self.w
    }

    #[inline]
    pub const fn y2(self) -> usize {
        self.y + self.h
    }

    #[inline]
    pub const fn cx(self) -> usize {
        self.x + self.w / 2
    }

    #[inline]
    pub const fn cy(self) -> usize {
        self.y + self.h / 2
    }

    #[inline]
    pub const fn contains(self, px: usize, py: usize) -> bool {
        px >= self.x && px < self.x2() && py >= self.y && py < self.y2()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TvPanelButton {
    Power,
    Av,
    VolDown,
    VolUp,
    ChDown,
    ChUp,
}

impl TvPanelButton {
    pub const ALL: [TvPanelButton; 6] = [
        Self::Power,
        Self::Av,
        Self::VolDown,
        Self::VolUp,
        Self::ChDown,
        Self::ChUp,
    ];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TvCabinetLayout {
    pub power: PixelRect,
    pub av: PixelRect,
    pub vol_down: PixelRect,
    pub vol_up: PixelRect,
    pub ch_down: PixelRect,
    pub ch_up: PixelRect,
    pub led_center: (usize, usize),
    pub led_restore_rect: PixelRect,
}

impl TvCabinetLayout {
    pub fn rect_for(self, btn: TvPanelButton) -> PixelRect {
        match btn {
            TvPanelButton::Power => self.power,
            TvPanelButton::Av => self.av,
            TvPanelButton::VolDown => self.vol_down,
            TvPanelButton::VolUp => self.vol_up,
            TvPanelButton::ChDown => self.ch_down,
            TvPanelButton::ChUp => self.ch_up,
        }
    }
}

const fn make_led_restore(cx: usize, cy: usize) -> PixelRect {
    let x0 = cx.saturating_sub(12);
    let y0 = cy.saturating_sub(12);
    PixelRect::new(x0, y0, 25, 25)
}

pub fn tv_cabinet_layout(theme: TvCabinetTheme) -> TvCabinetLayout {
    match theme {
        TvCabinetTheme::CharcoalXbr1990 => {
            let led = (484, 824);
            TvCabinetLayout {
                power: PixelRect::new(419, 809, 38, 30),
                av: PixelRect::new(602, 817, 37, 17),
                vol_down: PixelRect::new(653, 817, 42, 17),
                vol_up: PixelRect::new(697, 817, 42, 17),
                ch_down: PixelRect::new(748, 817, 42, 17),
                ch_up: PixelRect::new(792, 817, 42, 17),
                led_center: led,
                led_restore_rect: make_led_restore(led.0, led.1),
            }
        }
        TvCabinetTheme::TitaniumHifi1991 => {
            let led = (484, 824);
            TvCabinetLayout {
                power: PixelRect::new(419, 809, 38, 30),
                av: PixelRect::new(602, 817, 37, 17),
                vol_down: PixelRect::new(653, 817, 42, 17),
                vol_up: PixelRect::new(697, 817, 42, 17),
                ch_down: PixelRect::new(748, 817, 42, 17),
                ch_up: PixelRect::new(792, 817, 42, 17),
                led_center: led,
                led_restore_rect: make_led_restore(led.0, led.1),
            }
        }
        TvCabinetTheme::WalnutSilver1987 => {
            let led = (586, 799);
            TvCabinetLayout {
                power: PixelRect::new(525, 786, 44, 21),
                av: PixelRect::new(671, 786, 40, 21),
                vol_down: PixelRect::new(745, 786, 46, 21),
                vol_up: PixelRect::new(793, 786, 46, 21),
                ch_down: PixelRect::new(869, 786, 45, 21),
                ch_up: PixelRect::new(916, 786, 45, 21),
                led_center: led,
                led_restore_rect: make_led_restore(led.0, led.1),
            }
        }
        TvCabinetTheme::RosewoodBrass1988 => {
            let led = (285, 812);
            TvCabinetLayout {
                power: PixelRect::new(546, 808, 49, 17),
                av: PixelRect::new(597, 808, 37, 17),
                vol_down: PixelRect::new(636, 808, 46, 17),
                vol_up: PixelRect::new(684, 808, 46, 17),
                ch_down: PixelRect::new(732, 808, 45, 17),
                ch_up: PixelRect::new(779, 808, 45, 17),
                led_center: led,
                led_restore_rect: make_led_restore(led.0, led.1),
            }
        }
        TvCabinetTheme::Stereo91Wings => {
            let led = (776, 812);
            TvCabinetLayout {
                power: PixelRect::new(513, 803, 38, 14),
                av: PixelRect::new(564, 803, 33, 14),
                vol_down: PixelRect::new(610, 803, 35, 14),
                vol_up: PixelRect::new(647, 803, 35, 14),
                ch_down: PixelRect::new(690, 803, 30, 14),
                ch_up: PixelRect::new(722, 803, 30, 14),
                led_center: led,
                led_restore_rect: make_led_restore(led.0, led.1),
            }
        }
        TvCabinetTheme::AnthraciteVisor1992 => {
            let led = (747, 822);
            TvCabinetLayout {
                power: PixelRect::new(455, 812, 43, 17),
                av: PixelRect::new(514, 812, 33, 17),
                vol_down: PixelRect::new(557, 812, 41, 17),
                vol_up: PixelRect::new(600, 812, 41, 17),
                ch_down: PixelRect::new(644, 812, 41, 17),
                ch_up: PixelRect::new(687, 812, 41, 17),
                led_center: led,
                led_restore_rect: make_led_restore(led.0, led.1),
            }
        }
    }
}

pub fn hit_test_tv_panel(
    theme: TvCabinetTheme,
    win_x: usize,
    win_y: usize,
) -> Option<TvPanelButton> {
    let layout = tv_cabinet_layout(theme);
    for btn in TvPanelButton::ALL {
        let r = layout.rect_for(btn);
        let pad_x = 1usize;
        let pad_y = 2usize;
        if win_x >= r.x.saturating_sub(pad_x)
            && win_x < r.x2() + pad_x
            && win_y >= r.y.saturating_sub(pad_y)
            && win_y < r.y2() + pad_y
        {
            return Some(btn);
        }
    }
    None
}

// =====================================================================
// CRT tube geometry & color helpers
// =====================================================================

#[inline]
pub fn crt_tube_uv_with_bow(nx: f32, ny: f32, bow_x: f32, bow_y: f32, radial: f32) -> (f32, f32) {
    let r2 = nx * nx + ny * ny;
    let denom = 1.0 + radial;
    let u = nx * (1.0 + bow_x * ny * ny + radial * r2) / denom;
    let v = ny * (1.0 + bow_y * nx * nx + radial * r2) / denom;
    (u, v)
}

#[inline]
pub fn crt_tube_sdf_px(win_x: f32, win_y: f32) -> f32 {
    let hx = SCREEN_W as f32 * 0.5;
    let hy = SCREEN_H as f32 * 0.5;
    let nx = ((win_x - SCREEN_X as f32) / SCREEN_W as f32) * 2.0 - 1.0;
    let ny = ((win_y - SCREEN_Y as f32) / SCREEN_H as f32) * 2.0 - 1.0;
    let (u, v) = crt_tube_uv_with_bow(nx, ny, TUBE_BOW_X, TUBE_BOW_Y, TUBE_RADIAL_BULGE);
    let px = u * hx;
    let py = v * hy;
    let r_px = TUBE_CORNER_R_UV * hy;
    let qx = px.abs() - (hx - r_px);
    let qy = py.abs() - (hy - r_px);
    let out_dist = qx.max(0.0).hypot(qy.max(0.0));
    let in_dist = qx.max(qy).min(0.0);
    out_dist + in_dist - r_px
}

#[inline]
pub fn crt_tube_sdf_and_grad(win_x: f32, win_y: f32) -> (f32, f32, f32) {
    let d = crt_tube_sdf_px(win_x, win_y);
    let dx = crt_tube_sdf_px(win_x + 0.5, win_y) - crt_tube_sdf_px(win_x - 0.5, win_y);
    let dy = crt_tube_sdf_px(win_x, win_y + 0.5) - crt_tube_sdf_px(win_x, win_y - 0.5);
    let len = (dx * dx + dy * dy).sqrt().max(1e-5);
    (d, dx / len, dy / len)
}

#[inline]
pub fn rgb(r: u32, g: u32, b: u32) -> u32 {
    (r.min(255) << 16) | (g.min(255) << 8) | b.min(255)
}

#[inline]
fn adjust_color(color: u32, delta: i32) -> u32 {
    let r = (((color >> 16) & 0xFF) as i32 + delta).clamp(0, 255) as u32;
    let g = (((color >> 8) & 0xFF) as i32 + delta).clamp(0, 255) as u32;
    let b = ((color & 0xFF) as i32 + delta).clamp(0, 255) as u32;
    (r << 16) | (g << 8) | b
}

#[inline]
fn blend_color(dst: u32, src: u32, alpha: f32) -> u32 {
    let a = alpha.clamp(0.0, 1.0);
    let inv = 1.0 - a;
    let r = (((dst >> 16) & 0xFF) as f32 * inv + ((src >> 16) & 0xFF) as f32 * a).round() as u32;
    let g = (((dst >> 8) & 0xFF) as f32 * inv + ((src >> 8) & 0xFF) as f32 * a).round() as u32;
    let b = ((dst & 0xFF) as f32 * inv + (src & 0xFF) as f32 * a).round() as u32;
    rgb(r, g, b)
}

#[inline]
fn rounded_rect_sdf(x: f32, y: f32, rect: PixelRect, r: f32) -> f32 {
    let cx = rect.x as f32 + rect.w as f32 * 0.5;
    let cy = rect.y as f32 + rect.h as f32 * 0.5;
    let hw = rect.w as f32 * 0.5;
    let hh = rect.h as f32 * 0.5;
    let rr = r.min(hw).min(hh);
    let qx = (x - cx).abs() - (hw - rr);
    let qy = (y - cy).abs() - (hh - rr);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rr
}

// =====================================================================
// Safe pure-Rust PNG decoder for embedded 1092x880 8-bit RGB cabinets
// =====================================================================

#[inline]
fn paeth_predictor(a: u8, b: u8, c: u8) -> u8 {
    let a_i = a as i32;
    let b_i = b as i32;
    let c_i = c as i32;
    let p = a_i + b_i - c_i;
    let pa = (p - a_i).abs();
    let pb = (p - b_i).abs();
    let pc = (p - c_i).abs();
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

fn decode_embedded_cabinet_png(bytes: &[u8]) -> Result<Vec<u32>, String> {
    if bytes.len() < 8 || &bytes[..8] != PNG_SIGNATURE {
        return Err("invalid PNG signature".to_string());
    }

    let mut pos = 8usize;
    let mut saw_ihdr = false;
    let mut saw_iend = false;
    let mut idat = Vec::new();

    while pos < bytes.len() {
        if pos + 12 > bytes.len() {
            return Err("truncated PNG chunk header".to_string());
        }
        let length =
            u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
                as usize;
        let chunk_type = &bytes[pos + 4..pos + 8];
        let data_start = pos + 8;
        let data_end = data_start
            .checked_add(length)
            .ok_or_else(|| "PNG chunk length overflow".to_string())?;
        let crc_end = data_end
            .checked_add(4)
            .ok_or_else(|| "PNG chunk CRC overflow".to_string())?;
        if crc_end > bytes.len() {
            return Err("truncated PNG chunk payload".to_string());
        }

        let payload = &bytes[data_start..data_end];
        let expected_crc = u32::from_be_bytes([
            bytes[data_end],
            bytes[data_end + 1],
            bytes[data_end + 2],
            bytes[data_end + 3],
        ]);
        let mut hasher = Hasher::new();
        hasher.update(chunk_type);
        hasher.update(payload);
        if hasher.finalize() != expected_crc {
            return Err("PNG chunk CRC mismatch".to_string());
        }

        match chunk_type {
            b"IHDR" => {
                if saw_ihdr || length != 13 {
                    return Err("invalid PNG IHDR chunk".to_string());
                }
                let width =
                    u32::from_be_bytes([payload[0], payload[1], payload[2], payload[3]]) as usize;
                let height =
                    u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]) as usize;
                let bit_depth = payload[8];
                let color_type = payload[9];
                let compression = payload[10];
                let filter = payload[11];
                let interlace = payload[12];
                if (width, height) != (WINDOW_WIDTH, WINDOW_HEIGHT)
                    || bit_depth != 8
                    || color_type != 2
                    || compression != 0
                    || filter != 0
                    || interlace != 0
                {
                    return Err(format!(
                        "unsupported cabinet PNG format: {width}x{height} depth={bit_depth} color={color_type} comp={compression} filter={filter} interlace={interlace}"
                    ));
                }
                saw_ihdr = true;
            }
            b"IDAT" => {
                if !saw_ihdr {
                    return Err("PNG IDAT appeared before IHDR".to_string());
                }
                idat.extend_from_slice(payload);
            }
            b"IEND" => {
                saw_iend = true;
                break;
            }
            _ => {}
        }
        pos = crc_end;
    }

    if !saw_ihdr || !saw_iend || idat.is_empty() {
        return Err("incomplete PNG stream".to_string());
    }

    let bpp = 3usize;
    let stride = WINDOW_WIDTH * bpp;
    let expected_len = WINDOW_HEIGHT * (1 + stride);
    let mut raw = Vec::with_capacity(expected_len);
    let decoder = ZlibDecoder::new(idat.as_slice());
    decoder
        .take((expected_len + 1) as u64)
        .read_to_end(&mut raw)
        .map_err(|err| format!("PNG zlib decompression failed: {err}"))?;
    if raw.len() != expected_len {
        return Err(format!(
            "unexpected decoded PNG byte count: got {}, expected {expected_len}",
            raw.len()
        ));
    }

    let mut prev_row = vec![0u8; stride];
    let mut curr_row = vec![0u8; stride];
    let mut pixels = Vec::with_capacity(WINDOW_WIDTH * WINDOW_HEIGHT);

    for y in 0..WINDOW_HEIGHT {
        let row_start = y * (1 + stride);
        let filter_mode = raw[row_start];
        let src = &raw[row_start + 1..row_start + 1 + stride];
        match filter_mode {
            0 => curr_row.copy_from_slice(src),
            1 => {
                for i in 0..stride {
                    let left = if i >= bpp { curr_row[i - bpp] } else { 0 };
                    curr_row[i] = src[i].wrapping_add(left);
                }
            }
            2 => {
                for i in 0..stride {
                    curr_row[i] = src[i].wrapping_add(prev_row[i]);
                }
            }
            3 => {
                for i in 0..stride {
                    let left = if i >= bpp {
                        curr_row[i - bpp] as u16
                    } else {
                        0
                    };
                    let up = prev_row[i] as u16;
                    curr_row[i] = src[i].wrapping_add(((left + up) >> 1) as u8);
                }
            }
            4 => {
                for i in 0..stride {
                    let left = if i >= bpp { curr_row[i - bpp] } else { 0 };
                    let up = prev_row[i];
                    let up_left = if i >= bpp { prev_row[i - bpp] } else { 0 };
                    curr_row[i] = src[i].wrapping_add(paeth_predictor(left, up, up_left));
                }
            }
            other => {
                return Err(format!("invalid PNG filter mode {other} on row {y}"));
            }
        }

        for chunk in curr_row.as_chunks::<3>().0 {
            pixels.push(((chunk[0] as u32) << 16) | ((chunk[1] as u32) << 8) | (chunk[2] as u32));
        }
        std::mem::swap(&mut prev_row, &mut curr_row);
    }

    Ok(pixels)
}

fn theme_index_and_png(theme: TvCabinetTheme) -> (usize, &'static [u8]) {
    match theme {
        TvCabinetTheme::CharcoalXbr1990 => (0, CABINET_PNG_1A),
        TvCabinetTheme::TitaniumHifi1991 => (1, CABINET_PNG_1B),
        TvCabinetTheme::WalnutSilver1987 => (2, CABINET_PNG_2A),
        TvCabinetTheme::RosewoodBrass1988 => (3, CABINET_PNG_2B),
        TvCabinetTheme::Stereo91Wings => (4, CABINET_PNG_3A),
        TvCabinetTheme::AnthraciteVisor1992 => (5, CABINET_PNG_3B),
    }
}

pub fn build_tv_frame_for_theme(frame: &mut Vec<u32>, theme: TvCabinetTheme) {
    let (slot, bytes) = theme_index_and_png(theme);
    let cached = DECODED_CABINETS[slot].get_or_init(|| {
        decode_embedded_cabinet_png(bytes).unwrap_or_else(|err| {
            panic!("embedded TV cabinet PNG for {theme:?} failed to decode: {err}")
        })
    });
    frame.resize(WINDOW_WIDTH * WINDOW_HEIGHT, 0);
    frame.copy_from_slice(cached);
}

// =====================================================================
// Dynamic LED standby glow & photorealistic 3D button state overlays
// =====================================================================

pub fn restore_tv_panel_led(frame: &mut [u32], tv_frame_bg: &[u32], theme: TvCabinetTheme) {
    let rect = tv_cabinet_layout(theme).led_restore_rect;
    let height = frame.len().min(tv_frame_bg.len()) / WINDOW_WIDTH;
    let y0 = rect.y.min(height);
    let y1 = rect.y2().min(height);
    let x0 = rect.x.min(WINDOW_WIDTH);
    let x1 = rect.x2().min(WINDOW_WIDTH);
    for y in y0..y1 {
        let row_off = y * WINDOW_WIDTH;
        frame[row_off + x0..row_off + x1].copy_from_slice(&tv_frame_bg[row_off + x0..row_off + x1]);
    }
}

pub fn draw_standby_led(frame: &mut [u32], tv_frame_bg: &[u32], theme: TvCabinetTheme) {
    // Restore original themed panel pixels first so no stale halo persists across switches.
    restore_tv_panel_led(frame, tv_frame_bg, theme);
    let height = frame.len().min(tv_frame_bg.len()) / WINDOW_WIDTH;
    let (cx, cy) = tv_cabinet_layout(theme).led_center;
    let glow_r = 11.5f32;
    let dome_r = 4.6f32;

    let y0 = cy.saturating_sub(12);
    let y1 = (cy + 13).min(height);
    let x0 = cx.saturating_sub(12);
    let x1 = (cx + 13).min(WINDOW_WIDTH);

    for y in y0..y1 {
        let dy = y as f32 - cy as f32;
        let row_off = y * WINDOW_WIDTH;
        for x in x0..x1 {
            let dx = x as f32 - cx as f32;
            let dist = dx.hypot(dy);
            if dist > glow_r {
                continue;
            }
            let idx = row_off + x;
            let base = frame[idx];
            let br = (base >> 16) & 0xFF;
            let bg = (base >> 8) & 0xFF;
            let bb = base & 0xFF;

            // Neutralize baked emerald-green LED emission so zero green ring leaks in standby.
            let g_neutral = bg.min((br + bb) / 2);
            let neutralized = rgb(br, g_neutral, bb);

            // Soft ruby ambient spill over the surrounding faceplate.
            let spill_t = (1.0 - dist / glow_r).clamp(0.0, 1.0);
            let spill_alpha = spill_t * spill_t * 0.56;
            let mut out = blend_color(neutralized, rgb(212, 24, 34), spill_alpha);

            // 3D ruby-red dome core with tiny off-center specular glint at (cx-1, cy-1).
            if dist <= dome_r {
                let norm = (dist / dome_r).clamp(0.0, 1.0);
                let core_curve = (1.0 - norm * norm).max(0.0);
                let mut lr = 160.0 + 95.0 * core_curve;
                let mut lg = 10.0 + 18.0 * core_curve;
                let mut lb = 18.0 + 20.0 * core_curve;
                if dist <= 1.3 {
                    lr = 252.0;
                    lg = 22.0;
                    lb = 30.0;
                }
                let glint = ((1.0 - (dx + 1.0).hypot(dy + 1.0) / 1.45).max(0.0)).powf(2.0) * 105.0;
                let lens = rgb(
                    (lr + glint).round() as u32,
                    (lg + glint * 0.72).round() as u32,
                    (lb + glint * 0.72).round() as u32,
                );
                let alpha = ((dome_r + 0.6 - dist) / 1.1).clamp(0.0, 1.0);
                out = blend_color(out, lens, alpha);
            }

            frame[idx] = out;
        }
    }
}

pub fn apply_tv_panel_button_visual_state(
    frame: &mut [u32],
    tv_frame_bg: &[u32],
    theme: TvCabinetTheme,
    hovered: Option<TvPanelButton>,
    pressed: Option<TvPanelButton>,
) {
    let height = frame.len().min(tv_frame_bg.len()) / WINDOW_WIDTH;
    let layout = tv_cabinet_layout(theme);
    for btn in TvPanelButton::ALL {
        let r = layout.rect_for(btn);
        let y0 = r.y.min(height);
        let y1 = r.y2().min(height);
        let x0 = r.x.min(WINDOW_WIDTH);
        let x1 = r.x2().min(WINDOW_WIDTH);
        // Restore exact unlit photorealistic button pixels first.
        for y in y0..y1 {
            let row_off = y * WINDOW_WIDTH;
            frame[row_off + x0..row_off + x1]
                .copy_from_slice(&tv_frame_bg[row_off + x0..row_off + x1]);
        }

        let is_pressed = pressed == Some(btn);
        let is_hovered = hovered == Some(btn);
        if !is_pressed && !is_hovered {
            continue;
        }

        let corner_r = (r.h as f32 * 0.28).min(5.0);
        for y in y0..y1 {
            let ly = y - y0;
            let row_off = y * WINDOW_WIDTH;
            for x in x0..x1 {
                let d = rounded_rect_sdf(x as f32 + 0.5, y as f32 + 0.5, r, corner_r);
                let mask = ((0.6 - d) / 1.2).clamp(0.0, 1.0);
                if mask <= 0.0 {
                    continue;
                }
                let idx = row_off + x;
                let out = if is_pressed {
                    let src_y = if ly > 0 { y - 1 } else { y };
                    let orig = tv_frame_bg[src_y * WINDOW_WIDTH + x];
                    let delta = if d > -2.0 && ly < r.h / 2 {
                        -34
                    } else if ly + 2 >= r.h {
                        10
                    } else {
                        -16
                    };
                    adjust_color(orig, delta)
                } else {
                    let orig = tv_frame_bg[idx];
                    let rim = d > -1.7 && ly + 2 < r.h;
                    let delta = if rim { 30 } else { 18 };
                    adjust_color(orig, delta)
                };
                frame[idx] = blend_color(tv_frame_bg[idx], out, mask);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn all_six_embedded_cabinets_decode_distinct_textured_and_fast() {
        let mut frames = Vec::with_capacity(TvCabinetTheme::ALL.len());
        for theme in TvCabinetTheme::ALL {
            let mut buf = Vec::new();
            let t0 = Instant::now();
            build_tv_frame_for_theme(&mut buf, theme);
            let elapsed_ms = t0.elapsed().as_millis();
            assert_eq!(buf.len(), WINDOW_WIDTH * WINDOW_HEIGHT);
            assert!(
                elapsed_ms < 2500,
                "decode of {theme:?} took unexpectedly long: {elapsed_ms}ms"
            );

            // Corner studio backdrop must remain bright slate (#333A46, luma > 50).
            let c = buf[2 * WINDOW_WIDTH + 2];
            let c_luma = (((c >> 16) & 0xFF) + ((c >> 8) & 0xFF) + (c & 0xFF)) / 3;
            assert!(
                c_luma > 50,
                "expected slate backdrop luma > 50 on {theme:?}, got {c_luma}"
            );

            // Interior opaque CRT screen center must be zeroed black.
            assert_eq!(
                buf[(SCREEN_Y + SCREEN_H / 2) * WINDOW_WIDTH + (SCREEN_X + SCREEN_W / 2)],
                0,
                "expected black masked CRT interior on {theme:?}"
            );

            // Outer cabinet flank micro-texture variance.
            let mut min_l = 255u32;
            let mut max_l = 0u32;
            for y in 200..400 {
                let p = buf[y * WINDOW_WIDTH + 40];
                let l = (((p >> 16) & 0xFF) + ((p >> 8) & 0xFF) + (p & 0xFF)) / 3;
                min_l = min_l.min(l);
                max_l = max_l.max(l);
            }
            assert!(
                max_l > min_l,
                "expected outer flank texture variance on {theme:?}"
            );

            // Power-on emerald LED must be strongly green at led_center.
            let (lx, ly) = tv_cabinet_layout(theme).led_center;
            let led = buf[ly * WINDOW_WIDTH + lx];
            let (lr, lg, lb) = ((led >> 16) & 0xFF, (led >> 8) & 0xFF, led & 0xFF);
            assert!(
                lg > lr + 80 && lg > lb + 70,
                "expected emerald LED at ({lx},{ly}) on {theme:?}, got 0x{led:06X}"
            );

            frames.push(buf);
        }

        for i in 0..frames.len() {
            for j in (i + 1)..frames.len() {
                assert_ne!(
                    frames[i],
                    frames[j],
                    "themes {:?} and {:?} must decode distinct cabinets",
                    TvCabinetTheme::ALL[i],
                    TvCabinetTheme::ALL[j]
                );
            }
        }
    }

    #[test]
    fn all_panel_buttons_round_trip_without_overlap_and_states_restore() {
        for theme in TvCabinetTheme::ALL {
            let layout = tv_cabinet_layout(theme);
            for i in 0..TvPanelButton::ALL.len() {
                let b1 = TvPanelButton::ALL[i];
                let r1 = layout.rect_for(b1);
                assert_eq!(hit_test_tv_panel(theme, r1.cx(), r1.cy()), Some(b1));
                for j in (i + 1)..TvPanelButton::ALL.len() {
                    let r2 = layout.rect_for(TvPanelButton::ALL[j]);
                    let overlap_x = r1.x < r2.x2() && r2.x < r1.x2();
                    let overlap_y = r1.y < r2.y2() && r2.y < r1.y2();
                    assert!(
                        !(overlap_x && overlap_y),
                        "buttons {:?} and {:?} overlap on {theme:?}",
                        b1,
                        TvPanelButton::ALL[j]
                    );
                }
            }

            let mut bg = Vec::new();
            build_tv_frame_for_theme(&mut bg, theme);
            let mut frame = bg.clone();

            draw_standby_led(&mut frame, &bg, theme);
            let (lx, ly) = layout.led_center;
            let red = frame[ly * WINDOW_WIDTH + lx];
            let (rr, rg, rb) = ((red >> 16) & 0xFF, (red >> 8) & 0xFF, red & 0xFF);
            assert!(
                rr > rg + 110 && rr > rb + 110,
                "expected ruby standby LED core on {theme:?}, got 0x{red:06X}"
            );
            // Ensure zero green halo leaks anywhere inside led_restore_rect.
            for y in layout.led_restore_rect.y..layout.led_restore_rect.y2() {
                for x in layout.led_restore_rect.x..layout.led_restore_rect.x2() {
                    let px = frame[y * WINDOW_WIDTH + x];
                    let (pr, pg, pb) = ((px >> 16) & 0xFF, (px >> 8) & 0xFF, px & 0xFF);
                    assert!(
                        pg <= pr + 20 && pg <= pb + 20,
                        "green LED spill leaked at ({x},{y}) on {theme:?}: 0x{px:06X}"
                    );
                }
            }

            restore_tv_panel_led(&mut frame, &bg, theme);
            assert_eq!(
                frame, bg,
                "restore_tv_panel_led must restore exact pixels on {theme:?}"
            );

            apply_tv_panel_button_visual_state(
                &mut frame,
                &bg,
                theme,
                Some(TvPanelButton::Power),
                None,
            );
            assert_ne!(frame, bg, "hover state must highlight button on {theme:?}");
            apply_tv_panel_button_visual_state(
                &mut frame,
                &bg,
                theme,
                Some(TvPanelButton::Power),
                Some(TvPanelButton::Power),
            );
            assert_ne!(frame, bg, "pressed state must depress button on {theme:?}");
            apply_tv_panel_button_visual_state(&mut frame, &bg, theme, None, None);
            assert_eq!(
                frame, bg,
                "clearing button states must restore exact pixels on {theme:?}"
            );
        }
    }

    #[test]
    fn png_decoder_rejects_bad_signature_and_corrupted_crc() {
        assert!(decode_embedded_cabinet_png(b"not-a-png").is_err());
        let mut corrupted = CABINET_PNG_1A.to_vec();
        let last = corrupted.len() - 1;
        corrupted[last] ^= 0xFF;
        assert!(decode_embedded_cabinet_png(&corrupted).is_err());
    }
}
