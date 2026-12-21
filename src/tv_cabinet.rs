use crate::config::TvCabinetTheme;
use crate::rendering::{SCREEN_H, SCREEN_W, SCREEN_X, SCREEN_Y};

pub const WINDOW_WIDTH: usize = SCREEN_W + SCREEN_X * 2; // 1092
pub const WINDOW_HEIGHT: usize = 880;
pub const TUBE_BOW_X: f32 = 0.032;
pub const TUBE_BOW_Y: f32 = 0.036;
pub const TUBE_RADIAL_BULGE: f32 = 0.008;
pub const TUBE_CORNER_R_UV: f32 = 0.064;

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
            let led = (486, 828);
            TvCabinetLayout {
                power: PixelRect::new(428, 817, 42, 22),
                av: PixelRect::new(582, 818, 36, 21),
                vol_down: PixelRect::new(626, 818, 42, 21),
                vol_up: PixelRect::new(674, 818, 42, 21),
                ch_down: PixelRect::new(724, 818, 42, 21),
                ch_up: PixelRect::new(772, 818, 42, 21),
                led_center: led,
                led_restore_rect: make_led_restore(led.0, led.1),
            }
        }
        TvCabinetTheme::TitaniumHifi1991 => {
            let led = (412, 828);
            TvCabinetLayout {
                power: PixelRect::new(492, 818, 46, 21),
                av: PixelRect::new(548, 818, 38, 21),
                vol_down: PixelRect::new(596, 818, 46, 21),
                vol_up: PixelRect::new(650, 818, 46, 21),
                ch_down: PixelRect::new(706, 818, 46, 21),
                ch_up: PixelRect::new(760, 818, 46, 21),
                led_center: led,
                led_restore_rect: make_led_restore(led.0, led.1),
            }
        }
        TvCabinetTheme::WalnutSilver1987 => {
            let led = (524, 800);
            TvCabinetLayout {
                power: PixelRect::new(456, 790, 46, 20),
                av: PixelRect::new(622, 790, 38, 20),
                vol_down: PixelRect::new(676, 790, 46, 20),
                vol_up: PixelRect::new(730, 790, 46, 20),
                ch_down: PixelRect::new(792, 790, 46, 20),
                ch_up: PixelRect::new(846, 790, 46, 20),
                led_center: led,
                led_restore_rect: make_led_restore(led.0, led.1),
            }
        }
        TvCabinetTheme::RosewoodBrass1988 => {
            let led = (294, 827);
            TvCabinetLayout {
                power: PixelRect::new(508, 817, 48, 23),
                av: PixelRect::new(558, 817, 42, 23),
                vol_down: PixelRect::new(602, 817, 48, 23),
                vol_up: PixelRect::new(652, 817, 48, 23),
                ch_down: PixelRect::new(702, 817, 48, 23),
                ch_up: PixelRect::new(752, 817, 48, 23),
                led_center: led,
                led_restore_rect: make_led_restore(led.0, led.1),
            }
        }
        TvCabinetTheme::Stereo91Wings => {
            let led = (824, 823);
            TvCabinetLayout {
                power: PixelRect::new(468, 814, 46, 19),
                av: PixelRect::new(526, 814, 38, 19),
                vol_down: PixelRect::new(578, 814, 50, 19),
                vol_up: PixelRect::new(630, 814, 50, 19),
                ch_down: PixelRect::new(696, 814, 50, 19),
                ch_up: PixelRect::new(748, 814, 50, 19),
                led_center: led,
                led_restore_rect: make_led_restore(led.0, led.1),
            }
        }
        TvCabinetTheme::AnthraciteVisor1992 => {
            let led = (748, 830);
            TvCabinetLayout {
                power: PixelRect::new(428, 820, 46, 21),
                av: PixelRect::new(482, 820, 38, 21),
                vol_down: PixelRect::new(528, 820, 46, 21),
                vol_up: PixelRect::new(580, 820, 46, 21),
                ch_down: PixelRect::new(634, 820, 46, 21),
                ch_up: PixelRect::new(686, 820, 46, 21),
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
// Geometry & SDF helpers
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
pub fn tv_outer_sdf_px(x: f32, y: f32) -> f32 {
    let half_w = 530.0f32;
    let cx = WINDOW_WIDTH as f32 * 0.5; // 546.0
    let nx_cab = ((x - cx) / half_w).clamp(-1.2, 1.2);
    let crown = 7.0 * (1.0 - nx_cab * nx_cab).max(0.0);
    let y_top = 19.0 - crown;
    let y_bot = 860.0;
    let y_center = (y_top + y_bot) * 0.5;
    let half_h = (y_bot - y_top) * 0.5;
    let r = if y < y_center { 22.0 } else { 16.0 };
    let qx = (x - cx).abs() - (half_w - r);
    let qy = (y - y_center).abs() - (half_h - r);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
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
// Color & fast deterministic procedural noise helpers
// =====================================================================

#[inline]
pub fn rgb(r: u32, g: u32, b: u32) -> u32 {
    (r.min(255) << 16) | (g.min(255) << 8) | b.min(255)
}

#[inline]
pub fn color_channel(color: u32, shift: u32) -> u32 {
    (color >> shift) & 0xFF
}

#[inline]
pub fn adjust_color(color: u32, delta: i32) -> u32 {
    let adj = |ch: u32| -> u32 { (ch as i32 + delta).clamp(0, 255) as u32 };
    rgb(
        adj(color_channel(color, 16)),
        adj(color_channel(color, 8)),
        adj(color_channel(color, 0)),
    )
}

#[inline]
fn scale_rgb(color: u32, dr: i32, dg: i32, db: i32) -> u32 {
    let r = (color_channel(color, 16) as i32 + dr).clamp(0, 255) as u32;
    let g = (color_channel(color, 8) as i32 + dg).clamp(0, 255) as u32;
    let b = (color_channel(color, 0) as i32 + db).clamp(0, 255) as u32;
    rgb(r, g, b)
}

#[inline]
pub fn blend_color(color: u32, target: u32, alpha: f32) -> u32 {
    let a = alpha.clamp(0.0, 1.0);
    let ia = 1.0 - a;
    let r = (color_channel(color, 16) as f32 * ia + color_channel(target, 16) as f32 * a).round()
        as u32;
    let g =
        (color_channel(color, 8) as f32 * ia + color_channel(target, 8) as f32 * a).round() as u32;
    let b =
        (color_channel(color, 0) as f32 * ia + color_channel(target, 0) as f32 * a).round() as u32;
    rgb(r, g, b)
}

#[inline]
fn blend_pixel_u8(bg: u32, fg: u32, alpha_u8: u32) -> u32 {
    if alpha_u8 == 0 {
        return bg;
    }
    if alpha_u8 >= 255 {
        return fg;
    }
    let inv = 255 - alpha_u8;
    let r = (((bg >> 16) & 0xFF) * inv + ((fg >> 16) & 0xFF) * alpha_u8) / 255;
    let g = (((bg >> 8) & 0xFF) * inv + ((fg >> 8) & 0xFF) * alpha_u8) / 255;
    let b = ((bg & 0xFF) * inv + (fg & 0xFF) * alpha_u8) / 255;
    (r << 16) | (g << 8) | b
}

#[inline]
fn hash_u32(x: u32, y: u32, seed: u32) -> u32 {
    let mut h = x
        .wrapping_mul(374761393)
        .wrapping_add(y.wrapping_mul(668265263))
        .wrapping_add(seed.wrapping_mul(1442695041));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}

/// Fast deterministic noise in [-1.0, 1.0].
#[inline]
fn hash_signed(x: i32, y: i32, seed: u32) -> f32 {
    let v = (hash_u32(x as u32, y as u32, seed) & 0x3FF) as f32;
    (v * (1.0 / 511.5)) - 1.0
}

#[inline]
fn value_noise_2d(x: f32, y: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);

    let a = hash_signed(ix, iy, seed);
    let b = hash_signed(ix + 1, iy, seed);
    let c = hash_signed(ix, iy + 1, seed);
    let d = hash_signed(ix + 1, iy + 1, seed);
    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uy
}

/// Multi-scale ABS pebble-grain heightfield (coarse mold stipple + fine micro-grain).
#[inline]
fn pebble_height(x: usize, y: usize, seed: u32) -> f32 {
    let coarse = value_noise_2d(x as f32 * 0.28, y as f32 * 0.28, seed);
    let fine = hash_signed(x as i32, y as i32, seed ^ 0xA5A5);
    coarse * 0.62 + fine * 0.38
}

/// Normal-mapped ABS micro-texture shading delta (directional overhead-left key light).
#[inline]
fn pebble_abs_delta(x: usize, y: usize, seed: u32, strength: f32) -> f32 {
    let h0 = pebble_height(x, y, seed);
    let hx = pebble_height(x + 1, y, seed) - pebble_height(x.saturating_sub(1), y, seed);
    let hy = pebble_height(x, y + 1, seed) - pebble_height(x, y.saturating_sub(1), seed);
    let ndl = -hx * 0.34 - hy * 0.86;
    (h0 * 0.42 + ndl * 0.72) * strength
}

/// Anisotropic horizontal brushed anodized metal streak + specular delta.
#[inline]
fn brushed_metal_delta(x: usize, y: usize, seed: u32, amp: f32) -> f32 {
    let long_s = value_noise_2d(x as f32 * 0.045, y as f32 * 1.0, seed);
    let med_s = value_noise_2d(x as f32 * 0.14, y as f32 * 0.95, seed ^ 0x51F2);
    let micro = hash_signed(x as i32, y as i32, seed ^ 0x9973);
    (long_s * 0.56 + med_s * 0.30 + micro * 0.14) * amp
}

/// Smooth wood fiber sample returning (tone in [-1, 1], pore darkness in [0, 1]).
#[inline]
fn wood_fiber(along: f32, across: f32, seed: u32) -> (f32, f32) {
    let warp = value_noise_2d(along * 0.011, across * 0.036, seed) * 7.5
        + value_noise_2d(along * 0.028, across * 0.09, seed ^ 0x3C3C) * 2.2;
    let ring = ((across + warp) * 0.18).sin();
    let fine_streak = value_noise_2d(along * 0.022, across * 0.62, seed ^ 0x71E9);
    let pore_raw = value_noise_2d(along * 0.085, across * 0.85, seed ^ 0xC107);
    let pore = ((pore_raw - 0.35) * 2.6).clamp(0.0, 1.0);
    let tone = (ring * 0.48 + fine_streak * 0.52).clamp(-1.0, 1.0);
    (tone, pore)
}

/// Mitered American Walnut (2A): vertical grain on side stiles, horizontal grain on rails, 45° corner seams.
#[inline]
fn sample_walnut_mitered(x: usize, y: usize, px: f32, py: f32, fy: f32) -> u32 {
    let dist_l = (px - 16.0).max(0.0);
    let dist_r = (1076.0 - px).max(0.0);
    let dist_t = (py - 14.0).max(0.0);
    let dist_b = (860.0 - py).max(0.0);
    let dx = dist_l.min(dist_r);
    let dy = dist_t.min(dist_b);

    let horizontal = dy <= dx;
    let (tone, pore) = if horizontal {
        wood_fiber(x as f32, y as f32, 0x2A01)
    } else {
        wood_fiber(y as f32, x as f32, 0x2A02)
    };

    let miter_diff = (dx - dy).abs();
    let in_corner = (px < 110.0 || px > 982.0) && (py < 110.0 || py > 776.0);
    let miter_seam = if in_corner && miter_diff < 2.2 {
        (1.0 - miter_diff / 2.2).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let light = (1.0 - fy) * 14.0 + if px < 546.0 { 4.0 } else { -3.0 };
    let oil_sheen = (0.5 + 0.5 * tone) * 12.0;
    let r = (74.0 + tone * 26.0 - pore * 24.0 + light + oil_sheen * 0.4).clamp(18.0, 148.0);
    let g = (47.0 + tone * 17.0 - pore * 16.0 + light * 0.72 + oil_sheen * 0.25).clamp(12.0, 102.0);
    let b = (30.0 + tone * 11.0 - pore * 11.0 + light * 0.45).clamp(8.0, 68.0);
    let mut color = rgb(r as u32, g as u32, b as u32);
    if miter_seam > 0.0 {
        color = blend_color(color, 0x1A0F08, miter_seam * 0.78);
    } else if in_corner && (2.2..3.6).contains(&miter_diff) && horizontal {
        color = adjust_color(color, 7);
    }
    color
}

/// Satin-varnished reddish Brazilian Rosewood (2B) with subtle resin streaks and clearcoat highlight.
#[inline]
fn sample_rosewood(x: usize, y: usize, px: f32, py: f32, fy: f32) -> u32 {
    let dist_l = (px - 16.0).max(0.0);
    let dist_r = (1076.0 - px).max(0.0);
    let dist_t = (py - 14.0).max(0.0);
    let dist_b = (860.0 - py).max(0.0);
    let dx = dist_l.min(dist_r);
    let dy = dist_t.min(dist_b);

    let (tone, pore) = if dy <= dx * 1.15 {
        wood_fiber(x as f32, y as f32, 0x2B11)
    } else {
        wood_fiber(y as f32, x as f32, 0x2B22)
    };
    let dark_vein =
        ((value_noise_2d(x as f32 * 0.015, y as f32 * 0.24, 0x2B88) - 0.15) * 2.1).clamp(0.0, 1.0);
    let varnish = (1.0 - fy) * 18.0 + ((1.0 - ((px - 260.0) / 560.0).abs()).clamp(0.0, 1.0)) * 9.0;
    let r = (76.0 + tone * 26.0 - pore * 16.0 - dark_vein * 24.0 + varnish).clamp(20.0, 142.0);
    let g = (31.0 + tone * 11.0 - pore * 9.0 - dark_vein * 14.0 + varnish * 0.56).clamp(8.0, 74.0);
    let b = (23.0 + tone * 8.0 - pore * 7.0 - dark_vein * 10.0 + varnish * 0.42).clamp(6.0, 56.0);
    rgb(r as u32, g as u32, b as u32)
}

// =====================================================================
// 2x-Supersampled Geometric Retro Stroke Font (Eurostile / Microgramma)
// =====================================================================

#[inline]
fn dist_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let abx = bx - ax;
    let aby = by - ay;
    let apx = px - ax;
    let apy = py - ay;
    let len2 = abx * abx + aby * aby;
    let t = if len2 > 1e-6 {
        ((apx * abx + apy * aby) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (apx - abx * t).hypot(apy - aby * t)
}

#[derive(Clone, Copy)]
enum Stroke {
    Line(f32, f32, f32, f32),
    /// Squared-corner Eurostile superellipse loop box `(x0, y0, x1, y1, corner_r)`
    RoundBox(f32, f32, f32, f32, f32),
}

fn glyph_advance_ratio(ch: char) -> f32 {
    match ch.to_ascii_uppercase() {
        'I' | '1' | ':' | '.' => 0.34,
        'M' | 'W' => 0.86,
        'L' | 'F' | 'E' | 'T' => 0.66,
        '-' | '+' => 0.56,
        '/' => 0.52,
        ' ' => 0.38,
        _ => 0.72,
    }
}

fn glyph_strokes(ch: char) -> &'static [Stroke] {
    use Stroke::*;
    const A: &[Stroke] = &[
        Line(0.08, 0.96, 0.42, 0.04),
        Line(0.42, 0.04, 0.58, 0.04),
        Line(0.58, 0.04, 0.92, 0.96),
        Line(0.24, 0.66, 0.76, 0.66),
    ];
    const B: &[Stroke] = &[
        Line(0.14, 0.04, 0.14, 0.96),
        Line(0.14, 0.04, 0.68, 0.04),
        Line(0.68, 0.04, 0.86, 0.14),
        Line(0.86, 0.14, 0.86, 0.38),
        Line(0.86, 0.38, 0.68, 0.48),
        Line(0.14, 0.48, 0.72, 0.48),
        Line(0.72, 0.48, 0.90, 0.58),
        Line(0.90, 0.58, 0.90, 0.84),
        Line(0.90, 0.84, 0.72, 0.96),
        Line(0.72, 0.96, 0.14, 0.96),
    ];
    const C: &[Stroke] = &[
        Line(0.88, 0.22, 0.74, 0.04),
        Line(0.74, 0.04, 0.28, 0.04),
        Line(0.28, 0.04, 0.12, 0.20),
        Line(0.12, 0.20, 0.12, 0.80),
        Line(0.12, 0.80, 0.28, 0.96),
        Line(0.28, 0.96, 0.74, 0.96),
        Line(0.74, 0.96, 0.88, 0.78),
    ];
    const D: &[Stroke] = &[
        Line(0.14, 0.04, 0.14, 0.96),
        Line(0.14, 0.04, 0.68, 0.04),
        Line(0.68, 0.04, 0.88, 0.22),
        Line(0.88, 0.22, 0.88, 0.78),
        Line(0.88, 0.78, 0.68, 0.96),
        Line(0.68, 0.96, 0.14, 0.96),
    ];
    const E: &[Stroke] = &[
        Line(0.16, 0.04, 0.16, 0.96),
        Line(0.16, 0.04, 0.88, 0.04),
        Line(0.16, 0.49, 0.76, 0.49),
        Line(0.16, 0.96, 0.88, 0.96),
    ];
    const F: &[Stroke] = &[
        Line(0.16, 0.04, 0.16, 0.96),
        Line(0.16, 0.04, 0.88, 0.04),
        Line(0.16, 0.50, 0.76, 0.50),
    ];
    const G: &[Stroke] = &[
        Line(0.88, 0.22, 0.74, 0.04),
        Line(0.74, 0.04, 0.28, 0.04),
        Line(0.28, 0.04, 0.12, 0.20),
        Line(0.12, 0.20, 0.12, 0.80),
        Line(0.12, 0.80, 0.28, 0.96),
        Line(0.28, 0.96, 0.76, 0.96),
        Line(0.76, 0.96, 0.88, 0.80),
        Line(0.88, 0.80, 0.88, 0.52),
        Line(0.88, 0.52, 0.52, 0.52),
    ];
    const H: &[Stroke] = &[
        Line(0.14, 0.04, 0.14, 0.96),
        Line(0.86, 0.04, 0.86, 0.96),
        Line(0.14, 0.50, 0.86, 0.50),
    ];
    const I: &[Stroke] = &[Line(0.50, 0.04, 0.50, 0.96)];
    const J: &[Stroke] = &[
        Line(0.76, 0.04, 0.76, 0.80),
        Line(0.76, 0.80, 0.58, 0.96),
        Line(0.58, 0.96, 0.26, 0.96),
        Line(0.26, 0.96, 0.12, 0.78),
    ];
    const K: &[Stroke] = &[
        Line(0.14, 0.04, 0.14, 0.96),
        Line(0.86, 0.04, 0.22, 0.54),
        Line(0.38, 0.44, 0.88, 0.96),
    ];
    const L: &[Stroke] = &[Line(0.16, 0.04, 0.16, 0.96), Line(0.16, 0.96, 0.88, 0.96)];
    const M: &[Stroke] = &[
        Line(0.10, 0.96, 0.10, 0.04),
        Line(0.10, 0.04, 0.22, 0.04),
        Line(0.22, 0.04, 0.50, 0.74),
        Line(0.50, 0.74, 0.78, 0.04),
        Line(0.78, 0.04, 0.90, 0.04),
        Line(0.90, 0.04, 0.90, 0.96),
    ];
    const N: &[Stroke] = &[
        Line(0.14, 0.96, 0.14, 0.04),
        Line(0.14, 0.04, 0.24, 0.04),
        Line(0.24, 0.04, 0.76, 0.96),
        Line(0.76, 0.96, 0.86, 0.96),
        Line(0.86, 0.96, 0.86, 0.04),
    ];
    const O: &[Stroke] = &[RoundBox(0.10, 0.04, 0.90, 0.96, 0.22)];
    const P: &[Stroke] = &[
        Line(0.14, 0.96, 0.14, 0.04),
        Line(0.14, 0.04, 0.70, 0.04),
        Line(0.70, 0.04, 0.88, 0.18),
        Line(0.88, 0.18, 0.88, 0.42),
        Line(0.88, 0.42, 0.70, 0.56),
        Line(0.70, 0.56, 0.14, 0.56),
    ];
    const Q: &[Stroke] = &[
        RoundBox(0.10, 0.04, 0.90, 0.90, 0.22),
        Line(0.58, 0.72, 0.90, 0.98),
    ];
    const R: &[Stroke] = &[
        Line(0.14, 0.96, 0.14, 0.04),
        Line(0.14, 0.04, 0.70, 0.04),
        Line(0.70, 0.04, 0.88, 0.18),
        Line(0.88, 0.18, 0.88, 0.40),
        Line(0.88, 0.40, 0.70, 0.54),
        Line(0.70, 0.54, 0.14, 0.54),
        Line(0.60, 0.54, 0.88, 0.96),
    ];
    const S: &[Stroke] = &[
        Line(0.86, 0.18, 0.72, 0.04),
        Line(0.72, 0.04, 0.26, 0.04),
        Line(0.26, 0.04, 0.12, 0.18),
        Line(0.12, 0.18, 0.12, 0.36),
        Line(0.12, 0.36, 0.26, 0.48),
        Line(0.26, 0.48, 0.74, 0.52),
        Line(0.74, 0.52, 0.88, 0.64),
        Line(0.88, 0.64, 0.88, 0.82),
        Line(0.88, 0.82, 0.74, 0.96),
        Line(0.74, 0.96, 0.26, 0.96),
        Line(0.26, 0.96, 0.12, 0.82),
    ];
    const T: &[Stroke] = &[Line(0.06, 0.04, 0.94, 0.04), Line(0.50, 0.04, 0.50, 0.96)];
    const U: &[Stroke] = &[
        Line(0.14, 0.04, 0.14, 0.78),
        Line(0.14, 0.78, 0.30, 0.96),
        Line(0.30, 0.96, 0.70, 0.96),
        Line(0.70, 0.96, 0.86, 0.78),
        Line(0.86, 0.78, 0.86, 0.04),
    ];
    const V: &[Stroke] = &[
        Line(0.10, 0.04, 0.44, 0.96),
        Line(0.44, 0.96, 0.56, 0.96),
        Line(0.56, 0.96, 0.90, 0.04),
    ];
    const W: &[Stroke] = &[
        Line(0.06, 0.04, 0.22, 0.96),
        Line(0.22, 0.96, 0.34, 0.96),
        Line(0.34, 0.96, 0.50, 0.28),
        Line(0.50, 0.28, 0.66, 0.96),
        Line(0.66, 0.96, 0.78, 0.96),
        Line(0.78, 0.96, 0.94, 0.04),
    ];
    const X: &[Stroke] = &[Line(0.12, 0.04, 0.88, 0.96), Line(0.88, 0.04, 0.12, 0.96)];
    const Y: &[Stroke] = &[
        Line(0.12, 0.04, 0.50, 0.54),
        Line(0.88, 0.04, 0.50, 0.54),
        Line(0.50, 0.54, 0.50, 0.96),
    ];
    const Z: &[Stroke] = &[
        Line(0.12, 0.04, 0.88, 0.04),
        Line(0.88, 0.04, 0.12, 0.96),
        Line(0.12, 0.96, 0.88, 0.96),
    ];
    const D0: &[Stroke] = &[RoundBox(0.12, 0.04, 0.88, 0.96, 0.22)];
    const D1: &[Stroke] = &[Line(0.22, 0.20, 0.52, 0.04), Line(0.52, 0.04, 0.52, 0.96)];
    const D2: &[Stroke] = &[
        Line(0.14, 0.20, 0.28, 0.04),
        Line(0.28, 0.04, 0.74, 0.04),
        Line(0.74, 0.04, 0.88, 0.18),
        Line(0.88, 0.18, 0.88, 0.36),
        Line(0.88, 0.36, 0.14, 0.96),
        Line(0.14, 0.96, 0.88, 0.96),
    ];
    const D3: &[Stroke] = &[
        Line(0.14, 0.18, 0.28, 0.04),
        Line(0.28, 0.04, 0.72, 0.04),
        Line(0.72, 0.04, 0.86, 0.18),
        Line(0.86, 0.18, 0.86, 0.36),
        Line(0.86, 0.36, 0.70, 0.49),
        Line(0.36, 0.49, 0.70, 0.49),
        Line(0.70, 0.49, 0.88, 0.62),
        Line(0.88, 0.62, 0.88, 0.82),
        Line(0.88, 0.82, 0.72, 0.96),
        Line(0.72, 0.96, 0.28, 0.96),
        Line(0.28, 0.96, 0.14, 0.82),
    ];
    const D4: &[Stroke] = &[
        Line(0.70, 0.96, 0.70, 0.04),
        Line(0.70, 0.04, 0.12, 0.66),
        Line(0.12, 0.66, 0.90, 0.66),
    ];
    const D5: &[Stroke] = &[
        Line(0.84, 0.04, 0.18, 0.04),
        Line(0.18, 0.04, 0.16, 0.46),
        Line(0.16, 0.46, 0.72, 0.46),
        Line(0.72, 0.46, 0.88, 0.60),
        Line(0.88, 0.60, 0.88, 0.82),
        Line(0.88, 0.82, 0.72, 0.96),
        Line(0.72, 0.96, 0.26, 0.96),
        Line(0.26, 0.96, 0.12, 0.82),
    ];
    const D6: &[Stroke] = &[
        Line(0.82, 0.14, 0.68, 0.04),
        Line(0.68, 0.04, 0.28, 0.04),
        Line(0.28, 0.04, 0.12, 0.20),
        Line(0.12, 0.20, 0.12, 0.80),
        RoundBox(0.12, 0.46, 0.88, 0.96, 0.18),
    ];
    const D7: &[Stroke] = &[Line(0.12, 0.04, 0.88, 0.04), Line(0.88, 0.04, 0.34, 0.96)];
    const D8: &[Stroke] = &[
        RoundBox(0.16, 0.04, 0.84, 0.48, 0.16),
        RoundBox(0.12, 0.48, 0.88, 0.96, 0.18),
    ];
    const D9: &[Stroke] = &[
        RoundBox(0.12, 0.04, 0.88, 0.54, 0.18),
        Line(0.88, 0.20, 0.88, 0.80),
        Line(0.88, 0.80, 0.72, 0.96),
        Line(0.72, 0.96, 0.28, 0.96),
    ];
    const MINUS: &[Stroke] = &[Line(0.12, 0.50, 0.88, 0.50)];
    const PLUS: &[Stroke] = &[Line(0.12, 0.50, 0.88, 0.50), Line(0.50, 0.18, 0.50, 0.82)];
    const SLASH: &[Stroke] = &[Line(0.20, 0.96, 0.80, 0.04)];
    const COLON: &[Stroke] = &[Line(0.50, 0.28, 0.50, 0.32), Line(0.50, 0.72, 0.50, 0.76)];
    const DOT: &[Stroke] = &[Line(0.50, 0.88, 0.50, 0.92)];
    match ch.to_ascii_uppercase() {
        'A' => A,
        'B' => B,
        'C' => C,
        'D' => D,
        'E' => E,
        'F' => F,
        'G' => G,
        'H' => H,
        'I' => I,
        'J' => J,
        'K' => K,
        'L' => L,
        'M' => M,
        'N' => N,
        'O' => O,
        'P' => P,
        'Q' => Q,
        'R' => R,
        'S' => S,
        'T' => T,
        'U' => U,
        'V' => V,
        'W' => W,
        'X' => X,
        'Y' => Y,
        'Z' => Z,
        '0' => D0,
        '1' => D1,
        '2' => D2,
        '3' => D3,
        '4' => D4,
        '5' => D5,
        '6' => D6,
        '7' => D7,
        '8' => D8,
        '9' => D9,
        '-' => MINUS,
        '+' => PLUS,
        '/' => SLASH,
        ':' => COLON,
        '.' => DOT,
        _ => &[],
    }
}

#[inline]
fn glyph_sdf(strokes: &[Stroke], px: f32, py: f32, gw: f32, gh: f32) -> f32 {
    let mut d = f32::MAX;
    for &st in strokes {
        let sd = match st {
            Stroke::Line(ax, ay, bx, by) => {
                dist_to_segment(px, py, ax * gw, ay * gh, bx * gw, by * gh)
            }
            Stroke::RoundBox(x0, y0, x1, y1, cr) => {
                let cx = (x0 + x1) * 0.5 * gw;
                let cy = (y0 + y1) * 0.5 * gh;
                let hw = (x1 - x0) * 0.5 * gw;
                let hh = (y1 - y0) * 0.5 * gh;
                let r = (cr * gw.min(gh)).min(hw).min(hh);
                let qx = (px - cx).abs() - (hw - r);
                let qy = (py - cy).abs() - (hh - r);
                (qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r).abs()
            }
        };
        if sd < d {
            d = sd;
        }
    }
    d
}

fn retro_text_width(text: &str, cap_h: f32, tracking: f32) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let mut w = 0.0f32;
    let count = text.chars().count();
    for (i, ch) in text.chars().enumerate() {
        w += cap_h * glyph_advance_ratio(ch);
        if i + 1 < count {
            w += tracking;
        }
    }
    w
}

/// Renders anti-aliased `2x2` supersampled geometric retro typography with optional custom color callback.
#[allow(clippy::too_many_arguments)]
fn draw_retro_text_with<F>(
    frame: &mut [u32],
    text: &str,
    center_x: f32,
    top_y: f32,
    cap_h: f32,
    stroke_w: f32,
    tracking: f32,
    mut color_at: F,
) where
    F: FnMut(f32) -> (u32, u32), // returns (fg_rgb, alpha_0_255)
{
    let height = frame.len() / WINDOW_WIDTH;
    let total_w = retro_text_width(text, cap_h, tracking);
    let mut cursor_x = center_x - total_w * 0.5;
    let half_stroke = stroke_w * 0.5;
    let pad = (half_stroke + 1.5).ceil();

    for ch in text.chars() {
        let gw = cap_h * glyph_advance_ratio(ch);
        let strokes = glyph_strokes(ch);
        if !strokes.is_empty() {
            let x0 = (cursor_x - pad).floor().max(0.0) as usize;
            let x1 = (cursor_x + gw + pad).ceil().min(WINDOW_WIDTH as f32) as usize;
            let y0 = (top_y - pad).floor().max(0.0) as usize;
            let y1 = (top_y + cap_h + pad).ceil().min(height as f32) as usize;

            for y in y0..y1 {
                let row_off = y * WINDOW_WIDTH;
                let ny_norm = ((y as f32 + 0.5 - top_y) / cap_h).clamp(0.0, 1.0);
                let (fg, base_alpha) = color_at(ny_norm);
                for x in x0..x1 {
                    let mut hits = 0.0f32;
                    for sy in [0.25f32, 0.75f32] {
                        for sx in [0.25f32, 0.75f32] {
                            let lx = (x as f32 + sx) - cursor_x;
                            let ly = (y as f32 + sy) - top_y;
                            let d = glyph_sdf(strokes, lx, ly, gw, cap_h);
                            hits += ((half_stroke + 0.45 - d) / 0.9).clamp(0.0, 1.0);
                        }
                    }
                    let cov = hits * 0.25;
                    if cov > 0.01 {
                        let a = (cov * base_alpha as f32).round().clamp(0.0, 255.0) as u32;
                        let idx = row_off + x;
                        frame[idx] = blend_pixel_u8(frame[idx], fg, a);
                    }
                }
            }
        }
        cursor_x += gw + tracking;
    }
}

fn draw_silkscreen_centered(
    frame: &mut [u32],
    text: &str,
    center_x: usize,
    top_y: usize,
    color: u32,
) {
    // Unified 12px cap-height retro Eurostile silkscreen labels across all 6 cabinets.
    draw_retro_text_with(
        frame,
        text,
        center_x as f32 + 0.5,
        top_y as f32,
        12.0,
        1.55,
        1.4,
        |_| (color, 238),
    );
}

#[derive(Clone, Copy)]
enum EmblemPalette {
    Chrome,
    SatinSilver,
    GoldChrome,
    GunmetalChrome,
    DarkEtched,
}

fn draw_emblem_badge(
    frame: &mut [u32],
    text: &str,
    center_x: usize,
    top_y: usize,
    cap_h: f32,
    palette: EmblemPalette,
    plate_rect: Option<PixelRect>,
) {
    if let Some(rect) = plate_rect {
        draw_rounded_rect(frame, rect, 3, |x, y| {
            let ly = y - rect.y;
            let lx = x - rect.x;
            let border = ly == 0 || ly + 1 == rect.h || lx == 0 || lx + 1 == rect.w;
            if border {
                if ly == 0 || lx == 0 {
                    0x0A0C0E
                } else {
                    0x505660
                }
            } else {
                let brush = brushed_metal_delta(x, y, 0xE710, 4.0) as i32;
                adjust_color(0x1D2026, brush + if ly < rect.h / 2 { 3 } else { -3 })
            }
        });
    }

    let stroke = (cap_h * 0.165).clamp(1.85, 2.45);
    let tracking = (cap_h * 0.175).clamp(2.0, 2.6);

    if !matches!(palette, EmblemPalette::DarkEtched) {
        // Crisp drop shadow offset 1px down-right for metallic raised badges
        draw_retro_text_with(
            frame,
            text,
            center_x as f32 + 1.5,
            top_y as f32 + 1.2,
            cap_h,
            stroke + 0.1,
            tracking,
            |_| (0x060709, 215),
        );
    }

    // Metallic gradient or crisp dark anodized-etched letterforms
    draw_retro_text_with(
        frame,
        text,
        center_x as f32 + 0.5,
        top_y as f32,
        cap_h,
        stroke,
        tracking,
        |ny| {
            let c = match palette {
                EmblemPalette::Chrome => {
                    if ny < 0.35 {
                        0xF2F5FA
                    } else if ny < 0.55 {
                        0xC8D0DC
                    } else if ny < 0.80 {
                        0x9DA6B4
                    } else {
                        0xDDE3EC
                    }
                }
                EmblemPalette::SatinSilver => {
                    if ny < 0.45 {
                        0xE6E8EC
                    } else {
                        0xADB2BA
                    }
                }
                EmblemPalette::GoldChrome => {
                    if ny < 0.35 {
                        0xF5E3B3
                    } else if ny < 0.62 {
                        0xCFAF6E
                    } else {
                        0x9E7F46
                    }
                }
                EmblemPalette::GunmetalChrome => {
                    if ny < 0.38 {
                        0xCFD6DE
                    } else if ny < 0.68 {
                        0x8E97A4
                    } else {
                        0xAEB7C4
                    }
                }
                EmblemPalette::DarkEtched => {
                    if ny < 0.5 {
                        0x1C2027
                    } else {
                        0x2C323B
                    }
                }
            };
            (c, 255)
        },
    );
}

// =====================================================================
// Primitive cabinet hardware drawing helpers
// =====================================================================

#[inline]
fn rounded_rect_contains(lx: usize, ly: usize, w: usize, h: usize, radius: usize) -> bool {
    let radius = radius.min(w / 2).min(h / 2);
    if radius == 0 {
        return true;
    }
    let left = lx < radius;
    let right = lx >= w - radius;
    let top = ly < radius;
    let bottom = ly >= h - radius;
    if (left || right) && (top || bottom) {
        let cx = if left { radius } else { w - 1 - radius };
        let cy = if top { radius } else { h - 1 - radius };
        let dx = lx.abs_diff(cx);
        let dy = ly.abs_diff(cy);
        dx * dx + dy * dy <= radius * radius
    } else {
        true
    }
}

fn draw_rounded_rect<F>(frame: &mut [u32], rect: PixelRect, radius: usize, mut color_at: F)
where
    F: FnMut(usize, usize) -> u32,
{
    let height = frame.len() / WINDOW_WIDTH;
    let y_end = rect.y2().min(height);
    let x_end = rect.x2().min(WINDOW_WIDTH);
    for y in rect.y..y_end {
        let row_off = y * WINDOW_WIDTH;
        for x in rect.x..x_end {
            if rounded_rect_contains(x - rect.x, y - rect.y, rect.w, rect.h, radius) {
                frame[row_off + x] = color_at(x, y);
            }
        }
    }
}

fn draw_hline(frame: &mut [u32], x1: usize, x2: usize, y: usize, color: u32) {
    if y >= frame.len() / WINDOW_WIDTH {
        return;
    }
    let row_off = y * WINDOW_WIDTH;
    for x in x1..x2.min(WINDOW_WIDTH) {
        frame[row_off + x] = color;
    }
}

fn draw_vline(frame: &mut [u32], x: usize, y1: usize, y2: usize, color: u32) {
    if x >= WINDOW_WIDTH {
        return;
    }
    let height = frame.len() / WINDOW_WIDTH;
    for y in y1..y2.min(height) {
        frame[y * WINDOW_WIDTH + x] = color;
    }
}

fn draw_micro_grille(
    frame: &mut [u32],
    rect: PixelRect,
    frame_color: u32,
    pitch: usize,
    mesh: bool,
) {
    let well = PixelRect::new(
        rect.x.saturating_sub(3),
        rect.y.saturating_sub(3),
        rect.w + 6,
        rect.h + 6,
    );
    draw_rounded_rect(frame, well, 4, |x, y| {
        let ly = y - well.y;
        let lx = x - well.x;
        let d = if ly < 2 || lx < 2 {
            -14
        } else if ly + 2 >= well.h || lx + 2 >= well.w {
            16
        } else {
            -6
        };
        adjust_color(frame_color, d)
    });

    let cone_cx = rect.x as f32 + rect.w as f32 * 0.5;
    let cone_cy = rect.y as f32 + rect.h as f32 * 0.5;
    let max_r = (rect.w.min(rect.h) as f32 * 0.44).max(12.0);
    let height = frame.len() / WINDOW_WIDTH;

    for y in rect.y..rect.y2().min(height) {
        let ly = y - rect.y;
        let row_off = y * WINDOW_WIDTH;
        let py_slot = ly % pitch;
        let stag = if (ly / pitch).is_multiple_of(2) {
            0
        } else {
            pitch / 2
        };
        for x in rect.x..rect.x2().min(WINDOW_WIDTH) {
            let dx = x as f32 - cone_cx;
            let dy = y as f32 - cone_cy;
            let dist = (dx * dx * 0.65 + dy * dy).sqrt();
            let cone_shade = if dist < max_r {
                -(((1.0 - dist / max_r) * 8.0) as i32)
            } else {
                0
            };
            let px_slot = (x + stag) % pitch;
            let in_hole = if mesh {
                py_slot >= 1 && py_slot + 1 < pitch && px_slot >= 1 && px_slot + 1 < pitch
            } else {
                py_slot >= 1 && py_slot <= pitch / 2 && px_slot < pitch / 2
            };
            let c = if in_hole {
                if py_slot == 1 {
                    adjust_color(0x0B0C0F, cone_shade)
                } else {
                    0x050608
                }
            } else if py_slot == 0 {
                adjust_color(frame_color, 12 + cone_shade / 2)
            } else {
                adjust_color(frame_color, -4 + cone_shade / 2)
            };
            frame[row_off + x] = c;
        }
    }
}

fn draw_slatted_grille(
    frame: &mut [u32],
    rect: PixelRect,
    slat_color: u32,
    border_color: u32,
    num_slats: usize,
    wood_mode: bool,
) {
    let height = frame.len() / WINDOW_WIDTH;
    draw_rounded_rect(frame, rect, 3, |x, y| {
        let lx = x - rect.x;
        let ly = y - rect.y;
        let on_edge = lx < 2 || ly < 2 || lx + 2 >= rect.w || ly + 2 >= rect.h;
        if on_edge {
            if ly < 2 || lx < 2 {
                adjust_color(border_color, -18)
            } else {
                adjust_color(border_color, 14)
            }
        } else {
            0x090808
        }
    });

    if num_slats == 0 || rect.h <= 6 {
        return;
    }
    let inner_h = rect.h - 6;
    let slot_h = inner_h as f32 / num_slats as f32;
    for y in (rect.y + 3)..(rect.y2().saturating_sub(3)).min(height) {
        let ly = (y - rect.y - 3) as f32;
        let frac = (ly / slot_h).fract();
        let row_off = y * WINDOW_WIDTH;
        for x in (rect.x + 3)..(rect.x2().saturating_sub(3)).min(WINDOW_WIDTH) {
            let color = if frac < 0.56 {
                let base = if wood_mode {
                    let (t, p) = wood_fiber(x as f32, y as f32, 0x2A55);
                    scale_rgb(
                        slat_color,
                        (t * 14.0 - p * 12.0) as i32,
                        (t * 10.0 - p * 9.0) as i32,
                        (t * 7.0 - p * 6.0) as i32,
                    )
                } else {
                    adjust_color(slat_color, brushed_metal_delta(x, y, 0x2B44, 4.0) as i32)
                };
                if frac < 0.16 {
                    adjust_color(base, 14)
                } else if frac > 0.44 {
                    adjust_color(base, -14)
                } else {
                    base
                }
            } else {
                0x070606
            };
            frame[row_off + x] = color;
        }
    }
}

fn draw_rca_jack(frame: &mut [u32], cx: usize, cy: usize, ring_color: u32, collar_rgb: u32) {
    let fcx = cx as f32 + 0.5;
    let fcy = cy as f32 + 0.5;
    let height = frame.len() / WINDOW_WIDTH;
    let max_r = 10.0f32;
    let min_x = cx.saturating_sub(11);
    let max_x = (cx + 12).min(WINDOW_WIDTH);
    let min_y = cy.saturating_sub(11);
    let max_y = (cy + 12).min(height);

    for y in min_y..max_y {
        let row_off = y * WINDOW_WIDTH;
        for x in min_x..max_x {
            let dx = (x as f32 + 0.5) - fcx;
            let dy = (y as f32 + 0.5) - fcy;
            let dist = dx.hypot(dy);
            if dist > max_r {
                continue;
            }
            let light = (-dx * 0.45 - dy * 0.85) / max_r;
            let target = if dist < 2.5 {
                0x040507
            } else if dist < 4.2 {
                adjust_color(collar_rgb, (light * 48.0) as i32)
            } else if dist < 7.2 {
                adjust_color(ring_color, (light * 34.0) as i32)
            } else if dist < 8.6 {
                adjust_color(collar_rgb, (light * 36.0 - 18.0) as i32)
            } else {
                0x0A0B0E
            };
            let cov = (max_r - dist).clamp(0.0, 1.0);
            let idx = row_off + x;
            frame[idx] = blend_color(frame[idx], target, cov);
        }
    }
}

#[derive(Clone, Copy)]
enum ButtonStyle {
    CharcoalBevel,
    PowerLatch,
    BrushedMetal { base: u32, rim: u32 },
    PianoKey { base: u32 },
    Pill3d { base: u32 },
    RockerHalf { base: u32, is_left: bool },
    DualBevel { base: u32 },
}

fn draw_panel_button(frame: &mut [u32], rect: PixelRect, style: ButtonStyle) {
    match style {
        ButtonStyle::CharcoalBevel | ButtonStyle::PowerLatch => {
            let is_power = matches!(style, ButtonStyle::PowerLatch);
            let well = PixelRect::new(
                rect.x.saturating_sub(2),
                rect.y.saturating_sub(2),
                rect.w + 4,
                rect.h + 4,
            );
            draw_rounded_rect(frame, well, 3, |_, y| {
                if y == well.y {
                    0x07080B
                } else if y + 1 == well.y2() {
                    0x4A505A
                } else {
                    0x101216
                }
            });
            let base = if is_power { 0x353942 } else { 0x3B404A };
            draw_rounded_rect(frame, rect, 2, |x, y| {
                let lx = x - rect.x;
                let ly = y - rect.y;
                let bevel = if ly < 2 {
                    20
                } else if ly + 2 >= rect.h {
                    -16
                } else if lx < 2 {
                    8
                } else if lx + 2 >= rect.w {
                    -10
                } else {
                    0
                };
                let ridge = if is_power
                    && (6..16).contains(&ly)
                    && ly.is_multiple_of(3)
                    && lx > 6
                    && lx + 7 < rect.w
                {
                    -10
                } else {
                    0
                };
                let grain = pebble_abs_delta(x, y, 0xB001, 2.5) as i32;
                adjust_color(base, bevel + ridge + grain)
            });
        }
        ButtonStyle::BrushedMetal { base, rim } => {
            let well = PixelRect::new(
                rect.x.saturating_sub(1),
                rect.y.saturating_sub(1),
                rect.w + 2,
                rect.h + 2,
            );
            draw_rounded_rect(
                frame,
                well,
                3,
                |_, y| if y == well.y { 0x16181C } else { rim },
            );
            draw_rounded_rect(frame, rect, 2, |x, y| {
                let ly = y - rect.y;
                let lx = x - rect.x;
                let brush = brushed_metal_delta(x, y, 0xB002, 7.0) as i32;
                let bevel = if ly < 2 {
                    26
                } else if ly + 2 >= rect.h {
                    -20
                } else if lx < 1 {
                    10
                } else if lx + 1 >= rect.w {
                    -12
                } else {
                    0
                };
                adjust_color(base, bevel + brush)
            });
        }
        ButtonStyle::PianoKey { base } => {
            draw_rounded_rect(frame, rect, 2, |x, y| {
                let ly = y - rect.y;
                let lx = x - rect.x;
                let brush = brushed_metal_delta(x, y, 0xB003, 5.0) as i32;
                let rib = if (5..rect.h.saturating_sub(5)).contains(&ly) && ly.is_multiple_of(3) {
                    -11
                } else if (5..rect.h.saturating_sub(5)).contains(&ly) && ly % 3 == 1 {
                    7
                } else {
                    0
                };
                let bevel = if ly < 2 {
                    22
                } else if ly + 2 >= rect.h {
                    -20
                } else if lx == 0 || lx + 1 == rect.w {
                    -18
                } else {
                    0
                };
                adjust_color(base, bevel + brush + rib)
            });
        }
        ButtonStyle::Pill3d { base } => {
            let r = rect.h / 2;
            let well = PixelRect::new(
                rect.x.saturating_sub(2),
                rect.y.saturating_sub(2),
                rect.w + 4,
                rect.h + 4,
            );
            draw_rounded_rect(frame, well, r + 2, |_, y| {
                if y < well.y + well.h / 2 {
                    0x07080A
                } else {
                    0x3C414A
                }
            });
            draw_rounded_rect(frame, rect, r, |x, y| {
                let ly = y - rect.y;
                let t = ly as f32 / rect.h.max(1) as f32;
                let crown = ((0.5 - (t - 0.34).abs()).max(0.0) * 34.0) as i32;
                let bot = if t > 0.78 { -16 } else { 0 };
                let grain = pebble_abs_delta(x, y, 0xB004, 2.0) as i32;
                adjust_color(base, crown + bot + grain - 8)
            });
        }
        ButtonStyle::RockerHalf { base, is_left } => {
            let r = 4;
            draw_rounded_rect(frame, rect, r, |x, y| {
                let lx = x - rect.x;
                let ly = y - rect.y;
                let t = ly as f32 / rect.h.max(1) as f32;
                let concave = (((t - 0.5).abs()) * 20.0 - 4.0) as i32;
                let top_hi = if ly < 2 { 16 } else { 0 };
                let bot_sh = if ly + 2 >= rect.h { -14 } else { 0 };
                let split_edge = if (is_left && lx + 2 >= rect.w) || (!is_left && lx < 2) {
                    -16
                } else {
                    0
                };
                let grain = pebble_abs_delta(x, y, 0xB005, 1.8) as i32;
                adjust_color(base, concave + top_hi + bot_sh + split_edge + grain)
            });
        }
        ButtonStyle::DualBevel { base } => {
            let well = PixelRect::new(
                rect.x.saturating_sub(2),
                rect.y.saturating_sub(2),
                rect.w + 4,
                rect.h + 4,
            );
            draw_rounded_rect(frame, well, 3, |_, y| {
                if y == well.y {
                    0x060709
                } else if y + 1 == well.y2() {
                    0x444952
                } else {
                    0x0F1115
                }
            });
            draw_rounded_rect(frame, rect, 2, |x, y| {
                let lx = x - rect.x;
                let ly = y - rect.y;
                let outer_bevel = if ly < 2 {
                    22
                } else if ly + 2 >= rect.h {
                    -18
                } else if lx < 2 {
                    10
                } else if lx + 2 >= rect.w {
                    -12
                } else {
                    0
                };
                let inner_dish = if (4..rect.h.saturating_sub(4)).contains(&ly)
                    && (5..rect.w.saturating_sub(5)).contains(&lx)
                {
                    -6
                } else {
                    0
                };
                adjust_color(base, outer_bevel + inner_dish)
            });
        }
    }
}

fn draw_ir_window(frame: &mut [u32], rect: PixelRect, radius: usize) {
    let bezel = PixelRect::new(
        rect.x.saturating_sub(2),
        rect.y.saturating_sub(2),
        rect.w + 4,
        rect.h + 4,
    );
    draw_rounded_rect(frame, bezel, radius + 1, |_, y| {
        if y == bezel.y {
            0x08090C
        } else if y + 1 == bezel.y2() {
            0x444852
        } else {
            0x111318
        }
    });
    draw_rounded_rect(frame, rect, radius, |x, y| {
        let lx = x - rect.x;
        let ly = y - rect.y;
        let sheen = if ly < 6 && lx > 4 && (lx + ly * 2) < rect.w.saturating_sub(8) {
            22 - (ly as i32 * 2)
        } else {
            0
        };
        let dx = lx as f32 - rect.w as f32 * 0.56;
        let dy = ly as f32 - rect.h as f32 * 0.50;
        let dist = dx.hypot(dy);
        let diode = if dist < 6.0 {
            ((1.0 - dist / 6.0) * 18.0) as i32
        } else {
            0
        };
        let r = (34 + sheen + diode).clamp(0, 255) as u32;
        let g = (7 + sheen / 2 + diode / 6).clamp(0, 255) as u32;
        let b = (12 + sheen / 2 + diode / 4).clamp(0, 255) as u32;
        rgb(r, g, b)
    });
}

fn draw_led_dome(frame: &mut [u32], cx: usize, cy: usize, standby_red: bool) {
    let cxf = cx as f32 + 0.5;
    let cyf = cy as f32 + 0.5;
    let height = frame.len() / WINDOW_WIDTH;
    let glow_radius = 11.0f32;
    let outer_radius = 5.6f32;
    let lens_radius = 4.35f32;
    let min_x = (cxf - glow_radius - 1.0).max(0.0) as usize;
    let max_x = (cxf + glow_radius + 2.0).min(WINDOW_WIDTH as f32) as usize;
    let min_y = (cyf - glow_radius - 1.0).max(0.0) as usize;
    let max_y = (cyf + glow_radius + 2.0).min(height as f32) as usize;

    let glow_col = if standby_red { 0xFF2820 } else { 0x22EE66 };
    let rim_col = if standby_red { 0x18090B } else { 0x0A120C };

    for y in min_y..max_y {
        let row_off = y * WINDOW_WIDTH;
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let dist = (px - cxf).hypot(py - cyf);
            if dist < glow_radius {
                let glow = (1.0 - dist / glow_radius).powf(1.8) * 0.32;
                frame[row_off + x] = blend_color(frame[row_off + x], glow_col, glow);
            }
        }
    }

    for y in min_y..max_y {
        let row_off = y * WINDOW_WIDTH;
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let dist = (px - cxf).hypot(py - cyf);
            let outer_alpha = (outer_radius + 0.5 - dist).clamp(0.0, 1.0);
            if outer_alpha <= 0.0 {
                continue;
            }
            let idx = row_off + x;
            frame[idx] = blend_color(frame[idx], rim_col, outer_alpha);

            let lens_alpha = (lens_radius + 0.5 - dist).clamp(0.0, 1.0);
            if lens_alpha > 0.0 {
                let intensity = (1.0 - dist / lens_radius).clamp(0.0, 1.0);
                let spec = ((px - (cxf - 1.5)).hypot(py - (cyf - 1.5))).clamp(0.0, 3.0);
                let glint = ((1.0 - spec / 3.0) * 65.0) as u32;
                let lens = if standby_red {
                    rgb(
                        (178.0 + 74.0 * intensity) as u32 + glint,
                        (24.0 + 38.0 * intensity) as u32 + glint / 2,
                        (22.0 + 28.0 * intensity) as u32 + glint / 2,
                    )
                } else {
                    rgb(
                        (38.0 + 88.0 * intensity) as u32 + glint,
                        (182.0 + 68.0 * intensity) as u32 + glint,
                        (82.0 + 48.0 * intensity) as u32 + glint / 2,
                    )
                };
                frame[idx] = blend_color(frame[idx], lens, lens_alpha);
            }
        }
    }
}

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
    // Always restore original themed cabinet pixels before drawing the ruby standby glow
    // so light fascias (2A silver, 2B bronze) never show a hardcoded dark square patch.
    restore_tv_panel_led(frame, tv_frame_bg, theme);
    let (cx, cy) = tv_cabinet_layout(theme).led_center;
    draw_led_dome(frame, cx, cy, true);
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
        // Always restore exact original unlit button pixels first.
        for y in y0..y1 {
            let row_off = y * WINDOW_WIDTH;
            frame[row_off + x0..row_off + x1]
                .copy_from_slice(&tv_frame_bg[row_off + x0..row_off + x1]);
        }

        if pressed == Some(btn) {
            for y in y0..y1 {
                let ly = y - y0;
                let row_off = y * WINDOW_WIDTH;
                for x in x0..x1 {
                    let lx = x - x0;
                    let src_y = if ly > 0 { y - 1 } else { y };
                    let orig = tv_frame_bg[src_y * WINDOW_WIDTH + x];
                    let delta = if ly < 2 || lx == 0 {
                        -38
                    } else if ly + 1 >= y1 - y0 {
                        12
                    } else {
                        -18
                    };
                    frame[row_off + x] = adjust_color(orig, delta);
                }
            }
        } else if hovered == Some(btn) {
            for y in y0..y1 {
                let ly = y - y0;
                let row_off = y * WINDOW_WIDTH;
                for x in x0..x1 {
                    let lx = x - x0;
                    let rim = ly == 0 || lx == 0 || lx + 1 == x1 - x0;
                    let delta = if rim { 34 } else { 18 };
                    frame[row_off + x] = adjust_color(tv_frame_bg[row_off + x], delta);
                }
            }
        }
    }
}

