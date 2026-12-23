use crate::joypad::{Joypad, JoypadButton};
use crate::recording::sha256;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadlessRenderMode {
    Raw,
    Crt,
    Cabinet,
    Both,
}

impl HeadlessRenderMode {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "raw" => Ok(Self::Raw),
            "crt" => Ok(Self::Crt),
            "cabinet" => Ok(Self::Cabinet),
            "both" => Ok(Self::Both),
            other => Err(format!(
                "unsupported --render-mode '{other}' (expected raw, crt, cabinet, or both)"
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Raw => "raw",
            Self::Crt => "crt",
            Self::Cabinet => "cabinet",
            Self::Both => "both",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeadlessMenuEvent {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
    Backspace,
    PageUp,
    PageDown,
    Favorite,
    Select,
    Delete,
    Link,
    KeyL,
    OpenDialog,
    Pause,
    Eject,
    Scan,
    QuickSave,
    QuickLoad,
    ToggleVkb,
    PanelPower,
    PanelAv,
    PanelVolUp,
    PanelVolDown,
    PanelChUp,
    PanelChDown,
    SelectSlot(u8),
    CycleFilter,
    CycleCrtPreset,
    Rewind,
    TypeText(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeadlessFrameInput {
    pub p1_mask: u8,
    pub p2_mask: u8,
    pub reset: bool,
    pub rewind: bool,
    pub menu_events: Vec<HeadlessMenuEvent>,
}

impl HeadlessFrameInput {
    pub fn merge_from(&mut self, other: &HeadlessFrameInput) {
        self.p1_mask |= other.p1_mask;
        self.p2_mask |= other.p2_mask;
        self.reset |= other.reset;
        self.rewind |= other.rewind;
        self.menu_events.extend(other.menu_events.iter().cloned());
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeadlessInputScript {
    frames: BTreeMap<u32, HeadlessFrameInput>,
}

impl HeadlessInputScript {
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    pub fn frame_input(&self, frame_index: u32) -> HeadlessFrameInput {
        self.frames.get(&frame_index).cloned().unwrap_or_default()
    }

    pub fn add_range(&mut self, start_frame: u32, end_exclusive: u32, action: &HeadlessFrameInput) {
        for frame in start_frame..end_exclusive {
            self.frames.entry(frame).or_default().merge_from(action);
        }
    }

    pub fn parse(spec: &str) -> Result<Self, String> {
        let mut script = Self::default();
        let mut cursor_frame: u32 = 0;

        for raw_line in spec.split([';', '\n']) {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }

            let lower = line.to_ascii_lowercase();
            if let Some(rest) = lower.strip_prefix("wait:") {
                let count: u32 = rest
                    .trim()
                    .parse()
                    .map_err(|_| format!("invalid wait frame count in '{line}'"))?;
                cursor_frame = cursor_frame
                    .checked_add(count)
                    .ok_or_else(|| format!("frame cursor overflow in '{line}'"))?;
                continue;
            }

            if let Some(actions_raw) = strip_prefix_ignore_ascii_case(line, "tap:") {
                let action = parse_actions(actions_raw)?;
                script.add_range(cursor_frame, cursor_frame.saturating_add(1), &action);
                cursor_frame = cursor_frame
                    .checked_add(2)
                    .ok_or_else(|| format!("frame cursor overflow in '{line}'"))?;
                continue;
            }

            if let Some(rest) = strip_prefix_ignore_ascii_case(line, "hold:") {
                let Some((count_str, actions_raw)) = rest.split_once(':') else {
                    return Err(format!("hold directive missing ':': '{line}'"));
                };
                let count: u32 = count_str
                    .trim()
                    .parse()
                    .map_err(|_| format!("invalid hold frame count in '{line}'"))?;
                let action = parse_actions(actions_raw)?;
                let end = cursor_frame
                    .checked_add(count)
                    .ok_or_else(|| format!("frame cursor overflow in '{line}'"))?;
                script.add_range(cursor_frame, end, &action);
                cursor_frame = end;
                continue;
            }

            let Some((selector, actions_raw)) = line.split_once(':') else {
                return Err(format!(
                    "invalid input script directive '{line}' (expected wait:<N>, tap:<ACTIONS>, hold:<N>:<ACTIONS>, <F>:<ACTIONS>, or <S>..<E>:<ACTIONS>)"
                ));
            };
            let selector = selector.trim();
            let action = parse_actions(actions_raw)?;

            if let Some((start_s, end_s)) = selector.split_once("..=") {
                let start: u32 = start_s
                    .trim()
                    .parse()
                    .map_err(|_| format!("invalid start frame '{start_s}' in '{line}'"))?;
                let end_inclusive: u32 = end_s
                    .trim()
                    .parse()
                    .map_err(|_| format!("invalid end frame '{end_s}' in '{line}'"))?;
                if end_inclusive < start {
                    return Err(format!("inverted frame range '{selector}' in '{line}'"));
                }
                let end_exclusive = end_inclusive
                    .checked_add(1)
                    .ok_or_else(|| format!("frame range overflow in '{line}'"))?;
                script.add_range(start, end_exclusive, &action);
                cursor_frame = end_exclusive;
            } else if let Some((start_s, end_s)) = selector.split_once("..") {
                let start: u32 = start_s
                    .trim()
                    .parse()
                    .map_err(|_| format!("invalid start frame '{start_s}' in '{line}'"))?;
                let end_exclusive: u32 = end_s
                    .trim()
                    .parse()
                    .map_err(|_| format!("invalid end frame '{end_s}' in '{line}'"))?;
                if end_exclusive < start {
                    return Err(format!("inverted frame range '{selector}' in '{line}'"));
                }
                script.add_range(start, end_exclusive, &action);
                cursor_frame = end_exclusive;
            } else {
                let frame: u32 = selector
                    .parse()
                    .map_err(|_| format!("invalid frame selector '{selector}' in '{line}'"))?;
                let end_exclusive = frame
                    .checked_add(1)
                    .ok_or_else(|| format!("frame index overflow in '{line}'"))?;
                script.add_range(frame, end_exclusive, &action);
                cursor_frame = end_exclusive;
            }
        }

        Ok(script)
    }
}

fn strip_prefix_ignore_ascii_case<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    if value.len() >= prefix.len() && value[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&value[prefix.len()..])
    } else {
        None
    }
}

fn split_action_tokens(trimmed: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let mut start = 0usize;
    let bytes = trimmed.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b',' || b == b'+' {
            if b == b'+' {
                let candidate = trimmed[start..i].trim();
                if candidate.eq_ignore_ascii_case("menu:vol")
                    || candidate.eq_ignore_ascii_case("menu:ch")
                {
                    tokens.push(trimmed[start..=i].trim());
                    i += 1;
                    start = i;
                    continue;
                }
            }
            tokens.push(trimmed[start..i].trim());
            i += 1;
            start = i;
            continue;
        }
        i += 1;
    }
    if start < trimmed.len() {
        tokens.push(trimmed[start..].trim());
    }
    tokens
}

fn parse_actions(actions_raw: &str) -> Result<HeadlessFrameInput, String> {
    let mut input = HeadlessFrameInput::default();
    let trimmed = actions_raw.trim();
    if trimmed.is_empty() {
        return Err("empty action list".to_string());
    }

    for token_trimmed in split_action_tokens(trimmed) {
        if token_trimmed.is_empty() {
            continue;
        }
        if let Some(text) = strip_prefix_ignore_ascii_case(token_trimmed, "menu:type:") {
            input
                .menu_events
                .push(HeadlessMenuEvent::TypeText(text.to_string()));
            continue;
        }
        let token = token_trimmed.to_ascii_lowercase();
        if let Some(p2_btn) = token.strip_prefix("p2:") {
            let bit = parse_joypad_button_bit(p2_btn)
                .ok_or_else(|| format!("unknown P2 button '{p2_btn}'"))?;
            input.p2_mask |= bit;
            continue;
        }
        if let Some(menu_act) = token.strip_prefix("menu:") {
            let ev = match menu_act {
                "up" => HeadlessMenuEvent::Up,
                "down" => HeadlessMenuEvent::Down,
                "left" => HeadlessMenuEvent::Left,
                "right" => HeadlessMenuEvent::Right,
                "enter" | "confirm" | "a" => HeadlessMenuEvent::Confirm,
                "esc" | "back" | "b" => HeadlessMenuEvent::Back,
                "backspace" | "bksp" => HeadlessMenuEvent::Backspace,
                "pgup" | "pageup" => HeadlessMenuEvent::PageUp,
                "pgdn" | "pagedown" => HeadlessMenuEvent::PageDown,
                "fav" | "favorite" | "f" => HeadlessMenuEvent::Favorite,
                "tab" | "select" | "sel" => HeadlessMenuEvent::Select,
                "del" | "delete" => HeadlessMenuEvent::Delete,
                "link" => HeadlessMenuEvent::Link,
                "l" => HeadlessMenuEvent::KeyL,
                "open" | "opendialog" => HeadlessMenuEvent::OpenDialog,
                "pause" => HeadlessMenuEvent::Pause,
                "eject" | "close" => HeadlessMenuEvent::Eject,
                "scan" | "f5" => HeadlessMenuEvent::Scan,
                "quicksave" | "save" | "r" | "pad_r" | "pad:r" => HeadlessMenuEvent::QuickSave,
                "quickload" | "load" | "loadlast" | "pad_l" | "pad:l" => {
                    HeadlessMenuEvent::QuickLoad
                }
                "vkb" | "x" | "keyboard" => HeadlessMenuEvent::ToggleVkb,
                "pwr" | "power" | "panel_pwr" => HeadlessMenuEvent::PanelPower,
                "av" | "panel_av" => HeadlessMenuEvent::PanelAv,
                "vol+" | "volup" | "vol_up" => HeadlessMenuEvent::PanelVolUp,
                "vol-" | "voldown" | "vol_down" => HeadlessMenuEvent::PanelVolDown,
                "ch+" | "chup" | "ch_up" => HeadlessMenuEvent::PanelChUp,
                "ch-" | "chdown" | "ch_down" => HeadlessMenuEvent::PanelChDown,
                "slot1" => HeadlessMenuEvent::SelectSlot(1),
                "slot2" => HeadlessMenuEvent::SelectSlot(2),
                "slot3" => HeadlessMenuEvent::SelectSlot(3),
                "slot4" => HeadlessMenuEvent::SelectSlot(4),
                "slot5" => HeadlessMenuEvent::SelectSlot(5),
                "filter" | "f1" => HeadlessMenuEvent::CycleFilter,
                "preset" | "crt_preset" | "alt_f1" => HeadlessMenuEvent::CycleCrtPreset,
                "rewind" | "rew" | "pad_lr" | "vcr_rewind" => HeadlessMenuEvent::Rewind,
                other => return Err(format!("unknown menu action 'menu:{other}'")),
            };
            input.menu_events.push(ev);
            continue;
        }

        match token.as_str() {
            "none" | "idle" => {}
            "reset" => input.reset = true,
            "rewind" | "rew" | "pad_lr" | "vcr_rewind" => input.rewind = true,
            _ => {
                let bit = parse_joypad_button_bit(&token)
                    .ok_or_else(|| format!("unknown input token '{token_trimmed}'"))?;
                input.p1_mask |= bit;
            }
        }
    }

    Ok(input)
}

fn parse_joypad_button_bit(name: &str) -> Option<u8> {
    let bit = match name {
        "a" => 0,
        "b" => 1,
        "select" | "sel" => 2,
        "start" => 3,
        "up" => 4,
        "down" => 5,
        "left" => 6,
        "right" => 7,
        _ => return None,
    };
    Some(1 << bit)
}

pub fn apply_joypad_mask(joypad: &mut Joypad, mask: u8) {
    const BUTTONS: [(u8, JoypadButton); 8] = [
        (0x01, JoypadButton::A),
        (0x02, JoypadButton::B),
        (0x04, JoypadButton::Select),
        (0x08, JoypadButton::Start),
        (0x10, JoypadButton::Up),
        (0x20, JoypadButton::Down),
        (0x40, JoypadButton::Left),
        (0x80, JoypadButton::Right),
    ];
    for (bit, btn) in BUTTONS {
        joypad.set_button_pressed(btn, (mask & bit) != 0);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FrameVisualStats {
    pub frame_sha256: String,
    pub non_black_pixels: usize,
    pub unique_colors_sampled: usize,
    pub mean_luma: f64,
}

pub fn analyze_frame(pixels: &[u32]) -> FrameVisualStats {
    let mut rgb_bytes = Vec::with_capacity(pixels.len() * 3);
    let mut unique = HashSet::new();
    let mut non_black_pixels = 0usize;
    let mut luma_sum = 0.0f64;

    for &px in pixels {
        let rgb = px & 0x00FF_FFFF;
        let r = ((rgb >> 16) & 0xFF) as u8;
        let g = ((rgb >> 8) & 0xFF) as u8;
        let b = (rgb & 0xFF) as u8;
        rgb_bytes.push(r);
        rgb_bytes.push(g);
        rgb_bytes.push(b);
        if rgb != 0 {
            non_black_pixels += 1;
        }
        unique.insert(rgb);
        luma_sum += 0.299 * (r as f64) + 0.587 * (g as f64) + 0.114 * (b as f64);
    }

    let digest = sha256(&rgb_bytes);
    let mut sha_hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(sha_hex, "{byte:02x}");
    }

    let mean_luma = if pixels.is_empty() {
        0.0
    } else {
        (luma_sum / pixels.len() as f64 * 100.0).round() / 100.0
    };

    FrameVisualStats {
        frame_sha256: sha_hex,
        non_black_pixels,
        unique_colors_sampled: unique.len(),
        mean_luma,
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AudioStats {
    pub sample_count: usize,
    pub non_zero_samples: usize,
    pub peak_abs: f32,
    pub rms: f32,
}

#[derive(Debug, Default)]
pub struct AudioAccumulator {
    sample_count: usize,
    non_zero_samples: usize,
    peak_abs: f32,
    sum_squares: f64,
}

impl AudioAccumulator {
    pub fn add_samples(&mut self, samples: &[f32]) {
        for &sample in samples {
            let abs = sample.abs();
            if abs > 1e-6 {
                self.non_zero_samples += 1;
            }
            if abs > self.peak_abs {
                self.peak_abs = abs;
            }
            self.sum_squares += (sample as f64) * (sample as f64);
        }
        self.sample_count += samples.len();
    }

    pub fn finish(&self) -> AudioStats {
        let rms = if self.sample_count == 0 {
            0.0
        } else {
            (self.sum_squares / self.sample_count as f64).sqrt() as f32
        };
        AudioStats {
            sample_count: self.sample_count,
            non_zero_samples: self.non_zero_samples,
            peak_abs: self.peak_abs,
            rms,
        }
    }
}

pub fn parse_watch_ram_spec(spec: &str) -> Result<Vec<u16>, String> {
    let mut addrs = Vec::new();
    let mut seen = HashSet::new();

    for raw in spec.split(',') {
        let token = raw.trim();
        if token.is_empty() {
            continue;
        }
        if let Some((start_s, end_s)) = token.split_once("..=") {
            let start = parse_u16_addr(start_s)?;
            let end = parse_u16_addr(end_s)?;
            if end < start {
                return Err(format!("inverted watch-ram range '{token}'"));
            }
            for addr in start..=end {
                if seen.insert(addr) {
                    addrs.push(addr);
                }
            }
        } else if let Some((start_s, end_s)) = token.split_once("..") {
            let start = parse_u16_addr(start_s)?;
            let end = parse_u16_addr(end_s)?;
            if end < start {
                return Err(format!("inverted watch-ram range '{token}'"));
            }
            for addr in start..end {
                if seen.insert(addr) {
                    addrs.push(addr);
                }
            }
        } else {
            let addr = parse_u16_addr(token)?;
            if seen.insert(addr) {
                addrs.push(addr);
            }
        }
    }

    Ok(addrs)
}

fn parse_u16_addr(raw: &str) -> Result<u16, String> {
    let s = raw.trim();
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u16::from_str_radix(hex, 16).map_err(|_| format!("invalid hex address '{s}'"))
    } else if let Some(hex) = s.strip_prefix('$') {
        u16::from_str_radix(hex, 16).map_err(|_| format!("invalid hex address '{s}'"))
    } else {
        s.parse::<u16>()
            .map_err(|_| format!("invalid decimal/hex address '{s}'"))
    }
}

pub fn parse_screenshot_frames_spec(spec: &str) -> Result<Vec<u32>, String> {
    let mut frames = Vec::new();
    let mut seen = HashSet::new();
    for raw in spec.split(',') {
        let token = raw.trim();
        if token.is_empty() {
            continue;
        }
        let frame: u32 = token
            .parse()
            .map_err(|_| format!("invalid screenshot frame '{token}'"))?;
        if frame == 0 {
            return Err("screenshot frame numbers are 1-based and must be >= 1".to_string());
        }
        if seen.insert(frame) {
            frames.push(frame);
        }
    }
    Ok(frames)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HeadlessCpuSnapshot {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub pc: u16,
    pub pc_hex: String,
    pub status: u8,
    pub cycles: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HeadlessScreenshotRecord {
    pub frame: u32,
    pub kind: String,
    pub path: String,
    pub width: usize,
    pub height: usize,
    pub stats: FrameVisualStats,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HeadlessRunReport {
    pub mode: String,
    pub rom_label: String,
    pub mapper_id: Option<u16>,
    pub has_battery: bool,
    pub frames_executed: u32,
    pub final_ui_state: String,
    pub cpu: Option<HeadlessCpuSnapshot>,
    pub audio: AudioStats,
    pub watched_memory: BTreeMap<String, u8>,
    pub sram_non_zero_bytes: usize,
    pub screenshots: Vec<HeadlessScreenshotRecord>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sequential_and_explicit_input_scripts() {
        let script = HeadlessInputScript::parse(
            "wait:2; tap:menu:down; hold:3:right+a; 10..12:p2:b; 15:reset; tap:menu:type:Runner",
        )
        .expect("parse script");

        assert_eq!(script.frame_input(0), HeadlessFrameInput::default());
        assert_eq!(script.frame_input(1), HeadlessFrameInput::default());
        assert_eq!(
            script.frame_input(2).menu_events,
            vec![HeadlessMenuEvent::Down]
        );
        assert_eq!(script.frame_input(3), HeadlessFrameInput::default());
        assert_eq!(script.frame_input(4).p1_mask, 0x81);
        assert_eq!(script.frame_input(6).p1_mask, 0x81);
        assert_eq!(script.frame_input(7), HeadlessFrameInput::default());
        assert_eq!(script.frame_input(10).p2_mask, 0x02);
        assert_eq!(script.frame_input(11).p2_mask, 0x02);
        assert_eq!(script.frame_input(12), HeadlessFrameInput::default());
        assert!(script.frame_input(15).reset);
        assert_eq!(
            script.frame_input(16).menu_events,
            vec![HeadlessMenuEvent::TypeText("Runner".to_string())]
        );

        let pause_eject = HeadlessInputScript::parse(
            "0:menu:pause; 2:menu:eject; 4:menu:link; 6:menu:scan; 8:menu:quicksave; 10:menu:quickload",
        )
        .unwrap();
        assert_eq!(
            pause_eject.frame_input(0).menu_events,
            vec![HeadlessMenuEvent::Pause]
        );
        assert_eq!(
            pause_eject.frame_input(2).menu_events,
            vec![HeadlessMenuEvent::Eject]
        );
        assert_eq!(
            pause_eject.frame_input(4).menu_events,
            vec![HeadlessMenuEvent::Link]
        );
        assert_eq!(
            pause_eject.frame_input(6).menu_events,
            vec![HeadlessMenuEvent::Scan]
        );
        assert_eq!(
            pause_eject.frame_input(8).menu_events,
            vec![HeadlessMenuEvent::QuickSave]
        );
        assert_eq!(
            pause_eject.frame_input(10).menu_events,
            vec![HeadlessMenuEvent::QuickLoad]
        );

        let lr_state_aliases = HeadlessInputScript::parse(
            "0:menu:r; 2:menu:l; 4:menu:pad_r; 6:menu:pad_l; 7:menu:pad:l; 8:left+right; 9:menu:link",
        )
        .unwrap();
        assert_eq!(
            lr_state_aliases.frame_input(0).menu_events,
            vec![HeadlessMenuEvent::QuickSave]
        );
        assert_eq!(
            lr_state_aliases.frame_input(2).menu_events,
            vec![HeadlessMenuEvent::KeyL]
        );
        assert_eq!(
            lr_state_aliases.frame_input(4).menu_events,
            vec![HeadlessMenuEvent::QuickSave]
        );
        assert_eq!(
            lr_state_aliases.frame_input(6).menu_events,
            vec![HeadlessMenuEvent::QuickLoad]
        );
        assert_eq!(
            lr_state_aliases.frame_input(7).menu_events,
            vec![HeadlessMenuEvent::QuickLoad]
        );
        assert_eq!(lr_state_aliases.frame_input(8).p1_mask, 0xC0);
        assert_eq!(
            lr_state_aliases.frame_input(9).menu_events,
            vec![HeadlessMenuEvent::Link]
        );

        let rew_script = HeadlessInputScript::parse(
            "hold:15:rewind; tap:pad_lr; tap:menu:rewind; hold:10:menu:pad_l+menu:pad_r",
        )
        .unwrap();
        assert!(rew_script.frame_input(0).rewind);
        assert!(rew_script.frame_input(14).rewind);
        assert!(rew_script.frame_input(15).rewind);
        assert!(!rew_script.frame_input(16).rewind);
        assert_eq!(
            rew_script.frame_input(17).menu_events,
            vec![HeadlessMenuEvent::Rewind]
        );
        assert_eq!(
            rew_script.frame_input(19).menu_events,
            vec![HeadlessMenuEvent::QuickLoad, HeadlessMenuEvent::QuickSave]
        );
        assert_eq!(
            rew_script.frame_input(28).menu_events,
            vec![HeadlessMenuEvent::QuickLoad, HeadlessMenuEvent::QuickSave]
        );
        assert!(rew_script.frame_input(29).menu_events.is_empty());
    }

    #[test]
    fn parses_watch_ram_ranges_and_single_addresses() {
        let addrs =
            parse_watch_ram_spec("0x0010, $11..=$13, 0x6000..0x6002, 16").expect("parse watch ram");
        assert_eq!(addrs, vec![0x0010, 0x0011, 0x0012, 0x0013, 0x6000, 0x6001]);
    }

    #[test]
    fn analyzes_frame_and_audio_deterministically() {
        let pixels = vec![0x00000000, 0x00FF0000, 0x0000FF00, 0x00FF0000];
        let stats = analyze_frame(&pixels);
        assert_eq!(stats.non_black_pixels, 3);
        assert_eq!(stats.unique_colors_sampled, 3);
        assert_eq!(stats.frame_sha256.len(), 64);
        assert!(stats.mean_luma > 0.0);

        let mut acc = AudioAccumulator::default();
        acc.add_samples(&[0.0, 0.5, -0.5, 0.0]);
        let audio = acc.finish();
        assert_eq!(audio.sample_count, 4);
        assert_eq!(audio.non_zero_samples, 2);
        assert!((audio.peak_abs - 0.5).abs() < 1e-6);
        assert!(audio.rms > 0.3);
    }

    #[test]
    fn parses_filter_cycle_aliases() {
        let script = HeadlessInputScript::parse(
            "tap:menu:filter; tap:menu:f1; tap:menu:preset; tap:menu:crt_preset; tap:menu:alt_f1",
        )
        .expect("parse filter aliases");
        assert_eq!(
            script.frame_input(0).menu_events,
            vec![HeadlessMenuEvent::CycleFilter]
        );
        assert_eq!(
            script.frame_input(2).menu_events,
            vec![HeadlessMenuEvent::CycleFilter]
        );
        assert_eq!(
            script.frame_input(4).menu_events,
            vec![HeadlessMenuEvent::CycleCrtPreset]
        );
        assert_eq!(
            script.frame_input(6).menu_events,
            vec![HeadlessMenuEvent::CycleCrtPreset]
        );
        assert_eq!(
            script.frame_input(8).menu_events,
            vec![HeadlessMenuEvent::CycleCrtPreset]
        );
    }

    #[test]
    fn parses_panel_vol_ch_and_slot_events() {
        let script = HeadlessInputScript::parse(
            "0:menu:vol+; 1:menu:vol-; 2:menu:ch+; 3:menu:ch-; 4:menu:slot1; 5:menu:slot5",
        )
        .expect("parse panel and slot events");
        assert_eq!(
            script.frame_input(0).menu_events,
            vec![HeadlessMenuEvent::PanelVolUp]
        );
        assert_eq!(
            script.frame_input(1).menu_events,
            vec![HeadlessMenuEvent::PanelVolDown]
        );
        assert_eq!(
            script.frame_input(2).menu_events,
            vec![HeadlessMenuEvent::PanelChUp]
        );
        assert_eq!(
            script.frame_input(3).menu_events,
            vec![HeadlessMenuEvent::PanelChDown]
        );
        assert_eq!(
            script.frame_input(4).menu_events,
            vec![HeadlessMenuEvent::SelectSlot(1)]
        );
        assert_eq!(
            script.frame_input(5).menu_events,
            vec![HeadlessMenuEvent::SelectSlot(5)]
        );
    }
}