// =====================================================================
// Full cabinet builder across all 6 themes
// =====================================================================

pub fn build_tv_frame_for_theme(frame: &mut Vec<u32>, theme: TvCabinetTheme) {
    frame.resize(WINDOW_WIDTH * WINDOW_HEIGHT, 0);

    let light_len = (-0.26f32 * -0.26 + -0.89f32 * -0.89 + 0.38f32 * 0.38).sqrt();
    let (lx, ly_dir, lz) = (-0.26 / light_len, -0.89 / light_len, 0.38 / light_len);
    let tv_cx = WINDOW_WIDTH as f32 * 0.5;
    let shroud_rect = PixelRect::new(56, 33, 980, 735);
    let inner_trim_rect = PixelRect::new(49, 27, 994, 745);

    for y in 0..WINDOW_HEIGHT {
        let py = y as f32 + 0.5;
        let fy = y as f32 / WINDOW_HEIGHT as f32;
        let row_off = y * WINDOW_WIDTH;
        for x in 0..WINDOW_WIDTH {
            let px = x as f32 + 0.5;
            let fx = x as f32 / WINDOW_WIDTH as f32;

            // Ultra-fast skip strictly inside the curved CRT tube interior (tube_d < -10.0)
            if (126..966).contains(&x) && (94..709).contains(&y) {
                frame[row_off + x] = 0x0A0E10;
                continue;
            }

            // Studio slate backdrop framing the TV silhouette & soft 2-stage drop shadow
            let wx = fx - 0.5;
            let wy = fy - 0.5;
            let vig = ((wx * wx + wy * wy) * 12.0) as i32;
            let mut backdrop_rgb = rgb(
                (58 - vig).clamp(0, 255) as u32,
                (64 - vig).clamp(0, 255) as u32,
                (76 - vig).clamp(0, 255) as u32,
            );

            let outer_d = tv_outer_sdf_px(px, py);
            if outer_d > -1.0 {
                let ao_d = tv_outer_sdf_px(px, py - 1.5).max(0.0);
                let ao = if ao_d < 13.5 {
                    let t = 1.0 - ao_d / 13.5;
                    t * t * 0.78
                } else {
                    0.0
                };
                let cast_d = tv_outer_sdf_px(px - 3.0, py - 7.5).max(0.0);
                let cast = if cast_d < 19.0 {
                    let t = 1.0 - cast_d / 19.0;
                    t * t * 0.62
                } else {
                    0.0
                };
                backdrop_rgb = blend_color(backdrop_rgb, 0x020305, (ao + cast).clamp(0.0, 0.94));
            }

            if outer_d > 0.65 {
                frame[row_off + x] = backdrop_rgb;
                continue;
            }

            // Check tube distance before computing expensive material noise
            let tube_d_fast = crt_tube_sdf_px(px, py);
            if tube_d_fast < -10.0 {
                frame[row_off + x] = 0x0A0E10;
                continue;
            }

            let nx_cab = ((px - tv_cx) / 530.0).clamp(-1.0, 1.0);
            let cyl = (1.0 - nx_cab * nx_cab) * 8.0;
            let top_light = (1.0 - fy).powf(1.4) * 18.0;
            let lower_drop = fy * 11.0;

            let mut tv_pixel = match theme {
                TvCabinetTheme::CharcoalXbr1990 => {
                    let pebble = pebble_abs_delta(x, y, 0x1A00, 4.4);
                    let mut l = 44.0 + cyl + top_light - lower_drop + pebble;
                    if (42.0..838.0).contains(&py)
                        && ((px - 32.0).abs() < 1.6 || (px - 1060.0).abs() < 1.6)
                    {
                        let v_fade = ((py - 42.0) / 16.0)
                            .min((838.0 - py) / 16.0)
                            .clamp(0.0, 1.0);
                        let outer_side = px < 32.0 || px > 1060.0;
                        l += v_fade * if outer_side { -11.0 } else { 8.0 };
                    }
                    let c = l.clamp(14.0, 86.0);
                    rgb(c as u32, (c + 3.0) as u32, (c + 7.0) as u32)
                }
                TvCabinetTheme::TitaniumHifi1991 => {
                    let pebble = pebble_abs_delta(x, y, 0x1B00, 3.8);
                    let l = 52.0 + cyl + top_light * 0.9 - lower_drop * 0.9 + pebble;
                    let c = l.clamp(18.0, 96.0);
                    rgb((c + 4.0) as u32, (c + 3.0) as u32, c as u32)
                }
                TvCabinetTheme::WalnutSilver1987 => {
                    let sd = rounded_rect_sdf(px, py, shroud_rect, 10.0);
                    if sd < 0.0 {
                        let pebble = pebble_abs_delta(x, y, 0x2A09, 3.4);
                        let l = (30.0 + (1.0 - fy) * 14.0 + pebble).clamp(14.0, 62.0) as u32;
                        rgb(l, l + 1, l + 3)
                    } else if rounded_rect_sdf(px, py, inner_trim_rect, 12.0) < 0.0 {
                        let td = rounded_rect_sdf(px, py, inner_trim_rect, 12.0);
                        let brush = brushed_metal_delta(x, y, 0x2A10, 8.0);
                        let edge = if td > -1.8 {
                            -34.0
                        } else if sd < 1.8 {
                            28.0
                        } else {
                            0.0
                        };
                        let l =
                            (182.0 + (1.0 - fy) * 26.0 + brush + edge).clamp(108.0, 232.0) as u32;
                        rgb(l, l + 2, l + 5)
                    } else {
                        sample_walnut_mitered(x, y, px, py, fy)
                    }
                }
                TvCabinetTheme::RosewoodBrass1988 => {
                    let sd = rounded_rect_sdf(px, py, shroud_rect, 14.0);
                    if sd < 0.0 {
                        let pebble = pebble_abs_delta(x, y, 0x2B09, 3.2);
                        let l = (28.0 + (1.0 - fy) * 13.0 + pebble).clamp(12.0, 58.0) as u32;
                        rgb(l + 1, l, l)
                    } else if rounded_rect_sdf(px, py, inner_trim_rect, 16.0) < 0.0 {
                        let td = rounded_rect_sdf(px, py, inner_trim_rect, 16.0);
                        let brush = brushed_metal_delta(x, y, 0x2B10, 8.0);
                        let edge = if td > -1.8 {
                            -32.0
                        } else if sd < 1.8 {
                            26.0
                        } else {
                            0.0
                        };
                        let l = (166.0 + (1.0 - fy) * 24.0 + brush + edge).clamp(96.0, 226.0);
                        rgb(l as u32, (l * 0.87) as u32, (l * 0.62) as u32)
                    } else {
                        sample_rosewood(x, y, px, py, fy)
                    }
                }
                TvCabinetTheme::Stereo91Wings => {
                    let pebble = pebble_abs_delta(x, y, 0x3A00, 3.6);
                    let l = (36.0 + cyl * 0.8 + top_light * 0.78 - lower_drop * 0.8 + pebble)
                        .clamp(14.0, 76.0);
                    rgb(l as u32, (l + 2.0) as u32, (l + 4.0) as u32)
                }
                TvCabinetTheme::AnthraciteVisor1992 => {
                    let pebble = pebble_abs_delta(x, y, 0x3B00, 4.0);
                    let facet = if px < 84.0 && (30.0..760.0).contains(&py) {
                        10.0 * (1.0 - px / 84.0)
                    } else if px > 1008.0 && (30.0..760.0).contains(&py) {
                        -8.0 * ((px - 1008.0) / 84.0)
                    } else {
                        0.0
                    };
                    let l = (42.0 + cyl + top_light * 0.86 - lower_drop * 0.86 + pebble + facet)
                        .clamp(15.0, 84.0);
                    rgb(l as u32, (l + 2.0) as u32, (l + 6.0) as u32)
                }
            };

            // Outer sculpted bezel rim & shadow reveal groove
            if outer_d > -5.4 {
                let ogx = tv_outer_sdf_px(px + 0.5, py) - tv_outer_sdf_px(px - 0.5, py);
                let ogy = tv_outer_sdf_px(px, py + 0.5) - tv_outer_sdf_px(px, py - 0.5);
                let olen = ogx.hypot(ogy).max(1e-5);
                let onx = ogx / olen;
                let ony = ogy / olen;
                let rim_dot = (onx * -0.28 + ony * -0.96).clamp(-1.0, 1.0);

                match theme {
                    TvCabinetTheme::CharcoalXbr1990 => {
                        if outer_d > -0.85 {
                            tv_pixel = 0x07090C;
                        } else if outer_d > -3.95 {
                            let across = 1.0 - ((outer_d + 2.4).abs() / 1.55).clamp(0.0, 1.0);
                            let border_l =
                                (138.0 + rim_dot * 30.0 + across * 16.0).clamp(108.0, 196.0);
                            tv_pixel = rgb(
                                border_l as u32,
                                (border_l + 5.0).min(255.0) as u32,
                                (border_l + 12.0).min(255.0) as u32,
                            );
                        } else {
                            let groove_t = (1.0 - (outer_d + 4.65).abs() / 0.75).clamp(0.0, 1.0);
                            tv_pixel = blend_color(tv_pixel, 0x101319, groove_t * 0.85);
                        }
                    }
                    TvCabinetTheme::TitaniumHifi1991 => {
                        if outer_d > -0.85 {
                            tv_pixel = 0x0A0B0D;
                        } else if outer_d > -3.6 {
                            let edge_l = (102.0 + rim_dot * 28.0).clamp(62.0, 146.0);
                            tv_pixel =
                                rgb((edge_l + 4.0) as u32, (edge_l + 2.0) as u32, edge_l as u32);
                        }
                    }
                    TvCabinetTheme::WalnutSilver1987 => {
                        if outer_d > -0.9 {
                            tv_pixel = 0x140C07;
                        } else if outer_d > -3.2 {
                            tv_pixel = adjust_color(tv_pixel, (rim_dot * 26.0) as i32);
                        }
                    }
                    TvCabinetTheme::RosewoodBrass1988 => {
                        if outer_d > -0.9 {
                            tv_pixel = 0x140806;
                        } else if outer_d > -3.8 {
                            tv_pixel = adjust_color(tv_pixel, (rim_dot * 28.0) as i32);
                        }
                    }
                    TvCabinetTheme::Stereo91Wings | TvCabinetTheme::AnthraciteVisor1992 => {
                        if outer_d > -0.85 {
                            tv_pixel = 0x060709;
                        } else if outer_d > -3.4 {
                            let edge_l = (78.0 + rim_dot * 24.0).clamp(46.0, 118.0);
                            tv_pixel =
                                rgb(edge_l as u32, (edge_l + 2.0) as u32, (edge_l + 5.0) as u32);
                        }
                    }
                }
            }

            // Curved CRT tube bezel funnel + rubber shadow-mask gasket + theme pinstripe
            if tube_d_fast < 34.0 {
                let (tube_d, gx, gy) = crt_tube_sdf_and_grad(px, py);
                if tube_d < 0.0 {
                    tv_pixel = 0x0A0E10;
                } else if tube_d < 4.5 {
                    let bead = if tube_d > 3.2 {
                        (1.0 - (tube_d - 3.85).abs() / 0.65).max(0.0) * 6.0
                    } else {
                        0.0
                    };
                    let gl = (8.0 + bead).clamp(6.0, 18.0) as u32;
                    tv_pixel = rgb(gl, gl + 1, gl + 3);
                } else if tube_d < 26.8 {
                    let wall_t = ((tube_d - 4.5) / 22.3).clamp(0.0, 1.0);
                    let n_len = (gx * gx + gy * gy + 0.58 * 0.58).sqrt().max(1e-5);
                    let nx3 = -gx / n_len;
                    let ny3 = -gy / n_len;
                    let nz3 = 0.58 / n_len;
                    let ndotl = (nx3 * lx + ny3 * ly_dir + nz3 * lz).clamp(0.0, 1.0);
                    let rim_catch =
                        ((wall_t - 0.88).max(0.0) / 0.12).clamp(0.0, 1.0) * 14.0 * ndotl;
                    let grain = pebble_abs_delta(x, y, 0xF001, 2.1);
                    let base_offset = match theme {
                        TvCabinetTheme::TitaniumHifi1991 => 18.0,
                        TvCabinetTheme::Stereo91Wings => 12.0,
                        _ => 15.0,
                    };
                    let funnel_l = (base_offset
                        + wall_t * 15.0
                        + ndotl * (22.0 + wall_t * 22.0)
                        + rim_catch
                        + grain)
                        .clamp(11.0, 88.0);
                    let tint_r = if theme == TvCabinetTheme::TitaniumHifi1991 {
                        2.0
                    } else {
                        0.0
                    };
                    let tint_b = if theme == TvCabinetTheme::WalnutSilver1987
                        || theme == TvCabinetTheme::RosewoodBrass1988
                    {
                        4.0
                    } else {
                        7.0
                    };
                    tv_pixel = rgb(
                        (funnel_l + tint_r) as u32,
                        (funnel_l + 3.0) as u32,
                        (funnel_l + tint_b) as u32,
                    );
                } else if theme == TvCabinetTheme::TitaniumHifi1991 && tube_d < 30.8 {
                    // Continuous brushed champagne-silver bezel pinstripe ring (1B)
                    let t = (1.0 - (tube_d - 28.8).abs() / 2.0).clamp(0.0, 1.0);
                    let p_col = if (27.6..29.9).contains(&tube_d) {
                        let sheen = brushed_metal_delta(x, y, 0x1B99, 6.0) as i32;
                        adjust_color(0xC9C2B3, (t * 24.0) as i32 + sheen)
                    } else {
                        0x181716
                    };
                    tv_pixel = blend_color(tv_pixel, p_col, 0.94);
                } else if tube_d < 30.5 {
                    let groove_d = (tube_d - 28.0).abs();
                    if groove_d < 1.1 {
                        tv_pixel = adjust_color(tv_pixel, -22);
                    } else if tube_d > 28.5 {
                        tv_pixel = adjust_color(tv_pixel, 10);
                    }
                }
            }

            let out = if outer_d < -0.65 {
                tv_pixel
            } else {
                let cov = ((0.65 - outer_d) / 1.30).clamp(0.0, 1.0);
                blend_color(backdrop_rgb, tv_pixel, cov)
            };
            frame[row_off + x] = out;
        }
    }

    match theme {
        TvCabinetTheme::CharcoalXbr1990 => decorate_1a_charcoal_xbr(frame),
        TvCabinetTheme::TitaniumHifi1991 => decorate_1b_titanium_hifi(frame),
        TvCabinetTheme::WalnutSilver1987 => decorate_2a_walnut_silver(frame),
        TvCabinetTheme::RosewoodBrass1988 => decorate_2b_rosewood_brass(frame),
        TvCabinetTheme::Stereo91Wings => decorate_3a_stereo91_wings(frame),
        TvCabinetTheme::AnthraciteVisor1992 => decorate_3b_anthracite_visor(frame),
    }
}

fn decorate_1a_charcoal_xbr(frame: &mut [u32]) {
    let layout = tv_cabinet_layout(TvCabinetTheme::CharcoalXbr1990);
    // Horizontal brushed gunmetal accent strip beneath curved bezel
    let strip = PixelRect::new(34, 767, WINDOW_WIDTH - 68, 4);
    draw_rounded_rect(frame, strip, 1, |x, y| {
        let brush = brushed_metal_delta(x, y, 0x1A77, 8.0) as i32;
        let v = if y == strip.y {
            18
        } else if y + 1 == strip.y2() {
            -18
        } else {
            0
        };
        adjust_color(0x555B64, brush + v)
    });

    // Centered raised brushed-chrome OXIDENES badge
    draw_emblem_badge(
        frame,
        "OXIDENES",
        WINDOW_WIDTH / 2,
        775,
        14.0,
        EmblemPalette::Chrome,
        Some(PixelRect::new(WINDOW_WIDTH / 2 - 86, 773, 172, 19)),
    );

    // Lower left & right micro-perforated stereo speaker grilles
    draw_micro_grille(frame, PixelRect::new(36, 778, 218, 68), 0x2A2E35, 5, false);
    draw_micro_grille(frame, PixelRect::new(838, 778, 218, 68), 0x2A2E35, 5, false);

    // Recessed dark gunmetal control bay
    let bay = PixelRect::new(266, 795, 560, 52);
    draw_rounded_rect(frame, bay, 6, |x, y| {
        let ly = y - bay.y;
        let lx = x - bay.x;
        let brush = brushed_metal_delta(x, y, 0x1A33, 3.0) as i32;
        if ly < 2 || lx < 2 {
            0x090B0E
        } else if ly + 2 >= bay.h || lx + 2 >= bay.w {
            0x4A505A
        } else {
            adjust_color(0x1B1E24, brush)
        }
    });

    // Divider seams
    for sep_x in [414usize, 568usize] {
        draw_vline(frame, sep_x, 801, 841, 0x0B0D11);
        draw_vline(frame, sep_x + 1, 801, 841, 0x353A44);
    }

    // Gold-collared RCA jacks
    draw_silkscreen_centered(frame, "VIDEO", 296, 801, 0xBCC3CE);
    draw_silkscreen_centered(frame, "L", 344, 801, 0xBCC3CE);
    draw_silkscreen_centered(frame, "R", 386, 801, 0xBCC3CE);
    draw_rca_jack(frame, 296, 829, 0xE2B52B, 0xC8A550);
    draw_rca_jack(frame, 344, 829, 0xDFE4EA, 0xC8A550);
    draw_rca_jack(frame, 386, 829, 0xCC3535, 0xC8A550);

    // Power latch switch + emerald glass LED + ruby IR sensor window
    draw_silkscreen_centered(frame, "POWER", layout.power.cx(), 801, 0xBCC3CE);
    draw_panel_button(frame, layout.power, ButtonStyle::PowerLatch);
    draw_led_dome(frame, layout.led_center.0, layout.led_center.1, false);
    draw_silkscreen_centered(frame, "IR", 530, 801, 0x9CA4B2);
    draw_ir_window(frame, PixelRect::new(504, 816, 52, 24), 3);

    // 5 beveled tactile buttons
    draw_silkscreen_centered(frame, "AV", layout.av.cx(), 801, 0xBCC3CE);
    draw_silkscreen_centered(frame, "VOL -", layout.vol_down.cx(), 801, 0xBCC3CE);
    draw_silkscreen_centered(frame, "VOL +", layout.vol_up.cx(), 801, 0xBCC3CE);
    draw_silkscreen_centered(frame, "CH -", layout.ch_down.cx(), 801, 0xBCC3CE);
    draw_silkscreen_centered(frame, "CH +", layout.ch_up.cx(), 801, 0xBCC3CE);
    for btn in [
        layout.av,
        layout.vol_down,
        layout.vol_up,
        layout.ch_down,
        layout.ch_up,
    ] {
        draw_panel_button(frame, btn, ButtonStyle::CharcoalBevel);
    }
}

fn decorate_1b_titanium_hifi(frame: &mut [u32]) {
    let layout = tv_cabinet_layout(TvCabinetTheme::TitaniumHifi1991);
    // Top bevel cooling louver vent slots
    for start_x in [142usize, 816usize] {
        for i in 0..8usize {
            let sx = start_x + i * 16;
            for sy in 20..29usize {
                draw_hline(
                    frame,
                    sx,
                    sx + 9,
                    sy,
                    if sy == 20 { 0x101112 } else { 0x1B1B1B },
                );
            }
        }
    }

    draw_hline(frame, 30, WINDOW_WIDTH - 30, 771, 0x141413);
    draw_hline(frame, 30, WINDOW_WIDTH - 30, 772, 0x62605C);

    // Woven dark-metal lower left/right speaker grilles
    draw_micro_grille(frame, PixelRect::new(36, 780, 212, 66), 0x333230, 4, true);
    draw_micro_grille(frame, PixelRect::new(844, 780, 212, 66), 0x333230, 4, true);

    // Left-aligned raised satin-silver OXIDENES nameplate
    draw_emblem_badge(
        frame,
        "OXIDENES",
        344,
        778,
        15.0,
        EmblemPalette::SatinSilver,
        None,
    );

    // Nickel-collared RCA pod
    draw_silkscreen_centered(frame, "VIDEO", 290, 801, 0xD2D0C8);
    draw_silkscreen_centered(frame, "L", 338, 801, 0xD2D0C8);
    draw_silkscreen_centered(frame, "R", 380, 801, 0xD2D0C8);
    draw_rca_jack(frame, 290, 828, 0xE2B52B, 0xBFC2C7);
    draw_rca_jack(frame, 338, 828, 0xE4E7EC, 0xBFC2C7);
    draw_rca_jack(frame, 380, 828, 0xCC3535, 0xBFC2C7);

    // Emerald dome LED + ruby IR sensor
    draw_led_dome(frame, layout.led_center.0, layout.led_center.1, false);
    draw_silkscreen_centered(frame, "IR", 454, 801, 0xB4B2AC);
    draw_ir_window(frame, PixelRect::new(430, 817, 48, 22), 5);

    // 6 brushed satin-titanium rectangular pushbuttons
    for (btn, label) in [
        (layout.power, "POWER"),
        (layout.av, "AV"),
        (layout.vol_down, "VOL -"),
        (layout.vol_up, "VOL +"),
        (layout.ch_down, "CH -"),
        (layout.ch_up, "CH +"),
    ] {
        draw_silkscreen_centered(frame, label, btn.cx(), 801, 0xD4D2CC);
        draw_panel_button(
            frame,
            btn,
            ButtonStyle::BrushedMetal {
                base: 0x9C9991,
                rim: 0x454440,
            },
        );
    }
}

fn decorate_2a_walnut_silver(frame: &mut [u32]) {
    let layout = tv_cabinet_layout(TvCabinetTheme::WalnutSilver1987);

    // Full-width brushed satin-silver aluminum control fascia (y = 769..816)
    let fascia = PixelRect::new(46, 769, 1000, 47);
    draw_rounded_rect(frame, fascia, 2, |x, y| {
        let ly = y - fascia.y;
        let lx = x - fascia.x;
        if ly == 0 {
            0x282420
        } else if ly == 1 {
            0xEAECEF
        } else if ly + 1 == fascia.h {
            0x5E626A
        } else if lx < 2 || lx + 2 >= fascia.w {
            0x7D828A
        } else {
            let brush = brushed_metal_delta(x, y, 0x2A77, 10.0) as i32;
            let sheen = (1.0 - ((x as f32 - 420.0).abs() / 620.0)).clamp(0.0, 1.0) * 14.0;
            let l = (188.0 + sheen - (ly as f32 * 0.25) + brush as f32).clamp(138.0, 228.0) as u32;
            rgb(l, l + 2, l + 4)
        }
    });

    // Chrome-collared RCA jacks on left of silver fascia
    draw_silkscreen_centered(frame, "VIDEO", 84, 774, 0x22262D);
    draw_silkscreen_centered(frame, "L", 134, 774, 0x22262D);
    draw_silkscreen_centered(frame, "R", 180, 774, 0x22262D);
    draw_rca_jack(frame, 84, 799, 0xE2B52B, 0xC8CDD4);
    draw_rca_jack(frame, 134, 799, 0xECEFF2, 0xC8CDD4);
    draw_rca_jack(frame, 180, 799, 0xC93232, 0xC8CDD4);

    // Dark anodized-etched OXIDENES badge on silver fascia
    draw_emblem_badge(
        frame,
        "OXIDENES",
        324,
        786,
        16.0,
        EmblemPalette::DarkEtched,
        None,
    );

    // Power + emerald jewel LED + ruby IR sensor
    draw_silkscreen_centered(frame, "POWER", layout.power.cx(), 774, 0x22262D);
    draw_panel_button(
        frame,
        layout.power,
        ButtonStyle::BrushedMetal {
            base: 0xAEAFB3,
            rim: 0x3D4148,
        },
    );
    draw_led_dome(frame, layout.led_center.0, layout.led_center.1, false);
    draw_silkscreen_centered(frame, "IR", 569, 774, 0x22262D);
    draw_ir_window(frame, PixelRect::new(544, 789, 50, 22), 3);

    // Chrome-rimmed brushed aluminum pushbuttons
    for (btn, label) in [
        (layout.av, "AV"),
        (layout.vol_down, "VOL -"),
        (layout.vol_up, "VOL +"),
        (layout.ch_down, "CH -"),
        (layout.ch_up, "CH +"),
    ] {
        draw_silkscreen_centered(frame, label, btn.cx(), 774, 0x22262D);
        draw_panel_button(
            frame,
            btn,
            ButtonStyle::BrushedMetal {
                base: 0xB4B8BE,
                rim: 0x3C4048,
            },
        );
    }

    // 3-section walnut-framed slatted lower speaker grilles (y = 821..850)
    draw_slatted_grille(
        frame,
        PixelRect::new(46, 821, 320, 29),
        0x583A27,
        0x301D12,
        4,
        true,
    );
    draw_slatted_grille(
        frame,
        PixelRect::new(382, 821, 328, 29),
        0x583A27,
        0x301D12,
        4,
        true,
    );
    draw_slatted_grille(
        frame,
        PixelRect::new(726, 821, 320, 29),
        0x583A27,
        0x301D12,
        4,
        true,
    );
}

fn decorate_2b_rosewood_brass(frame: &mut [u32]) {
    let layout = tv_cabinet_layout(TvCabinetTheme::RosewoodBrass1988);

    // Continuous lower brass console frame border wrapping grilles + center bronze panel
    let brass_frame = PixelRect::new(38, 772, 1016, 78);
    draw_rounded_rect(frame, brass_frame, 5, |x, y| {
        let brush = brushed_metal_delta(x, y, 0x2B99, 6.0) as i32;
        adjust_color(0x9E875C, brush + if y == brass_frame.y { 20 } else { -12 })
    });

    // Flanked lower slatted dark speaker grilles
    draw_slatted_grille(
        frame,
        PixelRect::new(42, 776, 218, 70),
        0x2E2821,
        0xB39A6C,
        11,
        false,
    );
    draw_slatted_grille(
        frame,
        PixelRect::new(832, 776, 218, 70),
        0x2E2821,
        0xB39A6C,
        11,
        false,
    );

    // Recessed brushed dark-bronze / champagne-brass center console
    let console = PixelRect::new(268, 776, 556, 70);
    draw_rounded_rect(frame, console, 2, |x, y| {
        let ly = y - console.y;
        let lx = x - console.x;
        if ly == 0 || lx == 0 {
            0x2C241B
        } else if ly + 1 == console.h || lx + 1 == console.w {
            0xA89268
        } else {
            let brush = brushed_metal_delta(x, y, 0x2B33, 8.0) as i32;
            let glow = (1.0 - ((x as f32 - 546.0).abs() / 320.0)).clamp(0.0, 1.0) * 16.0;
            let r = (74.0 + glow + brush as f32).clamp(38.0, 128.0) as u32;
            let g = (62.0 + glow * 0.85 + brush as f32 * 0.85).clamp(32.0, 110.0) as u32;
            let b = (47.0 + glow * 0.62 + brush as f32 * 0.62).clamp(24.0, 84.0) as u32;
            rgb(r, g, b)
        }
    });

    // Centered raised gold-chrome OXIDENES emblem with clean bezel clearance
    draw_emblem_badge(
        frame,
        "OXIDENES",
        WINDOW_WIDTH / 2,
        784,
        12.0,
        EmblemPalette::GoldChrome,
        None,
    );

    // Emerald jewel LED + ruby IR window
    draw_led_dome(frame, layout.led_center.0, layout.led_center.1, false);
    draw_silkscreen_centered(frame, "IR", 336, 802, 0xDEC9A2);
    draw_ir_window(frame, PixelRect::new(314, 816, 44, 23), 3);

    // Gold-plated RCA jacks
    draw_silkscreen_centered(frame, "VIDEO", 388, 802, 0xE6D4B2);
    draw_silkscreen_centered(frame, "L", 434, 802, 0xE6D4B2);
    draw_silkscreen_centered(frame, "R", 476, 802, 0xE6D4B2);
    draw_rca_jack(frame, 388, 828, 0xE2B52B, 0xCFAF6A);
    draw_rca_jack(frame, 434, 828, 0xE8E6E0, 0xCFAF6A);
    draw_rca_jack(frame, 476, 828, 0xCC3535, 0xCFAF6A);

    // 6 contiguous ribbed mechanical piano-key pushbuttons
    for (btn, label) in [
        (layout.power, "POWER"),
        (layout.av, "AV"),
        (layout.vol_down, "VOL -"),
        (layout.vol_up, "VOL +"),
        (layout.ch_down, "CH -"),
        (layout.ch_up, "CH +"),
    ] {
        draw_silkscreen_centered(frame, label, btn.cx(), 802, 0xE8D8B8);
        draw_panel_button(frame, btn, ButtonStyle::PianoKey { base: 0x625542 });
    }
}

fn decorate_3a_stereo91_wings(frame: &mut [u32]) {
    let layout = tv_cabinet_layout(TvCabinetTheme::Stereo91Wings);

    // Left & right sculpted vertical wrap-around micro-perforated speaker grille wings
    for is_right in [false, true] {
        let rect = if is_right {
            PixelRect::new(1028, 56, 42, 696)
        } else {
            PixelRect::new(22, 56, 42, 696)
        };
        draw_micro_grille(frame, rect, 0x292C33, 5, false);

        // Diagonal molded styling ribs crossing each wing
        for rib_y in [210i32, 530i32] {
            for dy in 0..8i32 {
                for lx in 0..rect.w {
                    let y = rib_y
                        + dy
                        + if is_right {
                            -(lx as i32 / 2)
                        } else {
                            lx as i32 / 2
                        };
                    if y >= rect.y as i32 && y < rect.y2() as i32 {
                        let c = if dy < 2 {
                            0x484C56
                        } else if dy >= 6 {
                            0x121418
                        } else {
                            0x30343D
                        };
                        frame[y as usize * WINDOW_WIDTH + rect.x + lx] = c;
                    }
                }
            }
        }
    }

    // Left-aligned brushed-titanium OXIDENES nameplate
    draw_emblem_badge(
        frame,
        "OXIDENES",
        172,
        801,
        15.0,
        EmblemPalette::SatinSilver,
        Some(PixelRect::new(92, 797, 160, 22)),
    );

    // Sculpted recessed stadium/oval control pod (x=276..976, y=778..846, r=34)
    let pod = PixelRect::new(276, 778, 700, 68);
    draw_rounded_rect(frame, pod, 34, |x, y| {
        let sd = rounded_rect_sdf(x as f32 + 0.5, y as f32 + 0.5, pod, 34.0);
        if sd > -2.5 {
            if y < pod.y + pod.h / 2 {
                0x0A0C0F
            } else {
                0x4A505A
            }
        } else {
            let grain = pebble_abs_delta(x, y, 0x3A22, 2.2) as i32;
            adjust_color(0x1D2026, grain)
        }
    });

    // Machined RCA jacks
    draw_silkscreen_centered(frame, "VIDEO", 336, 794, 0xC2C8D0);
    draw_silkscreen_centered(frame, "L", 386, 794, 0xC2C8D0);
    draw_silkscreen_centered(frame, "R", 430, 794, 0xC2C8D0);
    draw_rca_jack(frame, 336, 822, 0xE2B52B, 0x9FA6B2);
    draw_rca_jack(frame, 386, 822, 0xDFE4EA, 0x9FA6B2);
    draw_rca_jack(frame, 430, 822, 0xCC3535, 0x9FA6B2);

    // 3D pill POWER & AV buttons
    draw_silkscreen_centered(frame, "POWER", layout.power.cx(), 794, 0xC2C8D0);
    draw_panel_button(frame, layout.power, ButtonStyle::Pill3d { base: 0x363A43 });
    draw_silkscreen_centered(frame, "AV", layout.av.cx(), 794, 0xC2C8D0);
    draw_panel_button(frame, layout.av, ButtonStyle::Pill3d { base: 0x363A43 });

    // Concave dual-end rocker bars: - VOL + and - CH +
    draw_silkscreen_centered(frame, "VOL -", layout.vol_down.cx(), 794, 0xC2C8D0);
    draw_silkscreen_centered(frame, "VOL +", layout.vol_up.cx(), 794, 0xC2C8D0);
    draw_panel_button(
        frame,
        layout.vol_down,
        ButtonStyle::RockerHalf {
            base: 0x383C45,
            is_left: true,
        },
    );
    draw_panel_button(
        frame,
        layout.vol_up,
        ButtonStyle::RockerHalf {
            base: 0x383C45,
            is_left: false,
        },
    );

    draw_silkscreen_centered(frame, "CH -", layout.ch_down.cx(), 794, 0xC2C8D0);
    draw_silkscreen_centered(frame, "CH +", layout.ch_up.cx(), 794, 0xC2C8D0);
    draw_panel_button(
        frame,
        layout.ch_down,
        ButtonStyle::RockerHalf {
            base: 0x383C45,
            is_left: true,
        },
    );
    draw_panel_button(
        frame,
        layout.ch_up,
        ButtonStyle::RockerHalf {
            base: 0x383C45,
            is_left: false,
        },
    );
    for (rect, sym) in [
        (layout.vol_down, "-"),
        (layout.vol_up, "+"),
        (layout.ch_down, "-"),
        (layout.ch_up, "+"),
    ] {
        draw_retro_text_with(
            frame,
            sym,
            rect.cx() as f32 + 0.5,
            rect.y as f32 + 5.0,
            9.0,
            1.5,
            0.0,
            |_| (0xCFD6E0, 235),
        );
    }

    // Emerald dome LED + curved ruby IR window
    draw_led_dome(frame, layout.led_center.0, layout.led_center.1, false);
    draw_silkscreen_centered(frame, "IR", 878, 794, 0xC2C8D0);
    draw_ir_window(frame, PixelRect::new(844, 811, 68, 25), 12);
}

fn decorate_3b_anthracite_visor(frame: &mut [u32]) {
    let layout = tv_cabinet_layout(TvCabinetTheme::AnthraciteVisor1992);

    // Horizontal side acoustic louver slots along left & right flanks
    for x0 in [22usize, 1030usize] {
        let mut sy = 76usize;
        while sy < 690 {
            draw_hline(frame, x0, x0 + 40, sy, 0x0B0C0F);
            draw_hline(frame, x0, x0 + 40, sy + 1, 0x101216);
            draw_hline(frame, x0, x0 + 40, sy + 2, 0x181B20);
            draw_hline(frame, x0, x0 + 40, sy + 3, 0x454A54);
            sy += 10;
        }
    }

    // Angled trapezoidal lower bass-reflex micro-mesh stereo speaker grilles
    let height = frame.len() / WINDOW_WIDTH;
    for is_right in [false, true] {
        let (x_start, x_end) = if is_right {
            (840usize, 1058)
        } else {
            (34usize, 252)
        };
        let y_start = 776usize;
        let y_end = 848usize.min(height);
        for y in y_start..y_end {
            let ly = y - y_start;
            let row_off = y * WINDOW_WIDTH;
            let drop = (ly * 24 / (y_end - y_start).max(1)).min(24);
            let lx0 = if is_right {
                x_start
            } else {
                x_start + 24 - drop
            };
            let lx1 = if is_right { x_end - 24 + drop } else { x_end };
            for x in lx0..lx1.min(WINDOW_WIDTH) {
                let on_rim = ly < 3 || ly + 3 >= y_end - y_start || x < lx0 + 3 || x + 3 >= lx1;
                if on_rim {
                    frame[row_off + x] = if ly < 3 { 0x121418 } else { 0x464B54 };
                } else {
                    let row_slot = ly % 4;
                    let col_slot = (x + if (ly / 4).is_multiple_of(2) { 0 } else { 2 }) % 4;
                    frame[row_off + x] = if (1..=2).contains(&row_slot) && col_slot <= 1 {
                        0x07080B
                    } else if row_slot == 0 {
                        0x30353E
                    } else {
                        0x21242B
                    };
                }
            }
        }
    }

    // Centered gunmetal-chrome OXIDENES emblem
    draw_emblem_badge(
        frame,
        "OXIDENES",
        WINDOW_WIDTH / 2,
        770,
        15.0,
        EmblemPalette::GunmetalChrome,
        None,
    );

    // Flush trapezoidal recessed control visor (x=276..816 at top, 266..826 at bottom)
    let vy0 = 792usize;
    let vy1 = 849usize.min(height);
    for y in vy0..vy1 {
        let ly = y - vy0;
        let taper = 10 - (ly * 10 / (vy1 - vy0).max(1)).min(10);
        let vx0 = 266 + taper;
        let vx1 = 826 - taper;
        let row_off = y * WINDOW_WIDTH;
        for x in vx0..vx1 {
            let on_top = ly < 2;
            let on_bot = ly + 2 >= vy1 - vy0;
            let on_side = x < vx0 + 2 || x + 2 >= vx1;
            let color = if on_top {
                0x090A0D
            } else if on_bot {
                0x4A4F5A
            } else if on_side {
                0x13151A
            } else {
                let brush = brushed_metal_delta(x, y, 0x3B55, 3.2) as i32;
                adjust_color(0x1D2027, brush)
            };
            frame[row_off + x] = color;
        }
    }

    // Gold-rimmed RCA jacks
    draw_silkscreen_centered(frame, "VIDEO", 302, 803, 0xC6CCD6);
    draw_silkscreen_centered(frame, "L", 350, 803, 0xC6CCD6);
    draw_silkscreen_centered(frame, "R", 392, 803, 0xC6CCD6);
    draw_rca_jack(frame, 302, 830, 0xE2B52B, 0xC9A452);
    draw_rca_jack(frame, 350, 830, 0xDFE4EA, 0xC9A452);
    draw_rca_jack(frame, 392, 830, 0xCC3535, 0xC9A452);

    // 6 sculpted dual-bevel rectangular buttons
    for (btn, label) in [
        (layout.power, "POWER"),
        (layout.av, "AV"),
        (layout.vol_down, "VOL -"),
        (layout.vol_up, "VOL +"),
        (layout.ch_down, "CH -"),
        (layout.ch_up, "CH +"),
    ] {
        draw_silkscreen_centered(frame, label, btn.cx(), 803, 0xC6CCD6);
        draw_panel_button(frame, btn, ButtonStyle::DualBevel { base: 0x343942 });
    }

    // Emerald dome LED + ruby IR lens
    draw_led_dome(frame, layout.led_center.0, layout.led_center.1, false);
    draw_silkscreen_centered(frame, "IR", 788, 803, 0xA4ACB8);
    draw_ir_window(frame, PixelRect::new(766, 819, 44, 23), 10);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn all_six_themes_build_distinct_textured_cabinets_quickly() {
        let mut frames = Vec::with_capacity(TvCabinetTheme::ALL.len());
        for theme in TvCabinetTheme::ALL {
            let mut buf = Vec::new();
            let t0 = Instant::now();
            build_tv_frame_for_theme(&mut buf, theme);
            let elapsed_ms = t0.elapsed().as_millis();
            assert_eq!(buf.len(), WINDOW_WIDTH * WINDOW_HEIGHT);
            assert!(
                elapsed_ms < 2500,
                "debug build of {theme:?} took unexpectedly long: {elapsed_ms}ms"
            );

            // Outer cabinet micro-texture variance (left bezel flank)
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
                "expected surface micro-texture variance on outer flank of {theme:?}"
            );

            // Inner funnel bezel variance
            let mut bmin = 255u32;
            let mut bmax = 0u32;
            for x in 300..700 {
                let p = buf[752 * WINDOW_WIDTH + x];
                let l = (((p >> 16) & 0xFF) + ((p >> 8) & 0xFF) + (p & 0xFF)) / 3;
                bmin = bmin.min(l);
                bmax = bmax.max(l);
            }
            assert!(
                bmax > bmin,
                "expected lighting/texture variance on bezel funnel of {theme:?}"
            );
            frames.push(buf);
        }

        for i in 0..frames.len() {
            for j in (i + 1)..frames.len() {
                assert_ne!(
                    frames[i],
                    frames[j],
                    "themes {:?} and {:?} must render distinct cabinets",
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
            assert_ne!(frame, bg, "standby LED must alter pixels on {theme:?}");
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
}
