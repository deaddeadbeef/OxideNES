#![windows_subsystem = "windows"]
#![allow(
    clippy::collapsible_match,
    clippy::unnecessary_min_or_max,
    clippy::unnecessary_sort_by
)]

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use gilrs::{Axis, Button, Gilrs};
use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Scale, ScaleMode, Window, WindowOptions};
use ringbuf::{traits::*, HeapRb};
use std::collections::VecDeque;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use oxidenes::achievements::{md5_hex, AchievementEngine};
use oxidenes::bus::Bus;
use oxidenes::cartridge::Cartridge;
use oxidenes::config::{
    add_recent_game, config_dir, is_favorite, load_config, load_config_from_path,
    promote_rom_reference, save_config, save_config_to_path, toggle_favorite, ControllerBindings,
    ControllerLayoutPreset, EmulatorConfig, InputBindings, TvCabinetTheme, VideoFilterPreset,
};
use oxidenes::cpu::Cpu;
use oxidenes::file_browser::FileBrowser;
use oxidenes::headless::{
    analyze_frame, apply_joypad_mask, parse_screenshot_frames_spec, parse_watch_ram_spec,
    AudioAccumulator, HeadlessCpuSnapshot, HeadlessInputScript, HeadlessMenuEvent,
    HeadlessRenderMode, HeadlessRunReport, HeadlessScreenshotRecord,
};
use oxidenes::input_mapping::{
    analog_stick_to_dpad, apply_single_player_arrow_fallback, controller_state_from_gilrs_poll,
    format_controller_button_label, gilrs_button_from_binding_name, keyboard_pair_from_minifb_keys,
    minifb_key_from_binding_name, AnalogStickState, DirectionalInput,
};
use oxidenes::joypad::JoypadButton;
use oxidenes::macos_app::{
    attach_window_file_drop, configure_window_presenter, init_platform_app, open_external_url,
    poll_platform_events, present_platform_frame, primary_screen_size, reveal_local_folder,
    DesktopMenuAction,
};
use oxidenes::metaos::{
    discover_folder_bookmarks, discover_save_slots, filter_shelf_entries,
    format_shelf_origin_banner, is_valid_rom_reference, load_rom_slot_thumbnail, rom_display_label,
    save_state_slot_path, scan_rom_shelf, CartridgeInspectorInfo, RomProvenance, ShelfEntry,
};
use oxidenes::netplay::{NetplaySession, NetplayState};
use oxidenes::platform_dialog::{
    drain_open_paths, pick_rom_file, pick_rom_folder, set_headless_dialog_guard,
};
use oxidenes::png::write_png_rgb;
use oxidenes::ppu::Region;
use oxidenes::recording::{sha256, InputRecording};
use oxidenes::rendering::*;
use oxidenes::rom_discovery::{
    auto_ingest_rom_for_open, auto_ingest_rom_or_pack_for_open, consolidate_link_in_library,
    count_user_library_roms, delete_vault_copy_from_library, effective_discovery_roots,
    effective_manual_discovery_roots, is_path_inside_library, link_rom_or_pack_to_library,
    prune_broken_links, restore_dismissed_roms, run_discovery_scan, should_auto_ingest_roms,
    try_heal_broken_rom_link, unlink_rom_from_library, DiscoveryWorker,
};
use oxidenes::rom_library::{
    default_rom_library_dir, import_rom_folder_and_configure_library, read_rom_bytes,
    shorten_home_path, RomImportMode,
};
use oxidenes::romdb::RomDatabase;
use oxidenes::scripting::ScriptEngine;
use oxidenes::state_io::StateReader;
use oxidenes::test_game::{
    build_test_game_rom, is_builtin_test_game_path, TEST_GAME_TITLE, TEST_GAME_VIRTUAL_PATH,
};
use oxidenes::three_d_demo::{
    build_3d_demo_rom, is_builtin_3d_demo_path, THREE_D_DEMO_TITLE, THREE_D_DEMO_VIRTUAL_PATH,
};
#[cfg(test)]
use oxidenes::tv_cabinet::tv_cabinet_layout;
use oxidenes::tv_cabinet::{
    apply_tv_panel_button_visual_state, build_tv_frame_for_theme, crt_tube_sdf_and_grad,
    crt_tube_sdf_px, crt_tube_uv_with_bow, draw_standby_led, hit_test_tv_panel,
    restore_tv_panel_led, rgb, TvPanelButton, TUBE_BOW_X, TUBE_BOW_Y, TUBE_RADIAL_BULGE,
    WINDOW_HEIGHT, WINDOW_WIDTH,
};
use oxidenes::updater::Updater;
use oxidenes::virtual_keyboard::{
    font_glyph_8x8, VirtualKeyboardState, VkbInput, VkbMode, VkbOutcome,
};
use oxidenes::zip_rom::is_zip_path;

const SCREEN_CURVE_SHADE_MASK: u32 = 0xFFFF;
const SCREEN_CURVE_COV_SHIFT: u32 = 16;
const SCREEN_CURVE_CORNER_R: usize = 18;
const DEFAULT_CURVATURE_STRENGTH: f32 = 28.0;

// Software UI palette: restrained enough for the cabinet, clear through the CRT pass.
const MENU_BG: u32 = 0x091017;
const MENU_PANEL: u32 = 0x0F1A22;
const MENU_WHITE: u32 = 0xF2F6F3;
const MENU_GOLD: u32 = 0xF2C14E;
const MENU_GRAY: u32 = 0xAFBBC0;
const MENU_DARK_GRAY: u32 = 0x75868D;
const MENU_LIGHT_BLUE: u32 = 0x52D6C5;
const MENU_BORDER_DIM: u32 = 0x28545A;
const MENU_SELECTION_BG: u32 = 0x17343C;
const MENU_SELECTION_EDGE: u32 = 0xF2C14E;
const MENU_GLASS_INTENSITY_CAP: u8 = 52;

fn key_to_string(key: Key) -> String {
    match key {
        Key::A => "A".to_string(),
        Key::B => "B".to_string(),
        Key::C => "C".to_string(),
        Key::D => "D".to_string(),
        Key::E => "E".to_string(),
        Key::F => "F".to_string(),
        Key::G => "G".to_string(),
        Key::H => "H".to_string(),
        Key::I => "I".to_string(),
        Key::J => "J".to_string(),
        Key::K => "K".to_string(),
        Key::L => "L".to_string(),
        Key::M => "M".to_string(),
        Key::N => "N".to_string(),
        Key::O => "O".to_string(),
        Key::P => "P".to_string(),
        Key::Q => "Q".to_string(),
        Key::R => "R".to_string(),
        Key::S => "S".to_string(),
        Key::T => "T".to_string(),
        Key::U => "U".to_string(),
        Key::V => "V".to_string(),
        Key::W => "W".to_string(),
        Key::X => "X".to_string(),
        Key::Y => "Y".to_string(),
        Key::Z => "Z".to_string(),
        Key::Up => "Up".to_string(),
        Key::Down => "Down".to_string(),
        Key::Left => "Left".to_string(),
        Key::Right => "Right".to_string(),
        Key::Enter => "Enter".to_string(),
        Key::Space => "Space".to_string(),
        Key::LeftShift => "LeftShift".to_string(),
        Key::RightShift => "RightShift".to_string(),
        Key::LeftCtrl => "LeftCtrl".to_string(),
        Key::RightCtrl => "RightCtrl".to_string(),
        Key::Comma => "Comma".to_string(),
        Key::Period => "Period".to_string(),
        Key::Slash => "Slash".to_string(),
        Key::Semicolon => "Semicolon".to_string(),
        Key::Apostrophe => "Apostrophe".to_string(),
        Key::Key1 => "1".to_string(),
        Key::Key2 => "2".to_string(),
        Key::Key3 => "3".to_string(),
        Key::Key4 => "4".to_string(),
        Key::Key5 => "5".to_string(),
        Key::Key6 => "6".to_string(),
        Key::Key7 => "7".to_string(),
        Key::Key8 => "8".to_string(),
        Key::Key9 => "9".to_string(),
        Key::Key0 => "0".to_string(),
        Key::Escape => "Escape".to_string(),
        Key::Tab => "Tab".to_string(),
        Key::Backspace => "Backspace".to_string(),
        Key::Delete => "Delete".to_string(),
        Key::Insert => "Insert".to_string(),
        Key::Home => "Home".to_string(),
        Key::End => "End".to_string(),
        Key::PageUp => "PageUp".to_string(),
        Key::PageDown => "PageDown".to_string(),
        Key::Pause => "Pause".to_string(),
        Key::Menu => "Menu".to_string(),
        Key::F1 => "F1".to_string(),
        Key::F2 => "F2".to_string(),
        Key::F3 => "F3".to_string(),
        Key::F4 => "F4".to_string(),
        Key::F5 => "F5".to_string(),
        Key::F6 => "F6".to_string(),
        Key::F7 => "F7".to_string(),
        Key::F8 => "F8".to_string(),
        Key::F9 => "F9".to_string(),
        Key::F10 => "F10".to_string(),
        Key::F11 => "F11".to_string(),
        Key::F12 => "F12".to_string(),
        Key::F13 => "F13".to_string(),
        Key::F14 => "F14".to_string(),
        Key::F15 => "F15".to_string(),
        Key::CapsLock => "CapsLock".to_string(),
        Key::NumLock => "NumLock".to_string(),
        Key::ScrollLock => "ScrollLock".to_string(),
        Key::NumPad0 => "NumPad0".to_string(),
        Key::NumPad1 => "NumPad1".to_string(),
        Key::NumPad2 => "NumPad2".to_string(),
        Key::NumPad3 => "NumPad3".to_string(),
        Key::NumPad4 => "NumPad4".to_string(),
        Key::NumPad5 => "NumPad5".to_string(),
        Key::NumPad6 => "NumPad6".to_string(),
        Key::NumPad7 => "NumPad7".to_string(),
        Key::NumPad8 => "NumPad8".to_string(),
        Key::NumPad9 => "NumPad9".to_string(),
        Key::NumPadDot => "NumPadDot".to_string(),
        Key::NumPadSlash => "NumPadSlash".to_string(),
        Key::NumPadAsterisk => "NumPadAsterisk".to_string(),
        Key::NumPadMinus => "NumPadMinus".to_string(),
        Key::NumPadPlus => "NumPadPlus".to_string(),
        Key::NumPadEnter => "NumPadEnter".to_string(),
        Key::LeftAlt => "LeftAlt".to_string(),
        Key::RightAlt => "RightAlt".to_string(),
        Key::LeftSuper => "LeftSuper".to_string(),
        Key::RightSuper => "RightSuper".to_string(),
        Key::Backquote => "Backquote".to_string(),
        Key::Backslash => "Backslash".to_string(),
        Key::Equal => "Equal".to_string(),
        Key::Minus => "Minus".to_string(),
        Key::LeftBracket => "LeftBracket".to_string(),
        Key::RightBracket => "RightBracket".to_string(),
        _ => format!("{:?}", key),
    }
}

fn gilrs_button_to_string(button: gilrs::Button) -> String {
    match button {
        gilrs::Button::South => "South".to_string(),
        gilrs::Button::East => "East".to_string(),
        gilrs::Button::North => "North".to_string(),
        gilrs::Button::West => "West".to_string(),
        gilrs::Button::Start => "Start".to_string(),
        gilrs::Button::Select => "Select".to_string(),
        gilrs::Button::Mode => "Mode".to_string(),
        gilrs::Button::LeftTrigger => "LeftTrigger".to_string(),
        gilrs::Button::RightTrigger => "RightTrigger".to_string(),
        gilrs::Button::LeftTrigger2 => "LeftTrigger2".to_string(),
        gilrs::Button::RightTrigger2 => "RightTrigger2".to_string(),
        gilrs::Button::LeftThumb => "LeftThumb".to_string(),
        gilrs::Button::RightThumb => "RightThumb".to_string(),
        gilrs::Button::DPadUp => "DPadUp".to_string(),
        gilrs::Button::DPadDown => "DPadDown".to_string(),
        gilrs::Button::DPadLeft => "DPadLeft".to_string(),
        gilrs::Button::DPadRight => "DPadRight".to_string(),
        _ => format!("{:?}", button),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OsdType {
    None,
    Volume { muted: bool },
    Brightness,
    Contrast,
    CrtGlow,
    Scanlines,
    Phosphor,
    Curvature,
    Glass,
    ChannelSlot { slot: u8 },
    ChannelWake,
    ChannelBoot,
    FilterPreset(VideoFilterPreset),
}

// =====================================================================
// Save state support (SRAM battery backup emulation)
// =====================================================================

fn save_state_dir() -> PathBuf {
    std::env::var_os("OXIDENES_SAVES_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| config_dir().join("saves"))
}

// =====================================================================
// Game Genie cheat code persistence
// =====================================================================

fn cheats_dir() -> PathBuf {
    config_dir().join("cheats")
}

fn save_cheats(rom_name: &str, cheats: &[oxidenes::bus::GameGenieCode]) {
    if rom_name.is_empty() {
        return;
    }
    let dir = cheats_dir();
    let _ = fs::create_dir_all(&dir);
    let entries: Vec<serde_json::Value> = cheats
        .iter()
        .map(|c| serde_json::json!({ "code": c.code_str, "enabled": c.enabled }))
        .collect();
    if let Ok(data) = serde_json::to_string_pretty(&entries) {
        let _ = fs::write(dir.join(format!("{}.json", rom_name)), data);
    }
}

fn load_cheats(rom_name: &str) -> Vec<oxidenes::bus::GameGenieCode> {
    if rom_name.is_empty() {
        return Vec::new();
    }
    let path = cheats_dir().join(format!("{}.json", rom_name));
    let Ok(data) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let Ok(entries) = serde_json::from_str::<Vec<serde_json::Value>>(&data) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|e| {
            let code_str = e.get("code")?.as_str()?;
            let enabled = e.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true);
            let mut code = oxidenes::bus::GameGenieCode::decode(code_str)?;
            code.enabled = enabled;
            Some(code)
        })
        .collect()
}

fn resolve_rom_save_slot_path(
    saves_dir: &Path,
    current_rom_path: &str,
    config: &EmulatorConfig,
    slot: u8,
) -> Option<PathBuf> {
    if !current_rom_path.is_empty() {
        save_state_slot_path(saves_dir, current_rom_path, slot)
    } else {
        config
            .recent_games
            .first()
            .and_then(|recent| save_state_slot_path(saves_dir, recent, slot))
    }
}

fn save_state_path(config: &EmulatorConfig, slot: u8) -> Option<PathBuf> {
    let recent = config.recent_games.first()?;
    save_state_slot_path(&save_state_dir(), recent, slot)
}

fn find_latest_saved_slot(
    saves_dir: &Path,
    current_rom_path: &str,
    config: &EmulatorConfig,
) -> Option<u8> {
    let mut best: Option<(std::time::SystemTime, u8)> = None;
    let mut fallback_existing: Option<u8> = None;
    for slot in 1..=5u8 {
        let Some(path) = resolve_rom_save_slot_path(saves_dir, current_rom_path, config, slot)
        else {
            continue;
        };
        if !path.is_file() {
            continue;
        }
        fallback_existing.get_or_insert(slot);
        let modified = fs::metadata(&path)
            .and_then(|m| m.modified())
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        if best.is_none_or(|(best_t, _)| modified >= best_t) {
            best = Some((modified, slot));
        }
    }
    best.map(|(_, slot)| slot).or(fallback_existing)
}

fn capture_thumbnail_cropped(frame_data: &[u32], crop_left_8: bool) -> Vec<u8> {
    let mut thumb = Vec::with_capacity(64 * 60 * 3);
    for y in (0..240).step_by(4) {
        for tx in 0..64 {
            let sx = if crop_left_8 {
                (8 + tx * 248 / 64).min(255)
            } else {
                tx * 4
            };
            let pixel = frame_data[y * 256 + sx];
            thumb.push(((pixel >> 16) & 0xFF) as u8);
            thumb.push(((pixel >> 8) & 0xFF) as u8);
            thumb.push((pixel & 0xFF) as u8);
        }
    }
    thumb
}

#[allow(dead_code)]
fn capture_thumbnail(frame_data: &[u32]) -> Vec<u8> {
    capture_thumbnail_cropped(frame_data, false)
}

fn save_thumbnail(config: &EmulatorConfig, slot: u8, frame_data: &[u32]) {
    if let Some(path) = save_state_path(config, slot) {
        let thumb_path = PathBuf::from(format!("{}.thumb", path.display()));
        let thumb = capture_thumbnail_cropped(frame_data, false);
        let _ = fs::write(&thumb_path, &thumb);
    }
}

fn load_thumbnail(config: &EmulatorConfig, slot: u8) -> Option<Vec<u8>> {
    let path = save_state_path(config, slot)?;
    let thumb_path = PathBuf::from(format!("{}.thumb", path.display()));
    let data = fs::read(&thumb_path).ok()?;
    if data.len() == 64 * 60 * 3 {
        Some(data)
    } else {
        None
    }
}

fn encode_save_state_bytes(bus: &Bus, cpu: &Cpu) -> Vec<u8> {
    let mut data = Vec::new();
    // Magic header + version
    data.extend_from_slice(b"NESSAV02");

    // CPU state
    let cpu_state = cpu.save_state();
    data.extend_from_slice(&(cpu_state.len() as u32).to_le_bytes());
    data.extend(cpu_state);

    // Bus state (RAM + PPU + mapper)
    let bus_state = bus.save_state();
    data.extend_from_slice(&(bus_state.len() as u32).to_le_bytes());
    data.extend(bus_state);

    data
}

#[allow(dead_code)]
fn save_state(bus: &Bus, cpu: &Cpu, config: &EmulatorConfig, slot: u8) -> bool {
    let path_opt = save_state_path(config, slot);
    let Some(path) = path_opt else {
        return false;
    };
    let _ = fs::create_dir_all(save_state_dir());

    let data = encode_save_state_bytes(bus, cpu);

    // Save thumbnail alongside state
    save_thumbnail(config, slot, &bus.ppu.frame_data);

    fs::write(&path, &data).is_ok()
}

fn save_state_for_rom(
    bus: &Bus,
    cpu: &Cpu,
    saves_dir: &Path,
    current_rom_path: &str,
    config: &EmulatorConfig,
    slot: u8,
) -> bool {
    let Some(path) = resolve_rom_save_slot_path(saves_dir, current_rom_path, config, slot) else {
        return false;
    };
    let _ = fs::create_dir_all(saves_dir);
    let data = encode_save_state_bytes(bus, cpu);
    let thumb_path = PathBuf::from(format!("{}.thumb", path.display()));
    let thumb = capture_thumbnail_cropped(&bus.ppu.frame_data, bus.ppu.left_column_blanked);
    let _ = fs::write(&thumb_path, &thumb);
    fs::write(&path, &data).is_ok()
}

#[allow(dead_code)]
fn load_state(bus: &mut Bus, cpu: &mut Cpu, config: &EmulatorConfig, slot: u8) -> bool {
    let path_opt = save_state_path(config, slot);
    let Some(path) = path_opt else {
        return false;
    };
    if !path.exists() {
        return false;
    }
    let Ok(data) = fs::read(&path) else {
        return false;
    };

    load_state_from_bytes(bus, cpu, &data)
}

fn load_state_for_rom(
    bus: &mut Bus,
    cpu: &mut Cpu,
    saves_dir: &Path,
    current_rom_path: &str,
    config: &EmulatorConfig,
    slot: u8,
) -> bool {
    let Some(path) = resolve_rom_save_slot_path(saves_dir, current_rom_path, config, slot) else {
        return false;
    };
    if !path.exists() {
        return false;
    }
    let Ok(data) = fs::read(&path) else {
        return false;
    };

    load_state_from_bytes(bus, cpu, &data)
}

fn parse_save_state_payload(data: &[u8]) -> Option<(&[u8], &[u8])> {
    let header = data.get(0..8)?;
    let is_v03 = header == b"NESSAV03";
    if header != b"NESSAV02" && !is_v03 {
        return None;
    }

    let mut reader = StateReader::new(data.get(8..)?);

    // V03: skip ROM fingerprint (deprecated — validation was too aggressive).
    if is_v03 {
        reader.skip(4)?;
    }

    let cpu_state = reader.read_len_prefixed_u32()?;
    let bus_state = reader.read_len_prefixed_u32()?;
    Some((cpu_state, bus_state))
}

fn load_state_from_bytes(bus: &mut Bus, cpu: &mut Cpu, data: &[u8]) -> bool {
    let Some((cpu_state, bus_state)) = parse_save_state_payload(data) else {
        return false;
    };

    let mut cpu_next = Cpu::new();
    if !cpu_next.load_state(cpu_state) {
        return false;
    }
    if !bus.load_state(bus_state) {
        return false;
    }
    *cpu = cpu_next;

    true
}

// =====================================================================
// Rewind support (hold Backspace to rewind)
// =====================================================================

struct RewindBuffer {
    snapshots: VecDeque<Vec<u8>>,
    recycle_pool: Vec<Vec<u8>>,
    max_snapshots: usize,
    max_bytes: usize,
    total_bytes: usize,
    frame_skip: u32,
    frame_counter: u32,
}

impl RewindBuffer {
    fn new() -> Self {
        RewindBuffer {
            snapshots: VecDeque::new(),
            recycle_pool: Vec::with_capacity(8),
            max_snapshots: 300,
            max_bytes: 64 * 1024 * 1024, // 64MB cap (includes PPU frame data for smooth rewind)
            total_bytes: 0,
            frame_skip: 4, // save every 4th frame (~15 snapshots/sec)
            frame_counter: 0,
        }
    }

    #[inline]
    fn write_len_prefixed(snapshot: &mut Vec<u8>, write_body: impl FnOnce(&mut Vec<u8>)) {
        let len_pos = snapshot.len();
        snapshot.extend_from_slice(&0u32.to_le_bytes());
        let body_start = snapshot.len();
        write_body(snapshot);
        let body_len = (snapshot.len() - body_start) as u32;
        snapshot[len_pos..len_pos + 4].copy_from_slice(&body_len.to_le_bytes());
    }

    #[inline]
    fn recycle_buf(&mut self, buf: Vec<u8>) {
        if self.recycle_pool.len() < 8 {
            self.recycle_pool.push(buf);
        }
    }

    fn push_snapshot(&mut self, bus: &Bus, cpu: &Cpu) {
        let estimated_size = 16 * 1024 + bus.ppu.frame_data.len() * 4;
        let mut snapshot = match self.recycle_pool.pop() {
            Some(mut reused) => {
                reused.clear();
                reused
            }
            None => Vec::with_capacity(estimated_size),
        };
        Self::write_len_prefixed(&mut snapshot, |buf| cpu.save_state_into(buf));
        Self::write_len_prefixed(&mut snapshot, |buf| bus.save_state_into(buf));
        // Store PPU frame buffer for smooth rewind playback
        let frame = &bus.ppu.frame_data;
        snapshot.extend_from_slice(&(frame.len() as u32).to_le_bytes());
        // Bulk copy: reinterpret u32 slice as bytes (safe on same-endian round-trip)
        let frame_bytes: &[u8] =
            unsafe { std::slice::from_raw_parts(frame.as_ptr() as *const u8, frame.len() * 4) };
        snapshot.extend_from_slice(frame_bytes);

        self.total_bytes += snapshot.len();
        self.snapshots.push_back(snapshot);

        // Cap at max_snapshots AND max_bytes (64MB default)
        while self.snapshots.len() > self.max_snapshots || self.total_bytes > self.max_bytes {
            if let Some(old) = self.snapshots.pop_front() {
                self.total_bytes = self.total_bytes.saturating_sub(old.len());
                self.recycle_buf(old);
            } else {
                break;
            }
        }
    }

    fn push_frame(&mut self, bus: &Bus, cpu: &Cpu) {
        self.frame_counter += 1;
        if !self.frame_counter.is_multiple_of(self.frame_skip) {
            return;
        }
        self.push_snapshot(bus, cpu);
    }

    fn push_immediate(&mut self, bus: &Bus, cpu: &Cpu) {
        self.push_snapshot(bus, cpu);
    }

    fn restore_snapshot(snapshot: &[u8], bus: &mut Bus, cpu: &mut Cpu) -> bool {
        let mut reader = StateReader::new(snapshot);
        let Some(cpu_state) = reader.read_len_prefixed_u32() else {
            return false;
        };

        let Some(bus_state) = reader.read_len_prefixed_u32() else {
            return false;
        };

        let mut cpu_next = Cpu::new();
        if !cpu_next.load_state(cpu_state) {
            return false;
        }
        if !bus.load_state(bus_state) {
            return false;
        }
        *cpu = cpu_next;

        // Restore PPU frame buffer for smooth rewind playback
        if reader.remaining() > 0 {
            let Some(frame_len) = reader.read_u32_le().map(|len| len as usize) else {
                return false;
            };
            let Some(frame_byte_len) = frame_len.checked_mul(4) else {
                return false;
            };
            let Some(src) = reader.read_bytes(frame_byte_len) else {
                return false;
            };
            bus.ppu.frame_data.resize(frame_len, 0);
            for (pixel, &chunk) in bus.ppu.frame_data.iter_mut().zip(src.as_chunks::<4>().0) {
                *pixel = u32::from_ne_bytes(chunk);
            }
        }
        true
    }

    fn pop_frame(&mut self, bus: &mut Bus, cpu: &mut Cpu) -> bool {
        let Some(snapshot) = self.snapshots.pop_back() else {
            return false;
        };
        self.total_bytes = self.total_bytes.saturating_sub(snapshot.len());
        let restored = Self::restore_snapshot(&snapshot, bus, cpu);
        self.recycle_buf(snapshot);
        restored
    }

    fn clear(&mut self) {
        while let Some(buf) = self.snapshots.pop_front() {
            if self.recycle_pool.len() < 8 {
                self.recycle_pool.push(buf);
            } else {
                break;
            }
        }
        self.snapshots.clear();
        self.total_bytes = 0;
        self.frame_counter = 0;
    }
}

// =====================================================================
// Battery SRAM persistence for cartridges that expose save RAM.
// =====================================================================

fn sram_path(config: &EmulatorConfig) -> Option<PathBuf> {
    let recent = config.recent_games.first()?;
    let filename = Path::new(recent).file_stem()?.to_string_lossy().to_string();
    Some(save_state_dir().join(format!("{}.sram", filename)))
}

fn auto_save_sram(bus: &Bus, config: &EmulatorConfig) {
    if !bus.cartridge.has_battery {
        return;
    }
    let Some(path) = sram_path(config) else {
        return;
    };
    let _ = fs::create_dir_all(save_state_dir());
    let sram = bus.get_sram();
    if !sram.is_empty() {
        let _ = fs::write(&path, &sram);
    }
}

fn auto_load_sram(bus: &mut Bus, config: &EmulatorConfig) {
    if !bus.cartridge.has_battery {
        return;
    }
    let Some(path) = sram_path(config) else {
        return;
    };
    if let Ok(data) = fs::read(&path) {
        bus.set_sram(&data);
    }
}

// =====================================================================
// Screenshot support
// =====================================================================

fn screenshot_path() -> PathBuf {
    let dir = config_dir().join("screenshots");
    let _ = fs::create_dir_all(&dir);
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    dir.join(format!("nes_{}.png", timestamp))
}

fn save_screenshot(frame_data: &[u32]) -> Option<String> {
    let path = screenshot_path();
    write_png_rgb(&path, frame_data, 256, 240)
        .ok()
        .map(|()| path.to_string_lossy().to_string())
}

// =====================================================================
// Emulator state machine
// =====================================================================

#[allow(clippy::large_enum_variant)]
enum EmulatorState {
    Menu(MenuState),
    Game,
}

struct MenuState {
    selected: usize,
    submenu: Option<SubMenu>,
    cursor_visible: bool,
    cursor_timer: u32,
    marquee_frame: u32,
    marquee_key: String,
    // Screen transition fade effect
    transition_timer: u8, // counts down from 6 to 0
    transition_out: bool, // true = fading out, false = fading in
    favorites_page: usize,
    vault_rom_count: usize,
    is_scanning: bool,
    home_status: Option<String>,
    home_status_timer: u16,
}

impl MenuState {
    fn new() -> Self {
        Self {
            selected: 0,
            submenu: None,
            cursor_visible: true,
            cursor_timer: 0,
            marquee_frame: 0,
            marquee_key: String::new(),
            transition_timer: 0,
            transition_out: false,
            favorites_page: 0,
            vault_rom_count: 0,
            is_scanning: false,
            home_status: None,
            home_status_timer: 0,
        }
    }

    fn refresh_vault_count(&mut self, config: &EmulatorConfig) {
        self.vault_rom_count = count_user_library_roms(config);
    }

    fn set_home_status(&mut self, msg: String, frames: u16) {
        self.home_status = Some(msg);
        self.home_status_timer = frames;
    }

    fn tick_home_status(&mut self) {
        if self.home_status_timer > 0 {
            self.home_status_timer -= 1;
            if self.home_status_timer == 0 {
                self.home_status = None;
            }
        }
    }

    fn input_context(&self) -> MenuInputContext {
        match &self.submenu {
            Some(SubMenu::RomShelf(_)) => MenuInputContext::LiveSearch,
            Some(
                SubMenu::FileBrowser(_) | SubMenu::FolderSetup { .. } | SubMenu::RomImport { .. },
            ) => MenuInputContext::FolderBrowser,
            _ => MenuInputContext::Standard,
        }
    }
}

#[allow(clippy::large_enum_variant)]
enum SubMenu {
    Settings {
        selected: usize,
        value_flash: u8,
    },
    FileBrowser(FileBrowser),
    InputSettings(InputSettingsState),
    CrtSettings {
        selected: usize,
        tables_dirty: bool,
        value_flash: u8,
    },
    FolderSetup {
        browser: FileBrowser,
        return_to: FolderSetupReturn,
    },
    RomLibrary(RomLibraryState),
    RomImport {
        browser: FileBrowser,
        mode: RomImportMode,
    },
    RomShelf(RomShelfState),
    CartridgeInspector(CartridgeInspectorState),
}

const HOME_LAUNCHER_ROW_COUNT: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HomeActionKind {
    LoadFavorite(usize),
    LoadRecent(usize),
    PlayTestGame,
    PlayOxide3d,
    OpenRomShelf,
    OpenNativeFileDialog,
    OpenSettings,
    ScanAndLinkRoms,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum InputPromptMode {
    #[default]
    Keyboard,
    Gamepad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MenuPromptLabels {
    ok: &'static str,
    back: &'static str,
    fav: &'static str,
    next: &'static str,
    search: &'static str,
    search_active: &'static str,
    home_footer_1: &'static str,
    home_footer_2: &'static str,
    home_footer_3: &'static str,
    shelf_footer_1: &'static str,
    shelf_footer_2: &'static str,
    shelf_footer_3: &'static str,
    insp_footer_1: &'static str,
    insp_footer_2: &'static str,
    settings_footer_1: &'static str,
    settings_footer_2: &'static str,
    crt_footer_1: &'static str,
    crt_footer_2: &'static str,
    input_footer_1: &'static str,
    input_footer_2: &'static str,
    lib_footer_1: &'static str,
    lib_footer_2: &'static str,
    lib_footer_3: &'static str,
    browser_footer_1: &'static str,
    browser_footer_2: &'static str,
    folder_nav_hint: &'static str,
    folder_use_hint: &'static str,
    import_use_hint: &'static str,
    pause_footer: &'static str,
}

impl MenuPromptLabels {
    fn for_config(cfg: &EmulatorConfig, mode: InputPromptMode) -> Self {
        match mode {
            InputPromptMode::Keyboard => Self {
                ok: "ENT",
                back: "ESC",
                fav: "F",
                next: "TAB",
                search: "SEARCH: TYPE OR CLICK",
                search_active: "SEARCH: TYPE / ENT:KEYS",
                home_footer_1: "ENT:PLAY  TAB:NEXT  F:FAV",
                home_footer_2: "RIGHT:INFO  F5:FIND GAMES",
                home_footer_3: "IN GAME: ESC = PAUSE MENU",
                shelf_footer_1: "ENT:PLAY   ESC:BACK",
                shelf_footer_2: "RIGHT:INFO  TAB:NEXT F:FAV",
                shelf_footer_3: "TYPE:SEARCH  DROP:ADD GAME",
                insp_footer_1: "ENT:OK   L/R/PG:SAVE SLOT",
                insp_footer_2: "ESC:BACK     F:FAVORITE",
                settings_footer_1: "ENT/L/R:CHANGE  TAB:NEXT",
                settings_footer_2: "ESC OR BACK TO RETURN",
                crt_footer_1: "LEFT/RIGHT:ADJUST  ENT:GO",
                crt_footer_2: "ESC OR BACK TO RETURN",
                input_footer_1: "ENT:REBIND  TAB:NEXT TAB",
                input_footer_2: "ESC OR BACK: SAVE & EXIT",
                lib_footer_1: "ENT:SELECT  DEL:CLR WATCH",
                lib_footer_2: "CMD/CTRL+SHIFT+R: SCAN",
                lib_footer_3: "ESC: BACK",
                browser_footer_1: "ENT:OPEN  ESC:BACK  BS:UP",
                browser_footer_2: "F:FAV  L:LINK  TAB:FOLDER",
                folder_nav_hint: "ENT:OPEN   BS/ESC:UP/BACK",
                folder_use_hint: "[ USE THIS FOLDER (TAB) ]",
                import_use_hint: "[ IMPORT FOLDER (TAB) ]",
                pause_footer: "ENT:OK ESC:PLAY R/L:SAVE",
            },
            InputPromptMode::Gamepad => {
                let is_modern = matches!(
                    cfg.input_bindings.controller_p1.layout_preset(),
                    ControllerLayoutPreset::AltBy
                );
                if is_modern {
                    Self {
                        ok: "A",
                        back: "B",
                        fav: "X",
                        next: "SEL",
                        search: "SEARCH: Y OR UP+A",
                        search_active: "SEARCH: A TO SPELL",
                        home_footer_1: "A/START:PLAY  SEL:NEXT",
                        home_footer_2: "RIGHT:INFO   X:FAVORITE",
                        home_footer_3: "IN GAME: START+SEL = MENU",
                        shelf_footer_1: "A/START:PLAY  B:GO BACK",
                        shelf_footer_2: "RIGHT:INFO  SEL:NEXT X:FAV",
                        shelf_footer_3: "Y/UP:SEARCH  DROP:ADD GAME",
                        insp_footer_1: "A/START:OK   L/R:SAVE SLOT",
                        insp_footer_2: "B:BACK      X:FAVORITE",
                        settings_footer_1: "A/L/R:CHANGE  SEL:NEXT",
                        settings_footer_2: "B OR BACK TO RETURN",
                        crt_footer_1: "LEFT/RIGHT:ADJUST   A:GO",
                        crt_footer_2: "B OR BACK TO RETURN",
                        input_footer_1: "A:REBIND    SEL:NEXT TAB",
                        input_footer_2: "B OR BACK: SAVE & EXIT",
                        lib_footer_1: "A:SELECT    DEL:CLR WATCH",
                        lib_footer_2: "F5/SCAN: CHECK FOLDERS",
                        lib_footer_3: "B: BACK",
                        browser_footer_1: "A:OPEN   B:BACK   L:LINK",
                        browser_footer_2: "X:FAV   SEL:NEXT FOLDER",
                        folder_nav_hint: "A:OPEN    B:UP / GO BACK",
                        folder_use_hint: "[ USE THIS FOLDER (SEL) ]",
                        import_use_hint: "[ IMPORT FOLDER (SEL) ]",
                        pause_footer: "A:OK  B:PLAY  R/L:SAVE",
                    }
                } else {
                    Self {
                        ok: "A",
                        back: "B",
                        fav: "Y",
                        next: "SEL",
                        search: "SEARCH: X OR UP+A",
                        search_active: "SEARCH: A TO SPELL",
                        home_footer_1: "A/START:PLAY  SEL:NEXT",
                        home_footer_2: "RIGHT:INFO   Y:FAVORITE",
                        home_footer_3: "IN GAME: START+SEL = MENU",
                        shelf_footer_1: "A/START:PLAY  B:GO BACK",
                        shelf_footer_2: "RIGHT:INFO  SEL:NEXT Y:FAV",
                        shelf_footer_3: "X/UP:SEARCH  DROP:ADD GAME",
                        insp_footer_1: "A/START:OK   L/R:SAVE SLOT",
                        insp_footer_2: "B:BACK      Y:FAVORITE",
                        settings_footer_1: "A/L/R:CHANGE  SEL:NEXT",
                        settings_footer_2: "B OR BACK TO RETURN",
                        crt_footer_1: "LEFT/RIGHT:ADJUST   A:GO",
                        crt_footer_2: "B OR BACK TO RETURN",
                        input_footer_1: "A:REBIND    SEL:NEXT TAB",
                        input_footer_2: "B OR BACK: SAVE & EXIT",
                        lib_footer_1: "A:SELECT    DEL:CLR WATCH",
                        lib_footer_2: "F5/SCAN: CHECK FOLDERS",
                        lib_footer_3: "B: BACK",
                        browser_footer_1: "A:OPEN   B:BACK   L:LINK",
                        browser_footer_2: "Y:FAV   SEL:NEXT FOLDER",
                        folder_nav_hint: "A:OPEN    B:UP / GO BACK",
                        folder_use_hint: "[ USE THIS FOLDER (SEL) ]",
                        import_use_hint: "[ IMPORT FOLDER (SEL) ]",
                        pause_footer: "A:OK  B:PLAY  R/L:SAVE",
                    }
                }
            }
        }
    }
}

const ROM_SHELF_FIRST_ROW: usize = 5;
const ROM_SHELF_VISIBLE_ROWS: usize = 18;

#[derive(Clone)]
struct RomShelfState {
    entries: Vec<ShelfEntry>,
    filtered: Vec<usize>,
    query: String,
    search_focused: bool,
    header_action: Option<u8>,
    vkb: VirtualKeyboardState,
    selected: usize,
    scroll_offset: usize,
    status_message: Option<String>,
    status_timer: u32,
}

impl RomShelfState {
    fn open(config: &EmulatorConfig, romdb: &RomDatabase, saves_dir: &Path) -> Self {
        let entries = scan_rom_shelf(config, romdb, saves_dir);
        let filtered = filter_shelf_entries(&entries, "");
        Self {
            entries,
            filtered,
            query: String::new(),
            search_focused: false,
            header_action: None,
            vkb: VirtualKeyboardState::default(),
            selected: 0,
            scroll_offset: 0,
            status_message: None,
            status_timer: 0,
        }
    }

    fn set_status(&mut self, msg: String) {
        self.status_message = Some(msg);
        self.status_timer = 240;
    }

    fn tick_status(&mut self) {
        if self.status_timer > 0 {
            self.status_timer -= 1;
            if self.status_timer == 0 {
                self.status_message = None;
            }
        }
    }

    fn refresh_entries(&mut self, config: &EmulatorConfig, romdb: &RomDatabase, saves_dir: &Path) {
        let prev_path = self.selected_entry().map(|e| e.path.clone());
        self.entries = scan_rom_shelf(config, romdb, saves_dir);
        self.filtered = filter_shelf_entries(&self.entries, &self.query);
        if self.filtered.is_empty() {
            self.selected = 0;
            self.scroll_offset = 0;
            return;
        }
        if let Some(target_path) = prev_path {
            if let Some(pos) = self
                .filtered
                .iter()
                .position(|&idx| self.entries[idx].path == target_path)
            {
                self.selected = pos;
            }
        }
        self.selected = self.selected.min(self.filtered.len() - 1);
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.selected >= self.scroll_offset + ROM_SHELF_VISIBLE_ROWS {
            self.scroll_offset = self.selected.saturating_sub(ROM_SHELF_VISIBLE_ROWS - 1);
        }
    }

    fn refilter(&mut self) {
        self.filtered = filter_shelf_entries(&self.entries, &self.query);
        if self.filtered.is_empty() {
            self.selected = 0;
            self.scroll_offset = 0;
        } else {
            self.selected = self.selected.min(self.filtered.len() - 1);
            if self.selected < self.scroll_offset {
                self.scroll_offset = self.selected;
            }
        }
    }

    fn selected_entry(&self) -> Option<&ShelfEntry> {
        let entry_idx = *self.filtered.get(self.selected)?;
        self.entries.get(entry_idx)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InspectorAction {
    ResumeSlot,
    StartFresh,
    ToggleFavorite,
    ShowDetails,
    LinkToLibrary,
    ConsolidateCopy,
    UnlinkFromLibrary,
    DeleteVaultCopy,
    HealBrokenLinks,
    Back,
}

struct CartridgeInspectorState {
    info: CartridgeInspectorInfo,
    detail_view: bool,
    selected_action: usize,
    slot_index: usize,
    thumbnail: Option<Vec<u8>>,
    return_to_shelf: Option<RomShelfState>,
    confirm_delete: bool,
    status_message: Option<String>,
}

impl CartridgeInspectorState {
    fn open(
        rom_path: &str,
        mut return_to_shelf: Option<RomShelfState>,
        config: &EmulatorConfig,
        romdb: &RomDatabase,
        saves_dir: &Path,
    ) -> Result<Self, String> {
        let mut info = CartridgeInspectorInfo::inspect(rom_path, config, romdb, saves_dir)?;
        let mut status_message = None;
        if info.is_broken_link {
            let lib_dir = default_rom_library_dir();
            if let Some(healed) =
                try_heal_broken_rom_link(Path::new(rom_path), config, &lib_dir, romdb)
            {
                let healed_str = healed.to_string_lossy();
                if let Ok(healed_info) =
                    CartridgeInspectorInfo::inspect(&healed_str, config, romdb, saves_dir)
                {
                    if !healed_info.is_broken_link {
                        info = healed_info;
                        status_message = Some("AUTO-HEALED LINK".to_string());
                        if let Some(ref mut shelf) = return_to_shelf {
                            shelf.refresh_entries(config, romdb, saves_dir);
                        }
                    }
                }
            }
        }
        let slot_index = find_latest_saved_slot(saves_dir, &info.path, config)
            .and_then(|latest| info.existing_slots.iter().position(|&s| s == latest))
            .unwrap_or(0);
        let thumbnail = info
            .existing_slots
            .get(slot_index)
            .copied()
            .and_then(|slot| load_rom_slot_thumbnail(saves_dir, &info.path, slot));
        let detail_view = info.existing_slots.is_empty() || info.is_broken_link;
        Ok(Self {
            info,
            detail_view,
            selected_action: 0,
            slot_index,
            thumbnail,
            return_to_shelf,
            confirm_delete: false,
            status_message,
        })
    }

    fn open_details(
        rom_path: &str,
        return_to_shelf: Option<RomShelfState>,
        config: &EmulatorConfig,
        romdb: &RomDatabase,
        saves_dir: &Path,
    ) -> Result<Self, String> {
        let mut state = Self::open(rom_path, return_to_shelf, config, romdb, saves_dir)?;
        state.detail_view = true;
        Ok(state)
    }

    fn reload_from_path(
        &mut self,
        rom_path: &str,
        config: &EmulatorConfig,
        romdb: &RomDatabase,
        saves_dir: &Path,
    ) -> Result<(), String> {
        let info = CartridgeInspectorInfo::inspect(rom_path, config, romdb, saves_dir)?;
        self.info = info;
        if self.slot_index >= self.info.existing_slots.len() {
            self.slot_index = 0;
        }
        self.reload_thumbnail(saves_dir);
        self.confirm_delete = false;
        let max_idx = self.action_count().saturating_sub(1);
        self.selected_action = self.selected_action.min(max_idx);
        Ok(())
    }

    fn current_slot(&self) -> Option<u8> {
        self.info.existing_slots.get(self.slot_index).copied()
    }

    fn reload_thumbnail(&mut self, saves_dir: &Path) {
        self.thumbnail = self
            .current_slot()
            .and_then(|slot| load_rom_slot_thumbnail(saves_dir, &self.info.path, slot));
    }

    fn available_actions(&self) -> Vec<InspectorAction> {
        let mut actions = Vec::with_capacity(6);
        match &self.info.provenance {
            RomProvenance::Symlink { broken: true, .. } => {
                actions.push(InspectorAction::UnlinkFromLibrary);
                actions.push(InspectorAction::HealBrokenLinks);
                actions.push(InspectorAction::Back);
                return actions;
            }
            _ => {
                if !self.info.existing_slots.is_empty() {
                    actions.push(InspectorAction::ResumeSlot);
                }
                actions.push(InspectorAction::StartFresh);
                actions.push(InspectorAction::ToggleFavorite);
            }
        }
        if !self.detail_view {
            actions.push(InspectorAction::ShowDetails);
            actions.push(InspectorAction::Back);
            return actions;
        }
        match &self.info.provenance {
            RomProvenance::Builtin => {}
            RomProvenance::Symlink { broken: false, .. } => {
                actions.push(InspectorAction::ConsolidateCopy);
                actions.push(InspectorAction::UnlinkFromLibrary);
            }
            RomProvenance::Symlink { broken: true, .. } => {}
            RomProvenance::ExternalFile => {
                actions.push(InspectorAction::LinkToLibrary);
            }
            RomProvenance::VaultCopy => {
                actions.push(InspectorAction::DeleteVaultCopy);
            }
        }
        actions.push(InspectorAction::Back);
        actions
    }

    fn action_count(&self) -> usize {
        self.available_actions().len()
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
enum FolderSetupReturn {
    MainMenu,
    RomLibrary,
    WatchFolder,
}

struct RomLibraryState {
    selected: usize,
    status_message: Option<String>,
    status_timer: u32,
}

impl RomLibraryState {
    fn new(selected: usize) -> Self {
        Self {
            selected,
            status_message: None,
            status_timer: 0,
        }
    }

    fn with_status(selected: usize, status_message: String) -> Self {
        Self {
            selected,
            status_message: Some(status_message),
            status_timer: 300,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RomLibraryAction {
    ToggleAutoDiscover,
    ScanNow,
    AddWatchFolder,
    Import(RomImportMode),
    CleanBrokenLinks,
    RestoreDismissed,
    RevealLibraryFolder,
    ChooseActiveFolder,
    Back,
}

fn rom_library_action(selected: usize) -> Option<RomLibraryAction> {
    match selected {
        0 => Some(RomLibraryAction::ToggleAutoDiscover),
        1 => Some(RomLibraryAction::ScanNow),
        2 => Some(RomLibraryAction::AddWatchFolder),
        3 => Some(RomLibraryAction::Import(RomImportMode::Symlink)),
        4 => Some(RomLibraryAction::Import(RomImportMode::Copy)),
        5 => Some(RomLibraryAction::CleanBrokenLinks),
        6 => Some(RomLibraryAction::RestoreDismissed),
        7 => Some(RomLibraryAction::RevealLibraryFolder),
        8 => Some(RomLibraryAction::ChooseActiveFolder),
        9 => Some(RomLibraryAction::Back),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq)]
struct InputSettingsState {
    tab: u8, // 0=KB P1, 1=KB P2, 2=Ctrl P1, 3=Ctrl P2
    selected: usize,
    waiting_for_input: bool,
    bindings: InputBindings, // working copy
    conflict_message: Option<String>,
    conflict_timer: u32,
}

enum MenuAction {
    LoadRom {
        path: String,
        resume_slot: Option<u8>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum MenuInputContext {
    Standard,
    FolderBrowser,
    LiveSearch,
    TextEntry,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PauseMainItem {
    ResumeGame = 0,
    SaveState = 1,
    LoadState = 2,
    SaveScreenshot = 3,
    QuickVolume = 4,
    ToggleCrtFilter = 5,
    TvCabinet = 6,
    ResetGame = 7,
    ToggleFavorite = 8,
    SettingsAndControls = 9,
    ToolsAndExtras = 10,
    ControlsAndShortcuts = 11,
    EjectCartridge = 12,
}

impl PauseMainItem {
    const COUNT: usize = 13;

    fn from_index(idx: usize) -> Option<Self> {
        match idx {
            0 => Some(Self::ResumeGame),
            1 => Some(Self::SaveState),
            2 => Some(Self::LoadState),
            3 => Some(Self::SaveScreenshot),
            4 => Some(Self::QuickVolume),
            5 => Some(Self::ToggleCrtFilter),
            6 => Some(Self::TvCabinet),
            7 => Some(Self::ResetGame),
            8 => Some(Self::ToggleFavorite),
            9 => Some(Self::SettingsAndControls),
            10 => Some(Self::ToolsAndExtras),
            11 => Some(Self::ControlsAndShortcuts),
            12 => Some(Self::EjectCartridge),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PauseToolsItem {
    Cheats = 0,
    Netplay = 1,
    Achievements = 2,
    LoadScript = 3,
    UnloadScript = 4,
    SaveRecording = 5,
    LoadRecording = 6,
    ExportFm2 = 7,
    Back = 8,
}

impl PauseToolsItem {
    const COUNT: usize = 9;

    fn from_index(idx: usize) -> Option<Self> {
        match idx {
            0 => Some(Self::Cheats),
            1 => Some(Self::Netplay),
            2 => Some(Self::Achievements),
            3 => Some(Self::LoadScript),
            4 => Some(Self::UnloadScript),
            5 => Some(Self::SaveRecording),
            6 => Some(Self::LoadRecording),
            7 => Some(Self::ExportFm2),
            8 => Some(Self::Back),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
enum PauseSettingsScreen {
    Main {
        selected: usize,
        value_flash: u8,
    },
    Crt {
        selected: usize,
        tables_dirty: bool,
        value_flash: u8,
    },
    Input(InputSettingsState),
}

#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
enum PauseSubMenu {
    None,
    Settings(PauseSettingsScreen),
    Tools {
        selected: usize,
    },
    Cheats {
        selected: usize,
        input_mode: bool,
        input_buffer: String,
        message: Option<String>,
        message_timer: u32,
    },
    Netplay {
        selected: usize,
        editing_port: bool,
        editing_ip: bool,
    },
    Achievements {
        scroll_offset: usize,
    },
    Controls,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PauseSoundEvent {
    Cursor,
    Confirm,
    Back,
    Error,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct PauseUiStepResult {
    eject_to_metaos: bool,
    save_sram_on_eject: bool,
    clear_rewind: bool,
    sound: Option<PauseSoundEvent>,
    overlay_message: Option<(String, u32)>,
    sync_crt_enabled: Option<bool>,
    sync_barrel_distortion: Option<bool>,
    sync_glass_intensity: Option<u8>,
    sync_signal_mode: Option<CrtSignalMode>,
    sync_region_pal: Option<bool>,
    sync_tv_cabinet_theme: Option<TvCabinetTheme>,
    sync_audio_volume: Option<u32>,
    rebuild_crt_tables: bool,
    reset_crt_defaults: bool,
    trigger_osd: Option<(OsdType, i32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InGameStateHotkey {
    LoadState,
    SaveState,
}

fn is_key_bound_to_keyboard_player(kb: &oxidenes::config::KeyboardBindings, target: Key) -> bool {
    [
        kb.up.as_str(),
        kb.down.as_str(),
        kb.left.as_str(),
        kb.right.as_str(),
        kb.a.as_str(),
        kb.b.as_str(),
        kb.start.as_str(),
        kb.select.as_str(),
        kb.turbo_a.as_str(),
        kb.turbo_b.as_str(),
    ]
    .iter()
    .any(|name| minifb_key_from_binding_name(name) == Some(target))
}

fn is_key_bound_to_any_joypad(bindings: &InputBindings, target: Key) -> bool {
    is_key_bound_to_keyboard_player(&bindings.keyboard_p1, target)
        || is_key_bound_to_keyboard_player(&bindings.keyboard_p2, target)
}

#[allow(clippy::too_many_arguments)]
fn resolve_in_game_lr_state_action(
    pad_l_held: bool,
    pad_r_held: bool,
    prev_pad_l_held: bool,
    prev_pad_r_held: bool,
    key_l_pressed: bool,
    key_r_pressed: bool,
    mod_held: bool,
    shift_held: bool,
    alt_held: bool,
    text_entry_active: bool,
    bindings: &InputBindings,
) -> Option<InGameStateHotkey> {
    let pad_load = pad_l_held && !prev_pad_l_held;
    let pad_save = pad_r_held && !prev_pad_r_held;
    if pad_load && pad_save {
        return None;
    }
    if text_entry_active {
        return None;
    }
    let allow_kb = !mod_held && !shift_held && !alt_held;
    let kb_load = allow_kb && key_l_pressed && !is_key_bound_to_any_joypad(bindings, Key::L);
    let kb_save = allow_kb && key_r_pressed && !is_key_bound_to_any_joypad(bindings, Key::R);
    let want_load = pad_load || kb_load;
    let want_save = pad_save || kb_save;
    match (want_load, want_save) {
        (true, false) => Some(InGameStateHotkey::LoadState),
        (false, true) => Some(InGameStateHotkey::SaveState),
        _ => None,
    }
}

fn poll_connected_gamepad_lr(
    gilrs: &mut Option<Gilrs>,
    ctrl_p1: &oxidenes::config::ControllerBindings,
    drain_events: bool,
) -> (bool, bool) {
    if let Some(ref mut g) = gilrs {
        if drain_events {
            while g.next_event().is_some() {}
        }
        if let Some((_, gamepad)) = g.gamepads().find(|(_, gp)| gp.is_connected()) {
            return oxidenes::input_mapping::unbound_controller_lr_triggers(ctrl_p1, |btn| {
                gamepad.is_pressed(btn)
            });
        }
    }
    (false, false)
}

struct GameUiState {
    paused: bool,
    pause_selected: usize,
    pause_cursor_timer: u32,
    pause_cursor_visible: bool,
    submenu: PauseSubMenu,
    pause_vkb: VirtualKeyboardState,
    confirm_reset: bool,
    show_help: bool,
    quit_hold_frames: u32,
    start_select_tap_frames: u32,
    prev_pad_l_held: bool,
    prev_pad_r_held: bool,
    prev_pad_pause_combo: bool,
    game_left_column_blanked: bool,
    current_save_slot: u8,
    last_saved_slot: Option<u8>,
    thumbnail_cache: [Option<Vec<u8>>; 5],
    p2_keyboard_active: bool,
}

impl GameUiState {
    fn new() -> Self {
        Self {
            paused: false,
            pause_selected: 0,
            pause_cursor_timer: 0,
            pause_cursor_visible: true,
            submenu: PauseSubMenu::None,
            pause_vkb: VirtualKeyboardState::default(),
            confirm_reset: false,
            show_help: false,
            quit_hold_frames: 0,
            start_select_tap_frames: 0,
            prev_pad_l_held: false,
            prev_pad_r_held: false,
            prev_pad_pause_combo: false,
            game_left_column_blanked: false,
            current_save_slot: 1,
            last_saved_slot: None,
            thumbnail_cache: [None, None, None, None, None],
            p2_keyboard_active: false,
        }
    }

    fn reset_for_eject(&mut self) {
        self.paused = false;
        self.pause_selected = 0;
        self.pause_cursor_timer = 0;
        self.pause_cursor_visible = true;
        self.submenu = PauseSubMenu::None;
        self.pause_vkb.close();
        self.confirm_reset = false;
        self.show_help = false;
        self.quit_hold_frames = 0;
        self.start_select_tap_frames = 0;
        self.prev_pad_l_held = false;
        self.prev_pad_r_held = false;
        self.prev_pad_pause_combo = false;
        self.game_left_column_blanked = false;
        self.last_saved_slot = None;
        self.thumbnail_cache = [None, None, None, None, None];
        self.p2_keyboard_active = false;
    }

    fn sync_slots_for_loaded_rom(
        &mut self,
        saves_dir: &Path,
        current_rom_path: &str,
        config: &EmulatorConfig,
        resumed_slot: Option<u8>,
    ) {
        self.last_saved_slot =
            resumed_slot.or_else(|| find_latest_saved_slot(saves_dir, current_rom_path, config));
        self.current_save_slot = self.last_saved_slot.unwrap_or(1).clamp(1, 5);
        self.reload_thumbnails(config, saves_dir, current_rom_path);
    }

    fn reload_thumbnails(&mut self, config: &EmulatorConfig, saves_dir: &Path, rom_path: &str) {
        for slot in 1..=5u8 {
            let thumb = if !rom_path.is_empty() {
                load_rom_slot_thumbnail(saves_dir, rom_path, slot)
            } else {
                load_thumbnail(config, slot)
            };
            self.thumbnail_cache[(slot - 1) as usize] = thumb;
        }
    }

    fn open_pause(&mut self, config: &EmulatorConfig, saves_dir: &Path, rom_path: &str) {
        self.paused = true;
        self.confirm_reset = false;
        self.show_help = false;
        self.pause_selected = 0;
        self.pause_cursor_timer = 0;
        self.pause_cursor_visible = true;
        self.submenu = PauseSubMenu::None;
        self.pause_vkb.close();
        if self.last_saved_slot.is_none() {
            self.last_saved_slot = find_latest_saved_slot(saves_dir, rom_path, config);
        }
        self.reload_thumbnails(config, saves_dir, rom_path);
    }

    fn cycle_save_slot(&mut self, delta: i8) {
        self.current_save_slot = if delta < 0 {
            if self.current_save_slot <= 1 {
                5
            } else {
                self.current_save_slot - 1
            }
        } else if self.current_save_slot >= 5 {
            1
        } else {
            self.current_save_slot + 1
        };
    }

    fn is_rebinding_input(&self) -> bool {
        matches!(
            &self.submenu,
            PauseSubMenu::Settings(PauseSettingsScreen::Input(s)) if s.waiting_for_input
        )
    }

    fn input_context(&self) -> MenuInputContext {
        match &self.submenu {
            PauseSubMenu::Cheats {
                input_mode: true, ..
            } => MenuInputContext::TextEntry,
            PauseSubMenu::Netplay {
                editing_port: true, ..
            }
            | PauseSubMenu::Netplay {
                editing_ip: true, ..
            } => MenuInputContext::TextEntry,
            _ => MenuInputContext::Standard,
        }
    }
}

fn execute_quick_save(
    ui: &mut GameUiState,
    bus: &Bus,
    cpu: &Cpu,
    saves_dir: &Path,
    current_rom_path: &str,
    config: &EmulatorConfig,
) -> Result<u8, ()> {
    let slot = ui.current_save_slot.clamp(1, 5);
    if save_state_for_rom(bus, cpu, saves_dir, current_rom_path, config, slot) {
        ui.last_saved_slot = Some(slot);
        let idx = (slot as usize).saturating_sub(1).min(4);
        ui.thumbnail_cache[idx] = if !current_rom_path.is_empty() {
            load_rom_slot_thumbnail(saves_dir, current_rom_path, slot)
        } else {
            load_thumbnail(config, slot)
        };
        Ok(slot)
    } else {
        Err(())
    }
}

fn execute_load_selected_slot(
    ui: &mut GameUiState,
    bus: &mut Bus,
    cpu: &mut Cpu,
    saves_dir: &Path,
    current_rom_path: &str,
    config: &EmulatorConfig,
) -> Result<u8, ()> {
    let slot = ui.current_save_slot.clamp(1, 5);
    if load_state_for_rom(bus, cpu, saves_dir, current_rom_path, config, slot) {
        ui.current_save_slot = slot;
        ui.last_saved_slot = Some(slot);
        Ok(slot)
    } else {
        Err(())
    }
}

fn execute_quick_load_last(
    ui: &mut GameUiState,
    bus: &mut Bus,
    cpu: &mut Cpu,
    saves_dir: &Path,
    current_rom_path: &str,
    config: &EmulatorConfig,
) -> Result<u8, ()> {
    let target_slot = ui
        .last_saved_slot
        .or_else(|| find_latest_saved_slot(saves_dir, current_rom_path, config))
        .unwrap_or_else(|| ui.current_save_slot.clamp(1, 5));
    if load_state_for_rom(bus, cpu, saves_dir, current_rom_path, config, target_slot) {
        ui.current_save_slot = target_slot;
        ui.last_saved_slot = Some(target_slot);
        Ok(target_slot)
    } else {
        Err(())
    }
}

fn execute_quick_load_preferred(
    ui: &mut GameUiState,
    bus: &mut Bus,
    cpu: &mut Cpu,
    saves_dir: &Path,
    current_rom_path: &str,
    config: &EmulatorConfig,
) -> Result<u8, ()> {
    execute_load_selected_slot(ui, bus, cpu, saves_dir, current_rom_path, config)
        .or_else(|_| execute_quick_load_last(ui, bus, cpu, saves_dir, current_rom_path, config))
}

struct CrtTableRefs<'a> {
    vignette_table: &'a mut Vec<u16>,
    sv_table: &'a mut Vec<u8>,
    distortion_table: &'a mut Vec<(u32, u32)>,
    packed_distortion_table: &'a mut PackedDistortionTable,
    packed_distortion_left8_table: &'a mut PackedDistortionTable,
    mask_table: &'a mut Vec<(u16, u16, u16)>,
    mask_tile: &'a mut Vec<(u16, u16, u16)>,
    ca_table: &'a mut CaTable,
    ghost_alpha_table: &'a mut Vec<u8>,
}

const BEZEL_GLOW_ZONES: usize = 32;
const UNIVERSAL_BEZEL_RASTER_RGB: [u16; 3] = [76, 86, 104];

struct BezelGlowCell {
    dst_idx: u32,
    mirror_src_idx: u32,
    zone0: u8,
    zone1: u8,
    lerp: u8,
    base_weight: u8,
    refl_weight: u8,
}

struct BezelZoneSample {
    src_idx: u32,
    zone: u8,
    weight: u8,
}

struct BezelGlowTable {
    cells: Vec<BezelGlowCell>,
    zone_samples: Vec<BezelZoneSample>,
}

fn bezel_zone_and_lerp(win_x: f32, win_y: f32) -> (u8, u8, u8) {
    let cx = SCREEN_X as f32 + SCREEN_W as f32 * 0.5;
    let cy = SCREEN_Y as f32 + SCREEN_H as f32 * 0.5;
    let nx = (win_x - cx) / (SCREEN_W as f32 * 0.5);
    let ny = (win_y - cy) / (SCREEN_H as f32 * 0.5);
    let mut angle = ny.atan2(nx);
    if angle < 0.0 {
        angle += std::f32::consts::TAU;
    }
    let scaled = angle * (BEZEL_GLOW_ZONES as f32 / std::f32::consts::TAU);
    let z0 = (scaled.floor() as usize) % BEZEL_GLOW_ZONES;
    let z1 = (z0 + 1) % BEZEL_GLOW_ZONES;
    let lerp = ((scaled - scaled.floor()) * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    (z0 as u8, z1 as u8, lerp)
}

fn build_bezel_glow_table() -> BezelGlowTable {
    let y_start = SCREEN_Y.saturating_sub(38);
    let y_end = (SCREEN_Y + SCREEN_H + 38).min(WINDOW_HEIGHT);
    let x_start = SCREEN_X.saturating_sub(38);
    let x_end = (SCREEN_X + SCREEN_W + 38).min(WINDOW_WIDTH);
    let mut cells = Vec::new();

    for y in y_start..y_end {
        let win_y = y as f32 + 0.5;
        for x in x_start..x_end {
            let win_x = x as f32 + 0.5;
            let (tube_d, gx, gy) = crt_tube_sdf_and_grad(win_x, win_y);
            if !(1.0..36.0).contains(&tube_d) {
                continue;
            }

            // Universal CRT phosphor aura: subdued on matte rubber gasket, soft peak on funnel.
            let base_profile = if tube_d < 4.5 {
                let gt = (tube_d - 1.0) / 3.5;
                0.08 + 0.14 * gt
            } else if tube_d < 12.0 {
                let ramp = (tube_d - 4.5) / 7.5;
                0.22 + 0.34 * ramp
            } else {
                let falloff = (1.0 - (tube_d - 12.0) / 24.0).clamp(0.0, 1.0);
                0.56 * falloff * falloff
            };

            // Grazing-angle satin Fresnel reflection bathing full 3D inner bezel funnel (4.5..36px).
            let refl_profile = if tube_d < 4.5 {
                let gt = (tube_d - 1.0) / 3.5;
                0.18 + 0.30 * gt
            } else if tube_d < 19.0 {
                let mid = (tube_d - 4.5) / 14.5;
                0.86 + 0.14 * (1.0 - (mid - 0.38).abs().min(1.0))
            } else {
                let falloff = (1.0 - (tube_d - 19.0) / 17.0).clamp(0.0, 1.0);
                0.92 * falloff * falloff
            };

            let rx = (win_x - gx * (tube_d * 1.15 + 2.0) - SCREEN_X as f32)
                .round()
                .clamp(2.0, (SCREEN_W - 3) as f32) as usize;
            let ry = (win_y - gy * (tube_d * 1.15 + 2.0) - SCREEN_Y as f32)
                .round()
                .clamp(2.0, (SCREEN_H - 3) as f32) as usize;
            let (zone0, zone1, lerp) = bezel_zone_and_lerp(win_x, win_y);

            cells.push(BezelGlowCell {
                dst_idx: (y * WINDOW_WIDTH + x) as u32,
                mirror_src_idx: (ry * SCREEN_W + rx) as u32,
                zone0,
                zone1,
                lerp,
                base_weight: (base_profile * 255.0).round().clamp(1.0, 255.0) as u8,
                refl_weight: (refl_profile * 255.0).round().clamp(1.0, 255.0) as u8,
            });
        }
    }

    // Precompute near-edge CRT samples (-96.0 <= tube_d <= -2.0) weighted toward tube edge
    // so both full-bleed skies/ground and centered wireframes (OXIDE 3D) gently color the funnel.
    let mut zone_samples = Vec::new();
    for sy in (0..SCREEN_H).step_by(3) {
        let win_y = (SCREEN_Y + sy) as f32 + 0.5;
        for sx in (0..SCREEN_W).step_by(3) {
            let win_x = (SCREEN_X + sx) as f32 + 0.5;
            let tube_d = crt_tube_sdf_px(win_x, win_y);
            if !(-96.0..=-2.0).contains(&tube_d) {
                continue;
            }
            let (zone, _, _) = bezel_zone_and_lerp(win_x, win_y);
            let weight = if tube_d >= -24.0 {
                3u8
            } else if tube_d >= -54.0 {
                2u8
            } else {
                1u8
            };
            zone_samples.push(BezelZoneSample {
                src_idx: (sy * SCREEN_W + sx) as u32,
                zone,
                weight,
            });
        }
    }

    BezelGlowTable {
        cells,
        zone_samples,
    }
}

fn rebuild_tv_frame_bg(
    tv_frame_bg: &mut Vec<u32>,
    composite_buffer: &mut Vec<u32>,
    bezel_glow_state: &mut [[u16; 3]; BEZEL_GLOW_ZONES],
    theme: TvCabinetTheme,
) {
    build_tv_frame_for_theme(tv_frame_bg, theme);
    composite_buffer.resize(tv_frame_bg.len(), 0);
    composite_buffer.copy_from_slice(tv_frame_bg);
    *bezel_glow_state = [[0u16; 3]; BEZEL_GLOW_ZONES];
}

fn apply_bezel_ambient_glow(
    composite_buffer: &mut [u32],
    tv_frame_bg: &[u32],
    crt_buffer: &[u32],
    table: &BezelGlowTable,
    state: &mut [[u16; 3]; BEZEL_GLOW_ZONES],
    glow_intensity: u8,
) {
    if table.cells.is_empty()
        || crt_buffer.len() < SCREEN_W * SCREEN_H
        || tv_frame_bg.len() < WINDOW_WIDTH * WINDOW_HEIGHT
        || composite_buffer.len() < WINDOW_WIDTH * WINDOW_HEIGHT
    {
        return;
    }

    let had_prior = state.iter().any(|rgb| (rgb[0] | rgb[1] | rgb[2]) != 0);
    if glow_intensity == 0 {
        if had_prior {
            for cell in &table.cells {
                let idx = cell.dst_idx as usize;
                composite_buffer[idx] = tv_frame_bg[idx];
            }
            *state = [[0u16; 3]; BEZEL_GLOW_ZONES];
        }
        return;
    }

    // 1. Accumulate 32-zone RGB averages from near-edge CRT samples.
    let mut sums = [[0u32; 3]; BEZEL_GLOW_ZONES];
    let mut counts = [0u32; BEZEL_GLOW_ZONES];
    for sample in &table.zone_samples {
        let p = crt_buffer[sample.src_idx as usize];
        let w = sample.weight as u32;
        let z = sample.zone as usize;
        sums[z][0] += ((p >> 16) & 0xFF) * w;
        sums[z][1] += ((p >> 8) & 0xFF) * w;
        sums[z][2] += (p & 0xFF) * w;
        counts[z] += w;
    }

    let mut raw_zones = [[0u32; 3]; BEZEL_GLOW_ZONES];
    for z in 0..BEZEL_GLOW_ZONES {
        let count = counts[z];
        raw_zones[z][0] = sums[z][0].checked_div(count).unwrap_or(0);
        raw_zones[z][1] = sums[z][1].checked_div(count).unwrap_or(0);
        raw_zones[z][2] = sums[z][2].checked_div(count).unwrap_or(0);
    }

    // 2. Circular angular smoothing with [1, 3, 4, 3, 1] / 12 + soft-knee luminance compression.
    let mut smooth_zones = [[0u16; 3]; BEZEL_GLOW_ZONES];
    for z in 0..BEZEL_GLOW_ZONES {
        let zm2 = (z + BEZEL_GLOW_ZONES - 2) % BEZEL_GLOW_ZONES;
        let zm1 = (z + BEZEL_GLOW_ZONES - 1) % BEZEL_GLOW_ZONES;
        let zp1 = (z + 1) % BEZEL_GLOW_ZONES;
        let zp2 = (z + 2) % BEZEL_GLOW_ZONES;
        let mut r = (raw_zones[zm2][0]
            + raw_zones[zm1][0] * 3
            + raw_zones[z][0] * 4
            + raw_zones[zp1][0] * 3
            + raw_zones[zp2][0])
            / 12;
        let mut g = (raw_zones[zm2][1]
            + raw_zones[zm1][1] * 3
            + raw_zones[z][1] * 4
            + raw_zones[zp1][1] * 3
            + raw_zones[zp2][1])
            / 12;
        let mut b = (raw_zones[zm2][2]
            + raw_zones[zm1][2] * 3
            + raw_zones[z][2] * 4
            + raw_zones[zp1][2] * 3
            + raw_zones[zp2][2])
            / 12;

        // Soft-knee luminance compression preserves vivid sky-blue and warm-amber hues.
        let lum = (r * 77 + g * 150 + b * 29) >> 8;
        if lum > 152 {
            let compressed = 152 + (((lum - 152) * 108) >> 8);
            r = (r * compressed / lum).min(255);
            g = (g * compressed / lum).min(255);
            b = (b * compressed / lum).min(255);
        }
        smooth_zones[z] = [r as u16, g as u16, b as u16];
    }

    // 3. Temporal smoothing (instant snap on first lit frame after zero/theme reset).
    if !had_prior {
        *state = smooth_zones;
    } else {
        for z in 0..BEZEL_GLOW_ZONES {
            for c in 0..3 {
                state[z][c] =
                    ((state[z][c] as u32 * 3 + smooth_zones[z][c] as u32 + 2) >> 2) as u16;
            }
        }
    }

    // 4. Composite 65% zone + 35% local mirrored cross + universal raster aura with Fresnel boost.
    let eff_i = ((glow_intensity.min(100) as u32) * 255) / 100;
    let screen_w = SCREEN_W;
    for cell in &table.cells {
        let s0 = state[cell.zone0 as usize];
        let s1 = state[cell.zone1 as usize];
        let t = cell.lerp as u32;
        let inv_t = 255 - t;
        let zr = (s0[0] as u32 * inv_t + s1[0] as u32 * t) >> 8;
        let zg = (s0[1] as u32 * inv_t + s1[1] as u32 * t) >> 8;
        let zb = (s0[2] as u32 * inv_t + s1[2] as u32 * t) >> 8;

        // Safe 3-tap horizontal/vertical cross sample around mirror_src_idx (clamped to 2..dim-3).
        let m = cell.mirror_src_idx as usize;
        let pc = crt_buffer[m];
        let pl = crt_buffer[m - 2];
        let pr = crt_buffer[m + 2];
        let pu = crt_buffer[m - screen_w * 2];
        let pd = crt_buffer[m + screen_w * 2];
        let lr = (((pc >> 16) & 0xFF) * 2
            + ((pl >> 16) & 0xFF)
            + ((pr >> 16) & 0xFF)
            + ((pu >> 16) & 0xFF)
            + ((pd >> 16) & 0xFF))
            / 6;
        let lg = (((pc >> 8) & 0xFF) * 2
            + ((pl >> 8) & 0xFF)
            + ((pr >> 8) & 0xFF)
            + ((pu >> 8) & 0xFF)
            + ((pd >> 8) & 0xFF))
            / 6;
        let lb = ((pc & 0xFF) * 2 + (pl & 0xFF) + (pr & 0xFF) + (pu & 0xFF) + (pd & 0xFF)) / 6;

        let rr = (zr * 166 + lr * 90) >> 8;
        let rg = (zg * 166 + lg * 90) >> 8;
        let rb = (zb * 166 + lb * 90) >> 8;

        let idx = cell.dst_idx as usize;
        let base = tv_frame_bg[idx];
        let br = (base >> 16) & 0xFF;
        let bg = (base >> 8) & 0xFF;
        let bb = base & 0xFF;
        let base_luma = (br * 77 + bg * 150 + bb * 29) >> 8;
        // Satin grain sheen modulation lets micro-textured bezel walls catch vivid specular color.
        let grain_mod = (248 + ((base_luma * 128) >> 8)).min(368);

        let bw = (cell.base_weight as u32 * eff_i) >> 8;
        let rw = (cell.refl_weight as u32 * eff_i) >> 8;

        let base_r = (UNIVERSAL_BEZEL_RASTER_RGB[0] as u32 * bw) >> 11;
        let base_g = (UNIVERSAL_BEZEL_RASTER_RGB[1] as u32 * bw) >> 11;
        let base_b = (UNIVERSAL_BEZEL_RASTER_RGB[2] as u32 * bw) >> 11;

        let refl_r = (((rr * rw) >> 9) * grain_mod) >> 8;
        let refl_g = (((rg * rw) >> 9) * grain_mod) >> 8;
        let refl_b = (((rb * rw) >> 9) * grain_mod) >> 8;

        let ar = (base_r + refl_r).min(255);
        let ag = (base_g + refl_g).min(255);
        let ab = (base_b + refl_b).min(255);

        let nr = (br + ((ar * (255 - br)) >> 8)).min(255);
        let ng = (bg + ((ag * (255 - bg)) >> 8)).min(255);
        let nb = (bb + ((ab * (255 - bb)) >> 8)).min(255);

        composite_buffer[idx] = (nr << 16) | (ng << 8) | nb;
    }
}

const STANDBY_COLLAPSE_FRAMES: u8 = 16;
const STANDBY_WARMUP_FRAMES: u8 = 6;

#[inline]
fn standby_glass_intensity(glass_intensity: u8) -> u8 {
    ((glass_intensity as u32 * 136) / 100).min(100) as u8
}

#[inline]
fn add_rgb_sat(base: u32, dr: u32, dg: u32, db: u32) -> u32 {
    let r = (((base >> 16) & 0xFF) + dr).min(255);
    let g = (((base >> 8) & 0xFF) + dg).min(255);
    let b = ((base & 0xFF) + db).min(255);
    (r << 16) | (g << 8) | b
}

fn standby_phosphor_bed() -> &'static [u32] {
    static STANDBY_PHOSPHOR_BED: std::sync::OnceLock<Vec<u32>> = std::sync::OnceLock::new();
    STANDBY_PHOSPHOR_BED
        .get_or_init(|| {
            let mut bed = vec![0u32; SCREEN_W * SCREEN_H];
            let half_w = SCREEN_W as f64 * 0.5;
            let half_h = SCREEN_H as f64 * 0.5;
            for y in 0..SCREEN_H {
                let win_y = SCREEN_Y as f32 + y as f32 + 0.5;
                let ny = ((y as f64 + 0.5) / half_h) - 1.0;
                for x in 0..SCREEN_W {
                    let win_x = SCREEN_X as f32 + x as f32 + 0.5;
                    let d_px = crt_tube_sdf_px(win_x, win_y);
                    let inner_d = (-d_px).max(0.0) as f64;
                    let nx = ((x as f64 + 0.5) / half_w) - 1.0;
                    let r2 = (nx * nx + ny * ny).min(2.0);

                    // Rubber-gasket ambient occlusion darkens the tube perimeter cleanly.
                    let ao_t = ((inner_d - 0.5) / 17.5).clamp(0.0, 1.0);
                    let ao = 0.22 + 0.78 * (ao_t * ao_t * (3.0 - 2.0 * ao_t));

                    // Double-pass smoked leaded glass transmission onto aluminized phosphor.
                    let key_light = (1.0 - 0.14 * nx - 0.16 * ny).clamp(0.72, 1.24);
                    let dome_falloff = (1.0 - 0.14 * r2).clamp(0.70, 1.0);
                    let base_luma = 25.5 * key_light * dome_falloff * ao;

                    // Whisper-subtle vertical aperture-grille triad + anti-banding grain under glass.
                    let grille = match x % 3 {
                        0 => 0.42,
                        1 => 0.0,
                        _ => -0.42,
                    };
                    let mut hash = (x as u32)
                        .wrapping_mul(374_761_393)
                        .wrapping_add((y as u32).wrapping_mul(668_265_263));
                    hash = (hash ^ (hash >> 13)).wrapping_mul(1_274_126_177);
                    let h1 = ((hash >> 24) & 0x0F) as f64 / 15.0;
                    let h2 = ((hash >> 16) & 0x0F) as f64 / 15.0;
                    let grain = (h1 + h2 - 1.0) * 0.72;
                    let micro = (grille + grain) * ao;

                    let r = (base_luma * 0.96 + micro).round().clamp(3.0, 255.0) as u32;
                    let g = (base_luma * 1.00 + micro).round().clamp(3.0, 255.0) as u32;
                    let b = (base_luma * 1.15 + micro).round().clamp(4.0, 255.0) as u32;
                    bed[y * SCREEN_W + x] = (r << 16) | (g << 8) | b;
                }
            }
            bed
        })
        .as_slice()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TvStandbyState {
    active: bool,
    collapse_frame: u8,
    warmup_frame: u8,
}

impl Default for TvStandbyState {
    fn default() -> Self {
        Self {
            active: false,
            collapse_frame: 0,
            warmup_frame: STANDBY_WARMUP_FRAMES,
        }
    }
}

impl TvStandbyState {
    fn enter(&mut self) {
        self.active = true;
        self.collapse_frame = 0;
    }

    fn wake(&mut self) {
        self.active = false;
        self.collapse_frame = 0;
        self.warmup_frame = 0;
    }

    fn tick(&mut self) {
        if self.active && self.collapse_frame < STANDBY_COLLAPSE_FRAMES {
            self.collapse_frame += 1;
        } else if !self.active && self.warmup_frame < STANDBY_WARMUP_FRAMES {
            self.warmup_frame += 1;
        }
    }

    fn bezel_glow_intensity(&self, base_glow: u8, crt_enabled: bool) -> u8 {
        if !crt_enabled || !self.active {
            return if crt_enabled { base_glow } else { 0 };
        }
        if self.collapse_frame < 10 {
            ((base_glow as u32 * (10 - self.collapse_frame as u32)) / 14) as u8
        } else {
            0
        }
    }

    fn apply_warmup_ramp(&self, crt_buffer: &mut [u32]) {
        if self.active || self.warmup_frame >= STANDBY_WARMUP_FRAMES {
            return;
        }
        let scale = 136u32 + (120u32 * self.warmup_frame as u32) / STANDBY_WARMUP_FRAMES as u32;
        let bed = standby_phosphor_bed();
        let len = crt_buffer.len().min(bed.len());
        let inv = 256u32.saturating_sub(scale);
        for i in 0..len {
            let fg = crt_buffer[i];
            let bg = bed[i];
            let r = ((((fg >> 16) & 0xFF) * scale + ((bg >> 16) & 0xFF) * inv) >> 8).min(255);
            let g = ((((fg >> 8) & 0xFF) * scale + ((bg >> 8) & 0xFF) * inv) >> 8).min(255);
            let b = (((fg & 0xFF) * scale + (bg & 0xFF) * inv) >> 8).min(255);
            crt_buffer[i] = (r << 16) | (g << 8) | b;
        }
    }

    fn render_standby_crt(&self, crt_buffer: &mut [u32]) {
        if crt_buffer.len() < SCREEN_W * SCREEN_H {
            return;
        }
        let bed = standby_phosphor_bed();
        crt_buffer[..SCREEN_W * SCREEN_H].copy_from_slice(bed);

        let cx = SCREEN_W as f32 * 0.5;
        let cy = SCREEN_H as f32 * 0.5;

        if self.collapse_frame < 6 {
            // Stage 1: Vertical field collapse into glowing horizontal scan band.
            let p = self.collapse_frame as f32 / 6.0;
            let half_h = ((SCREEN_H as f32 * 0.40) * (1.0 - p * p * 0.92)).max(3.0);
            let y0 = (cy - half_h - 4.0).floor().max(0.0) as usize;
            let y1 = (cy + half_h + 4.0).ceil().min(SCREEN_H as f32) as usize;
            let inv_sigma_sq = 1.0 / (half_h * 0.44).max(2.0).powi(2);
            for y in y0..y1 {
                let dy = y as f32 - cy;
                let band = (-(dy * dy) * inv_sigma_sq * 0.5).exp();
                let core = (1.0 - dy.abs() / (half_h * 0.14).max(2.4)).clamp(0.0, 1.0);
                let halo = band * 0.46;
                let dr = (core * 210.0 + halo * 46.0).round() as u32;
                let dg = (core * 232.0 + halo * 102.0).round() as u32;
                let db = (core * 246.0 + halo * 150.0).round() as u32;
                let row = y * SCREEN_W;
                for x in 0..SCREEN_W {
                    crt_buffer[row + x] = add_rgb_sat(crt_buffer[row + x], dr, dg, db);
                }
            }
        } else if self.collapse_frame < 11 {
            // Stage 2: Horizontal flyback collapse toward center with tapered beam tips.
            let p = (self.collapse_frame - 6) as f32 / 5.0;
            let half_w = ((SCREEN_W as f32 * 0.50) * (1.0 - p)).max(8.0);
            let half_h = 3.2 + (1.0 - p) * 2.2;
            let y0 = (cy - half_h - 6.0).floor().max(0.0) as usize;
            let y1 = (cy + half_h + 6.0).ceil().min(SCREEN_H as f32) as usize;
            let x0 = (cx - half_w - 8.0).floor().max(0.0) as usize;
            let x1 = (cx + half_w + 8.0).ceil().min(SCREEN_W as f32) as usize;
            for y in y0..y1 {
                let dy = (y as f32 - cy).abs();
                let v_core = (-(dy * dy) / (1.8 * 1.8)).exp();
                let v_halo = (-(dy * dy) / (half_h * half_h)).exp();
                let row = y * SCREEN_W;
                for x in x0..x1 {
                    let dx = (x as f32 - cx).abs();
                    let h_taper = (1.0 - (dx / half_w).powf(2.4)).clamp(0.0, 1.0);
                    let center_hot = (-(dx * dx) / ((half_w * 0.35).max(8.0)).powi(2)).exp();
                    let energy = h_taper * (0.65 + 0.55 * center_hot);
                    let dr = ((v_core * 245.0 + v_halo * 56.0) * energy).round() as u32;
                    let dg = ((v_core * 248.0 + v_halo * 138.0) * energy).round() as u32;
                    let db = ((v_core * 255.0 + v_halo * 188.0) * energy).round() as u32;
                    crt_buffer[row + x] = add_rgb_sat(crt_buffer[row + x], dr, dg, db);
                }
            }
        } else if self.collapse_frame < STANDBY_COLLAPSE_FRAMES {
            // Stage 3: Lingering warm-cyan P22 phosphor center spot decay.
            let p = (self.collapse_frame - 11) as f32 / (STANDBY_COLLAPSE_FRAMES - 11) as f32;
            let radius = (10.0 - p * 8.0).max(2.0);
            let fade = (1.0 - p).powf(1.85);
            let pad = (radius * 2.4).ceil() as usize;
            let y0 = (cy as usize).saturating_sub(pad);
            let y1 = (cy as usize + pad + 1).min(SCREEN_H);
            let x0 = (cx as usize).saturating_sub(pad);
            let x1 = (cx as usize + pad + 1).min(SCREEN_W);
            let core_inv = 1.0 / (radius * 0.55).powi(2);
            let halo_inv = 1.0 / (radius * 1.45).powi(2);
            for y in y0..y1 {
                let dy = y as f32 - cy;
                let row = y * SCREEN_W;
                for x in x0..x1 {
                    let dx = x as f32 - cx;
                    let d2 = dx * dx + dy * dy;
                    let core = (-d2 * core_inv).exp() * fade;
                    let halo = (-d2 * halo_inv).exp() * fade * 0.55;
                    let dr = (core * 215.0 + halo * 52.0).round() as u32;
                    let dg = (core * 238.0 + halo * 124.0).round() as u32;
                    let db = (core * 246.0 + halo * 140.0).round() as u32;
                    crt_buffer[row + x] = add_rgb_sat(crt_buffer[row + x], dr, dg, db);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_standby_to_composite(
    standby: &mut TvStandbyState,
    crt_buffer: &mut [u32],
    composite_buffer: &mut [u32],
    tv_frame_bg: &[u32],
    composite_table: &ScreenCompositeTable,
    bezel_glow_table: &BezelGlowTable,
    bezel_glow_state: &mut [[u16; 3]; BEZEL_GLOW_ZONES],
    theme: TvCabinetTheme,
    crt_enabled: bool,
    glass_intensity: u8,
    glow_intensity: u8,
) {
    standby.render_standby_crt(crt_buffer);
    let effective_glass = standby_glass_intensity(glass_intensity);
    composite_screen_with_glass(
        composite_buffer,
        tv_frame_bg,
        crt_buffer,
        composite_table,
        WINDOW_WIDTH,
        effective_glass,
        crt_enabled && effective_glass > 0,
    );
    apply_bezel_ambient_glow(
        composite_buffer,
        tv_frame_bg,
        crt_buffer,
        bezel_glow_table,
        bezel_glow_state,
        standby.bezel_glow_intensity(glow_intensity, crt_enabled),
    );
    draw_standby_led(composite_buffer, tv_frame_bg, theme);
    standby.tick();
}

struct CabinetCompositor {
    crt_buffer: Vec<u32>,
    padded_crt_input: Vec<u32>,
    analog_padded_512: Vec<u32>,
    ca_temp: Vec<u32>,
    crt_glow_scratch: CrtGlowScratch,
    frame_phase: u32,
    tv_frame_bg: Vec<u32>,
    composite_buffer: Vec<u32>,
    bezel_glow_table: BezelGlowTable,
    bezel_glow_state: [[u16; 3]; BEZEL_GLOW_ZONES],
    tv_theme: TvCabinetTheme,
    standby_led_dirty: bool,
    vignette_table: Vec<u16>,
    sv_table: Vec<u8>,
    distortion_table: Vec<(u32, u32)>,
    packed_distortion_table: PackedDistortionTable,
    packed_distortion_left8_table: PackedDistortionTable,
    flat_packed_distortion_table: PackedDistortionTable,
    flat_packed_distortion_left8_table: PackedDistortionTable,
    #[cfg_attr(not(test), allow(dead_code))]
    screen_curve_table: Vec<u32>,
    composite_table: ScreenCompositeTable,
    mask_table: Vec<(u16, u16, u16)>,
    mask_tile: Vec<(u16, u16, u16)>,
    ca_table: CaTable,
    ghost_alpha_table: Vec<u8>,
    osd_type: OsdType,
    osd_value: i32,
    osd_timer: u32,
    overlay_message: Option<String>,
    overlay_timer: u32,
}

fn draw_overlay_message_toast(composite_buffer: &mut [u32], msg: &str) {
    let text_w = crt_hud_text_width(msg);
    let ox = SCREEN_X + SCREEN_W.saturating_sub(text_w) / 2;
    let oy = SCREEN_Y + 26;
    for y in oy.saturating_sub(4)..=(oy + CRT_HUD_LINE_H + 3) {
        for x in ox.saturating_sub(8)..=(ox + text_w + 8) {
            if y < WINDOW_HEIGHT && x < WINDOW_WIDTH && hud_box_in_crt(x, y) {
                let idx = y * WINDOW_WIDTH + x;
                if idx < composite_buffer.len() {
                    composite_buffer[idx] = 0x222222;
                }
            }
        }
    }
    draw_crt_hud_text(composite_buffer, msg, ox, oy, 0x44FF44, 255);
}

impl CabinetCompositor {
    fn new(config: &EmulatorConfig) -> Self {
        let mut tv_frame_bg = Vec::new();
        build_tv_frame_for_theme(&mut tv_frame_bg, config.tv_cabinet_theme);
        let composite_buffer = tv_frame_bg.clone();
        let bezel_glow_table = build_bezel_glow_table();
        let vignette_table =
            build_vignette_table_with_strength(config.crt_config.vignette_strength);
        let sv_table = build_sv_table(&vignette_table, config.crt_config.scanline_intensity);
        let distortion_table =
            build_distortion_table_with_curvature(config.crt_config.curvature_strength);
        let packed_distortion_table =
            PackedDistortionTable::from_distortion_table(&distortion_table);
        let distortion_left8_table =
            build_left_crop8_distortion_table_with_curvature(config.crt_config.curvature_strength);
        let packed_distortion_left8_table =
            PackedDistortionTable::from_distortion_table(&distortion_left8_table);
        let flat_distortion_table = build_flat_distortion_table();
        let flat_packed_distortion_table =
            PackedDistortionTable::from_distortion_table(&flat_distortion_table);
        let flat_distortion_left8_table = build_flat_left_crop8_distortion_table();
        let flat_packed_distortion_left8_table =
            PackedDistortionTable::from_distortion_table(&flat_distortion_left8_table);
        let screen_curve_table = build_screen_curve_table();
        let glare_table = build_glare_table();
        let glass_thickness_table = build_glass_thickness_table();
        let composite_table =
            build_screen_composite_table(&screen_curve_table, &glass_thickness_table, &glare_table);
        let mask_table = build_mask_table(
            &config.crt_config.mask_mode,
            config.crt_config.mask_intensity,
        );
        let mask_tile = build_mask_tile(
            &config.crt_config.mask_mode,
            config.crt_config.mask_intensity,
        );
        let ca_table = build_ca_table_for_signal(
            SCREEN_W,
            SCREEN_H,
            config.glass_intensity,
            config.crt_config.signal_mode,
        );
        let ghost_alpha_table = build_ghost_alpha_table(config.glass_intensity);

        Self {
            crt_buffer: vec![0; SCREEN_W * SCREEN_H],
            padded_crt_input: vec![0; 256 * 241 + 1],
            analog_padded_512: vec![0; ANALOG_PADDED_LEN],
            ca_temp: vec![0; SCREEN_W * SCREEN_H],
            crt_glow_scratch: CrtGlowScratch::new(),
            frame_phase: 0,
            tv_frame_bg,
            composite_buffer,
            bezel_glow_table,
            bezel_glow_state: [[0u16; 3]; BEZEL_GLOW_ZONES],
            tv_theme: config.tv_cabinet_theme,
            standby_led_dirty: false,
            vignette_table,
            sv_table,
            distortion_table,
            packed_distortion_table,
            packed_distortion_left8_table,
            flat_packed_distortion_table,
            flat_packed_distortion_left8_table,
            screen_curve_table,
            composite_table,
            mask_table,
            mask_tile,
            ca_table,
            ghost_alpha_table,
            osd_type: OsdType::None,
            osd_value: 0,
            osd_timer: 0,
            overlay_message: None,
            overlay_timer: 0,
        }
    }

    fn refresh_tv_cabinet(&mut self, theme: TvCabinetTheme) {
        self.tv_theme = theme;
        rebuild_tv_frame_bg(
            &mut self.tv_frame_bg,
            &mut self.composite_buffer,
            &mut self.bezel_glow_state,
            theme,
        );
        self.standby_led_dirty = false;
    }

    #[allow(dead_code)]
    fn refresh_glass(&mut self, glass_intensity: u8, signal_mode: CrtSignalMode) {
        self.ca_table = build_ca_table_for_signal(SCREEN_W, SCREEN_H, glass_intensity, signal_mode);
        self.ghost_alpha_table = build_ghost_alpha_table(glass_intensity);
    }

    #[allow(dead_code)]
    fn refresh_mask(&mut self, crt_cfg: &CrtConfig) {
        self.mask_table = build_mask_table(&crt_cfg.mask_mode, crt_cfg.mask_intensity);
        self.mask_tile = build_mask_tile(&crt_cfg.mask_mode, crt_cfg.mask_intensity);
    }

    #[allow(dead_code)]
    fn refresh_crt_tables(&mut self, crt_cfg: &CrtConfig) {
        self.vignette_table = build_vignette_table_with_strength(crt_cfg.vignette_strength);
        self.distortion_table = build_distortion_table_with_curvature(crt_cfg.curvature_strength);
        self.packed_distortion_table =
            PackedDistortionTable::from_distortion_table(&self.distortion_table);
        let left8 = build_left_crop8_distortion_table_with_curvature(crt_cfg.curvature_strength);
        self.packed_distortion_left8_table = PackedDistortionTable::from_distortion_table(&left8);
        self.sv_table = build_sv_table(&self.vignette_table, crt_cfg.scanline_intensity);
    }

    fn as_table_refs(&mut self) -> CrtTableRefs<'_> {
        CrtTableRefs {
            vignette_table: &mut self.vignette_table,
            sv_table: &mut self.sv_table,
            distortion_table: &mut self.distortion_table,
            packed_distortion_table: &mut self.packed_distortion_table,
            packed_distortion_left8_table: &mut self.packed_distortion_left8_table,
            mask_table: &mut self.mask_table,
            mask_tile: &mut self.mask_tile,
            ca_table: &mut self.ca_table,
            ghost_alpha_table: &mut self.ghost_alpha_table,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_crt(
        &mut self,
        source_256x240: &[u32],
        config: &EmulatorConfig,
        crt_enabled: bool,
        barrel_distortion: bool,
        glass_intensity: u8,
        is_menu: bool,
        crop_left_8: bool,
    ) {
        let crop_active = !is_menu && crop_left_8;
        let pdt = match (barrel_distortion, crop_active) {
            (true, true) => &self.packed_distortion_left8_table,
            (true, false) => &self.packed_distortion_table,
            (false, true) => &self.flat_packed_distortion_left8_table,
            (false, false) => &self.flat_packed_distortion_table,
        };
        execute_crt_display_pipeline(
            source_256x240,
            &mut self.padded_crt_input,
            &mut self.analog_padded_512,
            &mut self.crt_buffer,
            &mut self.ca_temp,
            &mut self.crt_glow_scratch,
            &self.vignette_table,
            pdt,
            &config.crt_config,
            &self.mask_tile,
            &self.ca_table,
            glass_intensity,
            crt_enabled,
            is_menu,
            crop_active,
            self.frame_phase,
            None,
        );
    }

    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    fn render_cabinet(
        &mut self,
        source_256x240: &[u32],
        config: &EmulatorConfig,
        crt_enabled: bool,
        barrel_distortion: bool,
        glass_intensity: u8,
        is_menu: bool,
        crop_left_8: bool,
    ) {
        self.render_cabinet_with_standby(
            source_256x240,
            config,
            crt_enabled,
            barrel_distortion,
            glass_intensity,
            is_menu,
            crop_left_8,
            None,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn render_cabinet_with_standby(
        &mut self,
        source_256x240: &[u32],
        config: &EmulatorConfig,
        crt_enabled: bool,
        barrel_distortion: bool,
        glass_intensity: u8,
        is_menu: bool,
        crop_left_8: bool,
        standby: Option<&TvStandbyState>,
    ) {
        if self.tv_theme != config.tv_cabinet_theme {
            self.refresh_tv_cabinet(config.tv_cabinet_theme);
        }
        if self.standby_led_dirty {
            restore_tv_panel_led(&mut self.composite_buffer, &self.tv_frame_bg, self.tv_theme);
            self.standby_led_dirty = false;
        }
        self.render_crt(
            source_256x240,
            config,
            crt_enabled,
            barrel_distortion,
            glass_intensity,
            is_menu,
            crop_left_8,
        );
        if let Some(s) = standby {
            s.apply_warmup_ramp(&mut self.crt_buffer);
        }
        let effective_glass = if is_menu {
            glass_intensity.min(MENU_GLASS_INTENSITY_CAP)
        } else {
            glass_intensity
        };
        composite_screen_with_glass(
            &mut self.composite_buffer,
            &self.tv_frame_bg,
            &self.crt_buffer,
            &self.composite_table,
            WINDOW_WIDTH,
            effective_glass,
            crt_enabled && effective_glass > 0,
        );
        apply_bezel_ambient_glow(
            &mut self.composite_buffer,
            &self.tv_frame_bg,
            &self.crt_buffer,
            &self.bezel_glow_table,
            &mut self.bezel_glow_state,
            if crt_enabled {
                config.crt_config.glow_intensity
            } else {
                0
            },
        );
        if self.overlay_timer > 0 {
            self.overlay_timer -= 1;
            if let Some(ref msg) = self.overlay_message {
                draw_overlay_message_toast(&mut self.composite_buffer, msg);
            }
            if self.overlay_timer == 0 {
                self.overlay_message = None;
            }
        }
        if self.osd_timer > 0 {
            render_90s_tv_osd(
                &mut self.composite_buffer,
                self.osd_type,
                self.osd_value,
                &mut self.osd_timer,
            );
        }
    }

    fn render_cabinet_standby(
        &mut self,
        standby: &TvStandbyState,
        crt_enabled: bool,
        glass_intensity: u8,
        glow_intensity: u8,
    ) {
        standby.render_standby_crt(&mut self.crt_buffer);
        let effective_glass = standby_glass_intensity(glass_intensity);
        composite_screen_with_glass(
            &mut self.composite_buffer,
            &self.tv_frame_bg,
            &self.crt_buffer,
            &self.composite_table,
            WINDOW_WIDTH,
            effective_glass,
            crt_enabled && effective_glass > 0,
        );
        apply_bezel_ambient_glow(
            &mut self.composite_buffer,
            &self.tv_frame_bg,
            &self.crt_buffer,
            &self.bezel_glow_table,
            &mut self.bezel_glow_state,
            standby.bezel_glow_intensity(glow_intensity, crt_enabled),
        );
        draw_standby_led(&mut self.composite_buffer, &self.tv_frame_bg, self.tv_theme);
        self.standby_led_dirty = true;
    }
}

// =====================================================================
// 8x8 bitmap font
// =====================================================================

fn get_font_glyph(ch: char) -> [u8; 8] {
    font_glyph_8x8(ch)
}

#[allow(clippy::too_many_arguments)]
fn draw_90s_osd_meter_8x8(
    fb: &mut [u32],
    tile_x: usize,
    tile_y: usize,
    value: i32,
    min_val: i32,
    max_val: i32,
    ticks: usize,
    highlight: bool,
) {
    if fb.len() < 256 * 240 || ticks == 0 || max_val <= min_val {
        return;
    }
    let span = (max_val - min_val) as i64;
    let clamped = (value.clamp(min_val, max_val) - min_val) as i64;
    let filled = (((clamped * ticks as i64) + span / 2) / span) as usize;
    let is_bipolar = min_val < 0 && max_val > 0;
    let center_tick = ticks / 2;

    let base_x = tile_x * 8;
    let base_y = tile_y * 8;
    let bright_col = if highlight { MENU_GOLD } else { 0x28FF3C };
    let dim_col = 0x165E22u32;
    let blank_col = 0x030804u32;

    for i in 0..ticks {
        let sx = base_x + i * 6;
        let detent = is_bipolar && i == center_tick;
        let (fill_top, fill_bot, fill_col) = if i < filled {
            (
                if detent { 0 } else { 1 },
                if detent { 8 } else { 7 },
                bright_col,
            )
        } else {
            (
                if detent { 2 } else { 3 },
                if detent { 6 } else { 5 },
                dim_col,
            )
        };
        let box_x0 = sx.saturating_sub(1);
        let box_x1 = (sx + 4).min(256);
        let box_y0 = (base_y + fill_top).saturating_sub(1);
        let box_y1 = (base_y + fill_bot + 1).min(240);
        for y in box_y0..box_y1 {
            for x in box_x0..box_x1 {
                fb[y * 256 + x] = blank_col;
            }
        }
        let fy0 = (base_y + fill_top).min(240);
        let fy1 = (base_y + fill_bot).min(240);
        let fx1 = (sx + 3).min(256);
        for y in fy0..fy1 {
            for x in sx..fx1 {
                fb[y * 256 + x] = fill_col;
            }
        }
    }

    let val_tile_x = tile_x + (ticks * 6).div_ceil(8) + 1;
    let val_str = if is_bipolar {
        format!("{:+}", value)
    } else {
        format!("{:>3}%", value.clamp(0, 100))
    };
    draw_text_8x8(fb, &val_str, val_tile_x, tile_y, bright_col);
}

#[inline]
fn blend_osd_pixel(bg: u32, fg: u32, alpha: u32) -> u32 {
    if alpha >= 255 {
        return fg;
    }
    let inv = 255 - alpha;
    let r = ((((fg >> 16) & 0xFF) * alpha) + (((bg >> 16) & 0xFF) * inv)) >> 8;
    let g = ((((fg >> 8) & 0xFF) * alpha) + (((bg >> 8) & 0xFF) * inv)) >> 8;
    let b = (((fg & 0xFF) * alpha) + ((bg & 0xFF) * inv)) >> 8;
    (r << 16) | (g << 8) | b
}

fn fill_osd_rect_alpha(
    buf: &mut [u32],
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    color: u32,
    alpha: u32,
) {
    let x1 = (x0 + w).min(WINDOW_WIDTH);
    let y1 = (y0 + h).min(WINDOW_HEIGHT);
    for y in y0..y1 {
        let row_off = y * WINDOW_WIDTH;
        for x in x0..x1 {
            let idx = row_off + x;
            if idx < buf.len() {
                buf[idx] = blend_osd_pixel(buf[idx], color, alpha);
            }
        }
    }
}

fn draw_osd_90s_text(
    buf: &mut [u32],
    text: &str,
    start_x: usize,
    start_y: usize,
    scale: usize,
    fg_color: u32,
    alpha: u32,
) {
    const BLANK_COLOR: u32 = 0x020402;
    let outline = 2usize;

    // Pass 1: black 2px phosphor character-blanking cutout for crisp legibility on any video
    for (ci, ch) in text.chars().enumerate() {
        let glyph = get_font_glyph(ch);
        let gx0 = start_x + ci * 8 * scale;
        for (row, &bits) in glyph.iter().enumerate() {
            if bits == 0 {
                continue;
            }
            for col in 0..8usize {
                if bits & (0x80 >> col) != 0 {
                    let px = gx0 + col * scale;
                    let py = start_y + row * scale;
                    fill_osd_rect_alpha(
                        buf,
                        px.saturating_sub(outline),
                        py.saturating_sub(outline),
                        scale + outline * 2,
                        scale + outline * 2,
                        BLANK_COLOR,
                        alpha,
                    );
                }
            }
        }
    }

    // Pass 2: high-contrast 1990s phosphor foreground
    for (ci, ch) in text.chars().enumerate() {
        let glyph = get_font_glyph(ch);
        let gx0 = start_x + ci * 8 * scale;
        for (row, &bits) in glyph.iter().enumerate() {
            if bits == 0 {
                continue;
            }
            for col in 0..8usize {
                if bits & (0x80 >> col) != 0 {
                    let px = gx0 + col * scale;
                    let py = start_y + row * scale;
                    fill_osd_rect_alpha(buf, px, py, scale, scale, fg_color, alpha);
                }
            }
        }
    }
}

fn apply_osd_scanlines(buf: &mut [u32], x0: usize, y0: usize, x1: usize, y1: usize) {
    let rx0 = x0.min(WINDOW_WIDTH);
    let rx1 = x1.min(WINDOW_WIDTH);
    let ry0 = y0.min(WINDOW_HEIGHT);
    let ry1 = y1.min(WINDOW_HEIGHT);
    for y in ry0..ry1 {
        if y % 2 == 1 {
            let row_off = y * WINDOW_WIDTH;
            for x in rx0..rx1 {
                let idx = row_off + x;
                if idx < buf.len() {
                    let p = buf[idx];
                    let r = (((p >> 16) & 0xFF) * 162) >> 8;
                    let g = (((p >> 8) & 0xFF) * 162) >> 8;
                    let b = ((p & 0xFF) * 162) >> 8;
                    buf[idx] = (r << 16) | (g << 8) | b;
                }
            }
        }
    }
}

const CRT_HUD_SCALE: usize = 2;
const CRT_HUD_CHAR_ADVANCE: usize = 14;
const CRT_HUD_LINE_H: usize = 16;

fn crt_hud_text_width(text: &str) -> usize {
    if text.is_empty() {
        0
    } else {
        text.chars().count() * CRT_HUD_CHAR_ADVANCE + 2
    }
}

fn draw_crt_hud_text(
    buf: &mut [u32],
    text: &str,
    start_x: usize,
    start_y: usize,
    fg_color: u32,
    alpha: u32,
) {
    const BLANK_COLOR: u32 = 0x020402;
    let outline = 2usize;
    let scale = CRT_HUD_SCALE;
    let text_w = crt_hud_text_width(text);

    // Pass 1: 2px phosphor character-blanking cutout
    for (ci, ch) in text.chars().enumerate() {
        let glyph = get_font_glyph(ch);
        let gx0 = start_x + ci * CRT_HUD_CHAR_ADVANCE;
        for (row, &bits) in glyph.iter().enumerate() {
            if bits == 0 {
                continue;
            }
            for col in 0..8usize {
                if bits & (0x80 >> col) != 0 {
                    let px = gx0 + col * scale;
                    let py = start_y + row * scale;
                    fill_osd_rect_alpha(
                        buf,
                        px.saturating_sub(outline),
                        py.saturating_sub(outline),
                        scale + outline * 2,
                        scale + outline * 2,
                        BLANK_COLOR,
                        alpha,
                    );
                }
            }
        }
    }

    // Pass 2: crisp 1990s CRT phosphor foreground
    for (ci, ch) in text.chars().enumerate() {
        let glyph = get_font_glyph(ch);
        let gx0 = start_x + ci * CRT_HUD_CHAR_ADVANCE;
        for (row, &bits) in glyph.iter().enumerate() {
            if bits == 0 {
                continue;
            }
            for col in 0..8usize {
                if bits & (0x80 >> col) != 0 {
                    let px = gx0 + col * scale;
                    let py = start_y + row * scale;
                    fill_osd_rect_alpha(buf, px, py, scale, scale, fg_color, alpha);
                }
            }
        }
    }

    apply_osd_scanlines(
        buf,
        start_x.saturating_sub(outline),
        start_y.saturating_sub(outline),
        (start_x + text_w + outline).min(WINDOW_WIDTH),
        (start_y + CRT_HUD_LINE_H + outline).min(WINDOW_HEIGHT),
    );
}

fn render_90s_tv_osd(buf: &mut [u32], osd_type: OsdType, osd_value: i32, osd_timer: &mut u32) {
    if *osd_timer == 0 || osd_type == OsdType::None || buf.len() < WINDOW_WIDTH * WINDOW_HEIGHT {
        return;
    }
    *osd_timer -= 1;

    let alpha = if *osd_timer >= 24 {
        255u32
    } else {
        (*osd_timer * 255 / 24).max(16)
    };

    const OSD_GREEN: u32 = 0x28FF3C;
    const OSD_GREEN_CORE: u32 = 0x7CFF8A;
    const OSD_DIM_GREEN: u32 = 0x12641C;
    const OSD_MUTE_RED: u32 = 0xFF3820;
    const OSD_BLANK: u32 = 0x020402;

    if let OsdType::ChannelSlot { slot } = osd_type {
        let scale = 3usize;
        let line1 = "SAVE SLOT";
        let line2 = format!("SLOT {:02}", slot);
        let box_w = 9 * 8 * scale;
        let tx = SCREEN_X + SCREEN_W - 60 - box_w;
        let ty1 = SCREEN_Y + 42;
        let ty2 = SCREEN_Y + 74;
        draw_osd_90s_text(buf, line1, tx, ty1, scale, OSD_GREEN, alpha);
        draw_osd_90s_text(buf, &line2, tx, ty2, scale, OSD_GREEN, alpha);
        apply_osd_scanlines(
            buf,
            tx.saturating_sub(4),
            ty1.saturating_sub(4),
            tx + box_w + 4,
            ty2 + 8 * scale + 4,
        );
        return;
    }

    if osd_type == OsdType::ChannelWake {
        let scale = 3usize;
        let line1 = "CH 03";
        let line2 = "VIDEO 1";
        let box_w = 7 * 8 * scale;
        let tx = SCREEN_X + SCREEN_W - 60 - box_w;
        let ty1 = SCREEN_Y + 42;
        let ty2 = SCREEN_Y + 74;
        draw_osd_90s_text(buf, line1, tx, ty1, scale, OSD_GREEN, alpha);
        draw_osd_90s_text(buf, line2, tx, ty2, scale, OSD_GREEN, alpha);
        apply_osd_scanlines(
            buf,
            tx.saturating_sub(4),
            ty1.saturating_sub(4),
            tx + box_w + 4,
            ty2 + 8 * scale + 4,
        );
        return;
    }

    if let OsdType::FilterPreset(preset) = osd_type {
        let scale = 3usize;
        let (line1, line2) = preset.osd_lines();
        let box_w = line1.len().max(line2.len()) * 8 * scale;
        let tx = SCREEN_X + SCREEN_W - 60 - box_w;
        let ty1 = SCREEN_Y + 42;
        let ty2 = SCREEN_Y + 74;
        draw_osd_90s_text(buf, line1, tx, ty1, scale, OSD_GREEN, alpha);
        draw_osd_90s_text(buf, line2, tx, ty2, scale, OSD_GREEN, alpha);
        apply_osd_scanlines(
            buf,
            tx.saturating_sub(4),
            ty1.saturating_sub(4),
            tx + box_w + 4,
            ty2 + 8 * scale + 4,
        );
        return;
    }

    if osd_type == OsdType::ChannelBoot {
        let line1 = "CH 03";
        let line2 = "START+SEL:MENU";
        let scale1 = 3usize;
        let scale2 = 2usize;
        let tx1 = SCREEN_X + SCREEN_W - 56 - line1.len() * 8 * scale1;
        let tx2 = SCREEN_X + SCREEN_W - 56 - line2.len() * 8 * scale2;
        let ty1 = SCREEN_Y + 40;
        let ty2 = SCREEN_Y + 72;
        draw_osd_90s_text(buf, line1, tx1, ty1, scale1, OSD_GREEN, alpha);
        draw_osd_90s_text(buf, line2, tx2, ty2, scale2, OSD_GREEN, alpha);
        apply_osd_scanlines(
            buf,
            tx2.saturating_sub(4),
            ty1.saturating_sub(4),
            tx2 + line2.len() * 8 * scale2 + 4,
            ty2 + 8 * scale2 + 4,
        );
        return;
    }

    let (label, display_val, is_bipolar, is_muted) = match osd_type {
        OsdType::Volume { muted } => (
            if muted { "MUTE" } else { "VOLUME" },
            if muted { 0 } else { osd_value.clamp(0, 100) },
            false,
            muted,
        ),
        OsdType::Brightness => ("BRIGHT", (osd_value + 50).clamp(0, 100), true, false),
        OsdType::Contrast => ("CNTRST", (osd_value + 50).clamp(0, 100), true, false),
        OsdType::CrtGlow => ("GLOW", osd_value.clamp(0, 100), false, false),
        OsdType::Scanlines => ("SCANLN", osd_value.clamp(0, 100), false, false),
        OsdType::Phosphor => ("WARMTH", osd_value.clamp(0, 100), false, false),
        OsdType::Curvature => ("CURVE", osd_value.clamp(0, 100), false, false),
        OsdType::Glass => ("GLASS", osd_value.clamp(0, 100), false, false),
        OsdType::None
        | OsdType::ChannelSlot { .. }
        | OsdType::ChannelWake
        | OsdType::ChannelBoot
        | OsdType::FilterPreset(_) => return,
    };

    if matches!(osd_type, OsdType::Volume { .. }) {
        let badge = "VIDEO 1";
        let bx = SCREEN_X + SCREEN_W - 56 - badge.len() * 16;
        let by = SCREEN_Y + 40;
        draw_osd_90s_text(buf, badge, bx, by, 2, OSD_GREEN, alpha);
        apply_osd_scanlines(
            buf,
            bx.saturating_sub(4),
            by.saturating_sub(4),
            bx + badge.len() * 16 + 4,
            by + 20,
        );
    }

    let num_pipes: usize = 32;
    let pipe_w: usize = 8;
    let stride: usize = 18;
    let total_pipes_w = num_pipes * stride - (stride - pipe_w); // 566 px
    let bar_x = SCREEN_X + (SCREEN_W - total_pipes_w) / 2;
    let bar_y = SCREEN_Y + SCREEN_H - 86;
    let pipe_h: usize = 26;
    let label_y = bar_y - 34;

    let accent_color = if is_muted { OSD_MUTE_RED } else { OSD_GREEN };
    draw_osd_90s_text(buf, label, bar_x, label_y, 3, accent_color, alpha);

    let val_str = format!("{:02}", display_val);
    let val_x = bar_x + total_pipes_w - val_str.len() * 24;
    draw_osd_90s_text(buf, &val_str, val_x, label_y, 3, accent_color, alpha);

    // Classic flanking '-' and '+' markers
    draw_osd_90s_text(
        buf,
        "-",
        bar_x.saturating_sub(28),
        bar_y + 5,
        2,
        OSD_GREEN,
        alpha,
    );
    draw_osd_90s_text(
        buf,
        "+",
        bar_x + total_pipes_w + 12,
        bar_y + 5,
        2,
        OSD_GREEN,
        alpha,
    );

    let filled_count = if is_muted {
        0
    } else {
        (((display_val as usize) * num_pipes) + 50) / 100
    };

    for i in 0..num_pipes {
        let sx = bar_x + i * stride;
        let is_center = is_bipolar && i == num_pipes / 2;
        if i < filled_count {
            let py = if is_center {
                bar_y.saturating_sub(4)
            } else {
                bar_y
            };
            let ph = if is_center { pipe_h + 8 } else { pipe_h };
            fill_osd_rect_alpha(
                buf,
                sx.saturating_sub(2),
                py.saturating_sub(2),
                pipe_w + 4,
                ph + 4,
                OSD_BLANK,
                alpha,
            );
            fill_osd_rect_alpha(buf, sx, py, pipe_w, ph, OSD_GREEN, alpha);
            fill_osd_rect_alpha(
                buf,
                sx + 3,
                py + 2,
                2,
                ph.saturating_sub(4),
                OSD_GREEN_CORE,
                alpha,
            );
        } else {
            let tick_w = 6;
            let tick_h = if is_center { 16 } else { 6 };
            let tx = sx + 1;
            let ty = bar_y + (pipe_h - tick_h) / 2;
            fill_osd_rect_alpha(
                buf,
                tx.saturating_sub(2),
                ty.saturating_sub(2),
                tick_w + 4,
                tick_h + 4,
                OSD_BLANK,
                alpha,
            );
            fill_osd_rect_alpha(buf, tx, ty, tick_w, tick_h, OSD_DIM_GREEN, alpha);
        }
    }

    apply_osd_scanlines(
        buf,
        bar_x.saturating_sub(32),
        label_y.saturating_sub(4),
        bar_x + total_pipes_w + 32,
        bar_y + pipe_h + 8,
    );
}

// =====================================================================
// Menu rendering (256x240 framebuffer)
// =====================================================================

fn draw_char_8x8(fb: &mut [u32], ch: char, tile_x: usize, tile_y: usize, color: u32) {
    let glyph = get_font_glyph(ch);
    let px = tile_x * 8;
    let py = tile_y * 8;
    #[allow(clippy::needless_range_loop)]
    for row in 0..8 {
        let bits = glyph[row];
        let y = py + row;
        if y >= 240 {
            break;
        }
        for col in 0..8 {
            if bits & (0x80 >> col) != 0 {
                let x = px + col;
                if x < 256 {
                    fb[y * 256 + x] = color;
                }
            }
        }
    }
}

fn draw_text_8x8(fb: &mut [u32], text: &str, tile_x: usize, tile_y: usize, color: u32) {
    for (i, ch) in text.chars().enumerate() {
        draw_char_8x8(fb, ch, tile_x + i, tile_y, color);
    }
}

fn draw_text_centered_8x8(fb: &mut [u32], text: &str, tile_y: usize, color: u32) {
    let len = text.chars().count();
    let tile_x = if len < 32 { (32 - len) / 2 } else { 0 };
    draw_text_8x8(fb, text, tile_x, tile_y, color);
}

const MARQUEE_INITIAL_PAUSE_FRAMES: u32 = 45;
const MARQUEE_STEP_FRAMES: u32 = 8;
const MARQUEE_GAP: &str = "   ";

fn truncate_with_ellipsis_chars(text: &str, max_chars: usize) -> String {
    let len = text.chars().count();
    if len <= max_chars {
        return text.to_string();
    }
    if max_chars <= 3 {
        return ".".repeat(max_chars);
    }

    let prefix: String = text.chars().take(max_chars - 3).collect();
    format!("{}...", prefix)
}

fn marquee_text(text: &str, max_chars: usize, frame: u32) -> String {
    let chars: Vec<char> = text.chars().collect();
    if max_chars == 0 {
        return String::new();
    }
    if chars.len() <= max_chars {
        return text.to_string();
    }

    let gap: Vec<char> = MARQUEE_GAP.chars().collect();
    let cycle_len = chars.len() + gap.len();
    let offset = if frame < MARQUEE_INITIAL_PAUSE_FRAMES {
        0
    } else {
        ((frame - MARQUEE_INITIAL_PAUSE_FRAMES) / MARQUEE_STEP_FRAMES) as usize % cycle_len
    };

    chars
        .iter()
        .chain(gap.iter())
        .chain(chars.iter())
        .skip(offset)
        .take(max_chars)
        .copied()
        .collect()
}

fn draw_prefixed_name_8x8(
    fb: &mut [u32],
    prefix: &str,
    name: &str,
    tile: (usize, usize),
    name_max_chars: usize,
    color: u32,
    marquee_frame: Option<u32>,
) {
    let (tile_x, tile_y) = tile;
    draw_text_8x8(fb, prefix, tile_x, tile_y, color);
    let display_name = if let Some(frame) = marquee_frame {
        marquee_text(name, name_max_chars, frame)
    } else {
        truncate_with_ellipsis_chars(name, name_max_chars)
    };
    draw_text_8x8(
        fb,
        &display_name,
        tile_x + prefix.chars().count(),
        tile_y,
        color,
    );
}

struct HomeLayout {
    total_pages: usize,
    page: usize,
    fav_page: Vec<String>,
    recent_items: Vec<(usize, String)>,
    actions: Vec<HomeActionKind>,
}

fn compute_home_layout(
    cfg: &EmulatorConfig,
    favorites_page: usize,
    favorites_valid: &[bool],
) -> HomeLayout {
    let valid_favorites: Vec<String> = cfg
        .favorite_games
        .iter()
        .enumerate()
        .filter(|(i, _)| favorites_valid.get(*i).copied().unwrap_or(false))
        .map(|(_, p)| p.clone())
        .collect();
    let total_favs = valid_favorites.len();
    let per_page = 4usize;
    let total_pages = if total_favs == 0 {
        0
    } else {
        total_favs.div_ceil(per_page)
    };
    let page = favorites_page.min(total_pages.saturating_sub(1));
    let page_start = page * per_page;
    let page_end = (page_start + per_page).min(total_favs);
    let fav_page = valid_favorites[page_start..page_end].to_vec();

    // Fixed launcher block: 6 actions + optional separator line above (row budget: rows 4..=23 = 20 rows)
    let launcher_rows = HOME_LAUNCHER_ROW_COUNT;
    let fav_block_rows = if fav_page.is_empty() {
        0
    } else {
        1 + fav_page.len() + 1 // header + items + separator
    };
    let recent_candidates: Vec<(usize, String)> = cfg
        .recent_games
        .iter()
        .enumerate()
        .filter(|(_, p)| !cfg.favorite_games.contains(p))
        .map(|(idx, p)| (idx, p.clone()))
        .collect();
    let available_after_fav_and_launcher =
        20usize.saturating_sub(fav_block_rows + launcher_rows + 1);
    let max_recent = if recent_candidates.is_empty() || available_after_fav_and_launcher < 2 {
        0
    } else {
        (available_after_fav_and_launcher - 1).min(5)
    };
    let recent_items: Vec<(usize, String)> =
        recent_candidates.into_iter().take(max_recent).collect();

    let mut actions = Vec::with_capacity(fav_page.len() + recent_items.len() + launcher_rows);
    for idx in 0..fav_page.len() {
        actions.push(HomeActionKind::LoadFavorite(idx));
    }
    for idx in 0..recent_items.len() {
        actions.push(HomeActionKind::LoadRecent(idx));
    }
    actions.push(HomeActionKind::PlayTestGame);
    actions.push(HomeActionKind::PlayOxide3d);
    actions.push(HomeActionKind::OpenRomShelf);
    actions.push(HomeActionKind::ScanAndLinkRoms);
    actions.push(HomeActionKind::OpenNativeFileDialog);
    actions.push(HomeActionKind::OpenSettings);

    HomeLayout {
        total_pages,
        page,
        fav_page,
        recent_items,
        actions,
    }
}

fn selected_marquee_key(
    menu: &MenuState,
    cfg: &EmulatorConfig,
    favorites_valid: &[bool],
) -> String {
    match &menu.submenu {
        None => {
            let layout = compute_home_layout(cfg, menu.favorites_page, favorites_valid);
            match layout.actions.get(menu.selected).copied() {
                Some(HomeActionKind::LoadFavorite(i)) => format!("home:fav:{}", layout.fav_page[i]),
                Some(HomeActionKind::LoadRecent(i)) => {
                    format!("home:recent:{}", layout.recent_items[i].1)
                }
                _ => format!("home:item:{}:{}", layout.page, menu.selected),
            }
        }
        Some(SubMenu::RomShelf(shelf)) => {
            if let Some(h) = shelf.header_action {
                format!("shelf:header:{h}")
            } else if shelf.search_focused {
                "shelf:search".to_string()
            } else {
                shelf
                    .selected_entry()
                    .map(|entry| format!("shelf:{}", entry.path))
                    .unwrap_or_else(|| format!("shelf:empty:{}", shelf.query))
            }
        }
        Some(SubMenu::CartridgeInspector(state)) => {
            format!("inspector:{}:{}", state.info.path, state.selected_action)
        }
        Some(SubMenu::FileBrowser(browser)) => browser
            .entries
            .get(browser.selected)
            .map(|entry| format!("browser:{}", entry.full_path.display()))
            .unwrap_or_else(|| "browser:empty".to_string()),
        Some(SubMenu::FolderSetup { browser, .. }) => browser
            .entries
            .get(browser.selected)
            .map(|entry| format!("folder:{}", entry.full_path.display()))
            .unwrap_or_else(|| "folder:empty".to_string()),
        Some(SubMenu::RomImport { browser, mode }) => browser
            .entries
            .get(browser.selected)
            .map(|entry| format!("import:{}:{}", mode.as_str(), entry.full_path.display()))
            .unwrap_or_else(|| format!("import:{}:empty", mode.as_str())),
        Some(SubMenu::RomLibrary(state)) => format!("rom-library:{}", state.selected),
        Some(SubMenu::Settings { selected, .. }) => format!("settings:{}", selected),
        Some(SubMenu::InputSettings(state)) => format!("input:{}:{}", state.tab, state.selected),
        Some(SubMenu::CrtSettings { selected, .. }) => format!("crt:{}", selected),
    }
}

#[cfg(test)]
mod menu_text_tests {
    use super::*;

    #[test]
    fn marquee_keeps_short_text_static() {
        assert_eq!(marquee_text("CONTRA", 12, 0), "CONTRA");
        assert_eq!(marquee_text("CONTRA", 12, 240), "CONTRA");
    }

    #[test]
    fn marquee_pauses_then_scrolls_selected_long_text() {
        let title = "TEENAGE MUTANT NINJA TURTLES";
        assert_eq!(marquee_text(title, 14, 0), "TEENAGE MUTANT");
        assert_eq!(
            marquee_text(
                title,
                14,
                MARQUEE_INITIAL_PAUSE_FRAMES + MARQUEE_STEP_FRAMES
            ),
            "EENAGE MUTANT "
        );
    }

    #[test]
    fn truncation_is_char_count_based() {
        assert_eq!(truncate_with_ellipsis_chars("ABCDEFGHIJ", 7), "ABCD...");
        assert_eq!(truncate_with_ellipsis_chars("ABCDE", 7), "ABCDE");
    }

    #[test]
    fn rom_library_actions_map_copy_symlink_folder_and_back() {
        assert_eq!(
            rom_library_action(0),
            Some(RomLibraryAction::ToggleAutoDiscover)
        );
        assert_eq!(rom_library_action(1), Some(RomLibraryAction::ScanNow));
        assert_eq!(
            rom_library_action(2),
            Some(RomLibraryAction::AddWatchFolder)
        );
        assert_eq!(
            rom_library_action(3),
            Some(RomLibraryAction::Import(RomImportMode::Symlink))
        );
        assert_eq!(
            rom_library_action(4),
            Some(RomLibraryAction::Import(RomImportMode::Copy))
        );
        assert_eq!(
            rom_library_action(5),
            Some(RomLibraryAction::CleanBrokenLinks)
        );
        assert_eq!(
            rom_library_action(6),
            Some(RomLibraryAction::RestoreDismissed)
        );
        assert_eq!(
            rom_library_action(7),
            Some(RomLibraryAction::RevealLibraryFolder)
        );
        assert_eq!(
            rom_library_action(8),
            Some(RomLibraryAction::ChooseActiveFolder)
        );
        assert_eq!(rom_library_action(9), Some(RomLibraryAction::Back));
        assert_eq!(rom_library_action(10), None);
    }

    #[test]
    fn menu_selection_uses_fill_edge_and_outline() {
        let mut fb = vec![MENU_BG; 256 * 240];

        draw_menu_selection(&mut fb, 10, 20, 236);

        assert_eq!(fb[81 * 256 + 235], MENU_SELECTION_EDGE);
        assert_eq!(fb[80 * 256 + 22], MENU_BORDER_DIM);
        assert_eq!(fb[82 * 256 + 22], MENU_SELECTION_BG);
        assert_eq!(fb[87 * 256 + 235], MENU_BORDER_DIM);
        assert_eq!(fb[88 * 256 + 20], MENU_BG);
    }

    #[test]
    fn menu_transition_keeps_text_legible_at_initial_fade() {
        let mut fb = vec![MENU_WHITE];

        apply_menu_fade(&mut fb, 1, 1, 6);

        let red = (fb[0] >> 16) & 0xFF;
        let green = (fb[0] >> 8) & 0xFF;
        let blue = fb[0] & 0xFF;
        assert!(red >= 130 && green >= 130 && blue >= 130);
    }

    #[test]
    fn menu_background_separates_header_and_content_bands() {
        let mut fb = vec![0; 256 * 240];

        paint_menu_background(&mut fb);

        assert_eq!(fb[16 * 256 + 32], MENU_PANEL);
        assert_eq!(fb[80 * 256 + 32], MENU_BG);
        assert_eq!(fb[200 * 256 + 32], MENU_PANEL);
        assert_eq!(fb[200 * 256 + 8], MENU_BG);
    }

    fn write_menu_snapshot(path: &Path, fb: &[u32], width: usize, height: usize) {
        write_png_rgb(path, fb, width, height).expect("write menu PNG snapshot");
    }

    #[test]
    #[ignore = "developer visual artifact generator"]
    fn write_menu_visual_snapshots() {
        let output_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("visual-snapshots");
        fs::create_dir_all(&output_dir).expect("create visual snapshot directory");

        let cfg = EmulatorConfig {
            favorite_games: vec!["C:/ROMS/MEGA MAN 2.NES".to_string()],
            recent_games: vec![
                "C:/ROMS/MEGA MAN 2.NES".to_string(),
                "C:/ROMS/CASTLEVANIA III.NES".to_string(),
                "C:/ROMS/KIRBY'S ADVENTURE.NES".to_string(),
            ],
            ..Default::default()
        };
        let mut fb = vec![0; 256 * 240];

        let prompts = MenuPromptLabels::for_config(&cfg, InputPromptMode::Gamepad);
        render_home_screen(
            &mut fb,
            &MenuState::new(),
            &cfg,
            true,
            &[true],
            &[true; 3],
            &prompts,
            None,
        );
        write_menu_snapshot(&output_dir.join("home.png"), &fb, 256, 240);

        let mut compositor = CabinetCompositor::new(&cfg);
        compositor.render_cabinet(
            &fb,
            &cfg,
            cfg.crt_enabled,
            cfg.barrel_distortion,
            cfg.glass_intensity,
            true,
            false,
        );
        write_menu_snapshot(
            &output_dir.join("home-cabinet.png"),
            &compositor.composite_buffer,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
        );

        render_settings(&mut fb, &cfg, 2, true, 80, 60, 0, false, &prompts);
        write_menu_snapshot(&output_dir.join("settings.png"), &fb, 256, 240);

        let state = RomLibraryState::with_status(1, "READY TO IMPORT".to_string());
        render_rom_library(&mut fb, &cfg, &state, true, false, &prompts);
        write_menu_snapshot(&output_dir.join("rom-library.png"), &fb, 256, 240);
    }
}

#[cfg(test)]
mod cli_tests {
    use super::*;

    #[test]
    fn option_value_rejects_missing_or_option_like_values() {
        let args = vec![
            "oxidenes".to_string(),
            "--import-roms".to_string(),
            "--import-mode".to_string(),
            "copy".to_string(),
        ];

        assert_eq!(option_value(&args, "--import-roms"), None);
        assert_eq!(option_value(&args, "--import-mode"), Some("copy"));
    }

    #[test]
    fn parse_cli_args_handles_headless_options_and_positional_rom_in_any_order() {
        let args: Vec<String> = [
            "oxidenes",
            "-psn_0_12345",
            "--script",
            "overlay.lua",
            "game.nes",
            "--headless",
            "--frames",
            "120",
            "--render-mode",
            "both",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();

        let parsed = parse_cli_args(&args).expect("parse args");
        assert!(parsed.headless);
        assert_eq!(parsed.script_path.as_deref(), Some("overlay.lua"));
        assert_eq!(parsed.rom_path.as_deref(), Some("game.nes"));
        assert_eq!(parsed.frames, 120);
        assert_eq!(parsed.render_mode, HeadlessRenderMode::Both);
    }

    #[test]
    fn parse_cli_args_rejects_unknown_flag_and_conflicting_rom_sources() {
        let unknown: Vec<String> = ["oxidenes", "--no-such-flag"]
            .into_iter()
            .map(str::to_string)
            .collect();
        assert!(parse_cli_args(&unknown).is_err());

        let conflict: Vec<String> = ["oxidenes", "--diagnostic-rom", "game.nes"]
            .into_iter()
            .map(str::to_string)
            .collect();
        assert!(parse_cli_args(&conflict).is_err());

        for (raw, expected) in [
            ("1a", TvCabinetTheme::CharcoalXbr1990),
            ("charcoal-xbr", TvCabinetTheme::CharcoalXbr1990),
            ("1b", TvCabinetTheme::TitaniumHifi1991),
            ("titanium-hifi", TvCabinetTheme::TitaniumHifi1991),
            ("2a", TvCabinetTheme::WalnutSilver1987),
            ("walnut-silver", TvCabinetTheme::WalnutSilver1987),
            ("2b", TvCabinetTheme::RosewoodBrass1988),
            ("rosewood-brass", TvCabinetTheme::RosewoodBrass1988),
            ("3a", TvCabinetTheme::Stereo91Wings),
            ("stereo91-wings", TvCabinetTheme::Stereo91Wings),
            ("3b", TvCabinetTheme::AnthraciteVisor1992),
            ("anthracite-visor", TvCabinetTheme::AnthraciteVisor1992),
        ] {
            let args: Vec<String> = ["oxidenes", "--tv-theme", raw]
                .into_iter()
                .map(str::to_string)
                .collect();
            let parsed = parse_cli_args(&args).expect("parse --tv-theme");
            assert_eq!(parsed.tv_theme, Some(expected), "raw={raw}");
        }
        let bad_theme: Vec<String> = ["oxidenes", "--tv-theme", "neon-plasma"]
            .into_iter()
            .map(str::to_string)
            .collect();
        assert!(parse_cli_args(&bad_theme).is_err());

        for (flag, raw, expected) in [
            ("--filter", "composite", VideoFilterPreset::NtscComposite),
            ("--filter", "ntsc", VideoFilterPreset::NtscComposite),
            ("--filter", "rf", VideoFilterPreset::RfChannel3),
            ("--crt-filter", "ch3", VideoFilterPreset::RfChannel3),
            ("--filter", "svideo", VideoFilterPreset::SVideo),
            ("--filter", "rgb", VideoFilterPreset::RgbPvm),
            ("--filter", "pvm", VideoFilterPreset::RgbPvm),
            ("--filter", "off", VideoFilterPreset::RawPixels),
            ("--filter", "raw", VideoFilterPreset::RawPixels),
        ] {
            let args: Vec<String> = ["oxidenes", flag, raw]
                .into_iter()
                .map(str::to_string)
                .collect();
            let parsed = parse_cli_args(&args).expect("parse --filter");
            assert_eq!(parsed.filter_override, Some(expected), "{flag} {raw}");
        }
        let bad_filter: Vec<String> = ["oxidenes", "--filter", "hdmi-8k"]
            .into_iter()
            .map(str::to_string)
            .collect();
        assert!(parse_cli_args(&bad_filter).is_err());
    }
}

fn draw_horizontal_line_px(fb: &mut [u32], y: usize, x_start: usize, x_end: usize, color: u32) {
    if y < 240 {
        for x in x_start..x_end.min(256) {
            fb[y * 256 + x] = color;
        }
    }
}

fn draw_double_border_top(fb: &mut [u32], tile_row: usize) {
    let y_base = tile_row * 8;
    draw_horizontal_line_px(fb, y_base + 2, 16, 240, MENU_LIGHT_BLUE);
    draw_horizontal_line_px(fb, y_base + 4, 16, 240, MENU_BORDER_DIM);
    for y in (y_base + 2)..=(y_base + 4 + 8) {
        if y < 240 {
            fb[y * 256 + 16] = MENU_LIGHT_BLUE;
            fb[y * 256 + 18] = MENU_BORDER_DIM;
            fb[y * 256 + 239] = MENU_LIGHT_BLUE;
            fb[y * 256 + 237] = MENU_BORDER_DIM;
        }
    }
}

fn draw_double_border_bottom(fb: &mut [u32], tile_row: usize) {
    let y_base = tile_row * 8;
    for y in y_base..(y_base + 4) {
        if y < 240 {
            fb[y * 256 + 16] = MENU_LIGHT_BLUE;
            fb[y * 256 + 18] = MENU_BORDER_DIM;
            fb[y * 256 + 239] = MENU_LIGHT_BLUE;
            fb[y * 256 + 237] = MENU_BORDER_DIM;
        }
    }
    draw_horizontal_line_px(fb, y_base + 3, 16, 240, MENU_BORDER_DIM);
    draw_horizontal_line_px(fb, y_base + 5, 16, 240, MENU_LIGHT_BLUE);
}

fn draw_separator_line(fb: &mut [u32], tile_row: usize) {
    let y = tile_row * 8 + 4;
    for x in 24..232 {
        if x % 4 < 2 && y < 240 {
            fb[y * 256 + x] = MENU_DARK_GRAY;
        }
    }
}

fn draw_side_borders(fb: &mut [u32]) {
    for tile_row in 2..28 {
        let y_base = tile_row * 8;
        for y in y_base..(y_base + 8) {
            if y < 240 {
                fb[y * 256 + 16] = MENU_LIGHT_BLUE;
                fb[y * 256 + 18] = MENU_BORDER_DIM;
                fb[y * 256 + 239] = MENU_LIGHT_BLUE;
                fb[y * 256 + 237] = MENU_BORDER_DIM;
            }
        }
    }
}

fn paint_menu_background(fb: &mut [u32]) {
    fb.fill(MENU_BG);
    for y in 8..32 {
        for x in 19..237 {
            fb[y * 256 + x] = MENU_PANEL;
        }
    }
    for y in 192..224 {
        for x in 19..237 {
            fb[y * 256 + x] = MENU_PANEL;
        }
    }
}

/// Draw a selection highlight bar across a region of the framebuffer.
#[inline]
fn draw_highlight_bar(
    fb: &mut [u32],
    y_start: usize,
    height: usize,
    x_left: usize,
    x_right: usize,
    color: u32,
) {
    for row in y_start..y_start + height {
        if row >= 240 {
            break;
        }
        for col in x_left..x_right.min(256) {
            fb[row * 256 + col] = color;
        }
    }
}

fn draw_menu_selection(fb: &mut [u32], tile_row: usize, x_left: usize, x_right: usize) {
    let y_start = tile_row * 8;
    draw_highlight_bar(fb, y_start, 8, x_left, x_right, MENU_SELECTION_BG);
    draw_highlight_bar(
        fb,
        y_start + 1,
        6,
        x_right.saturating_sub(2).max(x_left),
        x_right,
        MENU_SELECTION_EDGE,
    );
    draw_horizontal_line_px(fb, y_start, x_left + 2, x_right, MENU_BORDER_DIM);
    draw_horizontal_line_px(fb, y_start + 7, x_left + 2, x_right, MENU_BORDER_DIM);
}

/// Apply a fade overlay to the framebuffer for screen transitions.
/// fade_level: 0=full brightness, larger values progressively dim the frame.
#[inline]
fn apply_menu_fade(fb: &mut [u32], width: usize, height: usize, fade_level: u8) {
    if fade_level == 0 {
        return;
    }
    // Keep navigation legible during transitions instead of briefly blacking out the CRT.
    let brightness = (255u32).saturating_sub(fade_level as u32 * 18);
    for pixel in fb[..width * height].iter_mut() {
        let r = (((*pixel >> 16) & 0xFF) * brightness) >> 8;
        let g = (((*pixel >> 8) & 0xFF) * brightness) >> 8;
        let b = ((*pixel & 0xFF) * brightness) >> 8;
        *pixel = (r << 16) | (g << 8) | b;
    }
}

#[allow(clippy::too_many_arguments)]
fn render_home_screen(
    fb: &mut [u32],
    menu: &MenuState,
    cfg: &EmulatorConfig,
    cursor_visible: bool,
    favorites_valid: &[bool],
    recents_valid: &[bool],
    prompts: &MenuPromptLabels,
    update_version: Option<&str>,
) {
    paint_menu_background(fb);

    draw_double_border_top(fb, 1);
    draw_double_border_bottom(fb, 28);
    draw_side_borders(fb);

    draw_text_centered_8x8(fb, "\x11 OXIDENES \x11", 2, MENU_GOLD);
    draw_separator_line(fb, 3);

    let layout = compute_home_layout(cfg, menu.favorites_page, favorites_valid);
    let saves_dir = save_state_dir();
    let mut current_row: usize = 4;
    let mut item_index: usize = 0;

    if !layout.fav_page.is_empty() {
        if layout.total_pages > 1 {
            let header = format!("\x11 FAVORITES  {}/{}", layout.page + 1, layout.total_pages);
            draw_text_8x8(fb, &header, 3, current_row, MENU_GOLD);
            draw_text_8x8(fb, "NEXT>", 24, current_row, MENU_DARK_GRAY);
        } else {
            draw_text_8x8(fb, "\x11 FAVORITES", 3, current_row, MENU_GOLD);
        }
        current_row += 1;

        for path_str in &layout.fav_page {
            if current_row >= 24 {
                break;
            }
            let row = current_row;
            let is_selected = menu.selected == item_index;
            if is_selected {
                draw_menu_selection(fb, row, 20, 236);
            }
            let color = if is_selected { MENU_WHITE } else { MENU_GOLD };
            if is_selected && cursor_visible {
                draw_char_8x8(fb, '\x10', 2, row, MENU_WHITE);
            }
            let display_name = rom_display_label(path_str);
            draw_prefixed_name_8x8(
                fb,
                "\x11 ",
                &display_name,
                (3, row),
                24,
                color,
                is_selected.then_some(menu.marquee_frame),
            );
            item_index += 1;
            current_row += 1;
        }
        draw_separator_line(fb, current_row);
        current_row += 1;
    }

    if !layout.recent_items.is_empty() {
        draw_text_8x8(fb, "RECENT GAMES", 3, current_row, MENU_DARK_GRAY);
        current_row += 1;

        for (orig_idx, path_str) in &layout.recent_items {
            if current_row >= 24 {
                break;
            }
            let row = current_row;
            let exists = recents_valid
                .get(*orig_idx)
                .copied()
                .unwrap_or_else(|| is_valid_rom_reference(path_str));
            let is_selected = menu.selected == item_index;
            if is_selected {
                draw_menu_selection(fb, row, 20, 236);
            }
            let color = if !exists {
                MENU_DARK_GRAY
            } else if is_selected {
                MENU_WHITE
            } else {
                MENU_GRAY
            };
            if is_selected && cursor_visible {
                draw_char_8x8(fb, '\x10', 2, row, MENU_WHITE);
            }
            let display_name = rom_display_label(path_str);
            let display = if is_selected {
                marquee_text(&display_name, 26, menu.marquee_frame)
            } else {
                truncate_with_ellipsis_chars(&display_name, 26)
            };
            draw_text_8x8(fb, &display, 3, row, color);

            item_index += 1;
            current_row += 1;
        }
        draw_separator_line(fb, current_row);
        current_row += 1;
    } else if layout.fav_page.is_empty() {
        draw_text_8x8(fb, "QUICK LAUNCH", 3, current_row, MENU_DARK_GRAY);
        current_row += 1;
    }

    let test_has_save = !discover_save_slots(&saves_dir, TEST_GAME_VIRTUAL_PATH).is_empty();
    let test_badge = if test_has_save { "[SAVE]" } else { "[PLAY]" };
    let oxide3d_has_save = !discover_save_slots(&saves_dir, THREE_D_DEMO_VIRTUAL_PATH).is_empty();
    let oxide3d_badge = if oxide3d_has_save { "[SAVE]" } else { "[PLAY]" };
    let library_badge = if menu.is_scanning {
        "[BUSY]".to_string()
    } else {
        format!("[{}]", menu.vault_rom_count + 2)
    };
    let scan_badge = if menu.is_scanning {
        "[BUSY]"
    } else if cfg.auto_discover_roms {
        "[AUTO]"
    } else {
        "[FIND]"
    };
    let launcher_rows: [(&str, Option<&str>, u32); HOME_LAUNCHER_ROW_COUNT] = [
        ("PLAY OXIDE RUNNER", Some(test_badge), MENU_GOLD),
        ("PLAY OXIDE 3D", Some(oxide3d_badge), MENU_GOLD),
        ("ALL GAMES", Some(library_badge.as_str()), MENU_LIGHT_BLUE),
        ("FIND MY GAMES", Some(scan_badge), MENU_LIGHT_BLUE),
        ("OPEN GAME FILE...", None, MENU_GRAY),
        ("SETTINGS", None, MENU_GRAY),
    ];
    for (label, badge, idle_color) in launcher_rows {
        if current_row >= 24 {
            break;
        }
        let row = current_row;
        let is_selected = menu.selected == item_index;
        if is_selected {
            draw_menu_selection(fb, row, 20, 236);
        }
        let color = if is_selected { MENU_WHITE } else { idle_color };
        if is_selected && cursor_visible {
            draw_char_8x8(fb, '\x10', 2, row, MENU_WHITE);
        }
        draw_text_8x8(fb, label, 3, row, color);
        if let Some(tag) = badge {
            let tag_x = 29usize.saturating_sub(tag.len());
            draw_text_8x8(
                fb,
                tag,
                tag_x,
                row,
                if is_selected {
                    MENU_GOLD
                } else {
                    MENU_DARK_GRAY
                },
            );
        }
        item_index += 1;
        current_row += 1;
    }

    if menu.vault_rom_count == 0
        && layout.fav_page.is_empty()
        && layout.recent_items.is_empty()
        && current_row + 4 <= 23
    {
        if menu.is_scanning {
            draw_text_centered_8x8(fb, "LOOKING FOR GAMES...", 14, MENU_LIGHT_BLUE);
            draw_text_centered_8x8(fb, "CHECKING YOUR FOLDERS", 15, MENU_DARK_GRAY);
            draw_text_centered_8x8(fb, "FOR .NES & .ZIP GAMES", 16, MENU_DARK_GRAY);
        } else {
            draw_text_centered_8x8(fb, "GOT MORE GAMES?", 14, MENU_GOLD);
            draw_text_centered_8x8(fb, "PICK FIND MY GAMES OR", 15, MENU_DARK_GRAY);
            draw_text_centered_8x8(fb, "DROP A GAME ON THE TV", 16, MENU_LIGHT_BLUE);
        }
    }

    if let Some(ver) = update_version {
        if current_row <= 23 {
            let banner = truncate_with_ellipsis_chars(&format!("NEW v{} READY - PRESS U", ver), 26);
            draw_highlight_bar(fb, 23 * 8, 8, 22, 234, MENU_PANEL);
            draw_text_centered_8x8(fb, &banner, 23, MENU_GOLD);
        }
    }

    draw_separator_line(fb, 24);
    if let Some(ref msg) = menu.home_status {
        let disp = truncate_with_ellipsis_chars(msg, 26);
        draw_text_centered_8x8(fb, &disp, 25, MENU_GOLD);
    } else if menu.is_scanning {
        draw_text_centered_8x8(fb, "LOOKING FOR GAMES...", 25, MENU_LIGHT_BLUE);
    } else {
        draw_text_centered_8x8(fb, prompts.home_footer_1, 25, MENU_DARK_GRAY);
    }
    draw_text_centered_8x8(fb, prompts.home_footer_2, 26, MENU_DARK_GRAY);
    draw_text_centered_8x8(fb, prompts.home_footer_3, 27, MENU_DARK_GRAY);
}

fn render_rom_shelf(
    fb: &mut [u32],
    shelf: &RomShelfState,
    cursor_visible: bool,
    marquee_frame: u32,
    is_scanning: bool,
    prompts: &MenuPromptLabels,
) {
    paint_menu_background(fb);
    draw_double_border_top(fb, 1);
    draw_double_border_bottom(fb, 28);
    draw_side_borders(fb);

    draw_text_8x8(fb, "<", 3, 2, MENU_LIGHT_BLUE);
    draw_text_8x8(fb, "ALL GAMES", 5, 2, MENU_GOLD);
    if is_scanning {
        draw_text_8x8(fb, "[FINDING]", 20, 2, MENU_LIGHT_BLUE);
    } else {
        let find_focused = shelf.header_action == Some(0);
        let add_focused = shelf.header_action == Some(1);
        if find_focused {
            draw_highlight_bar(fb, 2 * 8, 8, 126, 178, MENU_SELECTION_BG);
        }
        draw_text_8x8(
            fb,
            "[FIND]",
            16,
            2,
            if find_focused {
                MENU_WHITE
            } else {
                MENU_LIGHT_BLUE
            },
        );
        if add_focused {
            draw_highlight_bar(fb, 2 * 8, 8, 182, 234, MENU_SELECTION_BG);
        }
        draw_text_8x8(
            fb,
            "[+ADD]",
            23,
            2,
            if add_focused {
                MENU_WHITE
            } else {
                MENU_DARK_GRAY
            },
        );
    }

    // Live search bar at row 3
    let count_str = format!("{}/{}", shelf.filtered.len(), shelf.entries.len());
    let count_x = 29usize.saturating_sub(count_str.len());
    let clear_x = if shelf.query.is_empty() {
        None
    } else {
        Some(count_x.saturating_sub(4))
    };
    let bar_end_col = clear_x.unwrap_or(count_x);
    let search_active = shelf.header_action.is_none() && (shelf.search_focused || shelf.vkb.open);
    if search_active {
        let sel_end_px = (bar_end_col * 8).saturating_sub(2).max(28);
        draw_menu_selection(fb, 3, 20, sel_end_px);
        if shelf.search_focused && !shelf.vkb.open && cursor_visible {
            draw_char_8x8(fb, '\x10', 2, 3, MENU_WHITE);
        }
    }
    let query_budget = bar_end_col.saturating_sub(3);
    let query_disp = if shelf.query.is_empty() {
        let raw = if search_active {
            prompts.search_active
        } else {
            prompts.search
        };
        truncate_with_ellipsis_chars(raw, query_budget)
    } else {
        let q = shelf.query.to_ascii_uppercase();
        let val_budget = query_budget.saturating_sub(9).max(3);
        format!("SEARCH: {}_", truncate_with_ellipsis_chars(&q, val_budget))
    };
    let query_color = if search_active {
        MENU_GOLD
    } else if shelf.query.is_empty() {
        MENU_DARK_GRAY
    } else {
        MENU_LIGHT_BLUE
    };
    draw_text_8x8(fb, &query_disp, 3, 3, query_color);

    if let Some(cx) = clear_x {
        draw_text_8x8(
            fb,
            "[X]",
            cx,
            3,
            if search_active { MENU_GOLD } else { 0xF85858 },
        );
    }
    draw_text_8x8(fb, &count_str, count_x, 3, MENU_DARK_GRAY);

    draw_separator_line(fb, 4);

    if shelf.filtered.is_empty() {
        draw_text_centered_8x8(fb, "NO GAMES MATCH SEARCH", 13, MENU_DARK_GRAY);
        let clear_hint = format!("PRESS {} OR [X] TO CLEAR", prompts.back);
        draw_text_centered_8x8(
            fb,
            &truncate_with_ellipsis_chars(&clear_hint, 26),
            15,
            MENU_DARK_GRAY,
        );
    } else {
        let start = shelf.scroll_offset;
        let end = (start + ROM_SHELF_VISIBLE_ROWS).min(shelf.filtered.len());
        for i in start..end {
            let row = ROM_SHELF_FIRST_ROW + (i - start);
            let entry = &shelf.entries[shelf.filtered[i]];
            let is_selected = i == shelf.selected;

            if is_selected {
                draw_menu_selection(fb, row, 20, 236);
                if !search_active && shelf.header_action.is_none() && cursor_visible {
                    draw_char_8x8(fb, '\x10', 2, row, MENU_WHITE);
                }
            }

            let prefix = if entry.is_favorite {
                "\x11 "
            } else if entry.is_builtin {
                "> "
            } else {
                "  "
            };
            let title_color = if entry.is_broken_link {
                if is_selected {
                    0xFCA4A4
                } else {
                    0xF85858
                }
            } else if is_selected {
                MENU_WHITE
            } else if entry.is_favorite || entry.is_builtin {
                MENU_GOLD
            } else {
                MENU_GRAY
            };

            let tag = if entry.is_broken_link {
                "[LOST]"
            } else if !entry.existing_slots.is_empty() {
                "[SAVE]"
            } else {
                ""
            };
            let max_title = if tag.is_empty() {
                25
            } else {
                28usize.saturating_sub(tag.len() + 4)
            };
            draw_prefixed_name_8x8(
                fb,
                prefix,
                &entry.display_title,
                (3, row),
                max_title,
                title_color,
                is_selected.then_some(marquee_frame),
            );
            if !tag.is_empty() {
                let tag_x = 29usize.saturating_sub(tag.len());
                let tag_color = if entry.is_broken_link {
                    0xF85858
                } else {
                    MENU_LIGHT_BLUE
                };
                draw_text_8x8(fb, tag, tag_x, row, tag_color);
            }
        }
        if shelf.query.is_empty() && shelf.entries.iter().all(|e| e.is_builtin) {
            if is_scanning {
                draw_text_centered_8x8(fb, "LOOKING FOR GAMES...", 9, MENU_LIGHT_BLUE);
                draw_text_centered_8x8(fb, "CHECKING YOUR FOLDERS", 11, MENU_DARK_GRAY);
                draw_text_centered_8x8(fb, "FOR .NES & .ZIP GAMES", 12, MENU_DARK_GRAY);
            } else {
                draw_text_centered_8x8(fb, "ONLY BUILT-IN GAMES SO FAR", 9, MENU_GOLD);
                draw_text_centered_8x8(fb, "CLICK [FIND] OR PRESS F5", 11, MENU_DARK_GRAY);
                draw_text_centered_8x8(fb, "TO ADD YOUR .NES & .ZIP", 12, MENU_LIGHT_BLUE);
                draw_text_centered_8x8(fb, "OR DROP GAMES ON THE TV", 14, MENU_DARK_GRAY);
            }
        }
    }

    if let Some(sel) = shelf.selected_entry() {
        let origin_banner = format_shelf_origin_banner(sel, 26);
        let origin_color = if sel.is_broken_link {
            0xF85858
        } else if matches!(sel.provenance, RomProvenance::Symlink { .. }) {
            MENU_GOLD
        } else if sel.is_builtin || matches!(sel.provenance, RomProvenance::VaultCopy) {
            MENU_LIGHT_BLUE
        } else {
            MENU_DARK_GRAY
        };
        draw_text_8x8(fb, &origin_banner, 3, 23, origin_color);
    }

    draw_separator_line(fb, 24);
    if let Some(ref msg) = shelf.status_message {
        let disp = truncate_with_ellipsis_chars(msg, 26);
        draw_text_centered_8x8(fb, &disp, 25, MENU_GOLD);
    } else if is_scanning {
        draw_text_centered_8x8(fb, "LOOKING FOR GAMES...", 25, MENU_LIGHT_BLUE);
    } else {
        draw_text_centered_8x8(fb, prompts.shelf_footer_1, 25, MENU_DARK_GRAY);
    }
    draw_text_centered_8x8(fb, prompts.shelf_footer_2, 26, MENU_DARK_GRAY);
    draw_text_centered_8x8(fb, prompts.shelf_footer_3, 27, MENU_DARK_GRAY);

    shelf
        .vkb
        .render(fb, &shelf.query, Some(shelf.filtered.len()));
}

fn render_cartridge_inspector(
    fb: &mut [u32],
    state: &CartridgeInspectorState,
    cursor_visible: bool,
    marquee_frame: u32,
    prompts: &MenuPromptLabels,
) {
    paint_menu_background(fb);
    draw_double_border_top(fb, 1);
    draw_double_border_bottom(fb, 28);
    draw_side_borders(fb);

    draw_text_8x8(fb, "<", 3, 2, MENU_LIGHT_BLUE);
    draw_text_8x8(fb, "BACK", 4, 2, MENU_GRAY);
    let (header_title, header_x) = if !state.detail_view {
        ("\x11 READY TO PLAY \x11", 10)
    } else {
        ("\x11 GAME INFO \x11", 12)
    };
    draw_text_8x8(fb, header_title, header_x, 2, MENU_GOLD);
    draw_separator_line(fb, 3);

    let title_disp = marquee_text(&state.info.display_title, 26, marquee_frame);
    draw_text_centered_8x8(fb, &title_disp, 4, MENU_WHITE);
    draw_separator_line(fb, 5);

    let (src_label, src_color) = match &state.info.provenance {
        RomProvenance::Builtin => ("SRC: BUILT-IN", MENU_LIGHT_BLUE),
        RomProvenance::Symlink { broken: true, .. } => ("SRC: LOST FILE", 0xF85858),
        RomProvenance::Symlink { broken: false, .. } => {
            if state.info.is_zip {
                ("SRC: ZIP GAME", MENU_GOLD)
            } else {
                ("SRC: LINKED GAME", MENU_GOLD)
            }
        }
        RomProvenance::VaultCopy => ("SRC: SAVED ON TV", MENU_LIGHT_BLUE),
        RomProvenance::ExternalFile => {
            if state.info.is_zip {
                ("SRC: ZIP ARCHIVE", MENU_LIGHT_BLUE)
            } else {
                ("SRC: OTHER FOLDER", MENU_GRAY)
            }
        }
    };

    let saves_summary = if state.info.existing_slots.is_empty() {
        "SAVES: NONE".to_string()
    } else {
        let nums: Vec<String> = state
            .info
            .existing_slots
            .iter()
            .map(|s| s.to_string())
            .collect();
        format!("SAVES: {}", nums.join(","))
    };

    if !state.detail_view {
        draw_text_8x8(fb, src_label, 3, 7, src_color);
        draw_text_8x8(fb, &saves_summary, 3, 9, MENU_LIGHT_BLUE);
        draw_text_8x8(
            fb,
            if state.info.is_favorite {
                "FAV:  \x11 YES"
            } else {
                "FAV:  NO"
            },
            3,
            11,
            if state.info.is_favorite {
                MENU_GOLD
            } else {
                MENU_DARK_GRAY
            },
        );
        if let Some(ref msg) = state.status_message {
            let disp = truncate_with_ellipsis_chars(msg, 17);
            draw_text_8x8(fb, &disp, 3, 13, MENU_GOLD);
        } else {
            draw_text_8x8(fb, "PICK A SAVE &", 3, 13, MENU_GRAY);
            draw_text_8x8(fb, "PRESS TO RESUME", 3, 14, MENU_DARK_GRAY);
        }
    } else {
        // Hardware details on left (rows 7..14, cols 3..20)
        draw_text_8x8(fb, src_label, 3, 7, src_color);

        let mapper_line = match state.info.mapper {
            Some(m) => format!("MAPPER: {m}"),
            None => "MAPPER: ?".to_string(),
        };
        draw_text_8x8(fb, &mapper_line, 3, 8, MENU_GRAY);

        let mirror_short = match state.info.mirroring.as_str() {
            "HORIZONTAL" => "HORIZ",
            "VERTICAL" => "VERT",
            "FOUR-SCREEN" => "4-SCR",
            other => other,
        };
        draw_text_8x8(fb, &format!("MIRROR: {mirror_short}"), 3, 9, MENU_GRAY);
        draw_text_8x8(
            fb,
            &format!("ROM: {}K/{}K", state.info.prg_kb, state.info.chr_kb),
            3,
            10,
            MENU_GRAY,
        );
        draw_text_8x8(
            fb,
            if state.info.has_battery {
                "BATTERY: YES"
            } else {
                "BATTERY: NO"
            },
            3,
            11,
            MENU_GRAY,
        );
        draw_text_8x8(
            fb,
            if state.info.is_favorite {
                "FAV:  \x11 YES"
            } else {
                "FAV:  NO"
            },
            3,
            12,
            if state.info.is_favorite {
                MENU_GOLD
            } else {
                MENU_DARK_GRAY
            },
        );
        if let Some(ref msg) = state.status_message {
            let disp = truncate_with_ellipsis_chars(msg, 17);
            draw_text_8x8(fb, &disp, 3, 13, MENU_GOLD);
        } else if let RomProvenance::Symlink { ref target, .. } = state.info.provenance {
            let short_target = shorten_home_path(target);
            let tgt = format!("->{}", truncate_path_display(Path::new(&short_target), 15));
            draw_text_8x8(fb, &tgt, 3, 13, MENU_DARK_GRAY);
        }
        draw_text_8x8(fb, &saves_summary, 3, 14, MENU_LIGHT_BLUE);
    }

    // Framed 64x60 CRT preview box on right: (168..236, 54..118)
    let box_x = 168usize;
    let box_y = 54usize;
    let box_w = 68usize;
    let box_h = 64usize;
    for dy in 0..box_h {
        for dx in 0..box_w {
            let px = box_x + dx;
            let py = box_y + dy;
            let border = dx == 0 || dx == box_w - 1 || dy == 0 || dy == box_h - 1;
            let inner = dx == 1 || dx == box_w - 2 || dy == 1 || dy == box_h - 2;
            fb[py * 256 + px] = if border {
                if state.info.is_broken_link {
                    0xF85858
                } else {
                    MENU_GOLD
                }
            } else if inner {
                MENU_BORDER_DIM
            } else {
                MENU_PANEL
            };
        }
    }

    if let Some(ref thumb) = state.thumbnail {
        if thumb.len() >= 64 * 60 * 3 {
            for ty in 0..60usize {
                for tx in 0..64usize {
                    let off = (ty * 64 + tx) * 3;
                    let r = thumb[off] as u32;
                    let g = thumb[off + 1] as u32;
                    let b = thumb[off + 2] as u32;
                    fb[(box_y + 2 + ty) * 256 + (box_x + 2 + tx)] = (r << 16) | (g << 8) | b;
                }
            }
        }
        if let Some(slot) = state.current_slot() {
            if state.info.existing_slots.len() > 1 {
                draw_text_8x8(fb, &format!("<SAVE {slot}>"), 21, 15, MENU_GOLD);
            } else {
                draw_text_8x8(fb, &format!("SAVE {slot}"), 22, 15, MENU_GOLD);
            }
        }
    } else if state.info.is_broken_link {
        draw_text_8x8(fb, "LOST", 22, 9, 0xF85858);
        draw_text_8x8(fb, "FILE", 22, 11, MENU_DARK_GRAY);
    } else {
        draw_text_8x8(fb, "NO", 23, 9, MENU_DARK_GRAY);
        draw_text_8x8(fb, "SAVE", 22, 11, MENU_DARK_GRAY);
    }

    draw_separator_line(fb, 16);

    let action_list = state.available_actions();
    for (idx, act) in action_list.iter().enumerate() {
        let row = 18 + idx;
        if row >= 24 {
            break;
        }
        let label = match act {
            InspectorAction::ResumeSlot => {
                let slot = state.current_slot().unwrap_or(1);
                if state.info.existing_slots.len() > 1 {
                    format!("CONTINUE <SAVE {slot}>")
                } else {
                    format!("CONTINUE [SAVE {slot}]")
                }
            }
            InspectorAction::StartFresh => {
                if state.info.existing_slots.is_empty() {
                    "PLAY GAME".to_string()
                } else {
                    "START NEW GAME".to_string()
                }
            }
            InspectorAction::ToggleFavorite => {
                if state.info.is_favorite {
                    "FAVORITE STAR: ON".to_string()
                } else {
                    "FAVORITE STAR: OFF".to_string()
                }
            }
            InspectorAction::ShowDetails => "GAME INFO & FILES >".to_string(),
            InspectorAction::LinkToLibrary => "ADD TO ALL GAMES".to_string(),
            InspectorAction::ConsolidateCopy => "KEEP COPY ON THIS TV".to_string(),
            InspectorAction::UnlinkFromLibrary => {
                if state.info.is_broken_link {
                    "REMOVE LOST ENTRY".to_string()
                } else {
                    "REMOVE FROM SHELF".to_string()
                }
            }
            InspectorAction::DeleteVaultCopy => {
                if state.confirm_delete {
                    "CONFIRM DELETE (OK)!".to_string()
                } else {
                    "DELETE SAVED COPY...".to_string()
                }
            }
            InspectorAction::HealBrokenLinks => "FIND MISSING FILE".to_string(),
            InspectorAction::Back => "GO BACK".to_string(),
        };

        let is_selected = state.selected_action == idx;
        if is_selected {
            draw_menu_selection(fb, row, 20, 236);
            if cursor_visible {
                draw_char_8x8(fb, '\x10', 2, row, MENU_WHITE);
            }
        }
        let color = if matches!(act, InspectorAction::DeleteVaultCopy) && state.confirm_delete {
            0xF85858
        } else if is_selected {
            MENU_WHITE
        } else if idx == 0 {
            MENU_GOLD
        } else {
            MENU_GRAY
        };
        draw_text_8x8(fb, &label, 3, row, color);
    }

    draw_separator_line(fb, 24);
    draw_text_centered_8x8(fb, prompts.insp_footer_1, 25, MENU_DARK_GRAY);
    draw_text_centered_8x8(fb, prompts.insp_footer_2, 26, MENU_DARK_GRAY);
}

const SETTING_ROWS: [usize; 11] = [6, 8, 9, 11, 13, 15, 16, 18, 19, 21, 23];
const SETTINGS_IDX_TV_STYLE: usize = 0;
const SETTINGS_IDX_CRT_SETTINGS: usize = 6;
const SETTINGS_IDX_INPUT: usize = 7;
const SETTINGS_IDX_VAULT: usize = 9;
const SETTINGS_IDX_BACK: usize = 10;

#[allow(clippy::too_many_arguments)]
fn render_settings(
    fb: &mut [u32],
    cfg: &EmulatorConfig,
    selected: usize,
    cursor_visible: bool,
    audio_volume: u32,
    glass_intensity: u8,
    value_flash: u8,
    in_pause: bool,
    prompts: &MenuPromptLabels,
) {
    paint_menu_background(fb);

    draw_double_border_top(fb, 1);
    draw_double_border_bottom(fb, 28);
    draw_side_borders(fb);

    draw_text_8x8(fb, "<", 3, 2, MENU_LIGHT_BLUE);
    if in_pause {
        draw_text_8x8(fb, "PAUSE >", 5, 2, MENU_DARK_GRAY);
        draw_text_8x8(fb, "SETTINGS", 13, 2, MENU_WHITE);
    } else {
        draw_text_8x8(fb, "HOME >", 5, 2, MENU_DARK_GRAY);
        draw_text_8x8(fb, "SETTINGS", 12, 2, MENU_WHITE);
    }
    draw_text_centered_8x8(fb, "\x11 SETTINGS \x11", 4, MENU_GOLD);
    draw_separator_line(fb, 5);

    let pad_preset_tag = cfg
        .input_bindings
        .controller_p1
        .layout_preset()
        .settings_row_label();

    let library_row = if in_pause {
        "LIBRARY (ON HOME MENU)"
    } else {
        "GAME LIBRARY >"
    };
    let settings_items = [
        format!("TV: <{}>", cfg.tv_cabinet_theme.short_menu_label()),
        cfg.video_filter_preset().settings_menu_label().to_string(),
        format!(
            "TUBE CURVE: {}",
            if cfg.barrel_distortion { "ON" } else { "OFF" }
        ),
        "GLASS:".to_string(),
        "VOLUME:".to_string(),
        format!(
            "REGION: {}",
            if cfg.region == "pal" { "PAL" } else { "NTSC" }
        ),
        "CRT SETTINGS >".to_string(),
        pad_preset_tag.to_string(),
        format!(
            "AUTO-UPDATES: {}",
            if cfg.check_for_updates { "ON" } else { "OFF" }
        ),
        library_row.to_string(),
        "BACK".to_string(),
    ];

    for (i, (item, &row)) in settings_items.iter().zip(SETTING_ROWS.iter()).enumerate() {
        if i == selected {
            draw_menu_selection(fb, row, 28, 232);
        }
        let is_flashing = i == selected && value_flash > 0;
        let disabled = in_pause && i == SETTINGS_IDX_VAULT;
        let color = if disabled {
            MENU_DARK_GRAY
        } else if is_flashing {
            MENU_GOLD
        } else if i == selected {
            MENU_WHITE
        } else {
            MENU_GRAY
        };
        if i == selected && cursor_visible {
            draw_char_8x8(fb, '\x10', 3, row, MENU_WHITE);
        }
        let disp = truncate_with_ellipsis_chars(item, 24);
        draw_text_8x8(fb, &disp, 5, row, color);
        if i == 3 {
            draw_90s_osd_meter_8x8(fb, 15, row, glass_intensity as i32, 0, 100, 10, is_flashing);
        } else if i == 4 {
            draw_90s_osd_meter_8x8(fb, 15, row, audio_volume as i32, 0, 100, 10, is_flashing);
        }
    }

    draw_separator_line(fb, 25);

    draw_text_centered_8x8(fb, prompts.settings_footer_1, 26, MENU_DARK_GRAY);
    draw_text_centered_8x8(fb, prompts.settings_footer_2, 27, MENU_DARK_GRAY);
}

fn render_rom_library(
    fb: &mut [u32],
    cfg: &EmulatorConfig,
    state: &RomLibraryState,
    cursor_visible: bool,
    is_scanning: bool,
    prompts: &MenuPromptLabels,
) {
    paint_menu_background(fb);

    draw_double_border_top(fb, 1);
    draw_double_border_bottom(fb, 28);
    draw_side_borders(fb);

    draw_text_8x8(fb, "<", 3, 2, MENU_LIGHT_BLUE);
    draw_text_8x8(fb, "SETTINGS >", 5, 2, MENU_DARK_GRAY);
    draw_text_8x8(fb, "LIBRARY", 16, 2, MENU_WHITE);
    draw_text_centered_8x8(fb, "\x11 GAME LIBRARY \x11", 4, MENU_GOLD);
    draw_separator_line(fb, 5);

    let default_root = truncate_path_display(&default_rom_library_dir(), 19);
    draw_text_8x8(fb, "VAULT:", 3, 6, MENU_DARK_GRAY);
    draw_text_8x8(fb, &default_root, 10, 6, MENU_GOLD);

    let watch_label = format!("WATCHED:{}", cfg.watch_directories.len());
    draw_text_8x8(fb, &watch_label, 3, 7, MENU_GRAY);
    if is_scanning {
        draw_text_8x8(fb, "SCANNING...", 18, 7, MENU_LIGHT_BLUE);
    } else {
        let active_short = cfg
            .rom_directory
            .as_deref()
            .map(Path::new)
            .map(|path| truncate_path_display(path, 11))
            .unwrap_or_else(|| "AUTO".to_string());
        draw_text_8x8(fb, &format!("ACT:{active_short}"), 14, 7, MENU_DARK_GRAY);
    }
    draw_separator_line(fb, 8);

    let auto_item = if cfg.auto_discover_roms {
        "AUTO-DISCOVER: ON"
    } else {
        "AUTO-DISCOVER: OFF"
    };
    let items = [
        auto_item,
        "SCAN & LINK NOW",
        "ADD WATCH FOLDER >",
        "IMPORT FOLDER: SYMLINK >",
        "IMPORT FOLDER: COPY >",
        "CLEAN BROKEN LINKS",
        "RESTORE DISMISSED",
        "OPEN LIBRARY FOLDER",
        "CHOOSE ACTIVE FOLDER >",
        "BACK",
    ];
    for (index, item) in items.iter().enumerate() {
        let row = 9 + index;
        if index == state.selected {
            draw_menu_selection(fb, row, 28, 232);
        }
        let color = if index == state.selected {
            MENU_WHITE
        } else if index == 0 && cfg.auto_discover_roms {
            MENU_GOLD
        } else {
            MENU_GRAY
        };
        if index == state.selected && cursor_visible {
            draw_char_8x8(fb, '\x10', 3, row, MENU_WHITE);
        }
        draw_text_8x8(fb, item, 5, row, color);
    }

    if let Some(message) = state.status_message.as_deref() {
        let message = truncate_with_ellipsis_chars(message, 26);
        draw_text_centered_8x8(fb, &message, 20, MENU_GOLD);
    }

    draw_separator_line(fb, 22);
    draw_text_centered_8x8(fb, prompts.lib_footer_1, 23, MENU_DARK_GRAY);
    draw_text_centered_8x8(fb, prompts.lib_footer_2, 24, MENU_DARK_GRAY);
    draw_text_centered_8x8(fb, prompts.lib_footer_3, 25, MENU_DARK_GRAY);
}

const CRT_SETTING_ROWS: [usize; 14] = [6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 21];
const CRT_IDX_RESET: usize = 12;
const CRT_IDX_BACK: usize = 13;

fn render_crt_settings(
    fb: &mut [u32],
    cfg: &EmulatorConfig,
    selected: usize,
    cursor_visible: bool,
    value_flash: u8,
    prompts: &MenuPromptLabels,
) {
    paint_menu_background(fb);

    draw_double_border_top(fb, 1);
    draw_double_border_bottom(fb, 28);
    draw_side_borders(fb);

    draw_text_8x8(fb, "<", 3, 2, MENU_LIGHT_BLUE);
    draw_text_8x8(fb, "SETTINGS >", 5, 2, MENU_DARK_GRAY);
    draw_text_8x8(fb, "CRT", 16, 2, MENU_WHITE);
    draw_text_centered_8x8(fb, "\x11 CRT SETTINGS \x11", 4, MENU_GOLD);
    draw_separator_line(fb, 5);

    let crt = &cfg.crt_config;
    let filter_label = cfg
        .video_filter_preset()
        .settings_menu_label()
        .strip_prefix("FILTER: ")
        .unwrap_or_else(|| cfg.video_filter_preset().settings_menu_label());
    let mask_name = match crt.mask_mode {
        CrtMaskMode::Off => "OFF",
        CrtMaskMode::ShadowMask => "SHADOW MASK",
        CrtMaskMode::ApertureGrille => "APERTURE GRILLE",
        CrtMaskMode::SlotMask => "SLOT MASK",
    };

    enum CrtRowValue<'a> {
        Unipolar(u8),
        Bipolar(i8),
        Text(&'a str),
        None,
    }

    let items: [(&str, CrtRowValue<'_>); 14] = [
        ("FILTER", CrtRowValue::Text(filter_label)),
        ("SCANLINES", CrtRowValue::Unipolar(crt.scanline_intensity)),
        ("PHOSPHOR", CrtRowValue::Unipolar(crt.phosphor_warmth)),
        ("CRT GLOW", CrtRowValue::Unipolar(crt.glow_intensity)),
        ("VIGNETTE", CrtRowValue::Unipolar(crt.vignette_strength)),
        ("BLUR", CrtRowValue::Unipolar(crt.blur_amount)),
        ("CURVATURE", CrtRowValue::Unipolar(crt.curvature_strength)),
        ("GLASS", CrtRowValue::Unipolar(cfg.glass_intensity)),
        ("MASK", CrtRowValue::Text(mask_name)),
        ("MASK INT", CrtRowValue::Unipolar(crt.mask_intensity)),
        ("BRIGHTNESS", CrtRowValue::Bipolar(crt.brightness)),
        ("CONTRAST", CrtRowValue::Bipolar(crt.contrast)),
        ("RESET CRT DEFAULTS", CrtRowValue::None),
        ("BACK", CrtRowValue::None),
    ];

    for (i, ((label, value), &row)) in items.iter().zip(CRT_SETTING_ROWS.iter()).enumerate() {
        if i == selected {
            draw_menu_selection(fb, row, 28, 232);
        }
        let is_flashing = i == selected && value_flash > 0;
        let color = if is_flashing || (i == CRT_IDX_RESET && i != selected) {
            if i == selected {
                MENU_GOLD
            } else {
                MENU_LIGHT_BLUE
            }
        } else if i == selected {
            MENU_WHITE
        } else {
            MENU_GRAY
        };
        let value_color = if is_flashing { MENU_GOLD } else { color };
        if i == selected && cursor_visible {
            draw_char_8x8(fb, '\x10', 3, row, MENU_WHITE);
        }
        draw_text_8x8(fb, label, 4, row, color);
        match *value {
            CrtRowValue::Unipolar(v) => {
                draw_90s_osd_meter_8x8(fb, 15, row, v as i32, 0, 100, 10, is_flashing);
            }
            CrtRowValue::Bipolar(v) => {
                draw_90s_osd_meter_8x8(fb, 15, row, v as i32, -50, 50, 10, is_flashing);
            }
            CrtRowValue::Text(s) => {
                draw_text_8x8(fb, s, 14, row, value_color);
            }
            CrtRowValue::None => {}
        }
    }

    draw_separator_line(fb, 24);
    draw_text_centered_8x8(fb, prompts.crt_footer_1, 25, MENU_DARK_GRAY);
    draw_text_centered_8x8(fb, prompts.crt_footer_2, 26, MENU_DARK_GRAY);
}

fn render_input_settings(
    fb: &mut [u32],
    state: &InputSettingsState,
    cursor_visible: bool,
    in_pause: bool,
    prompts: &MenuPromptLabels,
) {
    paint_menu_background(fb);

    draw_double_border_top(fb, 1);
    draw_double_border_bottom(fb, 28);
    draw_side_borders(fb);

    draw_text_centered_8x8(fb, "\x11 INPUT SETTINGS \x11", 2, MENU_GOLD);
    draw_text_8x8(fb, "<", 3, 3, MENU_LIGHT_BLUE);
    if in_pause {
        draw_text_8x8(fb, "PAUSE >", 5, 3, MENU_DARK_GRAY);
        draw_text_8x8(fb, "INPUT", 13, 3, MENU_WHITE);
    } else {
        draw_text_8x8(fb, "SETTINGS >", 5, 3, MENU_DARK_GRAY);
        draw_text_8x8(fb, "INPUT", 16, 3, MENU_WHITE);
    }

    // Tab headers (fit strictly inside cols 3..29)
    let tabs: [(&str, usize); 4] = [
        ("[KB P1]", 3),
        ("[KB P2]", 10),
        ("[PAD1]", 17),
        ("[PAD2]", 23),
    ];
    for (i, (label, tab_x)) in tabs.iter().enumerate() {
        let color = if i == state.tab as usize {
            MENU_LIGHT_BLUE
        } else {
            MENU_DARK_GRAY
        };
        draw_text_8x8(fb, label, *tab_x, 4, color);
    }

    draw_separator_line(fb, 5);

    // Binding lists based on active tab
    let current_row = 7;

    match state.tab {
        0 | 1 => {
            // Keyboard bindings
            let bindings = if state.tab == 0 {
                &state.bindings.keyboard_p1
            } else {
                &state.bindings.keyboard_p2
            };
            let binding_names = [
                "UP", "DOWN", "LEFT", "RIGHT", "A", "B", "START", "SELECT", "TURBO A", "TURBO B",
            ];
            let binding_values = [
                &bindings.up,
                &bindings.down,
                &bindings.left,
                &bindings.right,
                &bindings.a,
                &bindings.b,
                &bindings.start,
                &bindings.select,
                &bindings.turbo_a,
                &bindings.turbo_b,
            ];

            for (i, (name, value)) in binding_names.iter().zip(binding_values.iter()).enumerate() {
                let row = current_row + i;
                if i == state.selected {
                    draw_menu_selection(fb, row, 28, 232);
                }
                let color = if i == state.selected {
                    MENU_WHITE
                } else {
                    MENU_GRAY
                };

                if i == state.selected && cursor_visible {
                    draw_char_8x8(fb, '\x10', 3, row, MENU_WHITE);
                }

                draw_text_8x8(fb, &format!("{}:", name), 5, row, color);
                if state.waiting_for_input && i == state.selected {
                    draw_text_8x8(fb, "PRESS KEY...", 16, row, MENU_GOLD);
                } else {
                    let disp = truncate_with_ellipsis_chars(value, 12);
                    draw_text_8x8(fb, &disp, 16, row, color);
                }
            }

            let reset_row = current_row + 10;
            let reset_sel = state.selected == 10;
            if reset_sel {
                draw_menu_selection(fb, reset_row, 28, 232);
                if cursor_visible {
                    draw_char_8x8(fb, '\x10', 3, reset_row, MENU_WHITE);
                }
            }
            draw_text_8x8(
                fb,
                "RESET DEFAULTS",
                5,
                reset_row,
                if reset_sel {
                    MENU_WHITE
                } else {
                    MENU_LIGHT_BLUE
                },
            );

            let back_row = current_row + 11;
            let back_sel = state.selected == 11;
            if back_sel {
                draw_menu_selection(fb, back_row, 28, 232);
                if cursor_visible {
                    draw_char_8x8(fb, '\x10', 3, back_row, MENU_WHITE);
                }
            }
            draw_text_8x8(
                fb,
                "BACK",
                5,
                back_row,
                if back_sel { MENU_WHITE } else { MENU_GRAY },
            );
        }
        2 | 3 => {
            // Controller bindings
            let bindings = if state.tab == 2 {
                &state.bindings.controller_p1
            } else {
                &state.bindings.controller_p2
            };
            let preset = bindings.layout_preset();
            let preset_badge = preset.badge_label();
            let binding_names = [
                "LAYOUT", "A", "B", "TURBO A", "TURBO B", "START", "SELECT", "DEADZONE",
            ];
            let binding_values = [
                preset_badge,
                format_controller_button_label(&bindings.a),
                format_controller_button_label(&bindings.b),
                format_controller_button_label(&bindings.turbo_a),
                format_controller_button_label(&bindings.turbo_b),
                format_controller_button_label(&bindings.start),
                format_controller_button_label(&bindings.select),
                "",
            ];

            for (i, (name, value)) in binding_names.iter().zip(binding_values.iter()).enumerate() {
                let row = current_row + i;
                if i == state.selected {
                    draw_menu_selection(fb, row, 28, 232);
                }
                let color = if i == state.selected {
                    MENU_WHITE
                } else {
                    MENU_GRAY
                };

                if i == state.selected && cursor_visible {
                    draw_char_8x8(fb, '\x10', 3, row, MENU_WHITE);
                }

                draw_text_8x8(fb, &format!("{}:", name), 5, row, color);
                if i == 0 {
                    let badge_col = if state.selected == 0 {
                        MENU_GOLD
                    } else {
                        MENU_LIGHT_BLUE
                    };
                    draw_text_8x8(fb, value, 14, row, badge_col);
                } else if i == 7 {
                    draw_text_8x8(fb, &format!("{:.2}", bindings.deadzone), 16, row, color);
                } else if state.waiting_for_input && i == state.selected {
                    draw_text_8x8(fb, "PRESS BTN...", 16, row, MENU_GOLD);
                } else {
                    let disp = truncate_with_ellipsis_chars(value, 12);
                    draw_text_8x8(fb, &disp, 16, row, color);
                }
            }

            let reset_row = current_row + 8;
            let reset_sel = state.selected == 8;
            if reset_sel {
                draw_menu_selection(fb, reset_row, 28, 232);
                if cursor_visible {
                    draw_char_8x8(fb, '\x10', 3, reset_row, MENU_WHITE);
                }
            }
            draw_text_8x8(
                fb,
                "RESET DEFAULTS",
                5,
                reset_row,
                if reset_sel {
                    MENU_WHITE
                } else {
                    MENU_LIGHT_BLUE
                },
            );

            let back_row = current_row + 9;
            let back_sel = state.selected == 9;
            if back_sel {
                draw_menu_selection(fb, back_row, 28, 232);
                if cursor_visible {
                    draw_char_8x8(fb, '\x10', 3, back_row, MENU_WHITE);
                }
            }
            draw_text_8x8(
                fb,
                "BACK",
                5,
                back_row,
                if back_sel { MENU_WHITE } else { MENU_GRAY },
            );

            draw_text_centered_8x8(fb, "MENU: A=OK  B=BACK", 18, MENU_LIGHT_BLUE);
            let game_legend = match preset {
                ControllerLayoutPreset::DirectAb => "NINTENDO: B/A  X/Y=TURBO",
                ControllerLayoutPreset::AltBy => "MODERN: A/X  B/Y=TURBO",
                ControllerLayoutPreset::Custom => "GAME: CUSTOM BINDINGS",
            };
            draw_text_centered_8x8(fb, game_legend, 19, MENU_DARK_GRAY);
        }
        _ => {}
    }

    // Conflict message
    if let Some(ref message) = state.conflict_message {
        let disp = truncate_with_ellipsis_chars(message, 26);
        draw_text_centered_8x8(fb, &disp, 21, 0xFF4444);
    }

    draw_separator_line(fb, 24);
    draw_text_centered_8x8(fb, prompts.input_footer_1, 25, MENU_DARK_GRAY);
    draw_text_centered_8x8(fb, prompts.input_footer_2, 26, MENU_DARK_GRAY);
}

fn truncate_path_display(path: &Path, max_chars: usize) -> String {
    let s = path.to_string_lossy().to_uppercase().replace('\\', "/");
    if s.len() <= max_chars {
        s
    } else {
        format!("...{}", &s[s.len() - (max_chars - 3)..])
    }
}

fn render_file_browser(
    fb: &mut [u32],
    browser: &FileBrowser,
    cursor_visible: bool,
    cfg: &EmulatorConfig,
    marquee_frame: u32,
    prompts: &MenuPromptLabels,
) {
    const VISIBLE_ROWS: usize = 20;
    const FIRST_ROW: usize = 5;
    const DIR_COLOR: u32 = MENU_LIGHT_BLUE;
    const DIR_COLOR_SEL: u32 = 0x7FE3D7;

    paint_menu_background(fb);

    draw_double_border_top(fb, 1);
    draw_double_border_bottom(fb, 28);
    draw_side_borders(fb);

    draw_text_8x8(fb, "<", 3, 2, MENU_LIGHT_BLUE);
    draw_text_8x8(fb, "BACK", 4, 2, MENU_GRAY);
    draw_text_8x8(fb, "OPEN GAME FILE", 11, 2, MENU_GOLD);

    draw_text_8x8(fb, "[UP ..]", 3, 3, MENU_LIGHT_BLUE);
    let max_path_chars = if browser.entries.len() > VISIBLE_ROWS {
        11
    } else {
        18
    };
    let path_str = truncate_path_display(&browser.current_dir, max_path_chars);
    draw_text_8x8(fb, &path_str, 11, 3, MENU_DARK_GRAY);

    draw_separator_line(fb, 4);

    if browser.entries.is_empty() {
        draw_text_centered_8x8(fb, "NO FILES FOUND", 14, MENU_DARK_GRAY);
    } else {
        let start = browser.scroll_offset;
        let end = (start + VISIBLE_ROWS).min(browser.entries.len());

        for i in start..end {
            let row = FIRST_ROW + (i - start);
            let entry = &browser.entries[i];
            let is_selected = i == browser.selected;

            let display_name = entry.name.to_uppercase();

            let is_fav = !entry.is_dir && is_favorite(cfg, &entry.full_path.to_string_lossy());

            let prefix = if entry.is_dir {
                "> "
            } else if is_fav {
                "\x11 "
            } else {
                "  "
            };

            if is_selected {
                draw_menu_selection(fb, row, 20, 236);
                if cursor_visible {
                    draw_char_8x8(fb, '\x10', 2, row, MENU_WHITE);
                }
                let color = if entry.is_dir {
                    DIR_COLOR_SEL
                } else {
                    MENU_WHITE
                };

                if !entry.is_dir && entry.size_kb > 0 {
                    let size_str = format!("{}K", entry.size_kb);
                    let size_x = 29 - size_str.len().min(6);
                    // Keep the size fixed while the selected long title scrolls.
                    let max_name_chars = size_x.saturating_sub(3);
                    let prefix_chars = prefix.chars().count();
                    let title_chars = max_name_chars.saturating_sub(prefix_chars);
                    draw_prefixed_name_8x8(
                        fb,
                        prefix,
                        &display_name,
                        (3, row),
                        title_chars,
                        color,
                        Some(marquee_frame),
                    );
                    draw_text_8x8(fb, &size_str, size_x, row, MENU_DARK_GRAY);
                } else {
                    draw_prefixed_name_8x8(
                        fb,
                        prefix,
                        &display_name,
                        (3, row),
                        24,
                        color,
                        Some(marquee_frame),
                    );
                }
            } else {
                let color = if entry.is_dir { DIR_COLOR } else { MENU_GRAY };
                draw_prefixed_name_8x8(fb, prefix, &display_name, (3, row), 24, color, None);
            }
        }

        // Scroll position indicator (top-right corner)
        if browser.entries.len() > VISIBLE_ROWS {
            let pos_str = format!("{}/{}", browser.selected + 1, browser.entries.len());
            let pos_x = 29 - pos_str.len().min(8);
            draw_text_8x8(fb, &pos_str, pos_x, 3, MENU_DARK_GRAY);
        }
    }

    draw_separator_line(fb, 25);
    draw_text_centered_8x8(fb, prompts.browser_footer_1, 26, MENU_DARK_GRAY);
    draw_text_centered_8x8(fb, prompts.browser_footer_2, 27, MENU_DARK_GRAY);

    // Error overlay
    if let Some(ref msg) = browser.error_message {
        let msg_upper = msg.to_uppercase();
        let box_row = 13;
        for x in 40..216 {
            for dy in 0..24 {
                let y = box_row * 8 + dy;
                if y < 240 {
                    fb[y * 256 + x] = 0x442200;
                }
            }
        }
        let disp = truncate_with_ellipsis_chars(&msg_upper, 20);
        draw_text_centered_8x8(fb, &disp, box_row + 1, 0xFFCC44);
    }
}

fn render_folder_setup(
    fb: &mut [u32],
    browser: &FileBrowser,
    cursor_visible: bool,
    marquee_frame: u32,
    prompts: &MenuPromptLabels,
) {
    render_folder_picker(
        fb,
        browser,
        cursor_visible,
        marquee_frame,
        FolderPickerLabels {
            heading: "WELCOME!",
            subtitle: "SELECT YOUR ROM FOLDER",
            navigation_hint: prompts.folder_nav_hint,
            action_hint: prompts.folder_use_hint,
        },
    );
}

fn render_rom_import(
    fb: &mut [u32],
    browser: &FileBrowser,
    mode: RomImportMode,
    cursor_visible: bool,
    marquee_frame: u32,
    prompts: &MenuPromptLabels,
) {
    let subtitle = match mode {
        RomImportMode::Copy => "IMPORT SOURCE: COPY",
        RomImportMode::Symlink => "IMPORT SOURCE: SYMLINK",
    };
    render_folder_picker(
        fb,
        browser,
        cursor_visible,
        marquee_frame,
        FolderPickerLabels {
            heading: "GAME LIBRARY",
            subtitle,
            navigation_hint: prompts.folder_nav_hint,
            action_hint: prompts.import_use_hint,
        },
    );
}

struct FolderPickerLabels<'a> {
    heading: &'a str,
    subtitle: &'a str,
    navigation_hint: &'a str,
    action_hint: &'a str,
}

fn render_folder_picker(
    fb: &mut [u32],
    browser: &FileBrowser,
    cursor_visible: bool,
    marquee_frame: u32,
    labels: FolderPickerLabels<'_>,
) {
    const VISIBLE_ROWS: usize = 14;
    const FIRST_ROW: usize = 9;
    const DIR_COLOR: u32 = MENU_LIGHT_BLUE;
    const DIR_COLOR_SEL: u32 = 0x7FE3D7;

    paint_menu_background(fb);

    draw_double_border_top(fb, 1);
    draw_double_border_bottom(fb, 28);
    draw_side_borders(fb);

    draw_text_8x8(fb, "<", 3, 2, MENU_LIGHT_BLUE);
    draw_text_8x8(fb, "BACK", 4, 2, MENU_GRAY);
    draw_text_8x8(fb, "OXIDENES", 12, 2, MENU_GOLD);
    draw_separator_line(fb, 3);

    draw_text_centered_8x8(fb, labels.heading, 4, MENU_WHITE);
    draw_text_centered_8x8(fb, labels.subtitle, 6, MENU_GRAY);

    draw_text_8x8(fb, "[UP ..]", 3, 7, MENU_LIGHT_BLUE);
    let max_path_chars = if browser.entries.len() > VISIBLE_ROWS {
        11
    } else {
        18
    };
    let path_str = truncate_path_display(&browser.current_dir, max_path_chars);
    draw_text_8x8(fb, &path_str, 11, 7, MENU_GOLD);

    draw_separator_line(fb, 8);

    if browser.entries.is_empty() {
        draw_text_centered_8x8(fb, "EMPTY FOLDER", 15, MENU_DARK_GRAY);
    } else {
        let start = browser.scroll_offset;
        let end = (start + VISIBLE_ROWS).min(browser.entries.len());

        for i in start..end {
            let row = FIRST_ROW + (i - start);
            let entry = &browser.entries[i];
            let is_selected = i == browser.selected;

            let display_name = entry.name.to_uppercase();
            let prefix = if entry.is_dir { "> " } else { "  " };

            if is_selected {
                draw_menu_selection(fb, row, 20, 236);
                if cursor_visible {
                    draw_char_8x8(fb, '\x10', 2, row, MENU_WHITE);
                }
                let color = if entry.is_dir {
                    DIR_COLOR_SEL
                } else {
                    MENU_WHITE
                };
                draw_prefixed_name_8x8(
                    fb,
                    prefix,
                    &display_name,
                    (3, row),
                    24,
                    color,
                    Some(marquee_frame),
                );
            } else {
                let color = if entry.is_dir {
                    DIR_COLOR
                } else {
                    MENU_DARK_GRAY
                };
                draw_prefixed_name_8x8(fb, prefix, &display_name, (3, row), 24, color, None);
            }
        }

        // Scroll position indicator
        if browser.entries.len() > VISIBLE_ROWS {
            let pos_str = format!("{}/{}", browser.selected + 1, browser.entries.len());
            let pos_x = 29 - pos_str.len().min(8);
            draw_text_8x8(fb, &pos_str, pos_x, 7, MENU_DARK_GRAY);
        }
    }

    draw_separator_line(fb, 23);
    draw_text_centered_8x8(fb, labels.navigation_hint, 24, MENU_DARK_GRAY);
    draw_highlight_bar(fb, 25 * 8, 8, 22, 234, MENU_SELECTION_BG);
    draw_text_centered_8x8(fb, labels.action_hint, 25, MENU_GOLD);

    // Game file count hint
    let game_count = browser.entries.iter().filter(|e| !e.is_dir).count();
    if game_count > 0 {
        let hint = format!("{} GAME FILES HERE", game_count);
        draw_text_centered_8x8(fb, &hint, 26, MENU_DARK_GRAY);
    }

    // Error overlay
    if let Some(ref msg) = browser.error_message {
        let msg_upper = msg.to_uppercase();
        let box_row = 13;
        for x in 40..216 {
            for dy in 0..24 {
                let y = box_row * 8 + dy;
                if y < 240 {
                    fb[y * 256 + x] = 0x442200;
                }
            }
        }
        let disp = truncate_with_ellipsis_chars(&msg_upper, 20);
        draw_text_centered_8x8(fb, &disp, box_row + 1, 0xFFCC44);
    }
}

fn build_flat_distortion_table_x_range(x_start: f32, x_span: f32) -> Vec<(u32, u32)> {
    let mut table = Vec::with_capacity(SCREEN_W * SCREEN_H);
    for dst_y in 0..SCREEN_H {
        for dst_x in 0..SCREEN_W {
            let src_x = x_start + (dst_x as f32 / SCREEN_W as f32) * x_span;
            let src_y = dst_y as f32 / SCREEN_H as f32 * 240.0;
            let src_x = src_x.clamp(x_start, 255.98);
            let src_y = src_y.clamp(0.0, 239.98);
            let src_xf = (src_x * 256.0) as u32;
            let src_yf = (src_y * 256.0) as u32;
            table.push((src_xf, src_yf));
        }
    }
    table
}

fn build_flat_distortion_table() -> Vec<(u32, u32)> {
    build_flat_distortion_table_x_range(0.0, 256.0)
}

fn build_flat_left_crop8_distortion_table() -> Vec<(u32, u32)> {
    build_flat_distortion_table_x_range(8.0, 248.0)
}

fn build_vignette_table_with_strength(strength: u8) -> Vec<u16> {
    let mut table = vec![0u16; SCREEN_W * SCREEN_H];
    let scale = strength as f32 / 60.0;
    for y in 0..SCREEN_H {
        for x in 0..SCREEN_W {
            let fx = (x as f32 / SCREEN_W as f32) - 0.5;
            let fy = (y as f32 / SCREEN_H as f32) - 0.5;
            let v = 1.0 - (fx * fx + fy * fy) * 1.5 * scale;
            table[y * SCREEN_W + x] = (v.clamp(0.3, 1.0) * 256.0) as u16;
        }
    }
    table
}

/// Precompute fused scanline × vignette table.
/// `sv_table[dst_y * SCREEN_W + dst_x]` stores `(scan_muls[dst_y % 4] * vig) >> 8`
/// as a `u8`, so the hot loop only does one table load instead of a multiply+shift.
fn build_sv_table(vignette_table: &[u16], scanline_intensity: u8) -> Vec<u8> {
    let si = scanline_intensity as u32;
    let scan_muls: [u32; 4] = [
        255,
        255 - (si * 15 / 100),
        255 - (si * 25 / 100),
        255 - si.min(255) * 55 / 100,
    ];
    let mut sv_table = vec![0u8; SCREEN_W * SCREEN_H];
    for dst_y in 0..SCREEN_H {
        let scan_mul = scan_muls[dst_y % 4];
        let row_base = dst_y * SCREEN_W;
        for dst_x in 0..SCREEN_W {
            let idx = row_base + dst_x;
            let vig = vignette_table[idx] as u32;
            sv_table[idx] = ((scan_mul * vig) >> 8) as u8;
        }
    }
    sv_table
}

/// Immediately rebuild sv_table after a scanline_intensity slider change.
/// Called on every slider tick so the CRT live preview is never stale.
fn apply_scanline_intensity_change(
    sv_table: &mut Vec<u8>,
    vignette_table: &[u16],
    new_intensity: u8,
) {
    *sv_table = build_sv_table(vignette_table, new_intensity);
}

/// Immediately rebuild vignette_table and sv_table after a vignette_strength slider change.
/// Both tables must be rebuilt together because sv_table depends on vignette_table.
fn apply_vignette_strength_change(
    sv_table: &mut Vec<u8>,
    vignette_table: &mut Vec<u16>,
    new_strength: u8,
    scanline_intensity: u8,
) {
    *vignette_table = build_vignette_table_with_strength(new_strength);
    *sv_table = build_sv_table(vignette_table, scanline_intensity);
}

fn build_distortion_table_with_curvature_x_range(
    curvature: u8,
    x_start: f32,
    x_span: f32,
) -> Vec<(u32, u32)> {
    if curvature == 0 {
        return build_flat_distortion_table_x_range(x_start, x_span);
    }
    let mut table = Vec::with_capacity(SCREEN_W * SCREEN_H);
    let scale = curvature as f32 / DEFAULT_CURVATURE_STRENGTH;
    let bow_x = TUBE_BOW_X * scale;
    let bow_y = TUBE_BOW_Y * scale;
    let radial = TUBE_RADIAL_BULGE * scale;
    for dst_y in 0..SCREEN_H {
        let ny = ((dst_y as f32 + 0.5) / SCREEN_H as f32) * 2.0 - 1.0;
        for dst_x in 0..SCREEN_W {
            let nx = ((dst_x as f32 + 0.5) / SCREEN_W as f32) * 2.0 - 1.0;
            let (u, v) = crt_tube_uv_with_bow(nx, ny, bow_x, bow_y, radial);
            if u.abs() > 1.004 || v.abs() > 1.004 {
                table.push((0xFFFFFFFF, 0));
            } else {
                let src_x = (x_start + (u + 1.0) * 0.5 * x_span).clamp(x_start, 255.98);
                let src_y = ((v + 1.0) * 0.5 * 240.0).clamp(0.0, 239.98);
                let src_xf = (src_x * 256.0) as u32;
                let src_yf = (src_y * 256.0) as u32;
                table.push((src_xf, src_yf));
            }
        }
    }
    table
}

fn build_distortion_table_with_curvature(curvature: u8) -> Vec<(u32, u32)> {
    build_distortion_table_with_curvature_x_range(curvature, 0.0, 256.0)
}

fn build_left_crop8_distortion_table_with_curvature(curvature: u8) -> Vec<(u32, u32)> {
    build_distortion_table_with_curvature_x_range(curvature, 8.0, 248.0)
}

fn build_screen_curve_table() -> Vec<u32> {
    let mut table = Vec::with_capacity(SCREEN_W * SCREEN_H);
    for dst_y in 0..SCREEN_H {
        let win_y = SCREEN_Y as f32 + dst_y as f32 + 0.5;
        for dst_x in 0..SCREEN_W {
            let win_x = SCREEN_X as f32 + dst_x as f32 + 0.5;
            let d_px = crt_tube_sdf_px(win_x, win_y);
            let t = ((0.65 - d_px) / 1.30).clamp(0.0, 1.0);
            let coverage = ((t * t * (3.0 - 2.0 * t)) * 256.0).round() as u32;
            let inner_d = (-d_px).max(0.0);
            let collar_t = ((22.0 - inner_d) / 22.0).clamp(0.0, 1.0);
            let lip_t = ((3.5 - inner_d) / 3.5).clamp(0.0, 1.0);
            let shade = (256.0 - collar_t * collar_t * 36.0 - lip_t * lip_t * 68.0)
                .clamp(132.0, 256.0) as u32;
            table.push((shade & SCREEN_CURVE_SHADE_MASK) | (coverage << SCREEN_CURVE_COV_SHIFT));
        }
    }
    table
}

struct MaskTriadLevels {
    on: u16,
    off: u16,
    dim_on: u16,
    dim_off: u16,
    slot_bridge_mul: u16,
}

fn mask_triad_levels(mask_intensity: u8) -> MaskTriadLevels {
    let t = mask_intensity.min(100) as i32;
    MaskTriadLevels {
        on: (256 + (t * 92) / 100).clamp(64, 348) as u16,
        off: (256 - (t * 82) / 100).clamp(64, 256) as u16,
        dim_on: (256 + (t * 58) / 100).clamp(64, 320) as u16,
        dim_off: (256 - (t * 96) / 100).clamp(56, 256) as u16,
        slot_bridge_mul: (256 - (t * 26) / 100).clamp(180, 256) as u16,
    }
}

#[inline]
fn mask_cell_rgb(mode: &CrtMaskMode, x: usize, y: usize, lv: &MaskTriadLevels) -> (u16, u16, u16) {
    match mode {
        CrtMaskMode::Off => (256, 256, 256),
        CrtMaskMode::ShadowMask => {
            let row_in_cell = y % 2;
            let col_offset = if (y / 2).is_multiple_of(2) { 0 } else { 1 };
            match (row_in_cell, (x + col_offset) % 3) {
                (0, 0) => (lv.on, lv.off, lv.off),
                (0, 1) => (lv.off, lv.on, lv.off),
                (0, 2) => (lv.off, lv.off, lv.on),
                (1, 0) => (lv.dim_on, lv.dim_off, lv.dim_off),
                (1, 1) => (lv.dim_off, lv.dim_on, lv.dim_off),
                _ => (lv.dim_off, lv.dim_off, lv.dim_on),
            }
        }
        CrtMaskMode::ApertureGrille => match x % 3 {
            0 => (lv.on, lv.off, lv.off),
            1 => (lv.off, lv.on, lv.off),
            _ => (lv.off, lv.off, lv.on),
        },
        CrtMaskMode::SlotMask => {
            let (mut r, mut g, mut b) = match x % 3 {
                0 => (lv.on, lv.off, lv.off),
                1 => (lv.off, lv.on, lv.off),
                _ => (lv.off, lv.off, lv.on),
            };
            // Alternating tie-bar bridge across adjacent RGB triads keeps row transmittance uniform
            // and eliminates low-frequency moire beating with curved 240p scanlines.
            if (y + ((x / 3) & 1) * 2).is_multiple_of(4) {
                r = ((r as u32 * lv.slot_bridge_mul as u32) >> 8) as u16;
                g = ((g as u32 * lv.slot_bridge_mul as u32) >> 8) as u16;
                b = ((b as u32 * lv.slot_bridge_mul as u32) >> 8) as u16;
            }
            (r, g, b)
        }
    }
}

fn fill_mask_buffer(mode: &CrtMaskMode, mask_intensity: u8, rows: usize) -> Vec<(u16, u16, u16)> {
    let mut table = vec![(256u16, 256u16, 256u16); SCREEN_W * rows];
    if *mode == CrtMaskMode::Off || mask_intensity == 0 {
        return table;
    }
    let lv = mask_triad_levels(mask_intensity);
    for y in 0..rows {
        let row_off = y * SCREEN_W;
        for x in 0..SCREEN_W {
            table[row_off + x] = mask_cell_rgb(mode, x, y, &lv);
        }
    }
    table
}

fn build_mask_table(mode: &CrtMaskMode, mask_intensity: u8) -> Vec<(u16, u16, u16)> {
    fill_mask_buffer(mode, mask_intensity, SCREEN_H)
}

fn build_mask_tile(mode: &CrtMaskMode, mask_intensity: u8) -> Vec<(u16, u16, u16)> {
    fill_mask_buffer(mode, mask_intensity, MASK_TILE_ROWS)
}

struct RepeatTracker {
    up_held: u32,
    down_held: u32,
    left_held: u32,
    right_held: u32,
}

impl RepeatTracker {
    fn new() -> Self {
        Self {
            up_held: 0,
            down_held: 0,
            left_held: 0,
            right_held: 0,
        }
    }

    fn update_axis(raw_held: bool, counter: &mut u32) -> bool {
        if raw_held {
            *counter += 1;
            if *counter == 1 {
                true // Immediate fire on first press
            } else if *counter <= 20 {
                false // Initial delay: 20 frames (~333ms) — no repeat
            } else if *counter <= 50 {
                // Slow phase: every 6 frames (~10/sec)
                (*counter - 20).is_multiple_of(6)
            } else if *counter <= 90 {
                // Medium phase: every 3 frames (~20/sec)
                (*counter - 50).is_multiple_of(3)
            } else {
                // Fast phase: every 2 frames (~30/sec)
                (*counter - 90).is_multiple_of(2)
            }
        } else {
            *counter = 0;
            false
        }
    }

    fn process(
        &mut self,
        raw_up: bool,
        raw_down: bool,
        raw_left: bool,
        raw_right: bool,
    ) -> (bool, bool, bool, bool) {
        let up = Self::update_axis(raw_up, &mut self.up_held);
        let down = Self::update_axis(raw_down, &mut self.down_held);
        let left = Self::update_axis(raw_left, &mut self.left_held);
        let right = Self::update_axis(raw_right, &mut self.right_held);
        (up, down, left, right)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuGamepadAction {
    None,
    Confirm,
    Back,
    Favorite,
    Backspace,
    ToggleVkb,
    VkbSpace,
    VkbSubmit,
    Select,
    PageUp,
    PageDown,
}

fn map_menu_gamepad_button(
    btn: Button,
    ctrl_p1: &ControllerBindings,
    vkb_open: bool,
) -> MenuGamepadAction {
    let (confirm_btn, back_btn) = match ctrl_p1.layout_preset() {
        ControllerLayoutPreset::DirectAb => (Some(Button::East), Some(Button::South)),
        ControllerLayoutPreset::AltBy => (Some(Button::South), Some(Button::East)),
        ControllerLayoutPreset::Custom => (
            gilrs_button_from_binding_name(&ctrl_p1.a).or(Some(Button::South)),
            gilrs_button_from_binding_name(&ctrl_p1.b).or(Some(Button::East)),
        ),
    };

    if vkb_open {
        if Some(btn) == confirm_btn {
            return MenuGamepadAction::Confirm;
        }
        if Some(btn) == back_btn {
            return MenuGamepadAction::Back;
        }
        match btn {
            Button::Start => MenuGamepadAction::VkbSubmit,
            Button::Select => MenuGamepadAction::Select,
            Button::North => MenuGamepadAction::VkbSpace,
            Button::West => MenuGamepadAction::Backspace,
            Button::LeftTrigger | Button::LeftTrigger2 => MenuGamepadAction::PageUp,
            Button::RightTrigger | Button::RightTrigger2 => MenuGamepadAction::PageDown,
            _ => MenuGamepadAction::None,
        }
    } else {
        if Some(btn) == confirm_btn || btn == Button::Start {
            return MenuGamepadAction::Confirm;
        }
        if Some(btn) == back_btn {
            return MenuGamepadAction::Back;
        }
        match btn {
            Button::North => MenuGamepadAction::ToggleVkb,
            Button::West => MenuGamepadAction::Favorite,
            Button::Select => MenuGamepadAction::Select,
            Button::LeftTrigger | Button::LeftTrigger2 => MenuGamepadAction::PageUp,
            Button::RightTrigger | Button::RightTrigger2 => MenuGamepadAction::PageDown,
            _ => MenuGamepadAction::None,
        }
    }
}

#[derive(Default, Clone, Debug, PartialEq, Eq)]
struct MenuInput {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    confirm: bool,
    back: bool,
    backspace: bool,
    page_up: bool,
    page_down: bool,
    favorite: bool,
    select: bool,
    delete: bool,
    link_rom: bool,
    open_dialog: bool,
    scan_library: bool,
    toggle_vkb: bool,
    vkb_space: bool,
    vkb_submit: bool,
    slider_set_pct: Option<u8>,
    typed_text: String,
}

impl MenuInput {
    fn from_headless_events(
        events: &[HeadlessMenuEvent],
        context: MenuInputContext,
        kb_p1: &oxidenes::config::KeyboardBindings,
    ) -> Self {
        let mut mi = Self::default();
        let l_bound_to_nav = [
            kb_p1.up.as_str(),
            kb_p1.down.as_str(),
            kb_p1.left.as_str(),
            kb_p1.right.as_str(),
            kb_p1.a.as_str(),
            kb_p1.b.as_str(),
        ]
        .iter()
        .any(|b| minifb_key_from_binding_name(b) == Some(Key::L));

        for event in events {
            match event {
                HeadlessMenuEvent::Up => mi.up = true,
                HeadlessMenuEvent::Down => mi.down = true,
                HeadlessMenuEvent::Left => mi.left = true,
                HeadlessMenuEvent::Right => mi.right = true,
                HeadlessMenuEvent::Confirm => mi.confirm = true,
                HeadlessMenuEvent::Back => mi.back = true,
                HeadlessMenuEvent::Backspace => mi.backspace = true,
                HeadlessMenuEvent::PageUp => mi.page_up = true,
                HeadlessMenuEvent::PageDown => mi.page_down = true,
                HeadlessMenuEvent::Favorite => mi.favorite = true,
                HeadlessMenuEvent::Select => mi.select = true,
                HeadlessMenuEvent::Delete => mi.delete = true,
                HeadlessMenuEvent::Link => mi.link_rom = true,
                HeadlessMenuEvent::KeyL => match context {
                    MenuInputContext::FolderBrowser if !l_bound_to_nav => {
                        mi.link_rom = true;
                    }
                    MenuInputContext::LiveSearch | MenuInputContext::TextEntry => {
                        mi.typed_text.push('L');
                    }
                    MenuInputContext::Standard | MenuInputContext::FolderBrowser => {
                        if minifb_key_from_binding_name(&kb_p1.up) == Some(Key::L) {
                            mi.up = true;
                        }
                        if minifb_key_from_binding_name(&kb_p1.down) == Some(Key::L) {
                            mi.down = true;
                        }
                        if minifb_key_from_binding_name(&kb_p1.left) == Some(Key::L) {
                            mi.left = true;
                        }
                        if minifb_key_from_binding_name(&kb_p1.right) == Some(Key::L) {
                            mi.right = true;
                        }
                        if minifb_key_from_binding_name(&kb_p1.a) == Some(Key::L) {
                            mi.confirm = true;
                        }
                        if minifb_key_from_binding_name(&kb_p1.b) == Some(Key::L) {
                            mi.back = true;
                        }
                    }
                },
                HeadlessMenuEvent::OpenDialog => mi.open_dialog = true,
                HeadlessMenuEvent::ToggleVkb => mi.toggle_vkb = true,
                HeadlessMenuEvent::Pause
                | HeadlessMenuEvent::Eject
                | HeadlessMenuEvent::QuickSave
                | HeadlessMenuEvent::QuickLoad
                | HeadlessMenuEvent::PanelPower
                | HeadlessMenuEvent::PanelAv
                | HeadlessMenuEvent::PanelVolUp
                | HeadlessMenuEvent::PanelVolDown
                | HeadlessMenuEvent::SelectSlot(_)
                | HeadlessMenuEvent::CycleFilter => {}
                HeadlessMenuEvent::PanelChUp => mi.up = true,
                HeadlessMenuEvent::PanelChDown => mi.down = true,
                HeadlessMenuEvent::Scan => mi.scan_library = true,
                HeadlessMenuEvent::TypeText(text) => mi.typed_text.push_str(text),
            }
        }
        mi
    }

    fn merge(&mut self, other: &Self) {
        self.up |= other.up;
        self.down |= other.down;
        self.left |= other.left;
        self.right |= other.right;
        self.confirm |= other.confirm;
        self.back |= other.back;
        self.backspace |= other.backspace;
        self.page_up |= other.page_up;
        self.page_down |= other.page_down;
        self.favorite |= other.favorite;
        self.select |= other.select;
        self.delete |= other.delete;
        self.link_rom |= other.link_rom;
        self.open_dialog |= other.open_dialog;
        self.scan_library |= other.scan_library;
        self.toggle_vkb |= other.toggle_vkb;
        self.vkb_space |= other.vkb_space;
        self.vkb_submit |= other.vkb_submit;
        if other.slider_set_pct.is_some() {
            self.slider_set_pct = other.slider_set_pct;
        }
        if !other.typed_text.is_empty() {
            self.typed_text.push_str(&other.typed_text);
        }
    }
}

fn minifb_key_to_search_char(key: Key) -> Option<char> {
    match key {
        Key::A => Some('A'),
        Key::B => Some('B'),
        Key::C => Some('C'),
        Key::D => Some('D'),
        Key::E => Some('E'),
        Key::F => Some('F'),
        Key::G => Some('G'),
        Key::H => Some('H'),
        Key::I => Some('I'),
        Key::J => Some('J'),
        Key::K => Some('K'),
        Key::L => Some('L'),
        Key::M => Some('M'),
        Key::N => Some('N'),
        Key::O => Some('O'),
        Key::P => Some('P'),
        Key::Q => Some('Q'),
        Key::R => Some('R'),
        Key::S => Some('S'),
        Key::T => Some('T'),
        Key::U => Some('U'),
        Key::V => Some('V'),
        Key::W => Some('W'),
        Key::X => Some('X'),
        Key::Y => Some('Y'),
        Key::Z => Some('Z'),
        Key::Key0 | Key::NumPad0 => Some('0'),
        Key::Key1 | Key::NumPad1 => Some('1'),
        Key::Key2 | Key::NumPad2 => Some('2'),
        Key::Key3 | Key::NumPad3 => Some('3'),
        Key::Key4 | Key::NumPad4 => Some('4'),
        Key::Key5 | Key::NumPad5 => Some('5'),
        Key::Key6 | Key::NumPad6 => Some('6'),
        Key::Key7 | Key::NumPad7 => Some('7'),
        Key::Key8 | Key::NumPad8 => Some('8'),
        Key::Key9 | Key::NumPad9 => Some('9'),
        Key::Space => Some(' '),
        Key::Minus => Some('-'),
        Key::Period | Key::NumPadDot => Some('.'),
        _ => None,
    }
}

fn is_reserved_menu_key(key: Key) -> bool {
    matches!(
        key,
        Key::Up
            | Key::Down
            | Key::Left
            | Key::Right
            | Key::Enter
            | Key::NumPadEnter
            | Key::Escape
            | Key::Backspace
            | Key::Tab
            | Key::F
            | Key::F5
            | Key::Delete
            | Key::PageUp
            | Key::PageDown
    )
}

#[allow(clippy::too_many_arguments)]
fn build_menu_input_with_gamepad_dirs(
    context: MenuInputContext,
    pressed_keys: &[Key],
    text_pressed_keys: &[Key],
    down_keys: &[Key],
    mod_held: bool,
    alt_held: bool,
    shift_held: bool,
    kb_p1: &oxidenes::config::KeyboardBindings,
    gamepad_dirs: (bool, bool, bool, bool),
    repeat: &mut RepeatTracker,
) -> MenuInput {
    let has_pressed = |k: Key| pressed_keys.contains(&k);
    let has_text_pressed = |k: Key| text_pressed_keys.contains(&k);
    let has_down = |k: Key| down_keys.contains(&k);

    let open_dialog = mod_held && !shift_held && has_pressed(Key::O);
    let scan_library = !mod_held && has_pressed(Key::F5);
    let mut confirm =
        !mod_held && ((!alt_held && has_pressed(Key::Enter)) || has_pressed(Key::NumPadEnter));
    let mut back = has_pressed(Key::Escape);
    let mut backspace = if context == MenuInputContext::TextEntry {
        has_text_pressed(Key::Backspace)
    } else {
        has_pressed(Key::Backspace)
    };
    let page_up = has_pressed(Key::PageUp);
    let page_down = has_pressed(Key::PageDown);
    let favorite = !mod_held && has_pressed(Key::F);
    let select = has_pressed(Key::Tab);
    let delete = !mod_held && has_pressed(Key::Delete);
    let l_bound_to_nav = [
        kb_p1.up.as_str(),
        kb_p1.down.as_str(),
        kb_p1.left.as_str(),
        kb_p1.right.as_str(),
        kb_p1.a.as_str(),
        kb_p1.b.as_str(),
    ]
    .iter()
    .any(|b| minifb_key_from_binding_name(b) == Some(Key::L));
    let link_rom = !mod_held
        && context == MenuInputContext::FolderBrowser
        && has_pressed(Key::L)
        && !l_bound_to_nav;

    let mut typed_text = String::new();
    if !mod_held {
        match context {
            MenuInputContext::LiveSearch => {
                for &key in pressed_keys {
                    if key == Key::Semicolon {
                        typed_text.push(':');
                    } else if key == Key::Slash {
                        typed_text.push('/');
                    } else if key == Key::Minus && shift_held {
                        typed_text.push('_');
                    } else if let Some(ch) = minifb_key_to_search_char(key) {
                        typed_text.push(ch);
                    }
                }
            }
            MenuInputContext::TextEntry => {
                for &key in text_pressed_keys {
                    if key == Key::Semicolon {
                        typed_text.push(':');
                    } else if let Some(ch) = minifb_key_to_search_char(key) {
                        typed_text.push(ch);
                    }
                }
            }
            MenuInputContext::Standard | MenuInputContext::FolderBrowser => {}
        }
    }

    let mut raw_up = has_down(Key::Up) || gamepad_dirs.0;
    let mut raw_down = has_down(Key::Down) || gamepad_dirs.1;
    let mut raw_left = has_down(Key::Left) || gamepad_dirs.2;
    let mut raw_right = has_down(Key::Right) || gamepad_dirs.3;

    if !mod_held
        && matches!(
            context,
            MenuInputContext::Standard | MenuInputContext::FolderBrowser
        )
    {
        let p1_key =
            |name: &str| minifb_key_from_binding_name(name).filter(|k| !is_reserved_menu_key(*k));
        if let Some(k) = p1_key(&kb_p1.up) {
            raw_up |= has_down(k);
        }
        if let Some(k) = p1_key(&kb_p1.down) {
            raw_down |= has_down(k);
        }
        if let Some(k) = p1_key(&kb_p1.left) {
            raw_left |= has_down(k);
        }
        if let Some(k) = p1_key(&kb_p1.right) {
            raw_right |= has_down(k);
        }
        if let Some(k) = p1_key(&kb_p1.a) {
            confirm |= has_pressed(k);
        }
        if let Some(k) = p1_key(&kb_p1.b) {
            if has_pressed(k) {
                if context == MenuInputContext::FolderBrowser {
                    backspace = true;
                } else {
                    back = true;
                }
            }
        }
    }

    let (up, down, left, right) = repeat.process(raw_up, raw_down, raw_left, raw_right);

    MenuInput {
        up,
        down,
        left,
        right,
        confirm,
        back,
        backspace,
        page_up,
        page_down,
        favorite,
        select,
        delete,
        link_rom,
        open_dialog,
        scan_library,
        toggle_vkb: false,
        vkb_space: false,
        vkb_submit: false,
        slider_set_pct: None,
        typed_text,
    }
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn build_menu_input_from_keys(
    context: MenuInputContext,
    pressed_keys: &[Key],
    down_keys: &[Key],
    mod_held: bool,
    shift_held: bool,
    kb_p1: &oxidenes::config::KeyboardBindings,
    repeat: &mut RepeatTracker,
) -> MenuInput {
    build_menu_input_with_gamepad_dirs(
        context,
        pressed_keys,
        pressed_keys,
        down_keys,
        mod_held,
        false,
        shift_held,
        kb_p1,
        (false, false, false, false),
        repeat,
    )
}

fn poll_menu_input(
    window: &Window,
    gilrs: &mut Option<Gilrs>,
    repeat: &mut RepeatTracker,
    input_bindings: &InputBindings,
    context: MenuInputContext,
    stick_state: &mut AnalogStickState,
    vkb_open: bool,
) -> MenuInput {
    let mod_held = window.is_key_down(Key::LeftCtrl)
        || window.is_key_down(Key::RightCtrl)
        || window.is_key_down(Key::LeftSuper)
        || window.is_key_down(Key::RightSuper);
    let alt_held = window.is_key_down(Key::LeftAlt) || window.is_key_down(Key::RightAlt);
    let shift_held = window.is_key_down(Key::LeftShift) || window.is_key_down(Key::RightShift);

    let pressed_keys = window.get_keys_pressed(KeyRepeat::No);
    let text_pressed_keys = if matches!(context, MenuInputContext::TextEntry) {
        window.get_keys_pressed(KeyRepeat::Yes)
    } else {
        Vec::new()
    };
    let down_keys = window.get_keys();

    let mut gp_confirm = false;
    let mut gp_back = false;
    let mut gp_backspace = false;
    let mut gp_favorite = false;
    let mut gp_toggle_vkb = false;
    let mut gp_vkb_space = false;
    let mut gp_vkb_submit = false;
    let mut gp_page_up = false;
    let mut gp_page_down = false;
    let mut gp_select = false;
    let mut gp_up = false;
    let mut gp_down = false;
    let mut gp_left = false;
    let mut gp_right = false;

    let ctrl_p1 = &input_bindings.controller_p1;
    let menu_deadzone = ctrl_p1.deadzone;

    if let Some(ref mut g) = gilrs {
        // Event-driven for one-shot buttons
        while let Some(event) = g.next_event() {
            if let gilrs::EventType::ButtonPressed(btn, _) = event.event {
                match map_menu_gamepad_button(btn, ctrl_p1, vkb_open) {
                    MenuGamepadAction::Confirm => gp_confirm = true,
                    MenuGamepadAction::Back => gp_back = true,
                    MenuGamepadAction::Favorite => gp_favorite = true,
                    MenuGamepadAction::Backspace => gp_backspace = true,
                    MenuGamepadAction::ToggleVkb => gp_toggle_vkb = true,
                    MenuGamepadAction::VkbSpace => gp_vkb_space = true,
                    MenuGamepadAction::VkbSubmit => gp_vkb_submit = true,
                    MenuGamepadAction::Select => gp_select = true,
                    MenuGamepadAction::PageUp => gp_page_up = true,
                    MenuGamepadAction::PageDown => gp_page_down = true,
                    MenuGamepadAction::None => {}
                }
            }
        }
        // State-polled for held directions
        if let Some((_id, gamepad)) = g.gamepads().find(|(_, gp)| gp.is_connected()) {
            gp_up |= gamepad.is_pressed(Button::DPadUp);
            gp_down |= gamepad.is_pressed(Button::DPadDown);
            gp_left |= gamepad.is_pressed(Button::DPadLeft);
            gp_right |= gamepad.is_pressed(Button::DPadRight);
            let stick_x = gamepad.value(Axis::LeftStickX);
            let stick_y = gamepad.value(Axis::LeftStickY);
            let stick_dpad = analog_stick_to_dpad(stick_x, stick_y, menu_deadzone, stick_state);
            gp_up |= stick_dpad.up;
            gp_down |= stick_dpad.down;
            gp_left |= stick_dpad.left;
            gp_right |= stick_dpad.right;
        }
    }

    let mut mi = build_menu_input_with_gamepad_dirs(
        context,
        &pressed_keys,
        &text_pressed_keys,
        &down_keys,
        mod_held,
        alt_held,
        shift_held,
        &input_bindings.keyboard_p1,
        (gp_up, gp_down, gp_left, gp_right),
        repeat,
    );
    mi.confirm |= gp_confirm;
    mi.back |= gp_back;
    mi.backspace |= gp_backspace;
    mi.favorite |= gp_favorite;
    mi.toggle_vkb |= gp_toggle_vkb;
    mi.vkb_space |= gp_vkb_space;
    mi.vkb_submit |= gp_vkb_submit;
    mi.page_up |= gp_page_up;
    mi.page_down |= gp_page_down;
    mi.select |= gp_select;
    mi
}

fn window_pos_to_frame_coords(
    mx: f32,
    my: f32,
    win_w: usize,
    win_h: usize,
) -> Option<(usize, usize)> {
    if !mx.is_finite() || !my.is_finite() || win_w == 0 || win_h == 0 {
        return None;
    }
    if win_w == WINDOW_WIDTH && win_h == WINDOW_HEIGHT {
        if mx < 0.0 || my < 0.0 {
            return None;
        }
        let fx = mx as usize;
        let fy = my as usize;
        if fx < WINDOW_WIDTH && fy < WINDOW_HEIGHT {
            return Some((fx, fy));
        }
        return None;
    }
    let scale = (win_w as f32 / WINDOW_WIDTH as f32).min(win_h as f32 / WINDOW_HEIGHT as f32);
    if scale <= 0.0 {
        return None;
    }
    let disp_w = WINDOW_WIDTH as f32 * scale;
    let disp_h = WINDOW_HEIGHT as f32 * scale;
    let off_x = (win_w as f32 - disp_w) * 0.5;
    let off_y = (win_h as f32 - disp_h) * 0.5;
    let fx = (mx - off_x) / scale;
    let fy = (my - off_y) / scale;
    if fx < 0.0 || fy < 0.0 || fx >= WINDOW_WIDTH as f32 || fy >= WINDOW_HEIGHT as f32 {
        None
    } else {
        Some((fx as usize, fy as usize))
    }
}

fn window_to_nes_coords(
    win_x: usize,
    win_y: usize,
    distortion_table: &[(u32, u32)],
    screen_curve_table: &[u32],
) -> Option<(usize, usize)> {
    if !(SCREEN_X..SCREEN_X + SCREEN_W).contains(&win_x)
        || !(SCREEN_Y..SCREEN_Y + SCREEN_H).contains(&win_y)
    {
        return None;
    }
    let sx = win_x - SCREEN_X;
    let sy = win_y - SCREEN_Y;
    let idx = sy * SCREEN_W + sx;
    let sample = *screen_curve_table.get(idx)?;
    if (sample >> SCREEN_CURVE_COV_SHIFT) == 0 {
        return None;
    }
    let (src_xf, src_yf) = *distortion_table.get(idx)?;
    if src_xf == 0xFFFF_FFFF {
        return None;
    }
    Some((
        ((src_xf >> 8) as usize).min(255),
        ((src_yf >> 8) as usize).min(239),
    ))
}

fn generate_menu_tone<P: ringbuf::traits::Producer<Item = f32>>(
    producer: &mut P,
    frequency: f32,
    duration_ms: u32,
    volume: f32,
    sample_rate: u32,
) {
    let num_samples = (sample_rate as f32 * duration_ms as f32 / 1000.0) as usize;
    for i in 0..num_samples {
        let t = i as f32 / sample_rate as f32;
        let envelope = if i < num_samples / 10 {
            i as f32 / (num_samples as f32 / 10.0)
        } else {
            1.0 - (i as f32 - num_samples as f32 / 10.0) / (num_samples as f32 * 9.0 / 10.0)
        };
        let sample = if (t * frequency * 2.0 * std::f32::consts::PI).sin() > 0.0 {
            volume
        } else {
            -volume
        };
        let _ = producer.try_push(sample * envelope);
    }
}

enum MenuSound {
    Cursor,
    Confirm,
    Back,
    Error,
    Adjust,
}

fn play_menu_sound<P: ringbuf::traits::Producer<Item = f32>>(
    producer: &mut P,
    sound: MenuSound,
    sample_rate: u32,
    volume: f32,
) {
    let vol = volume.max(0.3) * 0.15; // minimum 30% so menu is always audible
    match sound {
        MenuSound::Cursor => generate_menu_tone(producer, 880.0, 30, vol, sample_rate),
        MenuSound::Confirm => generate_menu_tone(producer, 440.0, 60, vol, sample_rate),
        MenuSound::Back => generate_menu_tone(producer, 330.0, 40, vol, sample_rate),
        MenuSound::Error => generate_menu_tone(producer, 220.0, 100, vol, sample_rate),
        MenuSound::Adjust => generate_menu_tone(producer, 1200.0, 15, vol, sample_rate),
    }
}

fn play_tv_power_sound<P: ringbuf::traits::Producer<Item = f32>>(
    producer: &mut P,
    turning_on: bool,
    sample_rate: u32,
    volume: f32,
) {
    let sr = sample_rate.max(8_000) as f32;
    let total_ms = if turning_on { 95.0 } else { 85.0 };
    let num_samples = (sr * total_ms / 1000.0) as usize;
    let master = volume.max(0.35) * 0.28;
    let mut seed: u32 = if turning_on { 0x51C7_1001 } else { 0xA9E3_0F0F };
    let mut flyback_phase = 0.0_f32;
    let mut body_phase = 0.0_f32;

    for i in 0..num_samples {
        let t = i as f32 / sr;
        let p = i as f32 / num_samples.max(1) as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;

        // Crisp double-click latching power switch transient (0..18ms)
        let click1 = if t < 0.0045 {
            noise * (1.0 - t / 0.0045) * 0.85
        } else {
            0.0
        };
        let click2_t = t - 0.011;
        let click2 = if (0.0..0.006).contains(&click2_t) {
            noise * (1.0 - click2_t / 0.006) * 0.55
        } else {
            0.0
        };

        // Low-mid plastic switch housing thump
        let body_freq = 180.0 - 85.0 * p;
        body_phase += body_freq / sr;
        let body = (body_phase * std::f32::consts::TAU).sin() * (-t * 58.0).exp() * 0.42;

        // Power-off high-voltage discharge sweep vs power-on degauss hum
        let tube = if turning_on {
            let hum = (t * 60.0 * std::f32::consts::TAU).sin() * 0.45
                + (t * 120.0 * std::f32::consts::TAU).sin() * 0.28;
            hum * (-t * 24.0).exp() * 0.58
        } else {
            let f = 2400.0 * (140.0_f32 / 2400.0).powf(p.powf(0.65));
            flyback_phase += f / sr;
            (flyback_phase * std::f32::consts::TAU).sin() * (-t * 32.0).exp() * 0.24
        };

        let sample = ((click1 + click2 + body + tube) * master).clamp(-0.35, 0.35);
        let _ = producer.try_push(sample);
    }
}

fn play_pause_sound_event<P: ringbuf::traits::Producer<Item = f32>>(
    producer: &mut P,
    ev: PauseSoundEvent,
    sound_cooldown: &mut u32,
    sample_rate: u32,
    volume: f32,
) {
    match ev {
        PauseSoundEvent::Cursor => {
            if *sound_cooldown == 0 {
                play_menu_sound(producer, MenuSound::Cursor, sample_rate, volume);
                *sound_cooldown = 3;
            }
        }
        PauseSoundEvent::Confirm => {
            play_menu_sound(producer, MenuSound::Confirm, sample_rate, volume);
        }
        PauseSoundEvent::Back => {
            play_menu_sound(producer, MenuSound::Back, sample_rate, volume);
        }
        PauseSoundEvent::Error => {
            play_menu_sound(producer, MenuSound::Error, sample_rate, volume);
        }
    }
}

// =====================================================================
// Main function
// =====================================================================

fn get_screen_resolution() -> (usize, usize) {
    primary_screen_size().unwrap_or((1920, 1080))
}

fn init_window_presenter(window: &mut Window) {
    window.set_target_fps(0); // Disabled: custom hybrid pacer handles timing
    attach_window_file_drop(window.get_window_handle());
    window.update();
    configure_window_presenter(window.get_window_handle());
}

#[inline]
fn present_window_buffer(window: &mut Window, buffer: &[u32]) -> Result<(), minifb::Error> {
    let res = window.update_with_buffer(buffer, WINDOW_WIDTH, WINDOW_HEIGHT);
    if res.is_ok() {
        present_platform_frame(window.get_window_handle());
    }
    res
}

fn prime_audio_cushion<P: Producer<Item = f32> + Observer>(producer: &mut P, target_fill: usize) {
    let current = producer.occupied_len();
    for _ in current..target_fill {
        if producer.try_push(0.0).is_err() {
            break;
        }
    }
}

fn toggle_fullscreen_window(window: &mut Window, is_fullscreen: &mut bool, title: &str) {
    *is_fullscreen = !*is_fullscreen;
    if *is_fullscreen {
        let (sw, sh) = get_screen_resolution();
        *window = Window::new(
            title,
            sw,
            sh,
            WindowOptions {
                borderless: true,
                scale: Scale::X1,
                scale_mode: ScaleMode::AspectRatioStretch,
                ..WindowOptions::default()
            },
        )
        .expect("Failed to create fullscreen window");
        window.set_position(0, 0);
    } else {
        *window = Window::new(
            title,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
            WindowOptions {
                scale: Scale::X1,
                ..WindowOptions::default()
            },
        )
        .expect("Failed to create window");
    }
    init_window_presenter(window);
}

fn oxidenes_version() -> &'static str {
    env!("OXIDENES_VERSION")
}

fn version_banner() -> String {
    format!("OxideNES v{}", oxidenes_version())
}

fn cli_version_line() -> String {
    format!("oxidenes {}", oxidenes_version())
}

fn print_cli_help() {
    println!("{}", version_banner());
    println!();
    println!("USAGE:");
    println!("    oxidenes [OPTIONS] [ROM_FILE]");
    println!();
    println!("ARGS:");
    println!("    <ROM_FILE>    Path to a .nes ROM file (optional, opens file browser if omitted)");
    println!();
    println!("OPTIONS:");
    println!("    -h, --help                   Show this help message");
    println!("    --version                    Show version");
    println!("    --script <FILE>              Load a Lua script on startup");
    println!("    --import-roms <DIR>          Import .nes files into the default ROM library");
    println!("    --import-mode <copy|symlink> Import mode for --import-roms (default: copy)");
    println!("    --discover-roms [DIR]        Discover valid iNES ROMs and link into library");
    println!("    --clean-broken-links         Remove dangling symlinks and .nes.link entries");
    println!("    --restore-dismissed-roms     Clear dismissed flags so unlinked ROMs rediscover");
    println!("    --headless                   Run without opening a GUI window");
    println!("    --headless-menu              Run MetaOS menu UI headlessly");
    println!("    --diagnostic-rom             Boot the built-in diagnostic cartridge");
    println!("    --test-game                  Boot the built-in OXIDE RUNNER test cartridge");
    println!("    --export-test-rom <FILE>     Write the OXIDE RUNNER test cartridge .nes file");
    println!("    --3d-demo                    Boot the built-in OXIDE 3D engine cartridge");
    println!("    --export-3d-rom <FILE>       Write the OXIDE 3D engine cartridge .nes file");
    println!("    --frames <N>                 Number of frames to execute in headless mode (default: 60)");
    println!(
        "    --input-script <SPEC>        Inline input script (wait:N; tap:A; hold:N:B; S..E:ACT)"
    );
    println!("    --input-script-file <FILE>   Read input script directives from a file");
    println!("    --screenshot <FILE>          Write final frame PNG screenshot");
    println!("    --screenshot-dir <DIR>       Directory for frame PNG screenshots");
    println!("    --screenshot-frames <LIST>   Comma-separated 1-based frames to capture");
    println!("    --screenshot-every <N>       Capture a screenshot every N frames");
    println!("    --render-mode <MODE>         raw (256x240), crt (900x675), cabinet (1092x880), or both");
    println!("    --report-json <FILE>         Write JSON execution telemetry report");
    println!(
        "    --watch-ram <SPEC>           Addresses/ranges to dump in report (e.g. 0x0010..0x0020)"
    );
    println!("    --config <FILE>              Use an explicit config.json path");
    println!("    --load-state-in <FILE>       Load initial save state bytes before stepping");
    println!("    --save-state-out <FILE>      Write final save state bytes after stepping");
    println!("    --sram-path <FILE>           Load/save cartridge battery SRAM at this path");
    println!("    --tv-theme <THEME>           TV cabinet theme (1a..3b or theme slug)");
    println!("    --filter <MODE>              Video filter (composite, rf, svideo, rgb, off)");
    println!("    --no-crt                     Disable CRT filter for this run");
    println!("    --quiet                      Suppress stdout summary in headless mode");
    println!();
    println!("CONTROLS:");
    println!("    Escape / Start+Select    Pause / Quick Actions Menu");
    println!("    R / F5 / Ctrl+S (Cmd+S)  Quick Save State");
    println!("    L / F9 / Ctrl+Shift+S    Load Last Saved State");
    println!("    1-5 / F2-F4,F6           Select Save Slot 1-5");
    println!("    Ctrl+D (Cmd+D)           Play OXIDE 3D");
    println!("    Ctrl+E (Cmd+E)           Eject Cartridge -> MetaOS");
    println!("    Ctrl+Shift+P / F8        Save PNG Screenshot");
    println!("    Shift + -/=              Volume -1 / +1");
    println!("    F1                       Cycle Video Signal Filter");
    println!("    Shift + F1               Cycle TV Cabinet Theme");
    println!("    Ctrl+Alt+P (Cmd+Opt+P)   Toggle TV Power (or click TV POWER)");
    println!("    F11                      Toggle Fullscreen");
    println!("    Backspace / Tab          Rewind / Fast Forward (hold)");
}

struct ParsedCliArgs {
    rom_path: Option<String>,
    script_path: Option<String>,
    headless: bool,
    headless_menu: bool,
    diagnostic_rom: bool,
    test_game: bool,
    export_test_rom: Option<String>,
    three_d_demo: bool,
    export_3d_rom: Option<String>,
    frames: u32,
    input_script: Option<String>,
    input_script_file: Option<String>,
    screenshot: Option<String>,
    screenshot_dir: Option<String>,
    screenshot_frames: Vec<u32>,
    screenshot_every: Option<u32>,
    render_mode: HeadlessRenderMode,
    report_json: Option<String>,
    watch_ram: Vec<u16>,
    config_path: Option<String>,
    save_state_out: Option<String>,
    load_state_in: Option<String>,
    sram_path: Option<String>,
    tv_theme: Option<TvCabinetTheme>,
    filter_override: Option<VideoFilterPreset>,
    no_crt: bool,
    quiet: bool,
}

fn take_cli_value<'a>(
    args: &'a [String],
    index: &mut usize,
    flag: &str,
) -> Result<&'a str, String> {
    let next = *index + 1;
    let Some(val) = args.get(next) else {
        return Err(format!("{flag} requires a value"));
    };
    if val.starts_with("--") {
        return Err(format!("{flag} requires a value (got '{val}')"));
    }
    *index += 2;
    Ok(val.as_str())
}

fn parse_cli_args(args: &[String]) -> Result<ParsedCliArgs, String> {
    let mut parsed = ParsedCliArgs {
        rom_path: None,
        script_path: None,
        headless: false,
        headless_menu: false,
        diagnostic_rom: false,
        test_game: false,
        export_test_rom: None,
        three_d_demo: false,
        export_3d_rom: None,
        frames: 60,
        input_script: None,
        input_script_file: None,
        screenshot: None,
        screenshot_dir: None,
        screenshot_frames: Vec::new(),
        screenshot_every: None,
        render_mode: HeadlessRenderMode::Raw,
        report_json: None,
        watch_ram: Vec::new(),
        config_path: None,
        save_state_out: None,
        load_state_in: None,
        sram_path: None,
        tv_theme: None,
        filter_override: None,
        no_crt: false,
        quiet: false,
    };

    let mut i = 1usize;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg.starts_with("-psn_") {
            i += 1;
            continue;
        }
        match arg {
            "--headless" => {
                parsed.headless = true;
                i += 1;
            }
            "--headless-menu" => {
                parsed.headless = true;
                parsed.headless_menu = true;
                i += 1;
            }
            "--diagnostic-rom" => {
                parsed.diagnostic_rom = true;
                i += 1;
            }
            "--test-game" => {
                parsed.test_game = true;
                i += 1;
            }
            "--export-test-rom" => {
                parsed.export_test_rom = Some(take_cli_value(args, &mut i, arg)?.to_string());
            }
            "--3d-demo" => {
                parsed.three_d_demo = true;
                i += 1;
            }
            "--export-3d-rom" => {
                parsed.export_3d_rom = Some(take_cli_value(args, &mut i, arg)?.to_string());
            }
            "--no-crt" => {
                parsed.no_crt = true;
                i += 1;
            }
            "--quiet" => {
                parsed.quiet = true;
                i += 1;
            }
            "--script" => {
                parsed.script_path = Some(take_cli_value(args, &mut i, arg)?.to_string());
            }
            "--frames" => {
                let raw = take_cli_value(args, &mut i, arg)?;
                let frames: u32 = raw
                    .parse()
                    .map_err(|_| format!("invalid --frames value '{raw}'"))?;
                if frames == 0 {
                    return Err("--frames must be >= 1".to_string());
                }
                parsed.frames = frames;
            }
            "--input-script" => {
                parsed.input_script = Some(take_cli_value(args, &mut i, arg)?.to_string());
            }
            "--input-script-file" => {
                parsed.input_script_file = Some(take_cli_value(args, &mut i, arg)?.to_string());
            }
            "--screenshot" => {
                parsed.screenshot = Some(take_cli_value(args, &mut i, arg)?.to_string());
            }
            "--screenshot-dir" => {
                parsed.screenshot_dir = Some(take_cli_value(args, &mut i, arg)?.to_string());
            }
            "--screenshot-frames" => {
                let raw = take_cli_value(args, &mut i, arg)?;
                parsed.screenshot_frames = parse_screenshot_frames_spec(raw)?;
            }
            "--screenshot-every" => {
                let raw = take_cli_value(args, &mut i, arg)?;
                let every: u32 = raw
                    .parse()
                    .map_err(|_| format!("invalid --screenshot-every value '{raw}'"))?;
                if every == 0 {
                    return Err("--screenshot-every must be >= 1".to_string());
                }
                parsed.screenshot_every = Some(every);
            }
            "--render-mode" => {
                let raw = take_cli_value(args, &mut i, arg)?;
                parsed.render_mode = HeadlessRenderMode::parse(raw)?;
            }
            "--report-json" => {
                parsed.report_json = Some(take_cli_value(args, &mut i, arg)?.to_string());
            }
            "--watch-ram" => {
                let raw = take_cli_value(args, &mut i, arg)?;
                parsed.watch_ram = parse_watch_ram_spec(raw)?;
            }
            "--config" => {
                parsed.config_path = Some(take_cli_value(args, &mut i, arg)?.to_string());
            }
            "--save-state-out" => {
                parsed.save_state_out = Some(take_cli_value(args, &mut i, arg)?.to_string());
            }
            "--load-state-in" => {
                parsed.load_state_in = Some(take_cli_value(args, &mut i, arg)?.to_string());
            }
            "--sram-path" => {
                parsed.sram_path = Some(take_cli_value(args, &mut i, arg)?.to_string());
            }
            "--tv-theme" => {
                let raw = take_cli_value(args, &mut i, arg)?;
                parsed.tv_theme = Some(TvCabinetTheme::parse_cli(raw).ok_or_else(|| {
                    format!(
                        "invalid --tv-theme value '{raw}' (expected 1a, 1b, 2a, 2b, 3a, 3b, or theme slug)"
                    )
                })?);
            }
            "--filter" | "--crt-filter" => {
                let raw = take_cli_value(args, &mut i, arg)?;
                parsed.filter_override =
                    Some(VideoFilterPreset::parse_cli(raw).ok_or_else(|| {
                        format!(
                        "invalid {arg} value '{raw}' (expected composite, rf, svideo, rgb, or off)"
                    )
                    })?);
            }
            "--help" | "-h" | "--version" | "--import-roms" | "--import-mode" => {
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown option '{other}' (use --help for usage)"));
            }
            positional => {
                if parsed.rom_path.is_some() {
                    return Err(format!("unexpected positional argument '{positional}'"));
                }
                parsed.rom_path = Some(positional.to_string());
                i += 1;
            }
        }
    }

    let source_count = (parsed.diagnostic_rom as u8)
        + (parsed.test_game as u8)
        + (parsed.three_d_demo as u8)
        + (parsed.rom_path.is_some() as u8);
    if source_count > 1 {
        return Err(
            "specify at most one of --diagnostic-rom, --test-game, --3d-demo, or <ROM_FILE>"
                .to_string(),
        );
    }

    Ok(parsed)
}

fn step_nes_frame(bus: &mut Bus, cpu: &mut Cpu) {
    loop {
        cpu.clock(bus);
        bus.tick(1);
        bus.tick_apu();
        let _ = bus.service_dmc_dma(cpu.is_odd_cycle());

        if bus.ppu.frame_complete() {
            break;
        }
    }
    bus.apu.end_frame();
}

fn persist_headless_config(config: &EmulatorConfig, config_save_path: Option<&Path>) {
    if let Some(path) = config_save_path {
        save_config_to_path(config, path);
    }
}

fn ui_state_label(state: &EmulatorState) -> String {
    match state {
        EmulatorState::Game => "game".to_string(),
        EmulatorState::Menu(menu) => match &menu.submenu {
            None => "menu:home".to_string(),
            Some(SubMenu::Settings { .. }) => "menu:settings".to_string(),
            Some(SubMenu::FileBrowser(_)) => "menu:file_browser".to_string(),
            Some(SubMenu::InputSettings(_)) => "menu:input_settings".to_string(),
            Some(SubMenu::CrtSettings { .. }) => "menu:crt_settings".to_string(),
            Some(SubMenu::FolderSetup { .. }) => "menu:folder_setup".to_string(),
            Some(SubMenu::RomLibrary(_)) => "menu:rom_library".to_string(),
            Some(SubMenu::RomImport { .. }) => "menu:rom_import".to_string(),
            Some(SubMenu::RomShelf(_)) => "menu:rom_shelf".to_string(),
            Some(SubMenu::CartridgeInspector(_)) => "menu:cartridge_inspector".to_string(),
        },
    }
}

fn cycle_video_filter_preset(
    config: &mut EmulatorConfig,
    crt_enabled: &mut bool,
    glass_intensity: u8,
    ca_table: &mut CaTable,
) -> VideoFilterPreset {
    let next_preset = config.video_filter_preset().next();
    config.set_video_filter_preset_persisted(next_preset);
    *crt_enabled = config.crt_enabled;
    *ca_table = build_ca_table_for_signal(
        SCREEN_W,
        SCREEN_H,
        glass_intensity,
        config.crt_config.signal_mode,
    );
    next_preset
}

#[allow(clippy::too_many_arguments)]
fn render_menu_state_to_fb(
    fb: &mut [u32],
    menu: &mut MenuState,
    config: &EmulatorConfig,
    favorites_valid: &[bool],
    recents_valid: &[bool],
    audio_volume: u32,
    glass_intensity: u8,
    prompts: &MenuPromptLabels,
) {
    let marquee_key = selected_marquee_key(menu, config, favorites_valid);
    if marquee_key == menu.marquee_key {
        menu.marquee_frame = menu.marquee_frame.wrapping_add(1);
    } else {
        menu.marquee_key = marquee_key;
        menu.marquee_frame = 0;
    }

    match menu.submenu {
        None => {
            render_home_screen(
                fb,
                menu,
                config,
                menu.cursor_visible,
                favorites_valid,
                recents_valid,
                prompts,
                None,
            );
        }
        Some(SubMenu::RomShelf(ref shelf)) => {
            render_rom_shelf(
                fb,
                shelf,
                menu.cursor_visible,
                menu.marquee_frame,
                menu.is_scanning,
                prompts,
            );
        }
        Some(SubMenu::CartridgeInspector(ref state)) => {
            render_cartridge_inspector(fb, state, menu.cursor_visible, menu.marquee_frame, prompts);
        }
        Some(SubMenu::Settings {
            selected,
            ref mut value_flash,
        }) => {
            render_settings(
                fb,
                config,
                selected,
                menu.cursor_visible,
                audio_volume,
                glass_intensity,
                *value_flash,
                false,
                prompts,
            );
            if *value_flash > 0 {
                *value_flash -= 1;
            }
        }
        Some(SubMenu::FileBrowser(ref browser)) => {
            render_file_browser(
                fb,
                browser,
                menu.cursor_visible,
                config,
                menu.marquee_frame,
                prompts,
            );
        }
        Some(SubMenu::InputSettings(ref state)) => {
            render_input_settings(fb, state, menu.cursor_visible, false, prompts);
        }
        Some(SubMenu::CrtSettings {
            selected,
            ref mut value_flash,
            ..
        }) => {
            render_crt_settings(
                fb,
                config,
                selected,
                menu.cursor_visible,
                *value_flash,
                prompts,
            );
            if *value_flash > 0 {
                *value_flash -= 1;
            }
        }
        Some(SubMenu::RomLibrary(ref state)) => {
            render_rom_library(fb, config, state, menu.cursor_visible, false, prompts);
        }
        Some(SubMenu::RomImport { ref browser, mode }) => {
            render_rom_import(
                fb,
                browser,
                mode,
                menu.cursor_visible,
                menu.marquee_frame,
                prompts,
            );
        }
        Some(SubMenu::FolderSetup { ref browser, .. }) => {
            render_folder_setup(
                fb,
                browser,
                menu.cursor_visible,
                menu.marquee_frame,
                prompts,
            );
        }
    }

    if menu.transition_timer > 0 {
        apply_menu_fade(fb, 256, 240, menu.transition_timer);
        menu.transition_timer -= 1;
    }
}

#[allow(clippy::large_enum_variant)]
enum SubMenuStepResult {
    Stay,
    ToHome,
    ToSubMenu(SubMenu),
    Action(MenuAction),
}

fn refresh_valid_lists(
    config: &EmulatorConfig,
    favorites_valid: &mut Vec<bool>,
    recents_valid: &mut Vec<bool>,
) {
    *favorites_valid = config
        .favorite_games
        .iter()
        .map(|p| is_valid_rom_reference(p))
        .collect();
    *recents_valid = config
        .recent_games
        .iter()
        .map(|p| is_valid_rom_reference(p))
        .collect();
}

fn persist_config_target(
    config: &EmulatorConfig,
    explicit_path: Option<&Path>,
    save_default: bool,
) {
    if let Some(path) = explicit_path {
        save_config_to_path(config, path);
    } else if save_default {
        save_config(config);
    }
}

fn cycle_file_browser_bookmark(browser: &mut FileBrowser, config: &EmulatorConfig) {
    let bookmarks = discover_folder_bookmarks(config);
    if bookmarks.is_empty() {
        return;
    }
    let current_canon =
        fs::canonicalize(&browser.current_dir).unwrap_or_else(|_| browser.current_dir.clone());
    let next_idx = bookmarks
        .iter()
        .position(|(_, dir)| fs::canonicalize(dir).unwrap_or_else(|_| dir.clone()) == current_canon)
        .map(|i| (i + 1) % bookmarks.len())
        .unwrap_or(0);
    let target = bookmarks[next_idx].1.clone();
    browser.navigate_to(&target);
}

#[allow(clippy::too_many_arguments)]
fn link_selected_file_browser_entry(
    browser: &mut FileBrowser,
    config: &mut EmulatorConfig,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
    favorites_valid: &mut Vec<bool>,
    recents_valid: &mut Vec<bool>,
    romdb: &RomDatabase,
) -> bool {
    let Some((is_dir, full_path)) = browser
        .entries
        .get(browser.selected)
        .map(|entry| (entry.is_dir, entry.full_path.clone()))
    else {
        return false;
    };
    let lib_dir = default_rom_library_dir();
    if is_dir {
        let summary = run_discovery_scan(std::slice::from_ref(&full_path), &lib_dir, romdb);
        refresh_valid_lists(config, favorites_valid, recents_valid);
        browser.error_message = Some(format!("+{} LINKED TO VAULT", summary.newly_linked));
        browser.error_timer = 120;
        return true;
    }
    match link_rom_or_pack_to_library(&full_path, &lib_dir) {
        Ok(linked_paths) if !linked_paths.is_empty() => {
            if let Some(first) = linked_paths.first() {
                if promote_rom_reference(config, &full_path, first) {
                    persist_config_target(config, explicit_config_path, save_default_config);
                }
            }
            refresh_valid_lists(config, favorites_valid, recents_valid);
            browser.error_message = Some(if linked_paths.len() > 1 {
                format!("+{} ZIP ROMS LINKED", linked_paths.len())
            } else {
                "LINKED TO VAULT".to_string()
            });
            browser.error_timer = 120;
            true
        }
        Ok(_) | Err(_) => {
            browser.error_message = Some(if is_zip_path(&full_path) {
                "NO NES ROM IN ZIP".to_string()
            } else {
                "INVALID NES ROM".to_string()
            });
            browser.error_timer = 120;
            false
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn confirm_file_browser_file_entry(
    browser: &mut FileBrowser,
    entry_path: PathBuf,
    config: &mut EmulatorConfig,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
    favorites_valid: &mut Vec<bool>,
    recents_valid: &mut Vec<bool>,
    romdb: &RomDatabase,
    saves_dir: &Path,
) -> SubMenuStepResult {
    let lib_dir = default_rom_library_dir();
    if is_zip_path(&entry_path) {
        if should_auto_ingest_roms(config) {
            match auto_ingest_rom_or_pack_for_open(&entry_path, config, &lib_dir) {
                Ok(linked) if linked.len() > 1 => {
                    persist_config_target(config, explicit_config_path, save_default_config);
                    refresh_valid_lists(config, favorites_valid, recents_valid);
                    let mut shelf = RomShelfState::open(config, romdb, saves_dir);
                    shelf.set_status(format!("+{} ZIP ROMS LINKED", linked.len()));
                    return SubMenuStepResult::ToSubMenu(SubMenu::RomShelf(shelf));
                }
                Ok(linked) if linked.len() == 1 => {
                    persist_config_target(config, explicit_config_path, save_default_config);
                    refresh_valid_lists(config, favorites_valid, recents_valid);
                    return SubMenuStepResult::Action(MenuAction::LoadRom {
                        path: linked[0].to_string_lossy().to_string(),
                        resume_slot: None,
                    });
                }
                _ => {
                    browser.error_message = Some("NO NES ROM IN ZIP".to_string());
                    browser.error_timer = 150;
                    return SubMenuStepResult::Stay;
                }
            }
        } else if oxidenes::zip_rom::list_zip_nes_members(&entry_path)
            .ok()
            .is_none_or(|m| m.is_empty())
        {
            browser.error_message = Some("NO NES ROM IN ZIP".to_string());
            browser.error_timer = 150;
            return SubMenuStepResult::Stay;
        }
    }
    let effective = if let Some(linked) = auto_ingest_rom_for_open(&entry_path, config, &lib_dir) {
        persist_config_target(config, explicit_config_path, save_default_config);
        refresh_valid_lists(config, favorites_valid, recents_valid);
        linked
    } else {
        entry_path
    };
    SubMenuStepResult::Action(MenuAction::LoadRom {
        path: effective.to_string_lossy().to_string(),
        resume_slot: None,
    })
}

#[allow(clippy::too_many_arguments)]
fn resolve_picked_or_dropped_path(
    path: PathBuf,
    config: &mut EmulatorConfig,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
    romdb: &RomDatabase,
    saves_dir: &Path,
    discovery_worker: Option<&mut DiscoveryWorker>,
) -> SubMenuStepResult {
    let lib_dir = default_rom_library_dir();
    if path.is_dir() {
        config.rom_directory = Some(path.to_string_lossy().to_string());
        let is_vault = is_path_inside_library(&path, &lib_dir)
            || fs::canonicalize(&path).ok() == fs::canonicalize(&lib_dir).ok();
        if !is_vault {
            add_watch_directory_and_persist(
                config,
                &path,
                explicit_config_path,
                save_default_config,
            );
            persist_config_target(config, explicit_config_path, save_default_config);
            let mut started_async = false;
            if let Some(worker) = discovery_worker {
                started_async = worker.trigger_scan(config);
            } else {
                let _ = run_discovery_scan(std::slice::from_ref(&path), &lib_dir, romdb);
            }
            let mut shelf = RomShelfState::open(config, romdb, saves_dir);
            if started_async {
                shelf.set_status("SCANNING FOLDER...".to_string());
            }
            return SubMenuStepResult::ToSubMenu(SubMenu::RomShelf(shelf));
        }
        persist_config_target(config, explicit_config_path, save_default_config);
        SubMenuStepResult::ToSubMenu(SubMenu::RomShelf(RomShelfState::open(
            config, romdb, saves_dir,
        )))
    } else {
        if is_zip_path(&path) && should_auto_ingest_roms(config) {
            match auto_ingest_rom_or_pack_for_open(&path, config, &lib_dir) {
                Ok(linked) if linked.len() > 1 => {
                    persist_config_target(config, explicit_config_path, save_default_config);
                    let mut shelf = RomShelfState::open(config, romdb, saves_dir);
                    shelf.set_status(format!("+{} ZIP ROMS LINKED", linked.len()));
                    return SubMenuStepResult::ToSubMenu(SubMenu::RomShelf(shelf));
                }
                Ok(linked) if linked.len() == 1 => {
                    persist_config_target(config, explicit_config_path, save_default_config);
                    return SubMenuStepResult::Action(MenuAction::LoadRom {
                        path: linked[0].to_string_lossy().to_string(),
                        resume_slot: None,
                    });
                }
                _ => {}
            }
        }
        let effective = if let Some(linked) = auto_ingest_rom_for_open(&path, config, &lib_dir) {
            persist_config_target(config, explicit_config_path, save_default_config);
            linked
        } else {
            path
        };
        SubMenuStepResult::Action(MenuAction::LoadRom {
            path: effective.to_string_lossy().to_string(),
            resume_slot: None,
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn open_rom_dialog_or_browser(
    config: &mut EmulatorConfig,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
    fallback_to_browser: bool,
    romdb: &RomDatabase,
    saves_dir: &Path,
    discovery_worker: Option<&mut DiscoveryWorker>,
) -> SubMenuStepResult {
    let initial = config.rom_directory.as_deref().map(Path::new);
    if let Some(picked) = pick_rom_file(initial) {
        resolve_picked_or_dropped_path(
            picked,
            config,
            explicit_config_path,
            save_default_config,
            romdb,
            saves_dir,
            discovery_worker,
        )
    } else if fallback_to_browser {
        SubMenuStepResult::ToSubMenu(SubMenu::FileBrowser(FileBrowser::new(
            config.rom_directory.as_deref(),
        )))
    } else {
        SubMenuStepResult::Stay
    }
}

#[allow(clippy::too_many_arguments)]
fn step_home_menu_input(
    menu: &mut MenuState,
    input: &MenuInput,
    config: &mut EmulatorConfig,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
    favorites_valid: &mut Vec<bool>,
    recents_valid: &mut Vec<bool>,
    romdb: &RomDatabase,
    saves_dir: &Path,
    discovery_worker: Option<&mut DiscoveryWorker>,
) -> (SubMenuStepResult, Option<PauseSoundEvent>) {
    let layout = compute_home_layout(config, menu.favorites_page, favorites_valid);
    let total_items = layout.actions.len();
    if total_items > 0 && menu.selected >= total_items {
        menu.selected = total_items - 1;
    }

    if input.scan_library {
        return (
            trigger_scan_and_open_library(
                menu,
                config,
                favorites_valid,
                recents_valid,
                romdb,
                saves_dir,
                discovery_worker,
            ),
            Some(PauseSoundEvent::Confirm),
        );
    }

    let prev_selected = menu.selected;
    let prev_page = menu.favorites_page;
    let mut sound = None;

    if layout.total_pages > 1 {
        if input.page_down {
            menu.favorites_page = (menu.favorites_page + 1) % layout.total_pages;
            menu.selected = 0;
        } else if input.page_up {
            menu.favorites_page =
                (menu.favorites_page + layout.total_pages - 1) % layout.total_pages;
            menu.selected = 0;
        }
    }
    if total_items > 0 {
        if input.up {
            menu.selected = if menu.selected == 0 {
                total_items - 1
            } else {
                menu.selected - 1
            };
        }
        if input.down {
            menu.selected = (menu.selected + 1) % total_items;
        }
        if input.select {
            if menu.selected + 1 >= total_items {
                menu.selected = 0;
                if layout.total_pages > 1 {
                    menu.favorites_page = (menu.favorites_page + 1) % layout.total_pages;
                }
            } else {
                menu.selected += 1;
            }
        }
    }
    if menu.selected != prev_selected || menu.favorites_page != prev_page {
        sound = Some(PauseSoundEvent::Cursor);
    }

    if input.favorite {
        let fav_target = match layout.actions.get(menu.selected).copied() {
            Some(HomeActionKind::LoadFavorite(i)) => layout.fav_page.get(i).cloned(),
            Some(HomeActionKind::LoadRecent(i)) => {
                layout.recent_items.get(i).map(|(_, p)| p.clone())
            }
            Some(HomeActionKind::PlayTestGame) => Some(TEST_GAME_VIRTUAL_PATH.to_string()),
            Some(HomeActionKind::PlayOxide3d) => Some(THREE_D_DEMO_VIRTUAL_PATH.to_string()),
            _ => None,
        };
        if let Some(path) = fav_target {
            let added = toggle_favorite(config, &path);
            persist_config_target(config, explicit_config_path, save_default_config);
            refresh_valid_lists(config, favorites_valid, recents_valid);
            if !added
                && matches!(
                    layout.actions.get(menu.selected).copied(),
                    Some(HomeActionKind::LoadFavorite(_))
                )
                && menu.selected > 0
            {
                menu.selected -= 1;
            }
            sound = Some(if added {
                PauseSoundEvent::Confirm
            } else {
                PauseSoundEvent::Back
            });
        }
    }

    let inspect_path = if input.right {
        match layout.actions.get(menu.selected).copied() {
            Some(HomeActionKind::LoadFavorite(i)) => layout.fav_page.get(i).cloned(),
            Some(HomeActionKind::LoadRecent(i)) => {
                layout.recent_items.get(i).map(|(_, p)| p.clone())
            }
            Some(HomeActionKind::PlayTestGame) => Some(TEST_GAME_VIRTUAL_PATH.to_string()),
            Some(HomeActionKind::PlayOxide3d) => Some(THREE_D_DEMO_VIRTUAL_PATH.to_string()),
            _ => None,
        }
    } else {
        None
    };
    if let Some(path) = inspect_path {
        if let Ok(inspector) =
            CartridgeInspectorState::open_details(&path, None, config, romdb, saves_dir)
        {
            return (
                SubMenuStepResult::ToSubMenu(SubMenu::CartridgeInspector(inspector)),
                Some(PauseSoundEvent::Confirm),
            );
        }
    }

    if input.confirm {
        match layout.actions.get(menu.selected).copied() {
            Some(HomeActionKind::LoadFavorite(i)) => {
                if let Some(path) = layout.fav_page.get(i).cloned() {
                    if !discover_save_slots(saves_dir, &path).is_empty() {
                        if let Ok(inspector) =
                            CartridgeInspectorState::open(&path, None, config, romdb, saves_dir)
                        {
                            return (
                                SubMenuStepResult::ToSubMenu(SubMenu::CartridgeInspector(
                                    inspector,
                                )),
                                Some(PauseSoundEvent::Confirm),
                            );
                        }
                    }
                    return (
                        SubMenuStepResult::Action(MenuAction::LoadRom {
                            path,
                            resume_slot: None,
                        }),
                        Some(PauseSoundEvent::Confirm),
                    );
                }
            }
            Some(HomeActionKind::LoadRecent(i)) => {
                if let Some((_, path)) = layout.recent_items.get(i).cloned() {
                    if is_valid_rom_reference(&path) {
                        if !discover_save_slots(saves_dir, &path).is_empty() {
                            if let Ok(inspector) =
                                CartridgeInspectorState::open(&path, None, config, romdb, saves_dir)
                            {
                                return (
                                    SubMenuStepResult::ToSubMenu(SubMenu::CartridgeInspector(
                                        inspector,
                                    )),
                                    Some(PauseSoundEvent::Confirm),
                                );
                            }
                        }
                        return (
                            SubMenuStepResult::Action(MenuAction::LoadRom {
                                path,
                                resume_slot: None,
                            }),
                            Some(PauseSoundEvent::Confirm),
                        );
                    } else {
                        menu.set_home_status("FILE NOT FOUND".to_string(), 180);
                        return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Error));
                    }
                }
            }
            Some(HomeActionKind::PlayTestGame) => {
                if !discover_save_slots(saves_dir, TEST_GAME_VIRTUAL_PATH).is_empty() {
                    if let Ok(inspector) = CartridgeInspectorState::open(
                        TEST_GAME_VIRTUAL_PATH,
                        None,
                        config,
                        romdb,
                        saves_dir,
                    ) {
                        return (
                            SubMenuStepResult::ToSubMenu(SubMenu::CartridgeInspector(inspector)),
                            Some(PauseSoundEvent::Confirm),
                        );
                    }
                }
                return (
                    SubMenuStepResult::Action(MenuAction::LoadRom {
                        path: TEST_GAME_VIRTUAL_PATH.to_string(),
                        resume_slot: None,
                    }),
                    Some(PauseSoundEvent::Confirm),
                );
            }
            Some(HomeActionKind::PlayOxide3d) => {
                if !discover_save_slots(saves_dir, THREE_D_DEMO_VIRTUAL_PATH).is_empty() {
                    if let Ok(inspector) = CartridgeInspectorState::open(
                        THREE_D_DEMO_VIRTUAL_PATH,
                        None,
                        config,
                        romdb,
                        saves_dir,
                    ) {
                        return (
                            SubMenuStepResult::ToSubMenu(SubMenu::CartridgeInspector(inspector)),
                            Some(PauseSoundEvent::Confirm),
                        );
                    }
                }
                return (
                    SubMenuStepResult::Action(MenuAction::LoadRom {
                        path: THREE_D_DEMO_VIRTUAL_PATH.to_string(),
                        resume_slot: None,
                    }),
                    Some(PauseSoundEvent::Confirm),
                );
            }
            Some(HomeActionKind::OpenRomShelf) => {
                return (
                    SubMenuStepResult::ToSubMenu(SubMenu::RomShelf(RomShelfState::open(
                        config, romdb, saves_dir,
                    ))),
                    Some(PauseSoundEvent::Confirm),
                );
            }
            Some(HomeActionKind::OpenNativeFileDialog) => {
                let res = open_rom_dialog_or_browser(
                    config,
                    explicit_config_path,
                    save_default_config,
                    true,
                    romdb,
                    saves_dir,
                    discovery_worker,
                );
                let sfx = match &res {
                    SubMenuStepResult::Action(_) | SubMenuStepResult::ToSubMenu(_) => {
                        Some(PauseSoundEvent::Confirm)
                    }
                    SubMenuStepResult::ToHome => Some(PauseSoundEvent::Back),
                    SubMenuStepResult::Stay => sound,
                };
                return (res, sfx);
            }
            Some(HomeActionKind::OpenSettings) => {
                return (
                    SubMenuStepResult::ToSubMenu(SubMenu::Settings {
                        selected: 0,
                        value_flash: 0,
                    }),
                    Some(PauseSoundEvent::Confirm),
                );
            }
            Some(HomeActionKind::ScanAndLinkRoms) => {
                return (
                    trigger_scan_and_open_library(
                        menu,
                        config,
                        favorites_valid,
                        recents_valid,
                        romdb,
                        saves_dir,
                        discovery_worker,
                    ),
                    Some(PauseSoundEvent::Confirm),
                );
            }
            None => {}
        }
    }

    (SubMenuStepResult::Stay, sound)
}

#[allow(clippy::too_many_arguments)]
fn trigger_scan_and_open_library(
    menu: &mut MenuState,
    config: &EmulatorConfig,
    favorites_valid: &mut Vec<bool>,
    recents_valid: &mut Vec<bool>,
    romdb: &RomDatabase,
    saves_dir: &Path,
    discovery_worker: Option<&mut DiscoveryWorker>,
) -> SubMenuStepResult {
    if let Some(worker) = discovery_worker {
        let started = worker.trigger_manual_scan(config);
        menu.is_scanning = worker.is_scanning();
        let mut shelf = RomShelfState::open(config, romdb, saves_dir);
        shelf.set_status(if started {
            "SCANNING ALL FOLDERS...".to_string()
        } else {
            "SCAN IN PROGRESS...".to_string()
        });
        SubMenuStepResult::ToSubMenu(SubMenu::RomShelf(shelf))
    } else {
        let roots = effective_manual_discovery_roots(config);
        let summary = run_discovery_scan(&roots, &default_rom_library_dir(), romdb);
        refresh_valid_lists(config, favorites_valid, recents_valid);
        menu.refresh_vault_count(config);
        let mut shelf = RomShelfState::open(config, romdb, saves_dir);
        shelf.set_status(format!(
            "+{} LINKED ({} HEALED)",
            summary.newly_linked, summary.healed_links
        ));
        SubMenuStepResult::ToSubMenu(SubMenu::RomShelf(shelf))
    }
}

#[allow(clippy::too_many_arguments)]
fn step_rom_shelf_input(
    shelf: &mut RomShelfState,
    input: &MenuInput,
    config: &mut EmulatorConfig,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
    favorites_valid: &mut Vec<bool>,
    recents_valid: &mut Vec<bool>,
    romdb: &RomDatabase,
    saves_dir: &Path,
    discovery_worker: Option<&mut DiscoveryWorker>,
) -> (SubMenuStepResult, Option<PauseSoundEvent>) {
    shelf.tick_status();
    let mut sound = None;

    let trigger_scan = input.scan_library || (shelf.header_action == Some(0) && input.confirm);
    if trigger_scan {
        shelf.header_action = None;
        if let Some(worker) = discovery_worker {
            let started = worker.trigger_manual_scan(config);
            shelf.set_status(if started {
                "SCANNING ALL FOLDERS...".to_string()
            } else {
                "SCAN IN PROGRESS...".to_string()
            });
        } else {
            let roots = effective_manual_discovery_roots(config);
            let summary = run_discovery_scan(&roots, &default_rom_library_dir(), romdb);
            refresh_valid_lists(config, favorites_valid, recents_valid);
            shelf.refresh_entries(config, romdb, saves_dir);
            shelf.set_status(format!(
                "+{} LINKED ({} HEALED)",
                summary.newly_linked, summary.healed_links
            ));
        }
        return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Confirm));
    }

    if !input.typed_text.is_empty() {
        let mut pushed_any = false;
        for ch in input.typed_text.chars() {
            if shelf.query.len() < 24
                && (ch.is_ascii_alphanumeric() || matches!(ch, ' ' | '-' | '.' | ':' | '_' | '/'))
            {
                shelf.query.push(ch);
                pushed_any = true;
            }
        }
        if pushed_any {
            shelf.header_action = None;
            shelf.selected = 0;
            shelf.scroll_offset = 0;
            shelf.refilter();
            sound = Some(PauseSoundEvent::Cursor);
        }
        if shelf.vkb.open {
            shelf.vkb.tick_blink();
            return (SubMenuStepResult::Stay, sound);
        }
    }

    if shelf.vkb.open {
        shelf.header_action = None;
        if input.toggle_vkb {
            shelf.vkb.close();
            shelf.search_focused = false;
            return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Back));
        }
        let prev_vkb_pos = (shelf.vkb.row, shelf.vkb.col);
        let prev_vkb_layout = shelf.vkb.layout;
        let vkb_sound = match shelf.vkb.step(
            VkbInput {
                up: input.up,
                down: input.down,
                left: input.left,
                right: input.right,
                confirm: input.confirm,
                back: input.back,
                select: input.select,
                space: input.vkb_space,
                backspace: input.backspace,
                submit: input.vkb_submit,
            },
            &mut shelf.query,
        ) {
            VkbOutcome::Edited => {
                shelf.selected = 0;
                shelf.scroll_offset = 0;
                shelf.refilter();
                Some(PauseSoundEvent::Cursor)
            }
            VkbOutcome::Submitted => {
                shelf.search_focused = false;
                Some(PauseSoundEvent::Confirm)
            }
            VkbOutcome::Closed => {
                shelf.search_focused = false;
                Some(PauseSoundEvent::Back)
            }
            VkbOutcome::None => {
                if (shelf.vkb.row, shelf.vkb.col) != prev_vkb_pos
                    || shelf.vkb.layout != prev_vkb_layout
                {
                    Some(PauseSoundEvent::Cursor)
                } else {
                    sound
                }
            }
        };
        return (SubMenuStepResult::Stay, vkb_sound);
    }

    if input.backspace && !shelf.query.is_empty() {
        shelf.query.pop();
        shelf.selected = 0;
        shelf.scroll_offset = 0;
        shelf.refilter();
        sound = Some(PauseSoundEvent::Cursor);
    }

    if input.toggle_vkb {
        shelf.header_action = None;
        shelf.vkb.open_with_mode(VkbMode::Search);
        shelf.search_focused = true;
        return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Confirm));
    }

    if let Some(h) = shelf.header_action {
        if input.left || input.right {
            shelf.header_action = Some(if h == 0 { 1 } else { 0 });
            return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Cursor));
        }
        if input.down || input.select {
            shelf.header_action = None;
            shelf.search_focused = true;
            return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Cursor));
        }
        if input.up {
            let count = shelf.filtered.len();
            if count > 0 {
                shelf.header_action = None;
                shelf.search_focused = false;
                shelf.selected = count - 1;
                shelf.scroll_offset = shelf.selected.saturating_sub(ROM_SHELF_VISIBLE_ROWS - 1);
                return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Cursor));
            }
            return (SubMenuStepResult::Stay, sound);
        }
        if input.confirm && h == 1 {
            let res = open_rom_dialog_or_browser(
                config,
                explicit_config_path,
                save_default_config,
                true,
                romdb,
                saves_dir,
                discovery_worker,
            );
            let sfx = match &res {
                SubMenuStepResult::Action(_) | SubMenuStepResult::ToSubMenu(_) => {
                    Some(PauseSoundEvent::Confirm)
                }
                SubMenuStepResult::ToHome => Some(PauseSoundEvent::Back),
                SubMenuStepResult::Stay => sound,
            };
            return (res, sfx);
        }
        if input.back {
            if !shelf.query.is_empty() {
                shelf.query.clear();
                shelf.selected = 0;
                shelf.scroll_offset = 0;
                shelf.refilter();
                return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Back));
            }
            shelf.header_action = None;
            return (SubMenuStepResult::ToHome, Some(PauseSoundEvent::Back));
        }
        return (SubMenuStepResult::Stay, sound);
    }

    if shelf.search_focused {
        if input.confirm {
            shelf.vkb.open_with_mode(VkbMode::Search);
            return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Confirm));
        }
        if input.down || input.select {
            shelf.search_focused = false;
            shelf.selected = 0;
            shelf.scroll_offset = 0;
            return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Cursor));
        }
        if input.up {
            shelf.search_focused = false;
            shelf.header_action = Some(0);
            return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Cursor));
        }
        if input.back {
            if !shelf.query.is_empty() {
                shelf.query.clear();
                shelf.selected = 0;
                shelf.scroll_offset = 0;
                shelf.refilter();
                return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Back));
            }
            shelf.search_focused = false;
            return (SubMenuStepResult::ToHome, Some(PauseSoundEvent::Back));
        }
        return (SubMenuStepResult::Stay, sound);
    }

    if input.up && shelf.selected == 0 {
        shelf.search_focused = true;
        return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Cursor));
    }

    let count = shelf.filtered.len();
    if count > 0 {
        let prev_sel = shelf.selected;
        if input.up && shelf.selected > 0 {
            shelf.selected -= 1;
            if shelf.selected < shelf.scroll_offset {
                shelf.scroll_offset = shelf.selected;
            }
        }
        if input.down || input.select {
            shelf.selected = (shelf.selected + 1) % count;
            if shelf.selected == 0 {
                shelf.scroll_offset = 0;
            } else if shelf.selected >= shelf.scroll_offset + ROM_SHELF_VISIBLE_ROWS {
                shelf.scroll_offset = shelf.selected.saturating_sub(ROM_SHELF_VISIBLE_ROWS - 1);
            }
        }
        if input.page_up && shelf.selected > 0 {
            shelf.selected = shelf.selected.saturating_sub(10);
            if shelf.selected < shelf.scroll_offset {
                shelf.scroll_offset = shelf.selected;
            }
        }
        if input.page_down {
            shelf.selected = (shelf.selected + 10).min(count - 1);
            if shelf.selected >= shelf.scroll_offset + ROM_SHELF_VISIBLE_ROWS {
                shelf.scroll_offset = shelf.selected.saturating_sub(ROM_SHELF_VISIBLE_ROWS - 1);
            }
        }
        if shelf.selected != prev_sel {
            sound = Some(PauseSoundEvent::Cursor);
        }
        if input.favorite && input.typed_text.is_empty() {
            if let Some(&entry_idx) = shelf.filtered.get(shelf.selected) {
                let path = shelf.entries[entry_idx].path.clone();
                let added = toggle_favorite(config, &path);
                persist_config_target(config, explicit_config_path, save_default_config);
                refresh_valid_lists(config, favorites_valid, recents_valid);
                shelf.entries[entry_idx].is_favorite = added;
                sound = Some(if added {
                    PauseSoundEvent::Confirm
                } else {
                    PauseSoundEvent::Back
                });
            }
        }
        if input.delete {
            if let Some(entry) = shelf.selected_entry().cloned() {
                match &entry.provenance {
                    RomProvenance::Symlink { .. } => {
                        let lib_dir = default_rom_library_dir();
                        if unlink_rom_from_library(Path::new(&entry.path), &lib_dir).is_ok() {
                            refresh_valid_lists(config, favorites_valid, recents_valid);
                            shelf.refresh_entries(config, romdb, saves_dir);
                            shelf.set_status("UNLINKED (ROM KEPT)".to_string());
                            sound = Some(PauseSoundEvent::Confirm);
                        } else {
                            shelf.set_status("UNLINK FAILED".to_string());
                            sound = Some(PauseSoundEvent::Error);
                        }
                    }
                    RomProvenance::VaultCopy => {
                        if let Ok(mut inspector) = CartridgeInspectorState::open_details(
                            &entry.path,
                            Some(shelf.clone()),
                            config,
                            romdb,
                            saves_dir,
                        ) {
                            if let Some(del_idx) = inspector
                                .available_actions()
                                .iter()
                                .position(|a| *a == InspectorAction::DeleteVaultCopy)
                            {
                                inspector.selected_action = del_idx;
                                inspector.confirm_delete = true;
                                inspector.status_message = Some("CONFIRM DELETE (OK)!".to_string());
                            }
                            return (
                                SubMenuStepResult::ToSubMenu(SubMenu::CartridgeInspector(
                                    inspector,
                                )),
                                Some(PauseSoundEvent::Confirm),
                            );
                        }
                    }
                    RomProvenance::Builtin => {
                        shelf.set_status("BUILT-IN CARTRIDGE".to_string());
                        sound = Some(PauseSoundEvent::Error);
                    }
                    RomProvenance::ExternalFile => {
                        shelf.set_status("EXTERNAL FILE (NOT LINK)".to_string());
                        sound = Some(PauseSoundEvent::Error);
                    }
                }
            }
        }
        if input.confirm {
            if let Some(entry) = shelf.selected_entry().cloned() {
                if entry.is_broken_link {
                    let lib_dir = default_rom_library_dir();
                    if let Some(healed) =
                        try_heal_broken_rom_link(Path::new(&entry.path), config, &lib_dir, romdb)
                    {
                        let healed_str = healed.to_string_lossy().to_string();
                        shelf.refresh_entries(config, romdb, saves_dir);
                        if !discover_save_slots(saves_dir, &healed_str).is_empty() {
                            if let Ok(inspector) = CartridgeInspectorState::open(
                                &healed_str,
                                Some(shelf.clone()),
                                config,
                                romdb,
                                saves_dir,
                            ) {
                                return (
                                    SubMenuStepResult::ToSubMenu(SubMenu::CartridgeInspector(
                                        inspector,
                                    )),
                                    Some(PauseSoundEvent::Confirm),
                                );
                            }
                        }
                        return (
                            SubMenuStepResult::Action(MenuAction::LoadRom {
                                path: healed_str,
                                resume_slot: None,
                            }),
                            Some(PauseSoundEvent::Confirm),
                        );
                    }
                    if let Ok(inspector) = CartridgeInspectorState::open(
                        &entry.path,
                        Some(shelf.clone()),
                        config,
                        romdb,
                        saves_dir,
                    ) {
                        return (
                            SubMenuStepResult::ToSubMenu(SubMenu::CartridgeInspector(inspector)),
                            Some(PauseSoundEvent::Confirm),
                        );
                    }
                    sound = Some(PauseSoundEvent::Error);
                } else {
                    if !discover_save_slots(saves_dir, &entry.path).is_empty() {
                        if let Ok(inspector) = CartridgeInspectorState::open(
                            &entry.path,
                            Some(shelf.clone()),
                            config,
                            romdb,
                            saves_dir,
                        ) {
                            return (
                                SubMenuStepResult::ToSubMenu(SubMenu::CartridgeInspector(
                                    inspector,
                                )),
                                Some(PauseSoundEvent::Confirm),
                            );
                        }
                    }
                    return (
                        SubMenuStepResult::Action(MenuAction::LoadRom {
                            path: entry.path,
                            resume_slot: None,
                        }),
                        Some(PauseSoundEvent::Confirm),
                    );
                }
            }
        }
        if input.right {
            if let Some(entry) = shelf.selected_entry() {
                let path = entry.path.clone();
                if let Ok(inspector) = CartridgeInspectorState::open_details(
                    &path,
                    Some(shelf.clone()),
                    config,
                    romdb,
                    saves_dir,
                ) {
                    return (
                        SubMenuStepResult::ToSubMenu(SubMenu::CartridgeInspector(inspector)),
                        Some(PauseSoundEvent::Confirm),
                    );
                }
            }
        }
    }

    if input.back {
        if !shelf.query.is_empty() {
            shelf.query.clear();
            shelf.selected = 0;
            shelf.scroll_offset = 0;
            shelf.refilter();
            return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Back));
        }
        return (SubMenuStepResult::ToHome, Some(PauseSoundEvent::Back));
    }

    (SubMenuStepResult::Stay, sound)
}

#[allow(clippy::too_many_arguments)]
fn step_cartridge_inspector_input(
    state: &mut CartridgeInspectorState,
    input: &MenuInput,
    config: &mut EmulatorConfig,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
    favorites_valid: &mut Vec<bool>,
    recents_valid: &mut Vec<bool>,
    romdb: &RomDatabase,
    saves_dir: &Path,
) -> (SubMenuStepResult, Option<PauseSoundEvent>) {
    let mut sound = None;
    let actions = state.available_actions();
    let action_count = actions.len();
    if action_count > 0 {
        let prev_action = state.selected_action;
        if input.up {
            state.selected_action = if state.selected_action == 0 {
                action_count - 1
            } else {
                state.selected_action - 1
            };
            state.confirm_delete = false;
            state.status_message = None;
        }
        if input.down || input.select {
            state.selected_action = (state.selected_action + 1) % action_count;
            state.confirm_delete = false;
            state.status_message = None;
        }
        if state.selected_action != prev_action {
            sound = Some(PauseSoundEvent::Cursor);
        }
    }

    let current_action = actions.get(state.selected_action).copied();
    if state.info.existing_slots.len() > 1 {
        let num_slots = state.info.existing_slots.len();
        let cycle_prev =
            input.page_up || (current_action == Some(InspectorAction::ResumeSlot) && input.left);
        let cycle_next =
            input.page_down || (current_action == Some(InspectorAction::ResumeSlot) && input.right);
        if cycle_prev {
            state.slot_index = (state.slot_index + num_slots - 1) % num_slots;
            state.reload_thumbnail(saves_dir);
            sound = Some(PauseSoundEvent::Cursor);
        } else if cycle_next {
            state.slot_index = (state.slot_index + 1) % num_slots;
            state.reload_thumbnail(saves_dir);
            sound = Some(PauseSoundEvent::Cursor);
        }
    }

    let mut do_toggle_fav = input.favorite;
    if input.confirm {
        match current_action {
            Some(InspectorAction::ResumeSlot) => {
                return (
                    SubMenuStepResult::Action(MenuAction::LoadRom {
                        path: state.info.path.clone(),
                        resume_slot: state.current_slot(),
                    }),
                    Some(PauseSoundEvent::Confirm),
                );
            }
            Some(InspectorAction::StartFresh) => {
                return (
                    SubMenuStepResult::Action(MenuAction::LoadRom {
                        path: state.info.path.clone(),
                        resume_slot: None,
                    }),
                    Some(PauseSoundEvent::Confirm),
                );
            }
            Some(InspectorAction::ToggleFavorite) => do_toggle_fav = true,
            Some(InspectorAction::ShowDetails) => {
                state.detail_view = true;
                state.selected_action = 0;
                state.confirm_delete = false;
                state.status_message = None;
                sound = Some(PauseSoundEvent::Confirm);
            }
            Some(InspectorAction::LinkToLibrary) => {
                let lib_dir = default_rom_library_dir();
                match link_rom_or_pack_to_library(Path::new(&state.info.path), &lib_dir) {
                    Ok(link_paths) if !link_paths.is_empty() => {
                        let new_str = link_paths[0].to_string_lossy().to_string();
                        let _ = state.reload_from_path(&new_str, config, romdb, saves_dir);
                        state.status_message = Some(if link_paths.len() > 1 {
                            format!("+{} LINKED TO VAULT", link_paths.len())
                        } else {
                            "LINKED TO VAULT".to_string()
                        });
                        if let Some(ref mut shelf) = state.return_to_shelf {
                            shelf.refresh_entries(config, romdb, saves_dir);
                        }
                        sound = Some(PauseSoundEvent::Confirm);
                    }
                    Ok(_) | Err(_) => {
                        state.status_message = Some("LINK FAILED".to_string());
                        sound = Some(PauseSoundEvent::Error);
                    }
                }
            }
            Some(InspectorAction::ConsolidateCopy) => {
                let lib_dir = default_rom_library_dir();
                match consolidate_link_in_library(Path::new(&state.info.path), &lib_dir) {
                    Ok(copy_path) => {
                        let new_str = copy_path.to_string_lossy().to_string();
                        let _ = state.reload_from_path(&new_str, config, romdb, saves_dir);
                        state.status_message = Some("COPIED TO VAULT".to_string());
                        if let Some(ref mut shelf) = state.return_to_shelf {
                            shelf.refresh_entries(config, romdb, saves_dir);
                        }
                        sound = Some(PauseSoundEvent::Confirm);
                    }
                    Err(_) => {
                        state.status_message = Some("COPY FAILED".to_string());
                        sound = Some(PauseSoundEvent::Error);
                    }
                }
            }
            Some(InspectorAction::UnlinkFromLibrary) => {
                let lib_dir = default_rom_library_dir();
                match unlink_rom_from_library(Path::new(&state.info.path), &lib_dir) {
                    Ok(()) => {
                        refresh_valid_lists(config, favorites_valid, recents_valid);
                        let next = if let Some(mut shelf) = state.return_to_shelf.take() {
                            shelf.refresh_entries(config, romdb, saves_dir);
                            shelf.set_status("UNLINKED (ROM KEPT)".to_string());
                            SubMenuStepResult::ToSubMenu(SubMenu::RomShelf(shelf))
                        } else {
                            SubMenuStepResult::ToHome
                        };
                        return (next, Some(PauseSoundEvent::Confirm));
                    }
                    Err(_) => {
                        state.status_message = Some("UNLINK FAILED".to_string());
                        sound = Some(PauseSoundEvent::Error);
                    }
                }
            }
            Some(InspectorAction::DeleteVaultCopy) => {
                if !state.confirm_delete {
                    state.confirm_delete = true;
                    state.status_message = Some("CONFIRM DELETE (OK)!".to_string());
                    sound = Some(PauseSoundEvent::Confirm);
                } else {
                    let lib_dir = default_rom_library_dir();
                    match delete_vault_copy_from_library(Path::new(&state.info.path), &lib_dir) {
                        Ok(()) => {
                            refresh_valid_lists(config, favorites_valid, recents_valid);
                            let next = if let Some(mut shelf) = state.return_to_shelf.take() {
                                shelf.refresh_entries(config, romdb, saves_dir);
                                shelf.set_status("DELETED VAULT COPY".to_string());
                                SubMenuStepResult::ToSubMenu(SubMenu::RomShelf(shelf))
                            } else {
                                SubMenuStepResult::ToHome
                            };
                            return (next, Some(PauseSoundEvent::Confirm));
                        }
                        Err(_) => {
                            state.confirm_delete = false;
                            state.status_message = Some("DELETE FAILED".to_string());
                            sound = Some(PauseSoundEvent::Error);
                        }
                    }
                }
            }
            Some(InspectorAction::HealBrokenLinks) => {
                let lib_dir = default_rom_library_dir();
                let roots = effective_manual_discovery_roots(config);
                let _ = run_discovery_scan(&roots, &lib_dir, romdb);
                let path = state.info.path.clone();
                let _ = state.reload_from_path(&path, config, romdb, saves_dir);
                if state.info.is_broken_link {
                    state.status_message = Some("TARGET MISSING".to_string());
                    sound = Some(PauseSoundEvent::Error);
                } else {
                    state.status_message = Some("LINK HEALED!".to_string());
                    if let Some(ref mut shelf) = state.return_to_shelf {
                        shelf.refresh_entries(config, romdb, saves_dir);
                    }
                    sound = Some(PauseSoundEvent::Confirm);
                }
            }
            Some(InspectorAction::Back) | None => {
                let next = if let Some(shelf) = state.return_to_shelf.take() {
                    SubMenuStepResult::ToSubMenu(SubMenu::RomShelf(shelf))
                } else {
                    SubMenuStepResult::ToHome
                };
                return (next, Some(PauseSoundEvent::Back));
            }
        }
    }

    if do_toggle_fav {
        let added = toggle_favorite(config, &state.info.path);
        state.info.is_favorite = added;
        if let Some(ref mut shelf) = state.return_to_shelf {
            if let Some(entry) = shelf.entries.iter_mut().find(|e| e.path == state.info.path) {
                entry.is_favorite = added;
            }
        }
        persist_config_target(config, explicit_config_path, save_default_config);
        refresh_valid_lists(config, favorites_valid, recents_valid);
        sound = Some(if added {
            PauseSoundEvent::Confirm
        } else {
            PauseSoundEvent::Back
        });
    }

    if input.back {
        let next = if let Some(shelf) = state.return_to_shelf.take() {
            SubMenuStepResult::ToSubMenu(SubMenu::RomShelf(shelf))
        } else {
            SubMenuStepResult::ToHome
        };
        return (next, Some(PauseSoundEvent::Back));
    }

    (SubMenuStepResult::Stay, sound)
}

fn add_watch_directory_and_persist(
    config: &mut EmulatorConfig,
    folder: &Path,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
) -> bool {
    let new_canon = fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
    let already_present = config.watch_directories.iter().any(|existing| {
        let p = Path::new(existing);
        fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()) == new_canon
    });
    if !already_present {
        config
            .watch_directories
            .push(folder.to_string_lossy().to_string());
        persist_config_target(config, explicit_config_path, save_default_config);
    }
    !already_present
}

#[allow(clippy::too_many_arguments)]
fn step_rom_library_input(
    state: &mut RomLibraryState,
    input: &MenuInput,
    config: &mut EmulatorConfig,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
    romdb: &RomDatabase,
    discovery_worker: Option<&mut DiscoveryWorker>,
) -> SubMenuStepResult {
    if state.status_timer > 0 {
        state.status_timer -= 1;
        if state.status_timer == 0 {
            state.status_message = None;
        }
    }

    if input.up {
        state.selected = if state.selected == 0 {
            9
        } else {
            state.selected - 1
        };
    }
    if input.down || input.select {
        state.selected = (state.selected + 1) % 10;
    }

    if input.delete && state.selected == 2 {
        config.watch_directories.clear();
        persist_config_target(config, explicit_config_path, save_default_config);
        state.status_message = Some("WATCH FOLDERS CLEARED".to_string());
        state.status_timer = 300;
        return SubMenuStepResult::Stay;
    }

    if input.confirm {
        match rom_library_action(state.selected) {
            Some(RomLibraryAction::ToggleAutoDiscover) => {
                config.auto_discover_roms = !config.auto_discover_roms;
                persist_config_target(config, explicit_config_path, save_default_config);
                let msg = if config.auto_discover_roms {
                    if let Some(worker) = discovery_worker {
                        worker.trigger_scan(config);
                        "AUTO ON (SCANNING)".to_string()
                    } else {
                        let summary = run_discovery_scan(
                            &effective_discovery_roots(config),
                            &default_rom_library_dir(),
                            romdb,
                        );
                        format!("AUTO ON (+{} LINKED)", summary.newly_linked)
                    }
                } else {
                    "AUTO-DISCOVER OFF".to_string()
                };
                state.status_message = Some(msg);
                state.status_timer = 300;
            }
            Some(RomLibraryAction::ScanNow) => {
                let msg = if let Some(worker) = discovery_worker {
                    worker.trigger_manual_scan(config);
                    "SCANNING FOLDERS...".to_string()
                } else {
                    let summary = run_discovery_scan(
                        &effective_manual_discovery_roots(config),
                        &default_rom_library_dir(),
                        romdb,
                    );
                    format!(
                        "+{} LINKED, {} HEALED",
                        summary.newly_linked, summary.healed_links
                    )
                };
                state.status_message = Some(msg);
                state.status_timer = 300;
            }
            Some(RomLibraryAction::AddWatchFolder) => {
                if let Some(picked) =
                    pick_rom_folder(config.rom_directory.as_deref().map(Path::new))
                {
                    add_watch_directory_and_persist(
                        config,
                        &picked,
                        explicit_config_path,
                        save_default_config,
                    );
                    let msg = if let Some(worker) = discovery_worker {
                        worker.trigger_scan(config);
                        "WATCHED (SCANNING)".to_string()
                    } else {
                        let summary =
                            run_discovery_scan(&[picked], &default_rom_library_dir(), romdb);
                        format!("WATCHED (+{} LINKED)", summary.newly_linked)
                    };
                    state.status_message = Some(msg);
                    state.status_timer = 300;
                } else {
                    return SubMenuStepResult::ToSubMenu(SubMenu::FolderSetup {
                        browser: FileBrowser::new(config.rom_directory.as_deref()),
                        return_to: FolderSetupReturn::WatchFolder,
                    });
                }
            }
            Some(RomLibraryAction::Import(mode)) => {
                return SubMenuStepResult::ToSubMenu(SubMenu::RomImport {
                    browser: FileBrowser::new_import_source(config.rom_directory.as_deref()),
                    mode,
                });
            }
            Some(RomLibraryAction::CleanBrokenLinks) => {
                let removed = prune_broken_links(&default_rom_library_dir());
                state.status_message = Some(format!("REMOVED {removed} BROKEN LINKS"));
                state.status_timer = 300;
            }
            Some(RomLibraryAction::RestoreDismissed) => {
                let restored = restore_dismissed_roms(&default_rom_library_dir());
                state.status_message = Some(format!("RESTORED {restored} DISMISSED"));
                state.status_timer = 300;
            }
            Some(RomLibraryAction::RevealLibraryFolder) => {
                let ok = reveal_local_folder(&default_rom_library_dir());
                state.status_message = Some(if ok {
                    "OPENED LIBRARY FOLDER".to_string()
                } else {
                    "LIBRARY FOLDER READY".to_string()
                });
                state.status_timer = 300;
            }
            Some(RomLibraryAction::ChooseActiveFolder) => {
                if let Some(picked) =
                    pick_rom_folder(config.rom_directory.as_deref().map(Path::new))
                {
                    config.rom_directory = Some(picked.to_string_lossy().to_string());
                    persist_config_target(config, explicit_config_path, save_default_config);
                    state.status_message = Some("FOLDER UPDATED".to_string());
                    state.status_timer = 300;
                } else {
                    return SubMenuStepResult::ToSubMenu(SubMenu::FolderSetup {
                        browser: FileBrowser::new(config.rom_directory.as_deref()),
                        return_to: FolderSetupReturn::RomLibrary,
                    });
                }
            }
            Some(RomLibraryAction::Back) => {
                return SubMenuStepResult::ToSubMenu(SubMenu::Settings {
                    selected: SETTINGS_IDX_VAULT,
                    value_flash: 0,
                });
            }
            None => {}
        }
    } else if input.back {
        return SubMenuStepResult::ToSubMenu(SubMenu::Settings {
            selected: SETTINGS_IDX_VAULT,
            value_flash: 0,
        });
    }

    SubMenuStepResult::Stay
}

#[allow(clippy::too_many_arguments)]
fn step_settings_input(
    selected: &mut usize,
    value_flash: &mut u8,
    input: &MenuInput,
    config: &mut EmulatorConfig,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
    crt_enabled: &mut bool,
    barrel_distortion: &mut bool,
    audio_volume: &mut u32,
    glass_intensity: &mut u8,
    mut crt_tables: Option<&mut CrtTableRefs<'_>>,
    in_pause: bool,
) -> (
    SubMenuStepResult,
    Option<PauseSoundEvent>,
    Option<(OsdType, i32)>,
) {
    let mut sound = None;
    let mut osd = None;
    if input.up {
        *selected = if *selected == 0 {
            SETTINGS_IDX_BACK
        } else {
            *selected - 1
        };
        sound = Some(PauseSoundEvent::Cursor);
    }
    if input.down || input.select {
        *selected = (*selected + 1) % SETTING_ROWS.len();
        sound = Some(PauseSoundEvent::Cursor);
    }
    let slider_active = input.slider_set_pct.is_some() && matches!(*selected, 3 | 4);
    if input.confirm || input.left || input.right || slider_active {
        match *selected {
            SETTINGS_IDX_TV_STYLE => {
                let next_theme = if input.left {
                    config.tv_cabinet_theme.prev()
                } else {
                    config.tv_cabinet_theme.next()
                };
                config.set_tv_cabinet_theme_persisted(next_theme);
                persist_config_target(config, explicit_config_path, save_default_config);
                *value_flash = 8;
                sound = Some(PauseSoundEvent::Confirm);
            }
            1 => {
                let next_preset = if input.left {
                    config.video_filter_preset().prev()
                } else {
                    config.video_filter_preset().next()
                };
                config.set_video_filter_preset_persisted(next_preset);
                *crt_enabled = config.crt_enabled;
                if let Some(ref mut crt_tables) = crt_tables {
                    *crt_tables.ca_table = build_ca_table_for_signal(
                        SCREEN_W,
                        SCREEN_H,
                        *glass_intensity,
                        config.crt_config.signal_mode,
                    );
                }
                persist_config_target(config, explicit_config_path, save_default_config);
                *value_flash = 8;
                osd = Some((OsdType::FilterPreset(next_preset), 0));
                sound = Some(PauseSoundEvent::Confirm);
            }
            2 => {
                *barrel_distortion = !*barrel_distortion;
                config.barrel_distortion = *barrel_distortion;
                persist_config_target(config, explicit_config_path, save_default_config);
                sound = Some(PauseSoundEvent::Confirm);
            }
            3 => {
                if let Some(pct) = input.slider_set_pct {
                    *glass_intensity = pct.min(100);
                } else if (input.right || input.confirm) && *glass_intensity < 100 {
                    *glass_intensity = (*glass_intensity + 5).min(100);
                } else if input.left {
                    *glass_intensity = glass_intensity.saturating_sub(5);
                }
                config.glass_intensity = *glass_intensity;
                if let Some(ref mut crt_tables) = crt_tables {
                    *crt_tables.ca_table = build_ca_table_for_signal(
                        SCREEN_W,
                        SCREEN_H,
                        *glass_intensity,
                        config.crt_config.signal_mode,
                    );
                    *crt_tables.ghost_alpha_table = build_ghost_alpha_table(*glass_intensity);
                }
                persist_config_target(config, explicit_config_path, save_default_config);
                *value_flash = 8;
                osd = Some((OsdType::Glass, *glass_intensity as i32));
                sound = Some(PauseSoundEvent::Confirm);
            }
            4 => {
                if let Some(pct) = input.slider_set_pct {
                    *audio_volume = pct.min(100) as u32;
                } else if (input.right || input.confirm) && *audio_volume < 100 {
                    *audio_volume = (*audio_volume + 5).min(100);
                } else if input.left {
                    *audio_volume = audio_volume.saturating_sub(5);
                }
                config.audio_volume = *audio_volume;
                persist_config_target(config, explicit_config_path, save_default_config);
                *value_flash = 8;
                osd = Some((
                    OsdType::Volume {
                        muted: *audio_volume == 0,
                    },
                    *audio_volume as i32,
                ));
                sound = Some(PauseSoundEvent::Confirm);
            }
            5 => {
                config.region = if config.region == "pal" {
                    "ntsc".to_string()
                } else {
                    "pal".to_string()
                };
                persist_config_target(config, explicit_config_path, save_default_config);
                sound = Some(PauseSoundEvent::Confirm);
            }
            SETTINGS_IDX_CRT_SETTINGS => {
                return (
                    SubMenuStepResult::ToSubMenu(SubMenu::CrtSettings {
                        selected: 0,
                        tables_dirty: false,
                        value_flash: 0,
                    }),
                    Some(PauseSoundEvent::Confirm),
                    osd,
                );
            }
            SETTINGS_IDX_INPUT => {
                if input.left || input.right {
                    let next_preset = match config.input_bindings.controller_p1.layout_preset() {
                        ControllerLayoutPreset::DirectAb => ControllerLayoutPreset::AltBy,
                        ControllerLayoutPreset::AltBy | ControllerLayoutPreset::Custom => {
                            ControllerLayoutPreset::DirectAb
                        }
                    };
                    config
                        .input_bindings
                        .controller_p1
                        .apply_layout_preset(next_preset);
                    config
                        .input_bindings
                        .controller_p2
                        .apply_layout_preset(next_preset);
                    config.controller_ab_default_applied = true;
                    persist_config_target(config, explicit_config_path, save_default_config);
                    *value_flash = 8;
                    sound = Some(PauseSoundEvent::Confirm);
                } else {
                    return (
                        SubMenuStepResult::ToSubMenu(SubMenu::InputSettings(InputSettingsState {
                            tab: 0,
                            selected: 0,
                            waiting_for_input: false,
                            bindings: config.input_bindings.clone(),
                            conflict_message: None,
                            conflict_timer: 0,
                        })),
                        Some(PauseSoundEvent::Confirm),
                        osd,
                    );
                }
            }
            8 => {
                config.check_for_updates = !config.check_for_updates;
                persist_config_target(config, explicit_config_path, save_default_config);
                sound = Some(PauseSoundEvent::Confirm);
            }
            SETTINGS_IDX_VAULT => {
                if in_pause {
                    return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Error), osd);
                }
                return (
                    SubMenuStepResult::ToSubMenu(SubMenu::RomLibrary(RomLibraryState::new(0))),
                    Some(PauseSoundEvent::Confirm),
                    osd,
                );
            }
            SETTINGS_IDX_BACK if input.confirm => {
                return (SubMenuStepResult::ToHome, Some(PauseSoundEvent::Back), osd);
            }
            _ => {}
        }
    } else if input.back {
        return (SubMenuStepResult::ToHome, Some(PauseSoundEvent::Back), osd);
    }

    (SubMenuStepResult::Stay, sound, osd)
}

fn rebuild_all_crt_tables(
    config: &EmulatorConfig,
    glass_intensity: u8,
    crt_tables: &mut CrtTableRefs<'_>,
) {
    *crt_tables.vignette_table =
        build_vignette_table_with_strength(config.crt_config.vignette_strength);
    *crt_tables.distortion_table =
        build_distortion_table_with_curvature(config.crt_config.curvature_strength);
    *crt_tables.packed_distortion_table =
        PackedDistortionTable::from_distortion_table(crt_tables.distortion_table);
    let left8_dt =
        build_left_crop8_distortion_table_with_curvature(config.crt_config.curvature_strength);
    *crt_tables.packed_distortion_left8_table =
        PackedDistortionTable::from_distortion_table(&left8_dt);
    *crt_tables.sv_table = build_sv_table(
        crt_tables.vignette_table,
        config.crt_config.scanline_intensity,
    );
    *crt_tables.mask_table = build_mask_table(
        &config.crt_config.mask_mode,
        config.crt_config.mask_intensity,
    );
    *crt_tables.mask_tile = build_mask_tile(
        &config.crt_config.mask_mode,
        config.crt_config.mask_intensity,
    );
    *crt_tables.ca_table = build_ca_table_for_signal(
        SCREEN_W,
        SCREEN_H,
        glass_intensity,
        config.crt_config.signal_mode,
    );
    *crt_tables.ghost_alpha_table = build_ghost_alpha_table(glass_intensity);
}

#[allow(clippy::too_many_arguments)]
fn step_crt_settings_input(
    selected: &mut usize,
    tables_dirty: &mut bool,
    value_flash: &mut u8,
    input: &MenuInput,
    config: &mut EmulatorConfig,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
    crt_enabled: &mut bool,
    barrel_distortion: &mut bool,
    glass_intensity: &mut u8,
    mut crt_tables: Option<&mut CrtTableRefs<'_>>,
) -> (
    SubMenuStepResult,
    Option<PauseSoundEvent>,
    Option<(OsdType, i32)>,
) {
    let mut sound = None;
    let mut osd = None;
    if input.up {
        *selected = if *selected == 0 {
            CRT_SETTING_ROWS.len() - 1
        } else {
            *selected - 1
        };
        sound = Some(PauseSoundEvent::Cursor);
    }
    if input.down || input.select {
        *selected = (*selected + 1) % CRT_SETTING_ROWS.len();
        sound = Some(PauseSoundEvent::Cursor);
    }
    if input.confirm && *selected == CRT_IDX_RESET {
        config.reset_crt_defaults();
        *crt_enabled = config.crt_enabled;
        *barrel_distortion = config.barrel_distortion;
        *glass_intensity = config.glass_intensity;
        if let Some(ref mut crt_tables) = crt_tables {
            rebuild_all_crt_tables(config, *glass_intensity, crt_tables);
            *tables_dirty = false;
        } else {
            *tables_dirty = true;
        }
        persist_config_target(config, explicit_config_path, save_default_config);
        *value_flash = 8;
        osd = Some((OsdType::FilterPreset(config.video_filter_preset()), 0));
        return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Confirm), osd);
    }
    let is_slider_row = matches!(*selected, 1..=7 | 9..=11);
    let adjust_text_on_confirm = input.confirm && (*selected == 0 || *selected == 8);
    let slider_set = if is_slider_row {
        input.slider_set_pct
    } else {
        None
    };
    if (input.left || input.right || adjust_text_on_confirm || slider_set.is_some())
        && *selected <= 11
    {
        let step_right = input.right || adjust_text_on_confirm;
        let delta: i16 = if step_right { 5 } else { -5 };
        match *selected {
            0 => {
                let next_preset = if step_right {
                    config.video_filter_preset().next()
                } else {
                    config.video_filter_preset().prev()
                };
                config.set_video_filter_preset_persisted(next_preset);
                *crt_enabled = config.crt_enabled;
                if let Some(ref mut crt_tables) = crt_tables {
                    *crt_tables.ca_table = build_ca_table_for_signal(
                        SCREEN_W,
                        SCREEN_H,
                        *glass_intensity,
                        config.crt_config.signal_mode,
                    );
                }
                osd = Some((OsdType::FilterPreset(next_preset), 0));
            }
            1 => {
                config.crt_config.scanline_intensity =
                    slider_set.map(|p| p.min(100)).unwrap_or_else(|| {
                        (config.crt_config.scanline_intensity as i16 + delta).clamp(0, 100) as u8
                    });
                if let Some(ref mut crt_tables) = crt_tables {
                    apply_scanline_intensity_change(
                        crt_tables.sv_table,
                        crt_tables.vignette_table,
                        config.crt_config.scanline_intensity,
                    );
                }
                *tables_dirty = true;
                osd = Some((
                    OsdType::Scanlines,
                    config.crt_config.scanline_intensity as i32,
                ));
            }
            2 => {
                config.crt_config.phosphor_warmth =
                    slider_set.map(|p| p.min(100)).unwrap_or_else(|| {
                        (config.crt_config.phosphor_warmth as i16 + delta).clamp(0, 100) as u8
                    });
                *tables_dirty = true;
                osd = Some((OsdType::Phosphor, config.crt_config.phosphor_warmth as i32));
            }
            3 => {
                config.crt_config.glow_intensity =
                    slider_set.map(|p| p.min(100)).unwrap_or_else(|| {
                        (config.crt_config.glow_intensity as i16 + delta).clamp(0, 100) as u8
                    });
                osd = Some((OsdType::CrtGlow, config.crt_config.glow_intensity as i32));
            }
            4 => {
                config.crt_config.vignette_strength =
                    slider_set.map(|p| p.min(100)).unwrap_or_else(|| {
                        (config.crt_config.vignette_strength as i16 + delta).clamp(0, 100) as u8
                    });
                if let Some(ref mut crt_tables) = crt_tables {
                    apply_vignette_strength_change(
                        crt_tables.sv_table,
                        crt_tables.vignette_table,
                        config.crt_config.vignette_strength,
                        config.crt_config.scanline_intensity,
                    );
                }
                *tables_dirty = true;
            }
            5 => {
                config.crt_config.blur_amount =
                    slider_set.map(|p| p.min(100)).unwrap_or_else(|| {
                        (config.crt_config.blur_amount as i16 + delta).clamp(0, 100) as u8
                    });
                *tables_dirty = true;
            }
            6 => {
                config.crt_config.curvature_strength =
                    slider_set.map(|p| p.min(100)).unwrap_or_else(|| {
                        (config.crt_config.curvature_strength as i16 + delta).clamp(0, 100) as u8
                    });
                if config.crt_config.curvature_strength > 0 && !*barrel_distortion {
                    *barrel_distortion = true;
                    config.barrel_distortion = true;
                }
                *tables_dirty = true;
                osd = Some((
                    OsdType::Curvature,
                    config.crt_config.curvature_strength as i32,
                ));
            }
            7 => {
                *glass_intensity = slider_set
                    .map(|p| p.min(100))
                    .unwrap_or_else(|| (*glass_intensity as i16 + delta).clamp(0, 100) as u8);
                config.glass_intensity = *glass_intensity;
                if let Some(ref mut crt_tables) = crt_tables {
                    *crt_tables.ca_table = build_ca_table_for_signal(
                        SCREEN_W,
                        SCREEN_H,
                        *glass_intensity,
                        config.crt_config.signal_mode,
                    );
                    *crt_tables.ghost_alpha_table = build_ghost_alpha_table(*glass_intensity);
                }
                osd = Some((OsdType::Glass, *glass_intensity as i32));
            }
            8 => {
                config.crt_config.mask_mode = match config.crt_config.mask_mode {
                    CrtMaskMode::Off => {
                        if step_right {
                            CrtMaskMode::ShadowMask
                        } else {
                            CrtMaskMode::SlotMask
                        }
                    }
                    CrtMaskMode::ShadowMask => {
                        if step_right {
                            CrtMaskMode::ApertureGrille
                        } else {
                            CrtMaskMode::Off
                        }
                    }
                    CrtMaskMode::ApertureGrille => {
                        if step_right {
                            CrtMaskMode::SlotMask
                        } else {
                            CrtMaskMode::ShadowMask
                        }
                    }
                    CrtMaskMode::SlotMask => {
                        if step_right {
                            CrtMaskMode::Off
                        } else {
                            CrtMaskMode::ApertureGrille
                        }
                    }
                };
                if let Some(ref mut crt_tables) = crt_tables {
                    *crt_tables.mask_table = build_mask_table(
                        &config.crt_config.mask_mode,
                        config.crt_config.mask_intensity,
                    );
                    *crt_tables.mask_tile = build_mask_tile(
                        &config.crt_config.mask_mode,
                        config.crt_config.mask_intensity,
                    );
                }
                *tables_dirty = true;
            }
            9 => {
                config.crt_config.mask_intensity =
                    slider_set.map(|p| p.min(100)).unwrap_or_else(|| {
                        (config.crt_config.mask_intensity as i16 + delta).clamp(0, 100) as u8
                    });
                if let Some(ref mut crt_tables) = crt_tables {
                    *crt_tables.mask_table = build_mask_table(
                        &config.crt_config.mask_mode,
                        config.crt_config.mask_intensity,
                    );
                    *crt_tables.mask_tile = build_mask_tile(
                        &config.crt_config.mask_mode,
                        config.crt_config.mask_intensity,
                    );
                }
                *tables_dirty = true;
            }
            10 => {
                config.crt_config.brightness = slider_set
                    .map(|p| (p.min(100) as i16 - 50).clamp(-50, 50) as i8)
                    .unwrap_or_else(|| {
                        (config.crt_config.brightness as i16 + delta).clamp(-50, 50) as i8
                    });
                osd = Some((OsdType::Brightness, config.crt_config.brightness as i32));
            }
            11 => {
                config.crt_config.contrast = slider_set
                    .map(|p| (p.min(100) as i16 - 50).clamp(-50, 50) as i8)
                    .unwrap_or_else(|| {
                        (config.crt_config.contrast as i16 + delta).clamp(-50, 50) as i8
                    });
                osd = Some((OsdType::Contrast, config.crt_config.contrast as i32));
            }
            _ => {}
        }
        persist_config_target(config, explicit_config_path, save_default_config);
        *value_flash = 8;
        sound = Some(PauseSoundEvent::Confirm);
    }

    if input.back || (input.confirm && *selected == CRT_IDX_BACK) {
        if *tables_dirty {
            if let Some(ref mut crt_tables) = crt_tables {
                rebuild_all_crt_tables(config, *glass_intensity, crt_tables);
                *tables_dirty = false;
            }
        }
        return (
            SubMenuStepResult::ToSubMenu(SubMenu::Settings {
                selected: SETTINGS_IDX_CRT_SETTINGS,
                value_flash: 0,
            }),
            Some(PauseSoundEvent::Back),
            osd,
        );
    }

    (SubMenuStepResult::Stay, sound, osd)
}

#[derive(Debug, PartialEq, Eq)]
enum InputSettingsStepOutcome {
    Stay,
    StartRebind,
    ExitToSettings,
}

fn step_input_settings_nav(
    state: &mut InputSettingsState,
    input: &MenuInput,
    config: &mut EmulatorConfig,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
) -> (InputSettingsStepOutcome, Option<PauseSoundEvent>) {
    let reset_idx = if state.tab < 2 { 10 } else { 8 };
    let back_idx = if state.tab < 2 { 11 } else { 9 };
    let mut sound = None;

    if input.up && state.selected > 0 {
        state.selected -= 1;
        sound = Some(PauseSoundEvent::Cursor);
    }
    if input.down && state.selected < back_idx {
        state.selected += 1;
        sound = Some(PauseSoundEvent::Cursor);
    }

    let preset_active = state.tab >= 2 && state.selected == 0;
    let deadzone_active = state.tab >= 2 && state.selected == 7;
    if preset_active && (input.confirm || input.left || input.right) {
        let ctrl = if state.tab == 2 {
            &mut state.bindings.controller_p1
        } else {
            &mut state.bindings.controller_p2
        };
        let next_preset = match ctrl.layout_preset() {
            ControllerLayoutPreset::DirectAb => ControllerLayoutPreset::AltBy,
            ControllerLayoutPreset::AltBy | ControllerLayoutPreset::Custom => {
                ControllerLayoutPreset::DirectAb
            }
        };
        ctrl.apply_layout_preset(next_preset);
        config.input_bindings = state.bindings.clone();
        config.controller_ab_default_applied = true;
        persist_config_target(config, explicit_config_path, save_default_config);
        return (
            InputSettingsStepOutcome::Stay,
            Some(PauseSoundEvent::Confirm),
        );
    }

    if input.select {
        state.tab = (state.tab + 1) % 4;
        state.selected = 0;
        sound = Some(PauseSoundEvent::Cursor);
    } else if input.left && state.tab > 0 && !deadzone_active && !preset_active {
        state.tab -= 1;
        state.selected = 0;
        sound = Some(PauseSoundEvent::Cursor);
    } else if input.right && state.tab < 3 && !deadzone_active && !preset_active {
        state.tab += 1;
        state.selected = 0;
        sound = Some(PauseSoundEvent::Cursor);
    } else if deadzone_active && (input.left || input.right) {
        let deadzone = if state.tab == 2 {
            &mut state.bindings.controller_p1.deadzone
        } else {
            &mut state.bindings.controller_p2.deadzone
        };
        if input.left {
            *deadzone = (*deadzone - 0.05).max(0.10);
        }
        if input.right {
            *deadzone = (*deadzone + 0.05).min(0.80);
        }
        sound = Some(PauseSoundEvent::Cursor);
    }

    if input.confirm && state.selected == reset_idx {
        state.bindings.reset_tab_defaults(state.tab);
        state.conflict_message = Some("TAB RESET TO DEFAULTS".to_string());
        state.conflict_timer = 90;
        config.input_bindings = state.bindings.clone();
        config.controller_ab_default_applied = true;
        persist_config_target(config, explicit_config_path, save_default_config);
        return (
            InputSettingsStepOutcome::Stay,
            Some(PauseSoundEvent::Confirm),
        );
    }

    if input.back || (input.confirm && state.selected == back_idx) {
        config.input_bindings = state.bindings.clone();
        config.controller_ab_default_applied = true;
        persist_config_target(config, explicit_config_path, save_default_config);
        return (
            InputSettingsStepOutcome::ExitToSettings,
            Some(PauseSoundEvent::Back),
        );
    }

    if input.confirm && !deadzone_active && !preset_active {
        return (
            InputSettingsStepOutcome::StartRebind,
            Some(PauseSoundEvent::Confirm),
        );
    }

    (InputSettingsStepOutcome::Stay, sound)
}

#[allow(clippy::too_many_arguments)]
fn step_folder_setup_input(
    browser: &mut FileBrowser,
    return_to: FolderSetupReturn,
    input: &MenuInput,
    config: &mut EmulatorConfig,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
    romdb: &RomDatabase,
    discovery_worker: Option<&mut DiscoveryWorker>,
) -> (SubMenuStepResult, Option<PauseSoundEvent>) {
    let mut sound = None;
    let count = browser.entries.len();
    if count > 0 {
        if input.up && browser.selected > 0 {
            browser.selected -= 1;
            if browser.selected < browser.scroll_offset {
                browser.scroll_offset = browser.selected;
            }
            sound = Some(PauseSoundEvent::Cursor);
        }
        if input.down && browser.selected < count - 1 {
            browser.selected += 1;
            if browser.selected >= browser.scroll_offset + 14 {
                browser.scroll_offset = browser.selected.saturating_sub(13);
            }
            sound = Some(PauseSoundEvent::Cursor);
        }
        if input.confirm && browser.entries[browser.selected].is_dir {
            let entry_path = browser.entries[browser.selected].full_path.clone();
            browser.navigate_to(&entry_path);
            sound = Some(PauseSoundEvent::Confirm);
        }
    }

    let cancel_result = || match return_to {
        FolderSetupReturn::MainMenu => SubMenuStepResult::ToHome,
        FolderSetupReturn::WatchFolder => {
            SubMenuStepResult::ToSubMenu(SubMenu::RomLibrary(RomLibraryState::new(2)))
        }
        FolderSetupReturn::RomLibrary => {
            SubMenuStepResult::ToSubMenu(SubMenu::RomLibrary(RomLibraryState::new(8)))
        }
    };

    if input.select || (count == 0 && input.confirm) {
        let picked_dir = browser.current_dir.clone();
        let next = match return_to {
            FolderSetupReturn::MainMenu => {
                config.rom_directory = Some(picked_dir.to_string_lossy().to_string());
                persist_config_target(config, explicit_config_path, save_default_config);
                SubMenuStepResult::ToHome
            }
            FolderSetupReturn::RomLibrary => {
                config.rom_directory = Some(picked_dir.to_string_lossy().to_string());
                persist_config_target(config, explicit_config_path, save_default_config);
                SubMenuStepResult::ToSubMenu(SubMenu::RomLibrary(RomLibraryState::with_status(
                    8,
                    "ACTIVE FOLDER UPDATED".to_string(),
                )))
            }
            FolderSetupReturn::WatchFolder => {
                let added = add_watch_directory_and_persist(
                    config,
                    &picked_dir,
                    explicit_config_path,
                    save_default_config,
                );
                let msg = if let Some(worker) = discovery_worker {
                    if added {
                        worker.trigger_scan(config);
                        "WATCH FOLDER ADDED".to_string()
                    } else {
                        "ALREADY WATCHED".to_string()
                    }
                } else {
                    let summary =
                        run_discovery_scan(&[picked_dir], &default_rom_library_dir(), romdb);
                    format!("WATCHED (+{} LINKED)", summary.newly_linked)
                };
                SubMenuStepResult::ToSubMenu(SubMenu::RomLibrary(RomLibraryState::with_status(
                    2, msg,
                )))
            }
        };
        return (next, Some(PauseSoundEvent::Confirm));
    }

    if input.back {
        return (cancel_result(), Some(PauseSoundEvent::Back));
    }

    if input.backspace {
        if let Some(parent) = browser.current_dir.parent().map(Path::to_path_buf) {
            if !parent.as_os_str().is_empty() {
                browser.navigate_to(&parent);
                return (SubMenuStepResult::Stay, Some(PauseSoundEvent::Back));
            }
        }
        return (cancel_result(), Some(PauseSoundEvent::Back));
    }

    (SubMenuStepResult::Stay, sound)
}

fn slider_pct_from_nes_x(nx: usize) -> Option<u8> {
    if !(118..=182).contains(&nx) {
        return None;
    }
    let raw = (((nx.saturating_sub(120)) * 100 + 27) / 54).min(100);
    Some(((raw + 2) / 5 * 5).min(100) as u8)
}

#[allow(clippy::too_many_arguments)]
fn apply_settings_mouse_row(
    selected: &mut usize,
    nx: usize,
    col: usize,
    row: usize,
    hover_moved: bool,
    left_click: bool,
    left_down: bool,
    mi: &mut MenuInput,
) {
    if !(3..29).contains(&col) {
        return;
    }
    let Some(idx) = SETTING_ROWS.iter().position(|&r| r == row) else {
        return;
    };
    if left_down && matches!(idx, 3 | 4) {
        if let Some(pct) = slider_pct_from_nes_x(nx) {
            *selected = idx;
            mi.slider_set_pct = Some(pct);
            return;
        }
        if left_click {
            *selected = idx;
            if nx < 118 {
                mi.left = true;
            } else {
                mi.right = true;
            }
            return;
        }
    }
    if left_click {
        *selected = idx;
        if matches!(idx, 0 | 1) {
            if col < 17 {
                mi.left = true;
            } else {
                mi.right = true;
            }
        } else {
            mi.confirm = true;
        }
    } else if hover_moved && !left_down {
        *selected = idx;
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_crt_settings_mouse_row(
    selected: &mut usize,
    nx: usize,
    col: usize,
    row: usize,
    hover_moved: bool,
    left_click: bool,
    left_down: bool,
    mi: &mut MenuInput,
) {
    if !(3..29).contains(&col) {
        return;
    }
    let Some(idx) = CRT_SETTING_ROWS.iter().position(|&r| r == row) else {
        return;
    };
    if left_down && matches!(idx, 1..=7 | 9..=11) {
        if let Some(pct) = slider_pct_from_nes_x(nx) {
            *selected = idx;
            mi.slider_set_pct = Some(pct);
            return;
        }
        if left_click {
            *selected = idx;
            if nx < 118 {
                mi.left = true;
            } else {
                mi.right = true;
            }
            return;
        }
    }
    if left_click {
        *selected = idx;
        if matches!(idx, CRT_IDX_RESET | CRT_IDX_BACK) {
            mi.confirm = true;
        } else if (14..21).contains(&col) {
            mi.left = true;
        } else {
            mi.right = true;
        }
    } else if hover_moved && !left_down {
        *selected = idx;
    }
}

fn apply_input_settings_mouse_interaction(
    state: &mut InputSettingsState,
    col: usize,
    row: usize,
    hover_moved: bool,
    left_click: bool,
    right_click: bool,
    mi: &mut MenuInput,
) {
    if state.waiting_for_input {
        if right_click || (left_click && (row != 7 + state.selected || !(3..29).contains(&col))) {
            mi.back = true;
        }
        return;
    }
    if right_click {
        mi.back = true;
        return;
    }
    if left_click && row == 3 && (3..26).contains(&col) {
        mi.back = true;
        return;
    }
    if left_click && row == 4 {
        if (3..10).contains(&col) {
            state.tab = 0;
            state.selected = 0;
            return;
        } else if (10..17).contains(&col) {
            state.tab = 1;
            state.selected = 0;
            return;
        } else if (17..23).contains(&col) {
            state.tab = 2;
            state.selected = 0;
            return;
        } else if (23..29).contains(&col) {
            state.tab = 3;
            state.selected = 0;
            return;
        }
    }
    let item_count = if state.tab < 2 { 12 } else { 10 };
    if (3..29).contains(&col) && row >= 7 && row < 7 + item_count {
        let idx = row - 7;
        if left_click {
            state.selected = idx;
            if state.tab >= 2 && idx == 7 {
                if col < 19 {
                    mi.left = true;
                } else {
                    mi.right = true;
                }
            } else {
                mi.confirm = true;
            }
        } else if hover_moved {
            state.selected = idx;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_menu_mouse_interaction(
    menu: &mut MenuState,
    config: &EmulatorConfig,
    favorites_valid: &[bool],
    nes_pos: Option<(usize, usize)>,
    hover_moved: bool,
    left_click: bool,
    left_down: bool,
    right_click: bool,
) -> MenuInput {
    let mut mi = MenuInput::default();
    if let Some(SubMenu::InputSettings(state)) = &mut menu.submenu {
        if state.waiting_for_input {
            let (col, row) = nes_pos.map(|(x, y)| (x / 8, y / 8)).unwrap_or((99, 99));
            apply_input_settings_mouse_interaction(
                state,
                col,
                row,
                hover_moved,
                left_click,
                right_click,
                &mut mi,
            );
            return mi;
        }
    }
    if right_click {
        match &menu.submenu {
            Some(
                SubMenu::FileBrowser(_) | SubMenu::FolderSetup { .. } | SubMenu::RomImport { .. },
            ) => {
                mi.backspace = true;
            }
            _ => {
                mi.back = true;
            }
        }
        return mi;
    }
    if !left_click && !hover_moved && !left_down {
        return mi;
    }
    let Some((nx, ny)) = nes_pos else {
        return mi;
    };
    let col = nx / 8;
    let row = ny / 8;

    if left_click {
        match &menu.submenu {
            Some(SubMenu::Settings { .. })
            | Some(SubMenu::CrtSettings { .. })
            | Some(SubMenu::RomLibrary(_))
                if row == 2 && (3..26).contains(&col) =>
            {
                mi.back = true;
                return mi;
            }
            Some(SubMenu::InputSettings(_)) if row == 3 && (3..26).contains(&col) => {
                mi.back = true;
                return mi;
            }
            Some(SubMenu::CartridgeInspector(_))
            | Some(SubMenu::FileBrowser(_))
            | Some(SubMenu::FolderSetup { .. })
            | Some(SubMenu::RomImport { .. })
                if row == 2 && (3..9).contains(&col) =>
            {
                mi.back = true;
                return mi;
            }
            _ => {}
        }
    }

    match &mut menu.submenu {
        None => {
            if !(2..29).contains(&col) {
                return mi;
            }
            let layout = compute_home_layout(config, menu.favorites_page, favorites_valid);
            let mut current_row = 4usize;
            let mut item_index = 0usize;
            let mut target_idx = None;

            if !layout.fav_page.is_empty() {
                if left_click
                    && layout.total_pages > 1
                    && row == current_row
                    && (24..29).contains(&col)
                {
                    mi.page_down = true;
                    return mi;
                }
                current_row += 1;
                for _ in &layout.fav_page {
                    if current_row >= 24 {
                        break;
                    }
                    if row == current_row {
                        target_idx = Some(item_index);
                    }
                    item_index += 1;
                    current_row += 1;
                }
                current_row += 1;
            }

            if !layout.recent_items.is_empty() {
                current_row += 1;
                for _ in &layout.recent_items {
                    if current_row >= 24 {
                        break;
                    }
                    if row == current_row {
                        target_idx = Some(item_index);
                    }
                    item_index += 1;
                    current_row += 1;
                }
                current_row += 1;
            } else if layout.fav_page.is_empty() {
                current_row += 1;
            }

            for _ in 0..HOME_LAUNCHER_ROW_COUNT {
                if current_row >= 24 {
                    break;
                }
                if row == current_row {
                    target_idx = Some(item_index);
                }
                item_index += 1;
                current_row += 1;
            }

            if let Some(idx) = target_idx {
                if let Some(act) = layout.actions.get(idx).copied() {
                    if left_click {
                        menu.selected = idx;
                        let is_game = matches!(
                            act,
                            HomeActionKind::LoadFavorite(_)
                                | HomeActionKind::LoadRecent(_)
                                | HomeActionKind::PlayTestGame
                                | HomeActionKind::PlayOxide3d
                        );
                        if is_game && (23..29).contains(&col) {
                            mi.right = true;
                        } else {
                            mi.confirm = true;
                        }
                    } else if hover_moved && !left_down {
                        menu.selected = idx;
                    }
                }
            }
        }
        Some(SubMenu::RomShelf(shelf)) => {
            if row == 2 {
                if left_click && (3..14).contains(&col) {
                    mi.back = true;
                    return mi;
                }
                if (16..22).contains(&col) {
                    if left_click {
                        shelf.header_action = Some(0);
                        mi.scan_library = true;
                    } else if hover_moved && !left_down {
                        shelf.header_action = Some(0);
                        shelf.search_focused = false;
                    }
                    return mi;
                }
                if (23..29).contains(&col) {
                    if left_click {
                        shelf.header_action = Some(1);
                        mi.open_dialog = true;
                    } else if hover_moved && !left_down {
                        shelf.header_action = Some(1);
                        shelf.search_focused = false;
                    }
                    return mi;
                }
            }
            if shelf.vkb.open {
                if let Some((r, c)) = shelf.vkb.hit_test(nx, ny) {
                    shelf.vkb.row = r;
                    shelf.vkb.col = c;
                    if left_click {
                        mi.confirm = true;
                    }
                    return mi;
                }
                if shelf.vkb.contains_point(nx, ny) {
                    return mi;
                }
                if left_click {
                    shelf.vkb.close();
                    shelf.search_focused = false;
                    if !((2..29).contains(&col) && (ROM_SHELF_FIRST_ROW..11).contains(&row)) {
                        return mi;
                    }
                } else {
                    return mi;
                }
            }
            if left_click && row == 3 {
                let count_str = format!("{}/{}", shelf.filtered.len(), shelf.entries.len());
                let count_x = 29usize.saturating_sub(count_str.len());
                if !shelf.query.is_empty() {
                    let clear_x = count_x.saturating_sub(4);
                    if (clear_x..clear_x + 3).contains(&col) {
                        shelf.query.clear();
                        shelf.selected = 0;
                        shelf.scroll_offset = 0;
                        shelf.refilter();
                        shelf.header_action = None;
                        return mi;
                    }
                    if (3..clear_x).contains(&col) {
                        shelf.header_action = None;
                        shelf.vkb.open_with_mode(VkbMode::Search);
                        shelf.search_focused = true;
                        return mi;
                    }
                } else if (3..count_x).contains(&col) {
                    shelf.header_action = None;
                    shelf.vkb.open_with_mode(VkbMode::Search);
                    shelf.search_focused = true;
                    return mi;
                }
            }
            if (2..29).contains(&col)
                && (ROM_SHELF_FIRST_ROW..ROM_SHELF_FIRST_ROW + ROM_SHELF_VISIBLE_ROWS)
                    .contains(&row)
            {
                let idx = shelf.scroll_offset + (row - ROM_SHELF_FIRST_ROW);
                if idx < shelf.filtered.len() {
                    if left_click {
                        shelf.selected = idx;
                        shelf.search_focused = false;
                        shelf.header_action = None;
                        if (3..=4).contains(&col) {
                            mi.favorite = true;
                        } else if (23..29).contains(&col) {
                            mi.right = true;
                        } else {
                            mi.confirm = true;
                        }
                    } else if hover_moved && !left_down {
                        shelf.selected = idx;
                        shelf.search_focused = false;
                        shelf.header_action = None;
                    }
                }
            }
        }
        Some(SubMenu::CartridgeInspector(state)) => {
            if left_click && state.info.existing_slots.len() > 1 {
                if (168..236).contains(&nx) && (54..118).contains(&ny) {
                    state.selected_action = 0;
                    mi.right = true;
                    return mi;
                }
                if row == 15 && (21..29).contains(&col) {
                    state.selected_action = 0;
                    if col < 25 {
                        mi.left = true;
                    } else {
                        mi.right = true;
                    }
                    return mi;
                }
            }
            if (2..29).contains(&col) && (18..24).contains(&row) {
                let idx = row - 18;
                if idx < state.action_count() {
                    if left_click {
                        state.selected_action = idx;
                        mi.confirm = true;
                    } else if hover_moved && !left_down {
                        state.selected_action = idx;
                    }
                }
            }
        }
        Some(SubMenu::Settings { selected, .. }) => {
            apply_settings_mouse_row(
                selected,
                nx,
                col,
                row,
                hover_moved,
                left_click,
                left_down,
                &mut mi,
            );
        }
        Some(SubMenu::CrtSettings { selected, .. }) => {
            apply_crt_settings_mouse_row(
                selected,
                nx,
                col,
                row,
                hover_moved,
                left_click,
                left_down,
                &mut mi,
            );
        }
        Some(SubMenu::InputSettings(state)) => {
            apply_input_settings_mouse_interaction(
                state,
                col,
                row,
                hover_moved,
                left_click,
                false,
                &mut mi,
            );
        }
        Some(SubMenu::RomLibrary(state)) => {
            if (3..29).contains(&col) && (9..19).contains(&row) {
                let idx = row - 9;
                if left_click {
                    state.selected = idx;
                    mi.confirm = true;
                } else if hover_moved && !left_down {
                    state.selected = idx;
                }
            }
        }
        Some(SubMenu::FileBrowser(browser)) => {
            const FIRST_ROW: usize = 5;
            const VISIBLE_ROWS: usize = 20;
            if left_click && row == 3 && (3..10).contains(&col) {
                mi.backspace = true;
                return mi;
            }
            if (2..29).contains(&col) && (FIRST_ROW..FIRST_ROW + VISIBLE_ROWS).contains(&row) {
                let idx = browser.scroll_offset + (row - FIRST_ROW);
                if idx < browser.entries.len() {
                    if left_click {
                        browser.selected = idx;
                        mi.confirm = true;
                    } else if hover_moved && !left_down {
                        browser.selected = idx;
                    }
                }
            }
        }
        Some(SubMenu::FolderSetup { browser, .. }) | Some(SubMenu::RomImport { browser, .. }) => {
            if left_click && row == 7 && (3..10).contains(&col) {
                mi.backspace = true;
                return mi;
            }
            if left_click && row == 25 && (3..29).contains(&col) {
                mi.select = true;
                return mi;
            }
            if (2..29).contains(&col) && (9..23).contains(&row) {
                let idx = browser.scroll_offset + (row - 9);
                if idx < browser.entries.len() {
                    if left_click {
                        browser.selected = idx;
                        mi.confirm = true;
                    } else if hover_moved && !left_down {
                        browser.selected = idx;
                    }
                }
            }
        }
    }

    mi
}

#[allow(clippy::too_many_arguments)]
fn step_headless_menu_frame(
    menu: &mut MenuState,
    events: &[HeadlessMenuEvent],
    config: &mut EmulatorConfig,
    config_save_path: Option<&Path>,
    favorites_valid: &mut Vec<bool>,
    recents_valid: &mut Vec<bool>,
    crt_enabled: &mut bool,
    barrel_distortion: &mut bool,
    audio_volume: &mut u32,
    glass_intensity: &mut u8,
    compositor: &mut CabinetCompositor,
    romdb: &RomDatabase,
) -> Option<MenuAction> {
    menu.cursor_timer += 1;
    if menu.cursor_timer >= 30 {
        menu.cursor_timer = 0;
        menu.cursor_visible = !menu.cursor_visible;
    }

    let saves_dir = save_state_dir();
    if let Some(queued_path) = drain_open_paths().into_iter().next() {
        match resolve_picked_or_dropped_path(
            queued_path,
            config,
            config_save_path,
            false,
            romdb,
            &saves_dir,
            None,
        ) {
            SubMenuStepResult::Action(act) => return Some(act),
            SubMenuStepResult::ToSubMenu(sub) => {
                menu.submenu = Some(sub);
                menu.transition_timer = 6;
                return None;
            }
            SubMenuStepResult::ToHome => {
                menu.submenu = None;
                menu.transition_timer = 6;
                return None;
            }
            SubMenuStepResult::Stay => {}
        }
    }

    let input = MenuInput::from_headless_events(
        events,
        menu.input_context(),
        &config.input_bindings.keyboard_p1,
    );
    if input.open_dialog {
        match open_rom_dialog_or_browser(
            config,
            config_save_path,
            false,
            true,
            romdb,
            &saves_dir,
            None,
        ) {
            SubMenuStepResult::Action(act) => return Some(act),
            SubMenuStepResult::ToSubMenu(sub) => {
                menu.submenu = Some(sub);
                menu.transition_timer = 6;
                return None;
            }
            SubMenuStepResult::ToHome => {
                menu.submenu = None;
                menu.transition_timer = 6;
                return None;
            }
            SubMenuStepResult::Stay => {}
        }
    }

    let mut action = None;

    match menu.submenu {
        None => {
            let (step, _) = step_home_menu_input(
                menu,
                &input,
                config,
                config_save_path,
                false,
                favorites_valid,
                recents_valid,
                romdb,
                &saves_dir,
                None,
            );
            match step {
                SubMenuStepResult::Stay => {}
                SubMenuStepResult::ToHome => {
                    menu.submenu = None;
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::ToSubMenu(sub) => {
                    menu.submenu = Some(sub);
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::Action(act) => action = Some(act),
            }
        }
        Some(SubMenu::RomShelf(ref mut shelf)) => {
            let (res, _) = step_rom_shelf_input(
                shelf,
                &input,
                config,
                config_save_path,
                false,
                favorites_valid,
                recents_valid,
                romdb,
                &saves_dir,
                None,
            );
            menu.refresh_vault_count(config);
            match res {
                SubMenuStepResult::Stay => {}
                SubMenuStepResult::ToHome => {
                    menu.submenu = None;
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::ToSubMenu(sub) => {
                    menu.submenu = Some(sub);
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::Action(act) => action = Some(act),
            }
        }
        Some(SubMenu::CartridgeInspector(ref mut state)) => {
            let (step, _) = step_cartridge_inspector_input(
                state,
                &input,
                config,
                config_save_path,
                false,
                favorites_valid,
                recents_valid,
                romdb,
                &saves_dir,
            );
            match step {
                SubMenuStepResult::Stay => {}
                SubMenuStepResult::ToHome => {
                    menu.submenu = None;
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::ToSubMenu(sub) => {
                    menu.submenu = Some(sub);
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::Action(act) => action = Some(act),
            }
        }
        Some(SubMenu::Settings {
            ref mut selected,
            ref mut value_flash,
        }) => {
            let prev_tv_theme = config.tv_cabinet_theme;
            let (step, _, osd) = {
                let mut tables = compositor.as_table_refs();
                step_settings_input(
                    selected,
                    value_flash,
                    &input,
                    config,
                    config_save_path,
                    false,
                    crt_enabled,
                    barrel_distortion,
                    audio_volume,
                    glass_intensity,
                    Some(&mut tables),
                    false,
                )
            };
            if config.tv_cabinet_theme != prev_tv_theme {
                compositor.refresh_tv_cabinet(config.tv_cabinet_theme);
            }
            if let Some((kind, value)) = osd {
                compositor.osd_type = kind;
                compositor.osd_value = value;
                compositor.osd_timer = 120;
            }
            match step {
                SubMenuStepResult::Stay => {}
                SubMenuStepResult::ToHome => {
                    menu.submenu = None;
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::ToSubMenu(sub) => {
                    menu.submenu = Some(sub);
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::Action(act) => action = Some(act),
            }
        }
        Some(SubMenu::CrtSettings {
            ref mut selected,
            ref mut tables_dirty,
            ref mut value_flash,
        }) => {
            let (step, _, osd) = {
                let mut tables = compositor.as_table_refs();
                step_crt_settings_input(
                    selected,
                    tables_dirty,
                    value_flash,
                    &input,
                    config,
                    config_save_path,
                    false,
                    crt_enabled,
                    barrel_distortion,
                    glass_intensity,
                    Some(&mut tables),
                )
            };
            if let Some((kind, value)) = osd {
                compositor.osd_type = kind;
                compositor.osd_value = value;
                compositor.osd_timer = 120;
            }
            match step {
                SubMenuStepResult::Stay => {}
                SubMenuStepResult::ToHome => {
                    menu.submenu = None;
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::ToSubMenu(sub) => {
                    menu.submenu = Some(sub);
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::Action(act) => action = Some(act),
            }
        }
        Some(SubMenu::InputSettings(ref mut state)) => {
            let (outcome, _) =
                step_input_settings_nav(state, &input, config, config_save_path, false);
            if outcome == InputSettingsStepOutcome::ExitToSettings {
                menu.submenu = Some(SubMenu::Settings {
                    selected: SETTINGS_IDX_INPUT,
                    value_flash: 0,
                });
                menu.transition_timer = 6;
            }
        }
        Some(SubMenu::FileBrowser(ref mut browser)) => {
            if input.select {
                cycle_file_browser_bookmark(browser, config);
            }
            let mut pending_submenu: Option<SubMenu> = None;
            let mut vault_dirty = false;
            let count = browser.entries.len();
            if count > 0 {
                if input.up && browser.selected > 0 {
                    browser.selected -= 1;
                    if browser.selected < browser.scroll_offset {
                        browser.scroll_offset = browser.selected;
                    }
                }
                if input.down && browser.selected < count - 1 {
                    browser.selected += 1;
                    if browser.selected >= browser.scroll_offset + 20 {
                        browser.scroll_offset = browser.selected - 19;
                    }
                }
                if (input.page_up || input.left) && browser.selected > 0 {
                    browser.selected = browser.selected.saturating_sub(10);
                    if browser.selected < browser.scroll_offset {
                        browser.scroll_offset = browser.selected;
                    }
                }
                if (input.page_down || input.right) && count > 0 {
                    browser.selected = (browser.selected + 10).min(count - 1);
                    if browser.selected >= browser.scroll_offset + 20 {
                        browser.scroll_offset = browser.selected.saturating_sub(19);
                    }
                }
                if input.confirm {
                    let entry_is_dir = browser.entries[browser.selected].is_dir;
                    let entry_path = browser.entries[browser.selected].full_path.clone();
                    if entry_is_dir {
                        browser.navigate_to(&entry_path);
                    } else {
                        match confirm_file_browser_file_entry(
                            browser,
                            entry_path,
                            config,
                            config_save_path,
                            false,
                            favorites_valid,
                            recents_valid,
                            romdb,
                            &saves_dir,
                        ) {
                            SubMenuStepResult::Action(act) => action = Some(act),
                            SubMenuStepResult::ToSubMenu(sub) => pending_submenu = Some(sub),
                            SubMenuStepResult::ToHome | SubMenuStepResult::Stay => {}
                        }
                        vault_dirty = true;
                    }
                }
                if input.favorite {
                    if let Some(entry) = browser.entries.get(browser.selected) {
                        if !entry.is_dir {
                            let path_str = entry.full_path.to_string_lossy().to_string();
                            toggle_favorite(config, &path_str);
                            persist_headless_config(config, config_save_path);
                            refresh_valid_lists(config, favorites_valid, recents_valid);
                        }
                    }
                }
                if input.link_rom
                    && link_selected_file_browser_entry(
                        browser,
                        config,
                        config_save_path,
                        false,
                        favorites_valid,
                        recents_valid,
                        romdb,
                    )
                {
                    vault_dirty = true;
                }
            }
            if input.back {
                menu.submenu = None;
                menu.transition_timer = 6;
            } else if input.backspace {
                let parent = browser.current_dir.parent().map(Path::to_path_buf);
                if let Some(parent) = parent {
                    if !parent.as_os_str().is_empty() {
                        browser.navigate_to(&parent);
                    } else {
                        menu.submenu = None;
                        menu.transition_timer = 6;
                    }
                } else {
                    menu.submenu = None;
                    menu.transition_timer = 6;
                }
            }
            if let Some(sub) = pending_submenu {
                menu.submenu = Some(sub);
                menu.transition_timer = 6;
            }
            if vault_dirty {
                menu.vault_rom_count = count_user_library_roms(config);
            }
        }
        Some(SubMenu::RomLibrary(ref mut state)) => {
            match step_rom_library_input(
                state,
                &input,
                config,
                config_save_path,
                false,
                romdb,
                None,
            ) {
                SubMenuStepResult::Stay => {}
                SubMenuStepResult::ToHome => {
                    menu.submenu = None;
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::ToSubMenu(sub) => {
                    menu.submenu = Some(sub);
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::Action(act) => action = Some(act),
            }
        }
        Some(SubMenu::RomImport {
            ref mut browser,
            mode,
        }) => {
            let count = browser.entries.len();
            if count > 0 {
                if input.up && browser.selected > 0 {
                    browser.selected -= 1;
                    if browser.selected < browser.scroll_offset {
                        browser.scroll_offset = browser.selected;
                    }
                }
                if input.down && browser.selected < count - 1 {
                    browser.selected += 1;
                    if browser.selected >= browser.scroll_offset + 14 {
                        browser.scroll_offset = browser.selected.saturating_sub(13);
                    }
                }
                if input.confirm && browser.entries[browser.selected].is_dir {
                    let entry_path = browser.entries[browser.selected].full_path.clone();
                    browser.navigate_to(&entry_path);
                }
            }
            if input.select {
                let source_dir = browser.current_dir.clone();
                if let Ok(summary) =
                    import_rom_folder_and_configure_library(config, &source_dir, mode)
                {
                    persist_headless_config(config, config_save_path);
                    let verb = match mode {
                        RomImportMode::Copy => "COPIED",
                        RomImportMode::Symlink => "LINKED",
                    };
                    let sel = match mode {
                        RomImportMode::Symlink => 3,
                        RomImportMode::Copy => 4,
                    };
                    let msg = format!(
                        "{} {} ROMS, {} SKIPPED",
                        verb,
                        summary.imported,
                        summary.skipped_existing + summary.skipped_entries
                    );
                    menu.submenu =
                        Some(SubMenu::RomLibrary(RomLibraryState::with_status(sel, msg)));
                    menu.transition_timer = 6;
                }
            } else if input.back {
                menu.submenu = Some(SubMenu::RomLibrary(RomLibraryState::new(match mode {
                    RomImportMode::Symlink => 3,
                    RomImportMode::Copy => 4,
                })));
                menu.transition_timer = 6;
            } else if input.backspace {
                if let Some(parent) = browser.current_dir.parent().map(Path::to_path_buf) {
                    if !parent.as_os_str().is_empty() {
                        browser.navigate_to(&parent);
                    }
                }
            }
        }
        Some(SubMenu::FolderSetup {
            ref mut browser,
            return_to,
        }) => {
            let (step, _) = step_folder_setup_input(
                browser,
                return_to,
                &input,
                config,
                config_save_path,
                false,
                romdb,
                None,
            );
            match step {
                SubMenuStepResult::Stay => {}
                SubMenuStepResult::ToHome => {
                    menu.submenu = None;
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::ToSubMenu(sub) => {
                    menu.submenu = Some(sub);
                    menu.transition_timer = 6;
                }
                SubMenuStepResult::Action(act) => action = Some(act),
            }
        }
    }

    action
}

fn derive_suffixed_png_path(base: &Path, suffix: &str) -> PathBuf {
    let stem = base
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("screenshot");
    let ext = base
        .extension()
        .and_then(|e| e.to_str())
        .filter(|e| !e.is_empty())
        .unwrap_or("png");
    base.with_file_name(format!("{stem}_{suffix}.{ext}"))
}

#[allow(clippy::too_many_arguments)]
fn capture_headless_screenshot_target(
    records: &mut Vec<HeadlessScreenshotRecord>,
    frame: u32,
    raw_256x240: &[u32],
    is_menu: bool,
    crop_left_8: bool,
    render_mode: HeadlessRenderMode,
    target_path: &Path,
    is_dir_target: bool,
    compositor: &mut CabinetCompositor,
    config: &EmulatorConfig,
    crt_enabled: bool,
    barrel_distortion: bool,
    glass_intensity: u8,
    standby: Option<&TvStandbyState>,
) -> Result<(), String> {
    let mut emit_kind =
        |kind: &str, pixels: &[u32], w: usize, h: usize, out_path: PathBuf| -> Result<(), String> {
            write_png_rgb(&out_path, pixels, w, h)?;
            let stats = analyze_frame(pixels);
            records.push(HeadlessScreenshotRecord {
                frame,
                kind: kind.to_string(),
                path: out_path.to_string_lossy().to_string(),
                width: w,
                height: h,
                stats,
            });
            Ok(())
        };

    match render_mode {
        HeadlessRenderMode::Raw => {
            let out_path = if is_dir_target {
                target_path.join(format!("frame_{frame:05}.png"))
            } else {
                target_path.to_path_buf()
            };
            emit_kind("raw", raw_256x240, 256, 240, out_path)?;
        }
        HeadlessRenderMode::Crt => {
            if let Some(s) = standby.filter(|s| s.active) {
                s.render_standby_crt(&mut compositor.crt_buffer);
            } else {
                compositor.render_crt(
                    raw_256x240,
                    config,
                    crt_enabled,
                    barrel_distortion,
                    glass_intensity,
                    is_menu,
                    crop_left_8,
                );
            }
            let out_path = if is_dir_target {
                target_path.join(format!("frame_{frame:05}.png"))
            } else {
                target_path.to_path_buf()
            };
            emit_kind("crt", &compositor.crt_buffer, SCREEN_W, SCREEN_H, out_path)?;
        }
        HeadlessRenderMode::Cabinet => {
            if let Some(s) = standby.filter(|s| s.active) {
                compositor.render_cabinet_standby(
                    s,
                    crt_enabled,
                    glass_intensity,
                    config.crt_config.glow_intensity,
                );
            } else {
                compositor.render_cabinet_with_standby(
                    raw_256x240,
                    config,
                    crt_enabled,
                    barrel_distortion,
                    glass_intensity,
                    is_menu,
                    crop_left_8,
                    standby,
                );
            }
            let out_path = if is_dir_target {
                target_path.join(format!("frame_{frame:05}.png"))
            } else {
                target_path.to_path_buf()
            };
            emit_kind(
                "cabinet",
                &compositor.composite_buffer,
                WINDOW_WIDTH,
                WINDOW_HEIGHT,
                out_path,
            )?;
        }
        HeadlessRenderMode::Both => {
            let raw_path = if is_dir_target {
                target_path.join(format!("frame_{frame:05}_raw.png"))
            } else {
                derive_suffixed_png_path(target_path, "raw")
            };
            emit_kind("raw", raw_256x240, 256, 240, raw_path)?;

            if let Some(s) = standby.filter(|s| s.active) {
                compositor.render_cabinet_standby(
                    s,
                    crt_enabled,
                    glass_intensity,
                    config.crt_config.glow_intensity,
                );
            } else {
                compositor.render_cabinet_with_standby(
                    raw_256x240,
                    config,
                    crt_enabled,
                    barrel_distortion,
                    glass_intensity,
                    is_menu,
                    crop_left_8,
                    standby,
                );
            }
            let cabinet_path = if is_dir_target {
                target_path.join(format!("frame_{frame:05}_cabinet.png"))
            } else {
                derive_suffixed_png_path(target_path, "cabinet")
            };
            emit_kind(
                "cabinet",
                &compositor.composite_buffer,
                WINDOW_WIDTH,
                WINDOW_HEIGHT,
                cabinet_path,
            )?;
        }
    }

    Ok(())
}

fn mapper_id_from_enum(mapper: &oxidenes::mapper::MapperEnum) -> u16 {
    use oxidenes::mapper::MapperEnum;
    match mapper {
        MapperEnum::Mapper000(_) => 0,
        MapperEnum::Mapper001(_) => 1,
        MapperEnum::Mapper002(_) => 2,
        MapperEnum::Mapper003(_) => 3,
        MapperEnum::Mapper004(_) => 4,
        MapperEnum::Mapper005(_) => 5,
        MapperEnum::Mapper007(_) => 7,
        MapperEnum::Mapper009(_) => 9,
        MapperEnum::Mapper010(_) => 10,
        MapperEnum::Mapper011(_) => 11,
        MapperEnum::Mapper019(_) => 19,
        MapperEnum::Mapper024(_) => 24,
        MapperEnum::Mapper026(_) => 26,
        MapperEnum::Mapper034(_) => 34,
        MapperEnum::Mapper066(_) => 66,
        MapperEnum::Mapper069(_) => 69,
        MapperEnum::Mapper071(_) => 71,
        MapperEnum::Mapper079(_) => 79,
        MapperEnum::Mapper085(_) => 85,
        MapperEnum::Mapper206(_) => 206,
    }
}

const PAUSE_MODAL_LEFT: usize = 3;
const PAUSE_MODAL_RIGHT: usize = 29;
const PAUSE_MODAL_TOP: usize = 2;
const PAUSE_MODAL_BOTTOM: usize = 28;
const PAUSE_MAIN_ROWS: [usize; PauseMainItem::COUNT] =
    [6, 7, 8, 9, 10, 11, 12, 13, 17, 18, 19, 20, 22];
const PAUSE_TOOLS_ROWS: [usize; PauseToolsItem::COUNT] = [6, 8, 10, 12, 14, 16, 18, 20, 23];
const PAUSE_NETPLAY_ROWS: [usize; 6] = [11, 13, 15, 17, 19, 21];

fn eject_hotkey_tag() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "CMD+E"
    }
    #[cfg(not(target_os = "macos"))]
    {
        "CTL+E"
    }
}

fn save_hotkey_tag() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "CMD+S"
    }
    #[cfg(not(target_os = "macos"))]
    {
        "CTL+S"
    }
}

fn load_hotkey_tag() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "S+CM+S"
    }
    #[cfg(not(target_os = "macos"))]
    {
        "S+CT+S"
    }
}

fn tv_power_hotkey_tag() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "CM+OP+P"
    }
    #[cfg(not(target_os = "macos"))]
    {
        "CT+AL+P"
    }
}

fn dim_game_backdrop(fb: &mut [u32], game_frame: &[u32], crop_left_8: bool, divisor: u32) {
    let n = fb.len().min(game_frame.len());
    if !crop_left_8 || n < 256 * 240 {
        for i in 0..n {
            let p = game_frame[i];
            let r = ((p >> 16) & 0xFF) / divisor;
            let g = ((p >> 8) & 0xFF) / divisor;
            let b = (p & 0xFF) / divisor;
            fb[i] = (r << 16) | (g << 8) | b;
        }
    } else {
        for y in 0..240usize {
            let src_row = y * 256;
            let dst_row = y * 256;
            for x in 0..256usize {
                let sx = (8 + x * 248 / 256).min(255);
                let p = game_frame[src_row + sx];
                let r = ((p >> 16) & 0xFF) / divisor;
                let g = ((p >> 8) & 0xFF) / divisor;
                let b = (p & 0xFF) / divisor;
                fb[dst_row + x] = (r << 16) | (g << 8) | b;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn eject_game_to_metaos(
    game_bus: &mut Option<Bus>,
    game_cpu: &mut Option<Cpu>,
    config: &EmulatorConfig,
    favorites_valid: &mut Vec<bool>,
    recents_valid: &mut Vec<bool>,
    netplay: &mut NetplaySession,
    script_engine: &mut Option<ScriptEngine>,
    game_ui: &mut GameUiState,
    repeat_tracker: &mut RepeatTracker,
    achievement_engine: &mut AchievementEngine,
    recorder: &mut InputRecording,
    rom_sha256: &mut [u8; 32],
    current_rom_name: &mut String,
    current_rom_path: &mut String,
    save_sram: bool,
) -> MenuState {
    if save_sram {
        if let Some(ref bus) = *game_bus {
            auto_save_sram(bus, config);
        }
    }
    netplay.disconnect();
    *script_engine = None;
    *game_bus = None;
    *game_cpu = None;
    game_ui.reset_for_eject();
    *repeat_tracker = RepeatTracker::new();
    *achievement_engine = AchievementEngine::new();
    *recorder = InputRecording::new([0u8; 32]);
    *rom_sha256 = [0u8; 32];
    current_rom_name.clear();
    current_rom_path.clear();
    refresh_valid_lists(config, favorites_valid, recents_valid);
    let mut m = MenuState::new();
    m.refresh_vault_count(config);
    m
}

fn draw_modal_box(
    fb: &mut [u32],
    box_left: usize,
    box_right: usize,
    box_top: usize,
    box_bottom: usize,
    bg_color: u32,
    border_color: u32,
) {
    let x_start = (box_left * 8).min(256);
    let x_end = (box_right * 8).min(256);
    let y_start = (box_top * 8).min(240);
    let y_end = (box_bottom * 8).min(240);
    if x_start >= x_end || y_start >= y_end {
        return;
    }

    for y in y_start..y_end {
        let row_off = y * 256;
        for x in x_start..x_end {
            fb[row_off + x] = bg_color;
        }
    }

    for x in x_start..x_end {
        fb[y_start * 256 + x] = border_color;
        if y_start + 1 < y_end {
            fb[(y_start + 1) * 256 + x] = border_color;
        }
        fb[(y_end - 1) * 256 + x] = border_color;
        if y_end - 2 >= y_start {
            fb[(y_end - 2) * 256 + x] = border_color;
        }
    }

    for y in y_start..y_end {
        let row_off = y * 256;
        fb[row_off + x_start] = border_color;
        if x_start + 1 < x_end {
            fb[row_off + x_start + 1] = border_color;
        }
        fb[row_off + x_end - 1] = border_color;
        if x_end - 2 >= x_start {
            fb[row_off + x_end - 2] = border_color;
        }
    }
}

fn short_binding_label(binding: &str) -> String {
    match binding {
        "RightShift" => "RSHFT".to_string(),
        "LeftShift" => "LSHFT".to_string(),
        "Backspace" => "BKSP".to_string(),
        "Escape" => "ESC".to_string(),
        "Enter" => "ENT".to_string(),
        "RightAlt" => "RALT".to_string(),
        "LeftAlt" => "LALT".to_string(),
        "RightCtrl" => "RCTL".to_string(),
        "LeftCtrl" => "LCTL".to_string(),
        "RightSuper" => "RCMD".to_string(),
        "LeftSuper" => "LCMD".to_string(),
        "Space" => "SPC".to_string(),
        _ => binding.to_uppercase().chars().take(5).collect(),
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_pause_mouse_interaction(
    ui: &mut GameUiState,
    cheats_len: usize,
    nes_pos: Option<(usize, usize)>,
    hover_moved: bool,
    left_click: bool,
    left_down: bool,
    right_click: bool,
) -> MenuInput {
    let mut mi = MenuInput::default();
    if let PauseSubMenu::Settings(PauseSettingsScreen::Input(ref mut state)) = ui.submenu {
        if state.waiting_for_input {
            let (col, row) = nes_pos.map(|(x, y)| (x / 8, y / 8)).unwrap_or((99, 99));
            apply_input_settings_mouse_interaction(
                state,
                col,
                row,
                hover_moved,
                left_click,
                right_click,
                &mut mi,
            );
            return mi;
        }
    }
    if right_click {
        mi.back = true;
        return mi;
    }
    if !left_click && !hover_moved && !left_down {
        return mi;
    }
    let Some((nx, ny)) = nes_pos else {
        return mi;
    };
    let col = nx / 8;
    let row = ny / 8;

    match &mut ui.submenu {
        PauseSubMenu::Settings(screen) => match screen {
            PauseSettingsScreen::Main { selected, .. } => {
                if left_click && row == 2 && (3..26).contains(&col) {
                    mi.back = true;
                    return mi;
                }
                apply_settings_mouse_row(
                    selected,
                    nx,
                    col,
                    row,
                    hover_moved,
                    left_click,
                    left_down,
                    &mut mi,
                );
            }
            PauseSettingsScreen::Crt { selected, .. } => {
                if left_click && row == 2 && (3..26).contains(&col) {
                    mi.back = true;
                    return mi;
                }
                apply_crt_settings_mouse_row(
                    selected,
                    nx,
                    col,
                    row,
                    hover_moved,
                    left_click,
                    left_down,
                    &mut mi,
                );
            }
            PauseSettingsScreen::Input(state) => {
                apply_input_settings_mouse_interaction(
                    state,
                    col,
                    row,
                    hover_moved,
                    left_click,
                    false,
                    &mut mi,
                );
            }
        },
        PauseSubMenu::Controls => {
            if left_click {
                mi.back = true;
            }
        }
        PauseSubMenu::Achievements { .. } => {
            if left_click {
                mi.back = true;
            }
        }
        PauseSubMenu::Cheats {
            selected,
            input_mode,
            ..
        } => {
            if *input_mode {
                if !ui.pause_vkb.open || ui.pause_vkb.mode != VkbMode::GameGenie {
                    ui.pause_vkb.open_with_mode(VkbMode::GameGenie);
                }
                if let Some((r, c)) = ui.pause_vkb.hit_test(nx, ny) {
                    ui.pause_vkb.row = r;
                    ui.pause_vkb.col = c;
                    if left_click {
                        mi.confirm = true;
                    }
                    return mi;
                }
                if left_click && !ui.pause_vkb.contains_point(nx, ny) {
                    mi.back = true;
                }
                return mi;
            }
            if !(PAUSE_MODAL_LEFT..PAUSE_MODAL_RIGHT).contains(&col) || !(4..26).contains(&row) {
                if left_click {
                    mi.back = true;
                }
                return mi;
            }
            let total_items = cheats_len + 3;
            let max_visible = 10usize;
            let scroll_offset = if *selected >= max_visible {
                *selected - max_visible + 1
            } else {
                0
            };
            if (4..28).contains(&col) && row >= 7 && row < 7 + max_visible {
                let item_idx = scroll_offset + (row - 7);
                if item_idx < total_items {
                    *selected = item_idx;
                    if left_click {
                        mi.confirm = true;
                    }
                }
            }
        }
        PauseSubMenu::Netplay {
            selected,
            editing_port,
            editing_ip,
        } => {
            if *editing_port || *editing_ip {
                let expected_mode = if *editing_ip {
                    VkbMode::NetplayAddr
                } else {
                    VkbMode::NetplayPort
                };
                if !ui.pause_vkb.open || ui.pause_vkb.mode != expected_mode {
                    ui.pause_vkb.open_with_mode(expected_mode);
                }
                if let Some((r, c)) = ui.pause_vkb.hit_test(nx, ny) {
                    ui.pause_vkb.row = r;
                    ui.pause_vkb.col = c;
                    if left_click {
                        mi.confirm = true;
                    }
                    return mi;
                }
                if left_click && !ui.pause_vkb.contains_point(nx, ny) {
                    mi.back = true;
                }
                return mi;
            }
            if !(PAUSE_MODAL_LEFT..PAUSE_MODAL_RIGHT).contains(&col) || !(7..26).contains(&row) {
                if left_click {
                    mi.back = true;
                }
                return mi;
            }
            if (4..28).contains(&col) {
                for (i, &r) in PAUSE_NETPLAY_ROWS.iter().enumerate() {
                    if row == r {
                        *selected = i;
                        if left_click {
                            if i == 4 {
                                if col < 18 {
                                    mi.left = true;
                                } else {
                                    mi.right = true;
                                }
                            } else {
                                mi.confirm = true;
                            }
                        }
                        break;
                    }
                }
            }
        }
        PauseSubMenu::Tools { selected } => {
            if !(PAUSE_MODAL_LEFT..PAUSE_MODAL_RIGHT).contains(&col)
                || !(PAUSE_MODAL_TOP..PAUSE_MODAL_BOTTOM).contains(&row)
            {
                if left_click {
                    mi.back = true;
                }
                return mi;
            }
            if (4..28).contains(&col) {
                for (i, &r) in PAUSE_TOOLS_ROWS.iter().enumerate() {
                    if row == r {
                        *selected = i;
                        if left_click {
                            mi.confirm = true;
                        }
                        break;
                    }
                }
            }
        }
        PauseSubMenu::None => {
            if !(PAUSE_MODAL_LEFT..PAUSE_MODAL_RIGHT).contains(&col)
                || !(PAUSE_MODAL_TOP..PAUSE_MODAL_BOTTOM).contains(&row)
            {
                if left_click {
                    mi.back = true;
                }
                return mi;
            }
            if left_click && (158..226).contains(&nx) && (50..128).contains(&ny) {
                ui.pause_selected = PauseMainItem::SaveState as usize;
                mi.right = true;
                return mi;
            }
            for (i, &r) in PAUSE_MAIN_ROWS.iter().enumerate() {
                if row == r {
                    if i <= 7 {
                        if !(4..19).contains(&col) {
                            continue;
                        }
                        ui.pause_selected = i;
                        if left_click {
                            if (i == PauseMainItem::SaveState as usize
                                || i == PauseMainItem::LoadState as usize)
                                && col == 16
                            {
                                mi.left = true;
                            } else if (i == PauseMainItem::SaveState as usize
                                || i == PauseMainItem::LoadState as usize)
                                && col == 18
                            {
                                mi.right = true;
                            } else if matches!(
                                PauseMainItem::from_index(i),
                                Some(
                                    PauseMainItem::QuickVolume
                                        | PauseMainItem::ToggleCrtFilter
                                        | PauseMainItem::TvCabinet
                                )
                            ) && col <= 10
                            {
                                mi.left = true;
                            } else if matches!(
                                PauseMainItem::from_index(i),
                                Some(
                                    PauseMainItem::QuickVolume
                                        | PauseMainItem::ToggleCrtFilter
                                        | PauseMainItem::TvCabinet
                                )
                            ) && col >= 16
                            {
                                mi.right = true;
                            } else {
                                mi.confirm = true;
                            }
                        }
                    } else if (4..28).contains(&col) {
                        ui.pause_selected = i;
                        if left_click {
                            mi.confirm = true;
                        }
                    }
                    break;
                }
            }
        }
    }
    mi
}

#[allow(clippy::too_many_arguments)]
fn step_pause_ui_interaction(
    ui: &mut GameUiState,
    input: &MenuInput,
    text_keys: &[Key],
    bus: &mut Bus,
    cpu: &mut Cpu,
    config: &mut EmulatorConfig,
    favorites_valid: &mut Vec<bool>,
    recents_valid: &mut Vec<bool>,
    netplay: &mut NetplaySession,
    script_engine: &mut Option<ScriptEngine>,
    default_script_path: Option<&str>,
    recorder: &mut InputRecording,
    netplay_port_input: &mut String,
    netplay_ip_input: &mut String,
    current_rom_name: &str,
    current_rom_path: &str,
    saves_dir: &Path,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
    rewind_buffer: Option<&mut RewindBuffer>,
) -> PauseUiStepResult {
    let mut result = PauseUiStepResult::default();
    let mut submenu = std::mem::replace(&mut ui.submenu, PauseSubMenu::None);
    if !matches!(submenu, PauseSubMenu::None) {
        ui.confirm_reset = false;
    }

    match &mut submenu {
        PauseSubMenu::Controls => {
            if input.back || input.confirm {
                result.sound = Some(PauseSoundEvent::Back);
                ui.submenu = PauseSubMenu::None;
                return result;
            }
            ui.submenu = submenu;
        }
        PauseSubMenu::Settings(screen) => {
            let prev_crt = config.crt_enabled;
            let prev_barrel = config.barrel_distortion;
            let prev_glass = config.glass_intensity;
            let prev_sig = config.crt_config.signal_mode;
            let prev_region = config.region.clone();
            let prev_theme = config.tv_cabinet_theme;
            let prev_vol = config.audio_volume;
            let prev_table_key = (
                config.crt_config.scanline_intensity,
                config.crt_config.vignette_strength,
                config.crt_config.curvature_strength,
                config.crt_config.mask_mode.clone(),
                config.crt_config.mask_intensity,
                config.crt_config.signal_mode,
                config.glass_intensity,
            );
            let mut next_submenu: Option<PauseSubMenu> = None;
            let mut was_reset = false;
            let mut was_dirty_exit = false;

            match screen {
                PauseSettingsScreen::Main {
                    selected,
                    value_flash,
                } => {
                    let mut crt_enabled = config.crt_enabled;
                    let mut barrel_distortion = config.barrel_distortion;
                    let mut audio_volume = config.audio_volume;
                    let mut glass_intensity = config.glass_intensity;
                    let (step, sound, osd) = step_settings_input(
                        selected,
                        value_flash,
                        input,
                        config,
                        explicit_config_path,
                        save_default_config,
                        &mut crt_enabled,
                        &mut barrel_distortion,
                        &mut audio_volume,
                        &mut glass_intensity,
                        None,
                        true,
                    );
                    result.sound = sound;
                    if let Some(o) = osd {
                        result.trigger_osd = Some(o);
                    }
                    match step {
                        SubMenuStepResult::Stay => {}
                        SubMenuStepResult::ToHome | SubMenuStepResult::Action(_) => {
                            next_submenu = Some(PauseSubMenu::None);
                        }
                        SubMenuStepResult::ToSubMenu(SubMenu::CrtSettings {
                            selected,
                            tables_dirty,
                            value_flash,
                        }) => {
                            next_submenu = Some(PauseSubMenu::Settings(PauseSettingsScreen::Crt {
                                selected,
                                tables_dirty,
                                value_flash,
                            }));
                        }
                        SubMenuStepResult::ToSubMenu(SubMenu::InputSettings(st)) => {
                            next_submenu =
                                Some(PauseSubMenu::Settings(PauseSettingsScreen::Input(st)));
                        }
                        SubMenuStepResult::ToSubMenu(_) => {
                            next_submenu = Some(PauseSubMenu::None);
                        }
                    }
                }
                PauseSettingsScreen::Crt {
                    selected,
                    tables_dirty,
                    value_flash,
                } => {
                    was_reset = input.confirm && *selected == CRT_IDX_RESET;
                    let mut crt_enabled = config.crt_enabled;
                    let mut barrel_distortion = config.barrel_distortion;
                    let mut glass_intensity = config.glass_intensity;
                    let (step, sound, osd) = step_crt_settings_input(
                        selected,
                        tables_dirty,
                        value_flash,
                        input,
                        config,
                        explicit_config_path,
                        save_default_config,
                        &mut crt_enabled,
                        &mut barrel_distortion,
                        &mut glass_intensity,
                        None,
                    );
                    result.sound = sound;
                    if let Some(o) = osd {
                        result.trigger_osd = Some(o);
                    }
                    if was_reset {
                        result.reset_crt_defaults = true;
                        result.rebuild_crt_tables = true;
                        *tables_dirty = false;
                    }
                    match step {
                        SubMenuStepResult::Stay => {}
                        SubMenuStepResult::ToSubMenu(SubMenu::Settings {
                            selected,
                            value_flash,
                        }) => {
                            was_dirty_exit = *tables_dirty;
                            *tables_dirty = false;
                            next_submenu =
                                Some(PauseSubMenu::Settings(PauseSettingsScreen::Main {
                                    selected,
                                    value_flash,
                                }));
                        }
                        _ => {
                            was_dirty_exit = *tables_dirty;
                            *tables_dirty = false;
                            next_submenu =
                                Some(PauseSubMenu::Settings(PauseSettingsScreen::Main {
                                    selected: SETTINGS_IDX_CRT_SETTINGS,
                                    value_flash: 0,
                                }));
                        }
                    }
                }
                PauseSettingsScreen::Input(state) => {
                    if state.conflict_timer > 0 {
                        state.conflict_timer -= 1;
                        if state.conflict_timer == 0 {
                            state.conflict_message = None;
                        }
                    }
                    if !state.waiting_for_input {
                        let (outcome, sound) = step_input_settings_nav(
                            state,
                            input,
                            config,
                            explicit_config_path,
                            save_default_config,
                        );
                        result.sound = sound;
                        match outcome {
                            InputSettingsStepOutcome::Stay => {}
                            InputSettingsStepOutcome::StartRebind => {
                                state.waiting_for_input = true;
                            }
                            InputSettingsStepOutcome::ExitToSettings => {
                                next_submenu =
                                    Some(PauseSubMenu::Settings(PauseSettingsScreen::Main {
                                        selected: SETTINGS_IDX_INPUT,
                                        value_flash: 0,
                                    }));
                            }
                        }
                    }
                }
            }

            if config.crt_enabled != prev_crt {
                result.sync_crt_enabled = Some(config.crt_enabled);
            }
            if config.barrel_distortion != prev_barrel {
                result.sync_barrel_distortion = Some(config.barrel_distortion);
            }
            if config.glass_intensity != prev_glass {
                result.sync_glass_intensity = Some(config.glass_intensity);
            }
            if config.crt_config.signal_mode != prev_sig {
                result.sync_signal_mode = Some(config.crt_config.signal_mode);
            }
            if config.region != prev_region {
                result.sync_region_pal = Some(config.region == "pal");
            }
            if config.tv_cabinet_theme != prev_theme {
                result.sync_tv_cabinet_theme = Some(config.tv_cabinet_theme);
            }
            if config.audio_volume != prev_vol {
                result.sync_audio_volume = Some(config.audio_volume);
            }
            let new_table_key = (
                config.crt_config.scanline_intensity,
                config.crt_config.vignette_strength,
                config.crt_config.curvature_strength,
                config.crt_config.mask_mode.clone(),
                config.crt_config.mask_intensity,
                config.crt_config.signal_mode,
                config.glass_intensity,
            );
            if new_table_key != prev_table_key || was_reset || was_dirty_exit {
                result.rebuild_crt_tables = true;
            }

            ui.submenu = next_submenu.unwrap_or(submenu);
            return result;
        }
        PauseSubMenu::Achievements { scroll_offset } => {
            if input.up {
                *scroll_offset = scroll_offset.saturating_sub(1);
                result.sound = Some(PauseSoundEvent::Cursor);
            }
            if input.down {
                *scroll_offset = scroll_offset.saturating_add(1);
                result.sound = Some(PauseSoundEvent::Cursor);
            }
            if input.back || input.confirm {
                result.sound = Some(PauseSoundEvent::Back);
                ui.submenu = PauseSubMenu::Tools {
                    selected: PauseToolsItem::Achievements as usize,
                };
                return result;
            }
            ui.submenu = submenu;
        }
        PauseSubMenu::Cheats {
            selected,
            input_mode,
            input_buffer,
            message,
            message_timer,
        } => {
            if *input_mode {
                if !ui.pause_vkb.open || ui.pause_vkb.mode != VkbMode::GameGenie {
                    ui.pause_vkb.open_with_mode(VkbMode::GameGenie);
                }
                let mut cancel = false;
                let mut submit = false;
                let had_text_events = !text_keys.is_empty() || !input.typed_text.is_empty();
                for &key in text_keys {
                    match key {
                        Key::A
                        | Key::E
                        | Key::G
                        | Key::I
                        | Key::K
                        | Key::L
                        | Key::N
                        | Key::O
                        | Key::P
                        | Key::S
                        | Key::T
                        | Key::U
                        | Key::V
                        | Key::X
                        | Key::Y
                        | Key::Z => {
                            if input_buffer.len() < 8 {
                                if let Some(ch) = minifb_key_to_search_char(key) {
                                    input_buffer.push(ch);
                                }
                            }
                        }
                        Key::Backspace => {
                            input_buffer.pop();
                        }
                        Key::Enter | Key::NumPadEnter => submit = true,
                        Key::Escape => cancel = true,
                        _ => {}
                    }
                }
                for ch in input.typed_text.chars() {
                    let up = ch.to_ascii_uppercase();
                    if matches!(
                        up,
                        'A' | 'E'
                            | 'G'
                            | 'I'
                            | 'K'
                            | 'L'
                            | 'N'
                            | 'O'
                            | 'P'
                            | 'S'
                            | 'T'
                            | 'U'
                            | 'V'
                            | 'X'
                            | 'Y'
                            | 'Z'
                    ) && input_buffer.len() < 8
                    {
                        input_buffer.push(up);
                    }
                }
                if had_text_events {
                    ui.pause_vkb.tick_blink();
                    if input.backspace && !text_keys.contains(&Key::Backspace) {
                        input_buffer.pop();
                    }
                    result.sound = Some(PauseSoundEvent::Cursor);
                    if input.back {
                        cancel = true;
                    }
                    if input.vkb_submit {
                        submit = true;
                    }
                } else {
                    let prev_pos = (ui.pause_vkb.row, ui.pause_vkb.col);
                    match ui.pause_vkb.step(
                        VkbInput {
                            up: input.up,
                            down: input.down,
                            left: input.left,
                            right: input.right,
                            confirm: input.confirm,
                            back: input.back,
                            select: input.select,
                            space: input.vkb_space,
                            backspace: input.backspace,
                            submit: input.vkb_submit,
                        },
                        input_buffer,
                    ) {
                        VkbOutcome::Edited => result.sound = Some(PauseSoundEvent::Cursor),
                        VkbOutcome::Submitted => submit = true,
                        VkbOutcome::Closed => cancel = true,
                        VkbOutcome::None => {
                            if (ui.pause_vkb.row, ui.pause_vkb.col) != prev_pos {
                                result.sound = Some(PauseSoundEvent::Cursor);
                            }
                        }
                    }
                }
                if cancel {
                    *input_mode = false;
                    input_buffer.clear();
                    ui.pause_vkb.close();
                    result.sound = Some(PauseSoundEvent::Back);
                } else if submit {
                    if input_buffer.len() == 6 || input_buffer.len() == 8 {
                        if let Some(code) = oxidenes::bus::GameGenieCode::decode(input_buffer) {
                            bus.cheats.push(code);
                            bus.update_cheats_cache();
                            save_cheats(current_rom_name, &bus.cheats);
                            *message = Some(format!("ADDED: {}", input_buffer));
                            *message_timer = 120;
                            *input_mode = false;
                            ui.pause_vkb.close();
                            result.sound = Some(PauseSoundEvent::Confirm);
                        } else {
                            *message = Some("INVALID CODE".to_string());
                            *message_timer = 90;
                            ui.pause_vkb.open_with_mode(VkbMode::GameGenie);
                            result.sound = Some(PauseSoundEvent::Error);
                        }
                    } else {
                        *message = Some("NEED 6 OR 8 CHARS".to_string());
                        *message_timer = 90;
                        ui.pause_vkb.open_with_mode(VkbMode::GameGenie);
                        result.sound = Some(PauseSoundEvent::Error);
                    }
                    input_buffer.clear();
                }
                ui.submenu = submenu;
                return result;
            }

            let item_count = bus.cheats.len() + 3;
            if *selected >= item_count {
                *selected = item_count.saturating_sub(1);
            }
            if input.up {
                *selected = if *selected == 0 {
                    item_count - 1
                } else {
                    *selected - 1
                };
                result.sound = Some(PauseSoundEvent::Cursor);
            }
            if input.down || input.select {
                *selected = (*selected + 1) % item_count;
                result.sound = Some(PauseSoundEvent::Cursor);
            }
            if input.confirm {
                if *selected < bus.cheats.len() {
                    bus.cheats[*selected].enabled = !bus.cheats[*selected].enabled;
                    bus.update_cheats_cache();
                    save_cheats(current_rom_name, &bus.cheats);
                    result.sound = Some(PauseSoundEvent::Cursor);
                } else if *selected == bus.cheats.len() {
                    *input_mode = true;
                    input_buffer.clear();
                    ui.pause_vkb.open_with_mode(VkbMode::GameGenie);
                    result.sound = Some(PauseSoundEvent::Confirm);
                } else if *selected == bus.cheats.len() + 1 {
                    bus.cheats.clear();
                    bus.update_cheats_cache();
                    save_cheats(current_rom_name, &bus.cheats);
                    *selected = 0;
                    *message = Some("ALL CHEATS CLEARED".to_string());
                    *message_timer = 90;
                    result.sound = Some(PauseSoundEvent::Confirm);
                } else {
                    result.sound = Some(PauseSoundEvent::Back);
                    ui.submenu = PauseSubMenu::Tools {
                        selected: PauseToolsItem::Cheats as usize,
                    };
                    return result;
                }
            }
            if input.backspace && *selected < bus.cheats.len() {
                bus.cheats.remove(*selected);
                bus.update_cheats_cache();
                save_cheats(current_rom_name, &bus.cheats);
                let new_count = bus.cheats.len() + 3;
                if *selected >= new_count {
                    *selected = new_count.saturating_sub(1);
                }
                result.sound = Some(PauseSoundEvent::Confirm);
            }
            if input.back {
                result.sound = Some(PauseSoundEvent::Back);
                ui.submenu = PauseSubMenu::Tools {
                    selected: PauseToolsItem::Cheats as usize,
                };
                return result;
            }
            ui.submenu = submenu;
        }
        PauseSubMenu::Netplay {
            selected,
            editing_port,
            editing_ip,
        } => {
            if *editing_port {
                if !ui.pause_vkb.open || ui.pause_vkb.mode != VkbMode::NetplayPort {
                    ui.pause_vkb.open_with_mode(VkbMode::NetplayPort);
                }
                let mut cancel = false;
                let mut finish = false;
                let had_text_events = !text_keys.is_empty() || !input.typed_text.is_empty();
                for &key in text_keys {
                    match key {
                        Key::Key0 | Key::NumPad0 => {
                            if netplay_port_input.len() < 5 {
                                netplay_port_input.push('0');
                            }
                        }
                        Key::Key1 | Key::NumPad1 => {
                            if netplay_port_input.len() < 5 {
                                netplay_port_input.push('1');
                            }
                        }
                        Key::Key2 | Key::NumPad2 => {
                            if netplay_port_input.len() < 5 {
                                netplay_port_input.push('2');
                            }
                        }
                        Key::Key3 | Key::NumPad3 => {
                            if netplay_port_input.len() < 5 {
                                netplay_port_input.push('3');
                            }
                        }
                        Key::Key4 | Key::NumPad4 => {
                            if netplay_port_input.len() < 5 {
                                netplay_port_input.push('4');
                            }
                        }
                        Key::Key5 | Key::NumPad5 => {
                            if netplay_port_input.len() < 5 {
                                netplay_port_input.push('5');
                            }
                        }
                        Key::Key6 | Key::NumPad6 => {
                            if netplay_port_input.len() < 5 {
                                netplay_port_input.push('6');
                            }
                        }
                        Key::Key7 | Key::NumPad7 => {
                            if netplay_port_input.len() < 5 {
                                netplay_port_input.push('7');
                            }
                        }
                        Key::Key8 | Key::NumPad8 => {
                            if netplay_port_input.len() < 5 {
                                netplay_port_input.push('8');
                            }
                        }
                        Key::Key9 | Key::NumPad9 => {
                            if netplay_port_input.len() < 5 {
                                netplay_port_input.push('9');
                            }
                        }
                        Key::Backspace => {
                            netplay_port_input.pop();
                        }
                        Key::Enter | Key::NumPadEnter => finish = true,
                        Key::Escape => cancel = true,
                        _ => {}
                    }
                }
                for ch in input.typed_text.chars() {
                    if ch.is_ascii_digit() && netplay_port_input.len() < 5 {
                        netplay_port_input.push(ch);
                    }
                }
                if had_text_events {
                    ui.pause_vkb.tick_blink();
                    if input.backspace && !text_keys.contains(&Key::Backspace) {
                        netplay_port_input.pop();
                    }
                    result.sound = Some(PauseSoundEvent::Cursor);
                    if input.back {
                        cancel = true;
                    }
                    if input.vkb_submit {
                        finish = true;
                    }
                } else {
                    let prev_pos = (ui.pause_vkb.row, ui.pause_vkb.col);
                    match ui.pause_vkb.step(
                        VkbInput {
                            up: input.up,
                            down: input.down,
                            left: input.left,
                            right: input.right,
                            confirm: input.confirm,
                            back: input.back,
                            select: input.select,
                            space: input.vkb_space,
                            backspace: input.backspace,
                            submit: input.vkb_submit,
                        },
                        netplay_port_input,
                    ) {
                        VkbOutcome::Edited => result.sound = Some(PauseSoundEvent::Cursor),
                        VkbOutcome::Submitted => finish = true,
                        VkbOutcome::Closed => cancel = true,
                        VkbOutcome::None => {
                            if (ui.pause_vkb.row, ui.pause_vkb.col) != prev_pos {
                                result.sound = Some(PauseSoundEvent::Cursor);
                            }
                        }
                    }
                }
                if finish || cancel {
                    *editing_port = false;
                    ui.pause_vkb.close();
                    result.sound = Some(if finish {
                        PauseSoundEvent::Confirm
                    } else {
                        PauseSoundEvent::Back
                    });
                }
                ui.submenu = submenu;
                return result;
            }

            if *editing_ip {
                if !ui.pause_vkb.open || ui.pause_vkb.mode != VkbMode::NetplayAddr {
                    ui.pause_vkb.open_with_mode(VkbMode::NetplayAddr);
                }
                let mut cancel = false;
                let mut submit = false;
                let had_text_events = !text_keys.is_empty() || !input.typed_text.is_empty();
                for &key in text_keys {
                    match key {
                        Key::Key0 | Key::NumPad0 => {
                            if netplay_ip_input.len() < 21 {
                                netplay_ip_input.push('0');
                            }
                        }
                        Key::Key1 | Key::NumPad1 => {
                            if netplay_ip_input.len() < 21 {
                                netplay_ip_input.push('1');
                            }
                        }
                        Key::Key2 | Key::NumPad2 => {
                            if netplay_ip_input.len() < 21 {
                                netplay_ip_input.push('2');
                            }
                        }
                        Key::Key3 | Key::NumPad3 => {
                            if netplay_ip_input.len() < 21 {
                                netplay_ip_input.push('3');
                            }
                        }
                        Key::Key4 | Key::NumPad4 => {
                            if netplay_ip_input.len() < 21 {
                                netplay_ip_input.push('4');
                            }
                        }
                        Key::Key5 | Key::NumPad5 => {
                            if netplay_ip_input.len() < 21 {
                                netplay_ip_input.push('5');
                            }
                        }
                        Key::Key6 | Key::NumPad6 => {
                            if netplay_ip_input.len() < 21 {
                                netplay_ip_input.push('6');
                            }
                        }
                        Key::Key7 | Key::NumPad7 => {
                            if netplay_ip_input.len() < 21 {
                                netplay_ip_input.push('7');
                            }
                        }
                        Key::Key8 | Key::NumPad8 => {
                            if netplay_ip_input.len() < 21 {
                                netplay_ip_input.push('8');
                            }
                        }
                        Key::Key9 | Key::NumPad9 => {
                            if netplay_ip_input.len() < 21 {
                                netplay_ip_input.push('9');
                            }
                        }
                        Key::Period | Key::NumPadDot => {
                            if netplay_ip_input.len() < 21 {
                                netplay_ip_input.push('.');
                            }
                        }
                        Key::Semicolon => {
                            if netplay_ip_input.len() < 21 {
                                netplay_ip_input.push(':');
                            }
                        }
                        Key::Backspace => {
                            netplay_ip_input.pop();
                        }
                        Key::Enter | Key::NumPadEnter => submit = true,
                        Key::Escape => cancel = true,
                        _ => {}
                    }
                }
                for ch in input.typed_text.chars() {
                    if (ch.is_ascii_digit() || matches!(ch, '.' | ':'))
                        && netplay_ip_input.len() < 21
                    {
                        netplay_ip_input.push(ch);
                    }
                }
                if had_text_events {
                    ui.pause_vkb.tick_blink();
                    if input.backspace && !text_keys.contains(&Key::Backspace) {
                        netplay_ip_input.pop();
                    }
                    result.sound = Some(PauseSoundEvent::Cursor);
                    if input.back {
                        cancel = true;
                    }
                    if input.vkb_submit {
                        submit = true;
                    }
                } else {
                    let prev_pos = (ui.pause_vkb.row, ui.pause_vkb.col);
                    match ui.pause_vkb.step(
                        VkbInput {
                            up: input.up,
                            down: input.down,
                            left: input.left,
                            right: input.right,
                            confirm: input.confirm,
                            back: input.back,
                            select: input.select,
                            space: input.vkb_space,
                            backspace: input.backspace,
                            submit: input.vkb_submit,
                        },
                        netplay_ip_input,
                    ) {
                        VkbOutcome::Edited => result.sound = Some(PauseSoundEvent::Cursor),
                        VkbOutcome::Submitted => submit = true,
                        VkbOutcome::Closed => cancel = true,
                        VkbOutcome::None => {
                            if (ui.pause_vkb.row, ui.pause_vkb.col) != prev_pos {
                                result.sound = Some(PauseSoundEvent::Cursor);
                            }
                        }
                    }
                }
                if cancel {
                    *editing_ip = false;
                    ui.pause_vkb.close();
                    result.sound = Some(PauseSoundEvent::Back);
                    ui.submenu = submenu;
                    return result;
                }
                if submit {
                    *editing_ip = false;
                    ui.pause_vkb.close();
                    match netplay.join(netplay_ip_input) {
                        Ok(()) => {
                            result.overlay_message =
                                Some((format!("JOINING {}", netplay_ip_input), 120));
                            ui.paused = false;
                            ui.submenu = PauseSubMenu::None;
                            result.sound = Some(PauseSoundEvent::Confirm);
                            return result;
                        }
                        Err(e) => {
                            result.overlay_message = Some((format!("JOIN FAILED: {}", e), 120));
                            result.sound = Some(PauseSoundEvent::Error);
                        }
                    }
                }
                ui.submenu = submenu;
                return result;
            }

            if input.up {
                *selected = if *selected == 0 { 5 } else { *selected - 1 };
                result.sound = Some(PauseSoundEvent::Cursor);
            }
            if input.down {
                *selected = (*selected + 1) % 6;
                result.sound = Some(PauseSoundEvent::Cursor);
            }
            if *selected == 4 && (input.left || input.right) {
                netplay.input_delay = if input.left {
                    netplay.input_delay.saturating_sub(1).max(1)
                } else {
                    (netplay.input_delay + 1).min(5)
                };
                result.sound = Some(PauseSoundEvent::Cursor);
            }
            if input.confirm {
                match *selected {
                    0 => {
                        *editing_port = true;
                        ui.pause_vkb.open_with_mode(VkbMode::NetplayPort);
                        result.sound = Some(PauseSoundEvent::Confirm);
                    }
                    1 => {
                        if let Ok(port) = netplay_port_input.parse::<u16>() {
                            netplay.port = port;
                            match netplay.host() {
                                Ok(()) => {
                                    result.overlay_message =
                                        Some((format!("HOSTING PORT {}", netplay.port), 120));
                                    ui.paused = false;
                                    ui.submenu = PauseSubMenu::None;
                                    result.sound = Some(PauseSoundEvent::Confirm);
                                    return result;
                                }
                                Err(e) => {
                                    result.overlay_message =
                                        Some((format!("HOST FAILED: {}", e), 120));
                                    result.sound = Some(PauseSoundEvent::Error);
                                }
                            }
                        } else {
                            result.overlay_message = Some(("INVALID PORT".to_string(), 120));
                            result.sound = Some(PauseSoundEvent::Error);
                        }
                    }
                    2 => {
                        *editing_ip = true;
                        ui.pause_vkb.open_with_mode(VkbMode::NetplayAddr);
                        result.sound = Some(PauseSoundEvent::Confirm);
                    }
                    3 => {
                        netplay.disconnect();
                        result.overlay_message = Some(("NETPLAY DISCONNECTED".to_string(), 90));
                        result.sound = Some(PauseSoundEvent::Confirm);
                        ui.submenu = PauseSubMenu::Tools {
                            selected: PauseToolsItem::Netplay as usize,
                        };
                        return result;
                    }
                    4 => {
                        netplay.input_delay = if netplay.input_delay >= 5 {
                            1
                        } else {
                            netplay.input_delay + 1
                        };
                        result.sound = Some(PauseSoundEvent::Cursor);
                    }
                    5 => {
                        result.sound = Some(PauseSoundEvent::Back);
                        ui.submenu = PauseSubMenu::Tools {
                            selected: PauseToolsItem::Netplay as usize,
                        };
                        return result;
                    }
                    _ => {}
                }
            }
            if input.back {
                result.sound = Some(PauseSoundEvent::Back);
                ui.submenu = PauseSubMenu::Tools {
                    selected: PauseToolsItem::Netplay as usize,
                };
                return result;
            }
            ui.submenu = submenu;
        }
        PauseSubMenu::Tools { selected } => {
            if input.up {
                *selected = if *selected == 0 {
                    PauseToolsItem::COUNT - 1
                } else {
                    *selected - 1
                };
                result.sound = Some(PauseSoundEvent::Cursor);
            }
            if input.down || input.select {
                *selected = (*selected + 1) % PauseToolsItem::COUNT;
                result.sound = Some(PauseSoundEvent::Cursor);
            }
            if input.back {
                result.sound = Some(PauseSoundEvent::Back);
                ui.submenu = PauseSubMenu::None;
                return result;
            }
            if input.confirm {
                match PauseToolsItem::from_index(*selected) {
                    Some(PauseToolsItem::Cheats) => {
                        result.sound = Some(PauseSoundEvent::Confirm);
                        ui.submenu = PauseSubMenu::Cheats {
                            selected: 0,
                            input_mode: false,
                            input_buffer: String::new(),
                            message: None,
                            message_timer: 0,
                        };
                        return result;
                    }
                    Some(PauseToolsItem::Netplay) => {
                        result.sound = Some(PauseSoundEvent::Confirm);
                        ui.submenu = PauseSubMenu::Netplay {
                            selected: 0,
                            editing_port: false,
                            editing_ip: false,
                        };
                        return result;
                    }
                    Some(PauseToolsItem::Achievements) => {
                        result.sound = Some(PauseSoundEvent::Confirm);
                        ui.submenu = PauseSubMenu::Achievements { scroll_offset: 0 };
                        return result;
                    }
                    Some(PauseToolsItem::LoadScript) => {
                        let path = script_engine
                            .as_ref()
                            .and_then(|s| s.script_path.clone())
                            .or_else(|| default_script_path.map(ToString::to_string));
                        let mut succeeded = false;
                        if let Some(spath) = path {
                            let mut engine = ScriptEngine::init();
                            match engine.load_script(&spath) {
                                Ok(()) => {
                                    *script_engine = Some(engine);
                                    result.overlay_message =
                                        Some(("SCRIPT LOADED".to_string(), 90));
                                    result.sound = Some(PauseSoundEvent::Confirm);
                                    succeeded = true;
                                }
                                Err(e) => {
                                    eprintln!("[scripting] {}", e);
                                    result.overlay_message = Some(("SCRIPT ERROR".to_string(), 90));
                                    result.sound = Some(PauseSoundEvent::Error);
                                }
                            }
                        } else {
                            result.overlay_message =
                                Some(("NO SCRIPT SET (--script)".to_string(), 90));
                            result.sound = Some(PauseSoundEvent::Error);
                        }
                        if succeeded {
                            ui.paused = false;
                            ui.submenu = PauseSubMenu::None;
                        } else {
                            ui.submenu = submenu;
                        }
                        return result;
                    }
                    Some(PauseToolsItem::UnloadScript) => {
                        let had_script = script_engine.is_some();
                        if let Some(ref mut engine) = *script_engine {
                            engine.unload();
                            result.overlay_message = Some(("SCRIPT UNLOADED".to_string(), 90));
                            result.sound = Some(PauseSoundEvent::Confirm);
                        } else {
                            result.overlay_message = Some(("NO ACTIVE SCRIPT".to_string(), 90));
                            result.sound = Some(PauseSoundEvent::Back);
                        }
                        *script_engine = None;
                        if had_script {
                            ui.paused = false;
                            ui.submenu = PauseSubMenu::None;
                        } else {
                            ui.submenu = submenu;
                        }
                        return result;
                    }
                    Some(PauseToolsItem::SaveRecording) => {
                        let mut succeeded = false;
                        if recorder.frame_count() > 0 {
                            if let Some(base) = recordings_dir() {
                                let _ = std::fs::create_dir_all(&base);
                                let path = base.join(format!("{}.nrec", current_rom_name));
                                match recorder
                                    .save_to_file(path.to_str().unwrap_or("recording.nrec"))
                                {
                                    Ok(()) => {
                                        result.overlay_message =
                                            Some(("RECORDING SAVED".to_string(), 90));
                                        result.sound = Some(PauseSoundEvent::Confirm);
                                        succeeded = true;
                                    }
                                    Err(e) => {
                                        eprintln!("[recording] Save error: {}", e);
                                        result.overlay_message =
                                            Some(("SAVE FAILED".to_string(), 90));
                                        result.sound = Some(PauseSoundEvent::Error);
                                    }
                                }
                            } else {
                                result.overlay_message =
                                    Some(("NO RECORDINGS DIR".to_string(), 90));
                                result.sound = Some(PauseSoundEvent::Error);
                            }
                        } else {
                            result.overlay_message = Some(("NO RECORDING DATA".to_string(), 90));
                            result.sound = Some(PauseSoundEvent::Error);
                        }
                        if succeeded {
                            ui.paused = false;
                            ui.submenu = PauseSubMenu::None;
                        } else {
                            ui.submenu = submenu;
                        }
                        return result;
                    }
                    Some(PauseToolsItem::LoadRecording) => {
                        let mut succeeded = false;
                        if let Some(base) = recordings_dir() {
                            let path = base.join(format!("{}.nrec", current_rom_name));
                            match InputRecording::load_from_file(path.to_str().unwrap_or("")) {
                                Ok(loaded) => {
                                    let count = loaded.frame_count();
                                    *recorder = loaded;
                                    result.overlay_message =
                                        Some((format!("LOADED {} FRAMES", count), 90));
                                    result.sound = Some(PauseSoundEvent::Confirm);
                                    succeeded = true;
                                }
                                Err(e) => {
                                    eprintln!("[recording] Load error: {}", e);
                                    result.overlay_message = Some(("LOAD FAILED".to_string(), 90));
                                    result.sound = Some(PauseSoundEvent::Error);
                                }
                            }
                        } else {
                            result.overlay_message = Some(("NO RECORDINGS DIR".to_string(), 90));
                            result.sound = Some(PauseSoundEvent::Error);
                        }
                        if succeeded {
                            ui.paused = false;
                            ui.submenu = PauseSubMenu::None;
                        } else {
                            ui.submenu = submenu;
                        }
                        return result;
                    }
                    Some(PauseToolsItem::ExportFm2) => {
                        let mut succeeded = false;
                        if recorder.frame_count() > 0 {
                            if let Some(base) = recordings_dir() {
                                let _ = std::fs::create_dir_all(&base);
                                let path = base.join(format!("{}.fm2", current_rom_name));
                                match recorder.export_fm2(
                                    path.to_str().unwrap_or("recording.fm2"),
                                    current_rom_name,
                                ) {
                                    Ok(()) => {
                                        result.overlay_message =
                                            Some(("FM2 EXPORTED".to_string(), 90));
                                        result.sound = Some(PauseSoundEvent::Confirm);
                                        succeeded = true;
                                    }
                                    Err(e) => {
                                        eprintln!("[recording] FM2 export error: {}", e);
                                        result.overlay_message =
                                            Some(("EXPORT FAILED".to_string(), 90));
                                        result.sound = Some(PauseSoundEvent::Error);
                                    }
                                }
                            } else {
                                result.overlay_message =
                                    Some(("NO RECORDINGS DIR".to_string(), 90));
                                result.sound = Some(PauseSoundEvent::Error);
                            }
                        } else {
                            result.overlay_message = Some(("NO RECORDING DATA".to_string(), 90));
                            result.sound = Some(PauseSoundEvent::Error);
                        }
                        if succeeded {
                            ui.paused = false;
                            ui.submenu = PauseSubMenu::None;
                        } else {
                            ui.submenu = submenu;
                        }
                        return result;
                    }
                    Some(PauseToolsItem::Back) | None => {
                        result.sound = Some(PauseSoundEvent::Back);
                        ui.submenu = PauseSubMenu::None;
                        return result;
                    }
                }
            }
            ui.submenu = submenu;
        }
        PauseSubMenu::None => {
            if input.up {
                ui.pause_selected = if ui.pause_selected == 0 {
                    PauseMainItem::COUNT - 1
                } else {
                    ui.pause_selected - 1
                };
                ui.confirm_reset = false;
                result.sound = Some(PauseSoundEvent::Cursor);
            }
            if input.down || input.select {
                ui.pause_selected = (ui.pause_selected + 1) % PauseMainItem::COUNT;
                ui.confirm_reset = false;
                result.sound = Some(PauseSoundEvent::Cursor);
            }
            if ui.pause_selected != PauseMainItem::ResetGame as usize {
                ui.confirm_reset = false;
            }
            if ui.pause_selected == PauseMainItem::SaveState as usize
                || ui.pause_selected == PauseMainItem::LoadState as usize
            {
                if input.left {
                    ui.cycle_save_slot(-1);
                    result.sound = Some(PauseSoundEvent::Cursor);
                }
                if input.right {
                    ui.cycle_save_slot(1);
                    result.sound = Some(PauseSoundEvent::Cursor);
                }
            } else if ui.pause_selected == PauseMainItem::QuickVolume as usize
                && (input.left || input.right)
            {
                if input.left {
                    config.audio_volume = config.audio_volume.saturating_sub(5);
                }
                if input.right {
                    config.audio_volume = (config.audio_volume + 5).min(100);
                }
                persist_config_target(config, explicit_config_path, save_default_config);
                result.sync_audio_volume = Some(config.audio_volume);
                result.trigger_osd = Some((
                    OsdType::Volume {
                        muted: config.audio_volume == 0,
                    },
                    config.audio_volume as i32,
                ));
                result.sound = Some(PauseSoundEvent::Cursor);
            } else if ui.pause_selected == PauseMainItem::ToggleCrtFilter as usize
                && (input.left || input.right)
            {
                let next_preset = if input.left {
                    config.video_filter_preset().prev()
                } else {
                    config.video_filter_preset().next()
                };
                config.set_video_filter_preset_persisted(next_preset);
                persist_config_target(config, explicit_config_path, save_default_config);
                result.sync_crt_enabled = Some(config.crt_enabled);
                result.sync_signal_mode = Some(config.crt_config.signal_mode);
                result.trigger_osd = Some((OsdType::FilterPreset(next_preset), 0));
                result.sound = Some(PauseSoundEvent::Cursor);
            } else if ui.pause_selected == PauseMainItem::TvCabinet as usize
                && (input.left || input.right)
            {
                let next_theme = if input.left {
                    config.tv_cabinet_theme.prev()
                } else {
                    config.tv_cabinet_theme.next()
                };
                config.set_tv_cabinet_theme_persisted(next_theme);
                persist_config_target(config, explicit_config_path, save_default_config);
                result.sync_tv_cabinet_theme = Some(config.tv_cabinet_theme);
                result.overlay_message =
                    Some((format!("TV: {}", config.tv_cabinet_theme.full_label()), 90));
                result.sound = Some(PauseSoundEvent::Cursor);
            }
            if input.confirm {
                match PauseMainItem::from_index(ui.pause_selected) {
                    Some(PauseMainItem::ResumeGame) => {
                        ui.paused = false;
                        ui.submenu = PauseSubMenu::None;
                        result.sound = Some(PauseSoundEvent::Confirm);
                        return result;
                    }
                    Some(PauseMainItem::SaveState) => {
                        match execute_quick_save(ui, bus, cpu, saves_dir, current_rom_path, config)
                        {
                            Ok(slot) => {
                                result.overlay_message = Some((format!("STATE {slot} SAVED"), 90));
                                result.sound = Some(PauseSoundEvent::Confirm);
                                ui.paused = false;
                            }
                            Err(()) => {
                                result.overlay_message = Some(("SAVE FAILED".to_string(), 90));
                                result.sound = Some(PauseSoundEvent::Error);
                            }
                        }
                        ui.submenu = PauseSubMenu::None;
                        return result;
                    }
                    Some(PauseMainItem::LoadState) => {
                        match execute_load_selected_slot(
                            ui,
                            bus,
                            cpu,
                            saves_dir,
                            current_rom_path,
                            config,
                        ) {
                            Ok(slot) => {
                                result.clear_rewind = true;
                                result.overlay_message = Some((format!("STATE {slot} LOADED"), 90));
                                result.sound = Some(PauseSoundEvent::Confirm);
                                ui.paused = false;
                            }
                            Err(()) => {
                                let slot = ui.current_save_slot.clamp(1, 5);
                                result.overlay_message = Some((format!("SLOT {slot} EMPTY"), 90));
                                result.sound = Some(PauseSoundEvent::Error);
                            }
                        }
                        ui.submenu = PauseSubMenu::None;
                        return result;
                    }
                    Some(PauseMainItem::SaveScreenshot) => {
                        if save_screenshot(&bus.ppu.frame_data).is_some() {
                            result.overlay_message = Some(("SCREENSHOT SAVED".to_string(), 90));
                            result.sound = Some(PauseSoundEvent::Confirm);
                            ui.paused = false;
                        } else {
                            result.overlay_message = Some(("SCREENSHOT FAILED".to_string(), 90));
                            result.sound = Some(PauseSoundEvent::Error);
                        }
                        ui.submenu = PauseSubMenu::None;
                        return result;
                    }
                    Some(PauseMainItem::QuickVolume) => {
                        config.audio_volume = if config.audio_volume > 0 { 0 } else { 75 };
                        persist_config_target(config, explicit_config_path, save_default_config);
                        result.sync_audio_volume = Some(config.audio_volume);
                        result.trigger_osd = Some((
                            OsdType::Volume {
                                muted: config.audio_volume == 0,
                            },
                            config.audio_volume as i32,
                        ));
                        result.sound = Some(PauseSoundEvent::Confirm);
                        ui.submenu = PauseSubMenu::None;
                        return result;
                    }
                    Some(PauseMainItem::ToggleCrtFilter) => {
                        let next_preset = config.video_filter_preset().next();
                        config.set_video_filter_preset_persisted(next_preset);
                        persist_config_target(config, explicit_config_path, save_default_config);
                        result.sync_crt_enabled = Some(config.crt_enabled);
                        result.sync_signal_mode = Some(config.crt_config.signal_mode);
                        result.trigger_osd = Some((OsdType::FilterPreset(next_preset), 0));
                        result.sound = Some(PauseSoundEvent::Confirm);
                        ui.submenu = PauseSubMenu::None;
                        return result;
                    }
                    Some(PauseMainItem::TvCabinet) => {
                        config.set_tv_cabinet_theme_persisted(config.tv_cabinet_theme.next());
                        persist_config_target(config, explicit_config_path, save_default_config);
                        result.sync_tv_cabinet_theme = Some(config.tv_cabinet_theme);
                        result.overlay_message =
                            Some((format!("TV: {}", config.tv_cabinet_theme.full_label()), 90));
                        result.sound = Some(PauseSoundEvent::Confirm);
                        ui.submenu = PauseSubMenu::None;
                        return result;
                    }
                    Some(PauseMainItem::ResetGame) => {
                        if !ui.confirm_reset {
                            ui.confirm_reset = true;
                            result.overlay_message =
                                Some(("PRESS OK AGAIN TO RESET".to_string(), 90));
                            result.sound = Some(PauseSoundEvent::Cursor);
                        } else {
                            if let Some(rb) = rewind_buffer {
                                rb.push_immediate(bus, cpu);
                            }
                            cpu.reset(bus);
                            ui.confirm_reset = false;
                            result.overlay_message =
                                Some(("GAME RESET (BKSP:UNDO)".to_string(), 90));
                            result.sound = Some(PauseSoundEvent::Confirm);
                            ui.paused = false;
                        }
                        ui.submenu = PauseSubMenu::None;
                        return result;
                    }
                    Some(PauseMainItem::ToggleFavorite) => {
                        if !current_rom_path.is_empty() {
                            let added = toggle_favorite(config, current_rom_path);
                            persist_config_target(
                                config,
                                explicit_config_path,
                                save_default_config,
                            );
                            refresh_valid_lists(config, favorites_valid, recents_valid);
                            if added {
                                result.overlay_message =
                                    Some(("ADDED TO FAVORITES".to_string(), 90));
                                result.sound = Some(PauseSoundEvent::Confirm);
                            } else {
                                result.overlay_message =
                                    Some(("REMOVED FROM FAVORITES".to_string(), 90));
                                result.sound = Some(PauseSoundEvent::Back);
                            }
                        } else {
                            result.overlay_message = Some(("NO CARTRIDGE PATH".to_string(), 90));
                            result.sound = Some(PauseSoundEvent::Error);
                        }
                        ui.submenu = PauseSubMenu::None;
                        return result;
                    }
                    Some(PauseMainItem::SettingsAndControls) => {
                        result.sound = Some(PauseSoundEvent::Confirm);
                        ui.submenu = PauseSubMenu::Settings(PauseSettingsScreen::Main {
                            selected: 0,
                            value_flash: 0,
                        });
                        return result;
                    }
                    Some(PauseMainItem::ToolsAndExtras) => {
                        result.sound = Some(PauseSoundEvent::Confirm);
                        ui.submenu = PauseSubMenu::Tools { selected: 0 };
                        return result;
                    }
                    Some(PauseMainItem::ControlsAndShortcuts) => {
                        result.sound = Some(PauseSoundEvent::Confirm);
                        ui.submenu = PauseSubMenu::Controls;
                        return result;
                    }
                    Some(PauseMainItem::EjectCartridge) => {
                        result.eject_to_metaos = true;
                        result.save_sram_on_eject = true;
                        result.sound = Some(PauseSoundEvent::Back);
                        ui.submenu = PauseSubMenu::None;
                        return result;
                    }
                    None => {}
                }
            }
            if input.back {
                ui.confirm_reset = false;
                ui.paused = false;
                ui.submenu = PauseSubMenu::None;
                result.sound = Some(PauseSoundEvent::Back);
                return result;
            }
            ui.submenu = submenu;
        }
    }
    result
}

#[allow(clippy::too_many_arguments)]
fn render_pause_ui_to_fb(
    fb: &mut [u32],
    game_frame: &[u32],
    ui: &mut GameUiState,
    config: &EmulatorConfig,
    cheats: &[oxidenes::bus::GameGenieCode],
    netplay: &NetplaySession,
    script_engine: Option<&ScriptEngine>,
    achievement_engine: &AchievementEngine,
    recorder: &InputRecording,
    netplay_port_input: &str,
    netplay_ip_input: &str,
    current_rom_name: &str,
    current_rom_path: &str,
    prompts: &MenuPromptLabels,
) {
    dim_game_backdrop(fb, game_frame, ui.game_left_column_blanked, 3);

    match &mut ui.submenu {
        PauseSubMenu::Controls => {
            paint_menu_background(fb);
            draw_double_border_top(fb, 1);
            draw_double_border_bottom(fb, 28);
            draw_side_borders(fb);
            draw_text_centered_8x8(fb, "\x11 CONTROLS & SHORTCUTS \x11", 2, MENU_GOLD);
            draw_separator_line(fb, 3);

            draw_text_8x8(fb, "KEY", 3, 4, MENU_DARK_GRAY);
            draw_text_8x8(fb, "KB P1", 9, 4, MENU_GOLD);
            draw_text_8x8(fb, "KB P2", 16, 4, MENU_GOLD);
            draw_text_8x8(fb, "PAD1", 23, 4, MENU_GOLD);

            let kb1 = &config.input_bindings.keyboard_p1;
            let kb2 = &config.input_bindings.keyboard_p2;
            let pad1 = &config.input_bindings.controller_p1;
            let rows: [(&str, &str, &str, &str); 10] = [
                ("UP", &kb1.up, &kb2.up, "DPAD"),
                ("DN", &kb1.down, &kb2.down, "DPAD"),
                ("LF", &kb1.left, &kb2.left, "DPAD"),
                ("RT", &kb1.right, &kb2.right, "DPAD"),
                ("A", &kb1.a, &kb2.a, &pad1.a),
                ("B", &kb1.b, &kb2.b, &pad1.b),
                ("STRT", &kb1.start, &kb2.start, &pad1.start),
                ("SEL", &kb1.select, &kb2.select, &pad1.select),
                ("TRBA", &kb1.turbo_a, &kb2.turbo_a, &pad1.turbo_a),
                ("TRBB", &kb1.turbo_b, &kb2.turbo_b, &pad1.turbo_b),
            ];
            for (i, (label, k1, k2, p1)) in rows.iter().enumerate() {
                let r = 5 + i;
                draw_text_8x8(fb, label, 3, r, MENU_GRAY);
                draw_text_8x8(fb, &short_binding_label(k1), 9, r, MENU_WHITE);
                draw_text_8x8(fb, &short_binding_label(k2), 16, r, MENU_WHITE);
                draw_text_8x8(fb, &short_binding_label(p1), 23, r, MENU_LIGHT_BLUE);
            }

            draw_separator_line(fb, 15);
            draw_text_centered_8x8(fb, "SYSTEM SHORTCUTS", 16, MENU_GOLD);

            let sys_left: [(&str, &str); 6] = [
                ("PAUSE", "ESC"),
                ("EJECT", eject_hotkey_tag()),
                ("SAVE", save_hotkey_tag()),
                ("LOAD", load_hotkey_tag()),
                ("SLOTS", "1-5,F2"),
                ("VOL", "- / ="),
            ];
            let sys_right: [(&str, &str); 6] = [
                ("P.SAV", "R/F5"),
                ("P.LOD", "L/F9"),
                ("P.MNU", "ST+SL"),
                ("SHOT", "F8"),
                ("RW/FF", "BS/TB"),
                ("CRT/M", "F1/M"),
            ];
            for (i, ((ll, lv), (rl, rv))) in sys_left.iter().zip(sys_right.iter()).enumerate() {
                let r = 17 + i;
                draw_text_8x8(fb, ll, 3, r, MENU_GRAY);
                draw_text_8x8(fb, lv, 10, r, MENU_WHITE);
                draw_text_8x8(fb, rl, 17, r, MENU_GRAY);
                draw_text_8x8(fb, rv, 24, r, MENU_WHITE);
            }
            draw_text_8x8(fb, "BRT", 3, 23, MENU_GRAY);
            draw_text_8x8(fb, "SH+-/=", 10, 23, MENU_LIGHT_BLUE);
            draw_text_8x8(fb, "RESET", 17, 23, MENU_GRAY);
            draw_text_8x8(fb, "F7x2", 24, 23, MENU_LIGHT_BLUE);
            draw_text_centered_8x8(fb, "2-BTN: TAP START+SEL=MENU", 24, MENU_GOLD);
            draw_text_centered_8x8(fb, "R-CLICK / ESC / OK: BACK", 26, MENU_DARK_GRAY);
        }
        PauseSubMenu::Settings(screen) => match screen {
            PauseSettingsScreen::Main {
                selected,
                value_flash,
            } => {
                render_settings(
                    fb,
                    config,
                    *selected,
                    ui.pause_cursor_visible,
                    config.audio_volume,
                    config.glass_intensity,
                    *value_flash,
                    true,
                    prompts,
                );
                if *value_flash > 0 {
                    *value_flash -= 1;
                }
            }
            PauseSettingsScreen::Crt {
                selected,
                value_flash,
                ..
            } => {
                render_crt_settings(
                    fb,
                    config,
                    *selected,
                    ui.pause_cursor_visible,
                    *value_flash,
                    prompts,
                );
                if *value_flash > 0 {
                    *value_flash -= 1;
                }
            }
            PauseSettingsScreen::Input(state) => {
                render_input_settings(fb, state, ui.pause_cursor_visible, true, prompts);
            }
        },
        PauseSubMenu::Achievements { scroll_offset } => {
            draw_modal_box(
                fb,
                PAUSE_MODAL_LEFT,
                PAUSE_MODAL_RIGHT,
                3,
                27,
                MENU_PANEL,
                MENU_GOLD,
            );
            let title_core = if achievement_engine.game_title.is_empty() {
                "ACHIEVEMENTS".to_string()
            } else {
                truncate_with_ellipsis_chars(&achievement_engine.game_title.to_uppercase(), 24)
            };
            draw_text_centered_8x8(fb, &title_core, 4, MENU_GOLD);
            let stats = format!(
                "{}/{} UNLOCKED {}PTS",
                achievement_engine.unlocked_count,
                achievement_engine.achievements.len(),
                achievement_engine.total_points
            );
            draw_text_centered_8x8(fb, &truncate_with_ellipsis_chars(&stats, 24), 5, MENU_WHITE);
            for x in 32..224 {
                if x % 4 < 2 {
                    fb[52 * 256 + x] = MENU_DARK_GRAY;
                }
            }
            let total_ach = achievement_engine.achievements.len();
            if total_ach == 0 {
                *scroll_offset = 0;
                draw_text_centered_8x8(fb, "NO ACHIEVEMENTS LOADED", 11, MENU_DARK_GRAY);
                draw_text_centered_8x8(fb, "PLACE JSON FILES IN", 13, MENU_DARK_GRAY);
                draw_text_centered_8x8(fb, "~/.nes-emulator/", 15, MENU_DARK_GRAY);
                draw_text_centered_8x8(fb, "achievements/", 16, MENU_DARK_GRAY);
            } else {
                let max_visible = 16usize;
                let max_scroll = total_ach.saturating_sub(max_visible);
                *scroll_offset = (*scroll_offset).min(max_scroll);
                for (i, ach) in achievement_engine
                    .achievements
                    .iter()
                    .skip(*scroll_offset)
                    .take(max_visible)
                    .enumerate()
                {
                    let row = 7 + i;
                    let icon = if ach.unlocked { "\x0F" } else { "." };
                    let raw = format!("{} {} ({})", icon, ach.title, ach.points);
                    let label = truncate_with_ellipsis_chars(&raw, 23);
                    let color = if ach.unlocked { 0x44FF44 } else { MENU_GRAY };
                    draw_text_8x8(fb, &label, 5, row, color);
                }
            }
            let footer = if total_ach > 16 {
                "UP/DN:SCROLL  ESC:BACK"
            } else {
                "ESC / OK / CLICK:BACK"
            };
            draw_text_centered_8x8(fb, footer, 25, MENU_DARK_GRAY);
        }
        PauseSubMenu::Cheats {
            selected,
            input_mode,
            input_buffer,
            message,
            message_timer,
        } => {
            draw_modal_box(
                fb,
                PAUSE_MODAL_LEFT,
                PAUSE_MODAL_RIGHT,
                4,
                26,
                MENU_PANEL,
                MENU_LIGHT_BLUE,
            );
            draw_text_centered_8x8(fb, "\x11 CHEATS \x11", 5, MENU_GOLD);
            for x in 32..224 {
                if x % 4 < 2 {
                    fb[52 * 256 + x] = MENU_DARK_GRAY;
                }
            }
            let total_items = cheats.len() + 3;
            let max_visible = 10usize;
            let scroll_offset = if *selected >= max_visible {
                *selected - max_visible + 1
            } else {
                0
            };
            for i in 0..max_visible.min(total_items) {
                let item_idx = scroll_offset + i;
                if item_idx >= total_items {
                    break;
                }
                let row = 7 + i;
                let is_sel = item_idx == *selected;
                if is_sel {
                    draw_menu_selection(fb, row, 28, 228);
                    if ui.pause_cursor_visible {
                        draw_char_8x8(fb, '\x10', 4, row, MENU_WHITE);
                    }
                }
                let color = if is_sel { MENU_WHITE } else { MENU_GRAY };
                let label = if item_idx < cheats.len() {
                    let status = if cheats[item_idx].enabled {
                        "ON "
                    } else {
                        "OFF"
                    };
                    truncate_with_ellipsis_chars(
                        &format!("[{}] {}", status, cheats[item_idx].code_str),
                        22,
                    )
                } else if item_idx == cheats.len() {
                    "ADD CODE...".to_string()
                } else if item_idx == cheats.len() + 1 {
                    "CLEAR ALL".to_string()
                } else {
                    "BACK".to_string()
                };
                draw_text_8x8(fb, &label, 5, row, color);
            }

            if *message_timer > 0 {
                *message_timer -= 1;
                if let Some(ref msg) = *message {
                    draw_text_centered_8x8(
                        fb,
                        &truncate_with_ellipsis_chars(msg, 24),
                        23,
                        0x44FF44,
                    );
                }
                if *message_timer == 0 {
                    *message = None;
                }
            }

            if *input_mode {
                if !ui.pause_vkb.open || ui.pause_vkb.mode != VkbMode::GameGenie {
                    ui.pause_vkb.open_with_mode(VkbMode::GameGenie);
                }
                ui.pause_vkb.render(fb, input_buffer, None);
            } else {
                draw_text_centered_8x8(fb, "ESC:BACK BS:DEL ENT:GO", 24, MENU_DARK_GRAY);
            }
        }
        PauseSubMenu::Netplay {
            selected,
            editing_port,
            editing_ip,
        } => {
            draw_modal_box(
                fb,
                PAUSE_MODAL_LEFT,
                PAUSE_MODAL_RIGHT,
                7,
                26,
                MENU_PANEL,
                MENU_LIGHT_BLUE,
            );
            draw_text_centered_8x8(fb, "\x11 NETPLAY \x11", 8, MENU_GOLD);
            let status_color = if netplay.is_connected() {
                0x44FF44
            } else {
                MENU_GRAY
            };
            draw_text_centered_8x8(
                fb,
                &truncate_with_ellipsis_chars(netplay.status_text(), 24),
                9,
                status_color,
            );
            for x in 32..224 {
                if x % 4 < 2 {
                    fb[84 * 256 + x] = MENU_DARK_GRAY;
                }
            }

            let port_str = if *editing_port {
                format!("PORT: {}_", netplay_port_input)
            } else {
                format!("PORT: {}", netplay_port_input)
            };
            let host_str = format!("HOST (PORT {})", netplay.port);
            let delay_str = format!("INPUT DELAY: < {} >", netplay.input_delay);
            let items: [String; 6] = [
                truncate_with_ellipsis_chars(&port_str, 22),
                truncate_with_ellipsis_chars(&host_str, 22),
                "JOIN...".to_string(),
                "DISCONNECT".to_string(),
                truncate_with_ellipsis_chars(&delay_str, 22),
                "BACK".to_string(),
            ];
            for (i, item) in items.iter().enumerate() {
                let row = PAUSE_NETPLAY_ROWS[i];
                let is_sel = i == *selected;
                if is_sel {
                    draw_menu_selection(fb, row, 28, 228);
                    if ui.pause_cursor_visible {
                        draw_char_8x8(fb, '\x10', 4, row, MENU_WHITE);
                    }
                }
                let color = if is_sel {
                    MENU_WHITE
                } else if i == 5 {
                    MENU_GOLD
                } else {
                    MENU_GRAY
                };
                draw_text_8x8(fb, item, 5, row, color);
            }

            if *editing_ip {
                if !ui.pause_vkb.open || ui.pause_vkb.mode != VkbMode::NetplayAddr {
                    ui.pause_vkb.open_with_mode(VkbMode::NetplayAddr);
                }
                ui.pause_vkb.render(fb, netplay_ip_input, None);
            } else if *editing_port {
                if !ui.pause_vkb.open || ui.pause_vkb.mode != VkbMode::NetplayPort {
                    ui.pause_vkb.open_with_mode(VkbMode::NetplayPort);
                }
                ui.pause_vkb.render(fb, netplay_port_input, None);
            } else {
                draw_text_centered_8x8(fb, "ESC:BACK L/R:DLY ENT:OK", 24, MENU_DARK_GRAY);
            }
        }
        PauseSubMenu::Tools { selected } => {
            draw_modal_box(
                fb,
                PAUSE_MODAL_LEFT,
                PAUSE_MODAL_RIGHT,
                PAUSE_MODAL_TOP,
                PAUSE_MODAL_BOTTOM,
                MENU_BG,
                MENU_LIGHT_BLUE,
            );
            draw_text_centered_8x8(fb, "\x11 TOOLS & EXTRAS \x11", 3, MENU_GOLD);
            for x in 32..224 {
                if x % 4 < 2 {
                    fb[36 * 256 + x] = MENU_DARK_GRAY;
                }
            }

            let net_status = match &netplay.state {
                NetplayState::Connected => format!("NETPLAY ({}MS)", netplay.ping_ms),
                NetplayState::Hosting { .. } => "NETPLAY (HOSTING)".to_string(),
                NetplayState::Connecting => "NETPLAY (...)".to_string(),
                _ => "NETPLAY".to_string(),
            };
            let script_status = if script_engine.is_some_and(|s| s.active) {
                "RELOAD SCRIPT".to_string()
            } else {
                "LOAD SCRIPT".to_string()
            };
            let ach_label = if achievement_engine.achievements.is_empty() {
                "ACHIEVEMENTS".to_string()
            } else {
                format!(
                    "ACHIEVEMENTS ({}/{})",
                    achievement_engine.unlocked_count,
                    achievement_engine.achievements.len()
                )
            };
            let rec_label = if recorder.is_recording() {
                format!("SAVE REC ({} FR)", recorder.frame_count())
            } else {
                "SAVE RECORDING".to_string()
            };
            let cheat_label = format!("CHEATS ({})", cheats.len());
            let items: [String; PauseToolsItem::COUNT] = [
                truncate_with_ellipsis_chars(&cheat_label, 22),
                truncate_with_ellipsis_chars(&net_status, 22),
                truncate_with_ellipsis_chars(&ach_label, 22),
                script_status,
                "UNLOAD SCRIPT".to_string(),
                truncate_with_ellipsis_chars(&rec_label, 22),
                "LOAD RECORDING".to_string(),
                "EXPORT FM2".to_string(),
                "BACK TO PAUSE MENU".to_string(),
            ];
            for (i, (item, &row)) in items.iter().zip(PAUSE_TOOLS_ROWS.iter()).enumerate() {
                if i == *selected {
                    draw_menu_selection(fb, row, 28, 228);
                    if ui.pause_cursor_visible {
                        draw_char_8x8(fb, '\x10', 4, row, MENU_WHITE);
                    }
                }
                let color = if i == *selected {
                    MENU_WHITE
                } else if i == PauseToolsItem::Back as usize {
                    MENU_GOLD
                } else {
                    MENU_GRAY
                };
                draw_text_8x8(fb, item, 5, row, color);
            }
            for x in 32..224 {
                if x % 4 < 2 {
                    fb[(21 * 8 + 4) * 256 + x] = MENU_DARK_GRAY;
                }
            }
            draw_text_centered_8x8(fb, "A/ENT:OK   B/ESC:BACK", 26, MENU_DARK_GRAY);
        }
        PauseSubMenu::None => {
            draw_modal_box(
                fb,
                PAUSE_MODAL_LEFT,
                PAUSE_MODAL_RIGHT,
                PAUSE_MODAL_TOP,
                PAUSE_MODAL_BOTTOM,
                MENU_BG,
                MENU_LIGHT_BLUE,
            );
            let title_core = if current_rom_name.is_empty() {
                "PAUSED".to_string()
            } else {
                truncate_with_ellipsis_chars(&current_rom_name.to_uppercase(), 20)
            };
            draw_text_centered_8x8(fb, &format!("\x11 {} \x11", title_core), 3, MENU_GOLD);
            for x in 30..226 {
                if x % 4 < 2 {
                    fb[34 * 256 + x] = MENU_DARK_GRAY;
                }
            }

            draw_text_8x8(fb, "QUICK ACTIONS", 5, 5, MENU_GOLD);
            draw_text_8x8(
                fb,
                &format!("SLOT {}/5", ui.current_save_slot),
                20,
                5,
                MENU_LIGHT_BLUE,
            );

            let save_label = format!("SAVE STATE <{}>", ui.current_save_slot);
            let load_label = format!("LOAD STATE <{}>", ui.current_save_slot);
            let vol_label = if config.audio_volume == 0 {
                "VOL: < MUTE >".to_string()
            } else {
                format!("VOL: <{:>3}% >", config.audio_volume.clamp(0, 100))
            };
            let crt_label = config.video_filter_preset().pause_label();
            let tv_label = format!("TV: <{}>", config.tv_cabinet_theme.pause_short_label());
            let reset_label = if ui.confirm_reset {
                "CONFIRM RESET!"
            } else {
                "RESET GAME"
            };
            let fav_label = if !current_rom_path.is_empty() && is_favorite(config, current_rom_path)
            {
                "FAVORITE: YES"
            } else {
                "FAVORITE: NO"
            };
            let eject_label = format!("EJECT CARTRIDGE  {}", eject_hotkey_tag());

            let items: [&str; PauseMainItem::COUNT] = [
                "RESUME GAME",
                &save_label,
                &load_label,
                "SCREENSHOT",
                &vol_label,
                crt_label,
                &tv_label,
                reset_label,
                fav_label,
                "SETTINGS & CONTROLS  >",
                "TOOLS & EXTRAS       >",
                "SHORTCUTS & HELP     >",
                &eject_label,
            ];

            for (i, (&item, &row)) in items.iter().zip(PAUSE_MAIN_ROWS.iter()).enumerate() {
                let is_selected = i == ui.pause_selected;
                let x_right = if i <= 7 { 154 } else { 228 };
                if is_selected {
                    draw_menu_selection(fb, row, 28, x_right);
                    if ui.pause_cursor_visible {
                        draw_char_8x8(fb, '\x10', 4, row, MENU_WHITE);
                    }
                }
                let color = if i == PauseMainItem::ResetGame as usize && ui.confirm_reset {
                    0xFF5555
                } else if i == PauseMainItem::EjectCartridge as usize {
                    MENU_GOLD
                } else if is_selected {
                    MENU_WHITE
                } else {
                    MENU_GRAY
                };
                draw_text_8x8(fb, item, 5, row, color);
            }

            // Inline 64x60 save-slot thumbnail preview inside modal box (y=50..114)
            let pbox_x = 158usize;
            let pbox_y = 50usize;
            let pbox_w = 68usize;
            let pbox_h = 64usize;
            let slot_idx = (ui.current_save_slot as usize).saturating_sub(1).min(4);
            let is_last = ui.last_saved_slot == Some(ui.current_save_slot);
            let has_thumb = ui.thumbnail_cache[slot_idx]
                .as_ref()
                .is_some_and(|t| t.len() >= 64 * 60 * 3);
            let border_hi = if has_thumb || is_last {
                MENU_GOLD
            } else {
                MENU_LIGHT_BLUE
            };
            for dy in 0..pbox_h {
                for dx in 0..pbox_w {
                    let px = pbox_x + dx;
                    let py = pbox_y + dy;
                    let outer = dx == 0 || dx == pbox_w - 1 || dy == 0 || dy == pbox_h - 1;
                    let inner = dx == 1 || dx == pbox_w - 2 || dy == 1 || dy == pbox_h - 2;
                    fb[py * 256 + px] = if outer {
                        border_hi
                    } else if inner {
                        MENU_BORDER_DIM
                    } else {
                        MENU_PANEL
                    };
                }
            }
            if let Some(ref thumb) = ui.thumbnail_cache[slot_idx] {
                if thumb.len() >= 64 * 60 * 3 {
                    for ty in 0..60usize {
                        for tx in 0..64usize {
                            let off = (ty * 64 + tx) * 3;
                            let r = thumb[off] as u32;
                            let g = thumb[off + 1] as u32;
                            let b = thumb[off + 2] as u32;
                            fb[(pbox_y + 2 + ty) * 256 + (pbox_x + 2 + tx)] =
                                (r << 16) | (g << 8) | b;
                        }
                    }
                }
            } else {
                draw_text_8x8(fb, "EMPTY", 21, 9, MENU_DARK_GRAY);
            }
            let slot_status = if is_last {
                format!("S{}  LAST", ui.current_save_slot)
            } else if has_thumb {
                format!("S{} SAVED", ui.current_save_slot)
            } else {
                format!("S{} EMPTY", ui.current_save_slot)
            };
            draw_text_8x8(
                fb,
                &slot_status,
                20,
                15,
                if is_last || has_thumb {
                    MENU_GOLD
                } else {
                    MENU_GRAY
                },
            );

            for x in 30..226 {
                if x % 4 < 2 {
                    fb[131 * 256 + x] = MENU_DARK_GRAY;
                    fb[172 * 256 + x] = MENU_DARK_GRAY;
                    fb[188 * 256 + x] = MENU_DARK_GRAY;
                }
            }
            let subhint = match PauseMainItem::from_index(ui.pause_selected) {
                Some(PauseMainItem::SaveState) => {
                    format!("LF/RT:SLOT {}/R:SAVE", save_hotkey_tag())
                }
                Some(PauseMainItem::LoadState) => {
                    format!("LF/RT:SLOT {}/L:LOAD", load_hotkey_tag())
                }
                Some(PauseMainItem::SaveScreenshot) => "SAVE PNG SCREENSHOT".to_string(),
                Some(PauseMainItem::QuickVolume) => "LF/RT:VOL +/-5 ENT:MUTE".to_string(),
                Some(PauseMainItem::ToggleCrtFilter) => "LF/RT: SIGNAL & CRT MODE".to_string(),
                Some(PauseMainItem::TvCabinet) => {
                    format!("<{}>", config.tv_cabinet_theme.full_label())
                }
                Some(PauseMainItem::ResetGame) => {
                    if ui.confirm_reset {
                        "OK:RESET NOW  ESC:CANCEL".to_string()
                    } else {
                        "PRESS OK TO ARM RESET".to_string()
                    }
                }
                Some(PauseMainItem::SettingsAndControls) => "CRT, TV, VOL & CONTROLS".to_string(),
                Some(PauseMainItem::EjectCartridge) => "SAVE & RETURN TO TV MENU".to_string(),
                _ => "SEL:NEXT  EJECT:NEW GAME".to_string(),
            };
            draw_text_centered_8x8(
                fb,
                &truncate_with_ellipsis_chars(&subhint, 24),
                24,
                MENU_GRAY,
            );
            draw_text_centered_8x8(fb, prompts.pause_footer, 26, MENU_DARK_GRAY);
        }
    }
}

fn hit_test_mouse_menu_pill(frame_x: usize, frame_y: usize) -> bool {
    (SCREEN_X + 18..=SCREEN_X + 104).contains(&frame_x)
        && (SCREEN_Y + 14..=SCREEN_Y + 40).contains(&frame_y)
}

fn draw_mouse_menu_pill_on_composite(composite_buffer: &mut [u32], hovered: bool) {
    let x0 = SCREEN_X + 18;
    let x1 = SCREEN_X + 104;
    let y0 = SCREEN_Y + 14;
    let y1 = SCREEN_Y + 40;
    let border = if hovered { MENU_GOLD } else { 0x6C7A8E };
    let text_col = if hovered { 0xFFFFFF } else { 0xD8E2EC };
    for y in y0..=y1 {
        if y >= WINDOW_HEIGHT {
            continue;
        }
        let row_off = y * WINDOW_WIDTH;
        for x in x0..=x1 {
            if x >= WINDOW_WIDTH {
                continue;
            }
            let is_edge = x == x0 || x == x1 || y == y0 || y == y1;
            let idx = row_off + x;
            if idx < composite_buffer.len() {
                if is_edge {
                    composite_buffer[idx] = border;
                } else {
                    let p = composite_buffer[idx];
                    let r = ((p >> 16) & 0xFF) / 3;
                    let g = ((p >> 8) & 0xFF) / 3;
                    let b = (p & 0xFF) / 3;
                    composite_buffer[idx] = (r << 16) | (g << 8) | b;
                }
            }
        }
    }
    let label = "[MENU]";
    let tw = crt_hud_text_width(label);
    let tx = x0 + (x1 - x0 + 1).saturating_sub(tw) / 2;
    let ty = y0 + (y1 - y0 + 1).saturating_sub(CRT_HUD_LINE_H) / 2;
    draw_crt_hud_text(composite_buffer, label, tx, ty, text_col, 255);
}

fn render_help_overlay_on_composite(composite_buffer: &mut [u32], config: &EmulatorConfig) {
    for y in SCREEN_Y..(SCREEN_Y + SCREEN_H) {
        for x in SCREEN_X..(SCREEN_X + SCREEN_W) {
            let idx = y * WINDOW_WIDTH + x;
            if idx < composite_buffer.len() {
                let p = composite_buffer[idx];
                let r = ((p >> 16) & 0xFF) / 4;
                let g = ((p >> 8) & 0xFF) / 4;
                let b = (p & 0xFF) / 4;
                composite_buffer[idx] = (r << 16) | (g << 8) | b;
            }
        }
    }

    let col1_x = SCREEN_X + 42;
    let col2_x = SCREEN_X + 472;
    let top_y = SCREEN_Y + 46;
    let color = 0x44FF44;
    let header_col = 0xFFFF00;
    let dim = 0xB8C2CC;

    let kb1 = &config.input_bindings.keyboard_p1;
    let dpad_line = if kb1.up == "W" && kb1.left == "A" && kb1.down == "S" && kb1.right == "D" {
        "WASD/ARROWS D-PAD".to_string()
    } else {
        format!(
            "{}/{}/{}/{} D-PAD",
            short_binding_label(&kb1.up),
            short_binding_label(&kb1.left),
            short_binding_label(&kb1.down),
            short_binding_label(&kb1.right)
        )
    };
    let ab_line = format!(
        "{:<5}/ {:<5} A / B",
        short_binding_label(&kb1.a),
        short_binding_label(&kb1.b)
    );
    let start_line = format!("{:<11} START", short_binding_label(&kb1.start));
    let select_line = format!("{:<11} SELECT", short_binding_label(&kb1.select));
    let turbo_line = format!(
        "{:<5}/ {:<5} TURBO A/B",
        short_binding_label(&kb1.turbo_a),
        short_binding_label(&kb1.turbo_b)
    );

    let mut y1 = top_y;
    draw_crt_hud_text(
        composite_buffer,
        "=== CONTROLS ===",
        col1_x,
        y1,
        header_col,
        255,
    );
    y1 += 32;
    for line in [
        dpad_line.as_str(),
        ab_line.as_str(),
        start_line.as_str(),
        select_line.as_str(),
        turbo_line.as_str(),
    ] {
        draw_crt_hud_text(composite_buffer, line, col1_x, y1, color, 255);
        y1 += 30;
    }

    y1 += 28;
    draw_crt_hud_text(
        composite_buffer,
        "=== DISPLAY ===",
        col1_x,
        y1,
        header_col,
        255,
    );
    y1 += 32;
    for line in [
        "SHIFT+F1    NEXT TV",
        "F1 / AV     CRT FILTER",
        "F10 / F12   PERF / HELP",
        "F11         FULLSCREEN",
        "M           MUTE/UNMUTE",
        "- / =       VOL -5/+5",
        "SHIFT+ -/=  BRIGHTNESS",
    ] {
        draw_crt_hud_text(composite_buffer, line, col1_x, y1, color, 255);
        y1 += 30;
    }

    let mut y2 = top_y;
    draw_crt_hud_text(
        composite_buffer,
        "=== EMULATOR ===",
        col2_x,
        y2,
        header_col,
        255,
    );
    y2 += 32;
    let eject_line = format!("{}       EJECT ROM", eject_hotkey_tag());
    let save_line = format!("{}/F5    QUICK SAVE", save_hotkey_tag());
    let load_line = format!("{}/F9   LOAD STATE", load_hotkey_tag());
    let power_line = format!("{}/PWR TV POWER", tv_power_hotkey_tag());
    let emu_lines: [&str; 13] = [
        "ESC/ST+SEL  PAUSE MENU",
        "R-CLICK     PAUSE MENU",
        &eject_line,
        &save_line,
        &load_line,
        "R / L       SAVE / LOAD",
        "TAB / BKSP  FFWD / REW",
        "F2-F4,F6    SLOT 1-5",
        "1-5         SELECT SLOT",
        "F7 (x2)     RESET GAME",
        "F8          SCREENSHOT",
        &power_line,
        "AV/VOL/CH   PANEL BTNS",
    ];
    for line in emu_lines {
        draw_crt_hud_text(composite_buffer, line, col2_x, y2, color, 255);
        y2 += 30;
    }

    let footer = "ESC, ENT, F12 OR CLICK TO CLOSE";
    let fx = SCREEN_X + SCREEN_W.saturating_sub(crt_hud_text_width(footer)) / 2;
    draw_crt_hud_text(composite_buffer, footer, fx, SCREEN_Y + 592, dim, 255);
}

fn should_dismiss_help_overlay(
    keys_pressed: &[Key],
    p1_b_key: Option<Key>,
    left_click: bool,
    right_click: bool,
) -> bool {
    if left_click || right_click {
        return true;
    }
    keys_pressed.iter().any(|&k| {
        matches!(k, Key::Escape | Key::Enter | Key::NumPadEnter | Key::F12) || Some(k) == p1_b_key
    })
}

fn run_headless_cli(opts: &ParsedCliArgs) -> ! {
    match run_headless_cli_inner(opts) {
        Ok(report) => {
            if !opts.quiet {
                println!(
                    "Headless run complete: mode={} rom={} frames={} final_state={} screenshots={}",
                    report.mode,
                    report.rom_label,
                    report.frames_executed,
                    report.final_ui_state,
                    report.screenshots.len()
                );
            }
            std::process::exit(0);
        }
        Err(err) => {
            eprintln!("Headless run failed: {err}");
            std::process::exit(1);
        }
    }
}

fn run_headless_cli_inner(opts: &ParsedCliArgs) -> Result<HeadlessRunReport, String> {
    set_headless_dialog_guard(true);
    let config_save_path = opts.config_path.as_deref().map(PathBuf::from);
    let mut config = if let Some(ref cfg_path) = config_save_path {
        load_config_from_path(cfg_path)
    } else {
        EmulatorConfig::default()
    };
    if let Some(preset) = opts.filter_override {
        config.apply_cli_filter_override(preset);
    }
    if opts.no_crt {
        config.apply_cli_filter_override(VideoFilterPreset::RawPixels);
    }
    if let Some(theme) = opts.tv_theme {
        config.apply_cli_tv_theme_override(theme);
    }

    let mut script_spec = String::new();
    if let Some(ref script_file) = opts.input_script_file {
        let content = fs::read_to_string(script_file)
            .map_err(|e| format!("failed to read --input-script-file '{script_file}': {e}"))?;
        script_spec.push_str(&content);
        script_spec.push('\n');
    }
    if let Some(ref inline) = opts.input_script {
        script_spec.push_str(inline);
    }
    let input_script = HeadlessInputScript::parse(&script_spec)?;

    let romdb = RomDatabase::new();
    if config.auto_discover_roms
        || std::env::var_os("OXIDENES_AUTO_DISCOVER").is_some_and(|v| v == "1" || v == "true")
    {
        let _ = run_discovery_scan(
            &effective_discovery_roots(&config),
            &default_rom_library_dir(),
            &romdb,
        );
    }
    let mut compositor = CabinetCompositor::new(&config);
    let mut crt_enabled = config.crt_enabled;
    let mut barrel_distortion = config.barrel_distortion;
    let mut audio_volume = config.audio_volume;
    let mut glass_intensity = config.glass_intensity;

    let mut initial_menu = MenuState::new();
    initial_menu.refresh_vault_count(&config);
    let mut emulator_state = EmulatorState::Menu(initial_menu);

    let mut game_bus: Option<Bus> = None;
    let mut game_cpu: Option<Cpu> = None;
    let mut rom_label = "metaos".to_string();
    let mut mapper_id: Option<u16> = None;
    let mut has_battery = false;
    let mut game_ui = GameUiState::new();
    let mut repeat_tracker = RepeatTracker::new();
    let mut netplay = NetplaySession::new();
    let mut achievement_engine = AchievementEngine::new();
    let mut recorder = InputRecording::new([0u8; 32]);
    let mut rom_sha256 = [0u8; 32];
    let mut current_rom_name = String::new();
    let mut current_rom_path = String::new();
    let mut netplay_port_input = "7777".to_string();
    let mut netplay_ip_input = "127.0.0.1:7777".to_string();
    let saves_dir = save_state_dir();

    fn load_headless_rom_bytes(
        romdb: &RomDatabase,
        region: &str,
        sram_path_opt: Option<&str>,
        label: &str,
        rom_data: &[u8],
    ) -> Result<(Bus, Cpu, String, u16, bool), String> {
        let cart = Cartridge::new_with_romdb(rom_data, Some(romdb))?;
        let m_id = mapper_id_from_enum(&cart.mapper);
        let battery = cart.has_battery;
        let display = cart.rom_title.clone().unwrap_or_else(|| label.to_string());
        let mut bus = Bus::new(cart);
        bus.set_apu_sample_rate(44100);
        if region == "pal" {
            bus.ppu.set_region(Region::Pal);
        }
        let mut cpu = Cpu::new();
        cpu.reset(&mut bus);
        if let Some(sram_file) = sram_path_opt {
            let sram_path = Path::new(sram_file);
            if sram_path.exists() {
                let sram_data = fs::read(sram_path)
                    .map_err(|e| format!("failed to read --sram-path '{sram_file}': {e}"))?;
                bus.set_sram(&sram_data);
            }
        }
        Ok((bus, cpu, display, m_id, battery))
    }

    let start_in_menu = opts.headless_menu
        || (!opts.diagnostic_rom
            && !opts.test_game
            && !opts.three_d_demo
            && opts.rom_path.is_none());
    let mode_label = if start_in_menu { "metaos" } else { "game" }.to_string();

    if !start_in_menu {
        let (label, rom_bytes, vpath) = if opts.diagnostic_rom {
            (
                "oxidenes-diagnostic".to_string(),
                oxidenes::diagnostic::build_diagnostic_cartridge()?,
                "oxidenes-diagnostic".to_string(),
            )
        } else if opts.test_game {
            (
                oxidenes::test_game::TEST_GAME_TITLE.to_string(),
                oxidenes::test_game::build_test_game_rom(),
                TEST_GAME_VIRTUAL_PATH.to_string(),
            )
        } else if opts.three_d_demo {
            (
                THREE_D_DEMO_TITLE.to_string(),
                build_3d_demo_rom(),
                THREE_D_DEMO_VIRTUAL_PATH.to_string(),
            )
        } else if let Some(ref rom_path) = opts.rom_path {
            if oxidenes::test_game::is_builtin_test_game_path(rom_path) {
                (
                    oxidenes::test_game::TEST_GAME_TITLE.to_string(),
                    oxidenes::test_game::build_test_game_rom(),
                    TEST_GAME_VIRTUAL_PATH.to_string(),
                )
            } else if is_builtin_3d_demo_path(rom_path) {
                (
                    THREE_D_DEMO_TITLE.to_string(),
                    build_3d_demo_rom(),
                    THREE_D_DEMO_VIRTUAL_PATH.to_string(),
                )
            } else {
                let bytes = read_rom_bytes(Path::new(rom_path))
                    .map_err(|e| format!("failed to read ROM '{rom_path}': {e}"))?;
                (rom_path.clone(), bytes, rom_path.clone())
            }
        } else {
            return Err("no ROM source provided".to_string());
        };
        let (mut bus, mut cpu, display, m_id, battery) = load_headless_rom_bytes(
            &romdb,
            &config.region,
            opts.sram_path.as_deref(),
            &label,
            &rom_bytes,
        )?;
        if let Some(ref state_path) = opts.load_state_in {
            let data = fs::read(state_path)
                .map_err(|e| format!("failed to read --load-state-in '{state_path}': {e}"))?;
            if !load_state_from_bytes(&mut bus, &mut cpu, &data) {
                return Err(format!("invalid save state payload in '{state_path}'"));
            }
        }
        current_rom_name = display.clone();
        current_rom_path = vpath;
        rom_sha256 = sha256(&rom_bytes);
        achievement_engine = AchievementEngine::load_for_rom(&md5_hex(&rom_bytes));
        recorder = InputRecording::new(rom_sha256);
        bus.cheats = load_cheats(&current_rom_name);
        bus.update_cheats_cache();
        game_ui.reset_for_eject();
        game_ui.sync_slots_for_loaded_rom(&saves_dir, &current_rom_path, &config, None);
        game_bus = Some(bus);
        game_cpu = Some(cpu);
        rom_label = display;
        mapper_id = Some(m_id);
        has_battery = battery;
        emulator_state = EmulatorState::Game;
    }

    let mut script_engine = if let Some(ref spath) = opts.script_path {
        let mut engine = ScriptEngine::init();
        engine
            .load_script(spath)
            .map_err(|e| format!("failed to load --script '{spath}': {e}"))?;
        Some(engine)
    } else {
        None
    };

    let mut favorites_valid = Vec::new();
    let mut recents_valid = Vec::new();
    refresh_valid_lists(&config, &mut favorites_valid, &mut recents_valid);
    let mut menu_framebuffer = vec![0u32; 256 * 240];
    let mut audio_acc = AudioAccumulator::default();
    let mut screenshots = Vec::new();
    let mut tv_standby = TvStandbyState::default();

    for frame_idx in 0..opts.frames {
        let frame_num = frame_idx + 1;
        let frame_input = input_script.frame_input(frame_idx);
        let mut pending_load_rom: Option<(String, Option<u8>)> = None;

        let power_pressed = frame_input
            .menu_events
            .contains(&HeadlessMenuEvent::PanelPower);
        if tv_standby.active {
            if power_pressed {
                tv_standby.wake();
                compositor.osd_type = OsdType::ChannelWake;
                compositor.osd_value = 0;
                compositor.osd_timer = 95;
            }
        } else if power_pressed {
            if let Some(ref bus) = game_bus {
                auto_save_sram(bus, &config);
            }
            tv_standby.enter();
            compositor.osd_timer = 0;
            compositor.overlay_timer = 0;
            compositor.overlay_message = None;
        } else {
            if frame_input
                .menu_events
                .contains(&HeadlessMenuEvent::CycleFilter)
                || frame_input
                    .menu_events
                    .contains(&HeadlessMenuEvent::PanelAv)
            {
                let next_preset = cycle_video_filter_preset(
                    &mut config,
                    &mut crt_enabled,
                    glass_intensity,
                    &mut compositor.ca_table,
                );
                persist_headless_config(&config, config_save_path.as_deref());
                compositor.osd_type = OsdType::FilterPreset(next_preset);
                compositor.osd_value = 0;
                compositor.osd_timer = 120;
            }
            if frame_input
                .menu_events
                .contains(&HeadlessMenuEvent::PanelVolUp)
            {
                audio_volume = (audio_volume + 5).min(100);
                config.audio_volume = audio_volume;
                persist_headless_config(&config, config_save_path.as_deref());
                compositor.osd_type = OsdType::Volume {
                    muted: audio_volume == 0,
                };
                compositor.osd_value = audio_volume as i32;
                compositor.osd_timer = 120;
            }
            if frame_input
                .menu_events
                .contains(&HeadlessMenuEvent::PanelVolDown)
            {
                audio_volume = audio_volume.saturating_sub(5);
                config.audio_volume = audio_volume;
                persist_headless_config(&config, config_save_path.as_deref());
                compositor.osd_type = OsdType::Volume {
                    muted: audio_volume == 0,
                };
                compositor.osd_value = audio_volume as i32;
                compositor.osd_timer = 120;
            }
            match emulator_state {
                EmulatorState::Menu(ref mut menu) => {
                    if let Some(MenuAction::LoadRom { path, resume_slot }) =
                        step_headless_menu_frame(
                            menu,
                            &frame_input.menu_events,
                            &mut config,
                            config_save_path.as_deref(),
                            &mut favorites_valid,
                            &mut recents_valid,
                            &mut crt_enabled,
                            &mut barrel_distortion,
                            &mut audio_volume,
                            &mut glass_intensity,
                            &mut compositor,
                            &romdb,
                        )
                    {
                        pending_load_rom = Some((path, resume_slot));
                    }
                }
                EmulatorState::Game => {
                    if frame_input.menu_events.contains(&HeadlessMenuEvent::Eject) {
                        let menu = eject_game_to_metaos(
                            &mut game_bus,
                            &mut game_cpu,
                            &config,
                            &mut favorites_valid,
                            &mut recents_valid,
                            &mut netplay,
                            &mut script_engine,
                            &mut game_ui,
                            &mut repeat_tracker,
                            &mut achievement_engine,
                            &mut recorder,
                            &mut rom_sha256,
                            &mut current_rom_name,
                            &mut current_rom_path,
                            true,
                        );
                        rom_label = "metaos".to_string();
                        mapper_id = None;
                        has_battery = false;
                        emulator_state = EmulatorState::Menu(menu);
                    } else if let (Some(ref mut bus), Some(ref mut cpu)) =
                        (&mut game_bus, &mut game_cpu)
                    {
                        for ev in &frame_input.menu_events {
                            if let HeadlessMenuEvent::SelectSlot(slot) = *ev {
                                let clamped = slot.clamp(1, 5);
                                game_ui.current_save_slot = clamped;
                                compositor.osd_type = OsdType::ChannelSlot { slot: clamped };
                                compositor.osd_value = clamped as i32;
                                compositor.osd_timer = 105;
                            }
                        }
                        let toggled_pause =
                            frame_input.menu_events.contains(&HeadlessMenuEvent::Pause);
                        if toggled_pause {
                            if game_ui.paused {
                                game_ui.paused = false;
                                game_ui.submenu = PauseSubMenu::None;
                                game_ui.confirm_reset = false;
                            } else {
                                game_ui.open_pause(&config, &saves_dir, &current_rom_path);
                            }
                        }
                        if !game_ui.paused {
                            if frame_input
                                .menu_events
                                .contains(&HeadlessMenuEvent::PanelChUp)
                            {
                                game_ui.cycle_save_slot(1);
                                compositor.osd_type = OsdType::ChannelSlot {
                                    slot: game_ui.current_save_slot,
                                };
                                compositor.osd_value = game_ui.current_save_slot as i32;
                                compositor.osd_timer = 105;
                            }
                            if frame_input
                                .menu_events
                                .contains(&HeadlessMenuEvent::PanelChDown)
                            {
                                game_ui.cycle_save_slot(-1);
                                compositor.osd_type = OsdType::ChannelSlot {
                                    slot: game_ui.current_save_slot,
                                };
                                compositor.osd_value = game_ui.current_save_slot as i32;
                                compositor.osd_timer = 105;
                            }
                        }
                        let allow_headless_lr = !game_ui.paused
                            || (!game_ui.pause_vkb.open
                                && !matches!(game_ui.input_context(), MenuInputContext::TextEntry));
                        if allow_headless_lr
                            && frame_input
                                .menu_events
                                .contains(&HeadlessMenuEvent::QuickSave)
                            && execute_quick_save(
                                &mut game_ui,
                                bus,
                                cpu,
                                &saves_dir,
                                &current_rom_path,
                                &config,
                            )
                            .is_ok()
                        {
                            compositor.overlay_message =
                                Some(format!("STATE {} SAVED", game_ui.current_save_slot));
                            compositor.overlay_timer = 90;
                            game_ui.paused = false;
                            game_ui.submenu = PauseSubMenu::None;
                            game_ui.confirm_reset = false;
                        }
                        let wants_headless_quickload = frame_input
                            .menu_events
                            .contains(&HeadlessMenuEvent::QuickLoad)
                            || (frame_input.menu_events.contains(&HeadlessMenuEvent::KeyL)
                                && !is_key_bound_to_any_joypad(&config.input_bindings, Key::L));
                        if allow_headless_lr
                            && wants_headless_quickload
                            && execute_quick_load_preferred(
                                &mut game_ui,
                                bus,
                                cpu,
                                &saves_dir,
                                &current_rom_path,
                                &config,
                            )
                            .is_ok()
                        {
                            if let Some(slot) = game_ui.last_saved_slot {
                                compositor.overlay_message = Some(format!("STATE {slot} LOADED"));
                                compositor.overlay_timer = 90;
                            }
                            game_ui.paused = false;
                            game_ui.submenu = PauseSubMenu::None;
                            game_ui.confirm_reset = false;
                        }

                        if (frame_input.p1_mask & 0x0C) == 0x0C {
                            game_ui.quit_hold_frames += 1;
                            game_ui.start_select_tap_frames += 1;
                        } else {
                            if (1..=30).contains(&game_ui.start_select_tap_frames)
                                && !game_ui.paused
                            {
                                game_ui.open_pause(&config, &saves_dir, &current_rom_path);
                            }
                            game_ui.quit_hold_frames = 0;
                            game_ui.start_select_tap_frames = 0;
                        }

                        if game_ui.quit_hold_frames >= 60 {
                            let menu = eject_game_to_metaos(
                                &mut game_bus,
                                &mut game_cpu,
                                &config,
                                &mut favorites_valid,
                                &mut recents_valid,
                                &mut netplay,
                                &mut script_engine,
                                &mut game_ui,
                                &mut repeat_tracker,
                                &mut achievement_engine,
                                &mut recorder,
                                &mut rom_sha256,
                                &mut current_rom_name,
                                &mut current_rom_path,
                                true,
                            );
                            rom_label = "metaos".to_string();
                            mapper_id = None;
                            has_battery = false;
                            emulator_state = EmulatorState::Menu(menu);
                        } else if game_ui.paused {
                            game_ui.pause_cursor_timer += 1;
                            if game_ui.pause_cursor_timer >= 30 {
                                game_ui.pause_cursor_timer = 0;
                                game_ui.pause_cursor_visible = !game_ui.pause_cursor_visible;
                            }
                            if !toggled_pause && !frame_input.menu_events.is_empty() {
                                let mi = MenuInput::from_headless_events(
                                    &frame_input.menu_events,
                                    game_ui.input_context(),
                                    &config.input_bindings.keyboard_p1,
                                );
                                let step_res = step_pause_ui_interaction(
                                    &mut game_ui,
                                    &mi,
                                    &[],
                                    bus,
                                    cpu,
                                    &mut config,
                                    &mut favorites_valid,
                                    &mut recents_valid,
                                    &mut netplay,
                                    &mut script_engine,
                                    opts.script_path.as_deref(),
                                    &mut recorder,
                                    &mut netplay_port_input,
                                    &mut netplay_ip_input,
                                    &current_rom_name,
                                    &current_rom_path,
                                    &saves_dir,
                                    config_save_path.as_deref(),
                                    false,
                                    None,
                                );
                                if let Some(c) = step_res.sync_crt_enabled {
                                    crt_enabled = c;
                                }
                                if let Some(b) = step_res.sync_barrel_distortion {
                                    barrel_distortion = b;
                                }
                                if let Some(g) = step_res.sync_glass_intensity {
                                    glass_intensity = g;
                                }
                                if let Some(pal) = step_res.sync_region_pal {
                                    bus.ppu.set_region(if pal {
                                        Region::Pal
                                    } else {
                                        Region::Ntsc
                                    });
                                }
                                if step_res.rebuild_crt_tables || step_res.reset_crt_defaults {
                                    let mut tables = compositor.as_table_refs();
                                    rebuild_all_crt_tables(&config, glass_intensity, &mut tables);
                                } else if let Some(sig) = step_res.sync_signal_mode {
                                    compositor.ca_table = build_ca_table_for_signal(
                                        SCREEN_W,
                                        SCREEN_H,
                                        glass_intensity,
                                        sig,
                                    );
                                }
                                if let Some(theme) = step_res.sync_tv_cabinet_theme {
                                    compositor.refresh_tv_cabinet(theme);
                                }
                                if let Some(v) = step_res.sync_audio_volume {
                                    audio_volume = v;
                                }
                                if let Some((kind, val)) = step_res.trigger_osd {
                                    compositor.osd_type = kind;
                                    compositor.osd_value = val;
                                    compositor.osd_timer = 120;
                                }
                                if let Some((msg, frames)) = step_res.overlay_message {
                                    compositor.overlay_message = Some(msg);
                                    compositor.overlay_timer = frames;
                                }
                                if step_res.eject_to_metaos {
                                    let menu = eject_game_to_metaos(
                                        &mut game_bus,
                                        &mut game_cpu,
                                        &config,
                                        &mut favorites_valid,
                                        &mut recents_valid,
                                        &mut netplay,
                                        &mut script_engine,
                                        &mut game_ui,
                                        &mut repeat_tracker,
                                        &mut achievement_engine,
                                        &mut recorder,
                                        &mut rom_sha256,
                                        &mut current_rom_name,
                                        &mut current_rom_path,
                                        step_res.save_sram_on_eject,
                                    );
                                    rom_label = "metaos".to_string();
                                    mapper_id = None;
                                    has_battery = false;
                                    emulator_state = EmulatorState::Menu(menu);
                                }
                            }
                        } else {
                            if frame_input.reset {
                                cpu.reset(bus);
                            }
                            apply_joypad_mask(&mut bus.joypad1, frame_input.p1_mask);
                            apply_joypad_mask(&mut bus.joypad2, frame_input.p2_mask);
                            step_nes_frame(bus, cpu);
                            let samples = bus.apu.drain_samples();
                            audio_acc.add_samples(&samples);
                            if let Some(ref mut script) = script_engine {
                                let ram_snapshot = bus.ram_snapshot();
                                script.on_frame(&ram_snapshot, frame_idx as u64)?;
                                for (x, y, color) in script.overlay_pixels.drain(..) {
                                    if x < 256 && y < 240 {
                                        bus.ppu.frame_data[y * 256 + x] = color;
                                    }
                                }
                                script.messages.clear();
                            }
                        }
                    }
                }
            }
        }

        if let Some((mut path, resume_slot)) = pending_load_rom {
            let (label, bytes) = if is_builtin_test_game_path(&path) {
                (TEST_GAME_TITLE.to_string(), build_test_game_rom())
            } else if is_builtin_3d_demo_path(&path) {
                (THREE_D_DEMO_TITLE.to_string(), build_3d_demo_rom())
            } else {
                let bytes = match read_rom_bytes(Path::new(&path)) {
                    Ok(bytes) => bytes,
                    Err(orig_err) => {
                        let lib_dir = default_rom_library_dir();
                        if let Some(healed) =
                            try_heal_broken_rom_link(Path::new(&path), &config, &lib_dir, &romdb)
                        {
                            path = healed.to_string_lossy().to_string();
                            read_rom_bytes(Path::new(&path))
                                .map_err(|e| format!("failed to read healed ROM '{path}': {e}"))?
                        } else {
                            return Err(format!(
                                "failed to read ROM '{path}' selected from menu: {orig_err}"
                            ));
                        }
                    }
                };
                (path.clone(), bytes)
            };
            let (mut bus, mut cpu, display, m_id, battery) = load_headless_rom_bytes(
                &romdb,
                &config.region,
                opts.sram_path.as_deref(),
                &label,
                &bytes,
            )?;
            if let Some(slot) = resume_slot {
                let slot_path =
                    save_state_slot_path(&save_state_dir(), &path, slot).ok_or_else(|| {
                        format!("unable to resolve save-state slot {slot} path for '{path}'")
                    })?;
                let data = fs::read(&slot_path).map_err(|e| {
                    format!(
                        "failed to read save slot '{}' for '{path}': {e}",
                        slot_path.display()
                    )
                })?;
                if !load_state_from_bytes(&mut bus, &mut cpu, &data) {
                    return Err(format!(
                        "invalid save state payload in '{}'",
                        slot_path.display()
                    ));
                }
            } else if let Some(ref state_path) = opts.load_state_in {
                let data = fs::read(state_path)
                    .map_err(|e| format!("failed to read --load-state-in '{state_path}': {e}"))?;
                if !load_state_from_bytes(&mut bus, &mut cpu, &data) {
                    return Err(format!("invalid save state payload in '{state_path}'"));
                }
            }
            add_recent_game(&mut config, &path);
            persist_headless_config(&config, config_save_path.as_deref());
            refresh_valid_lists(&config, &mut favorites_valid, &mut recents_valid);
            current_rom_name = display.clone();
            current_rom_path = if is_builtin_test_game_path(&path) {
                TEST_GAME_VIRTUAL_PATH.to_string()
            } else if is_builtin_3d_demo_path(&path) {
                THREE_D_DEMO_VIRTUAL_PATH.to_string()
            } else {
                path
            };
            rom_sha256 = sha256(&bytes);
            achievement_engine = AchievementEngine::load_for_rom(&md5_hex(&bytes));
            recorder = InputRecording::new(rom_sha256);
            bus.cheats = load_cheats(&current_rom_name);
            bus.update_cheats_cache();
            game_ui.reset_for_eject();
            game_ui.sync_slots_for_loaded_rom(&saves_dir, &current_rom_path, &config, resume_slot);
            game_bus = Some(bus);
            game_cpu = Some(cpu);
            rom_label = display;
            mapper_id = Some(m_id);
            has_battery = battery;
            emulator_state = EmulatorState::Game;
        }

        let want_dir_capture = opts.screenshot_dir.is_some()
            && (opts.screenshot_frames.contains(&frame_num)
                || opts
                    .screenshot_every
                    .is_some_and(|every| frame_num % every == 0));
        let want_final_capture = opts.screenshot.is_some() && frame_num == opts.frames;

        if want_dir_capture || want_final_capture {
            let prompts = MenuPromptLabels::for_config(&config, InputPromptMode::Gamepad);
            let is_menu = match &emulator_state {
                EmulatorState::Menu(_) => true,
                EmulatorState::Game => game_ui.paused,
            };
            if tv_standby.active {
                menu_framebuffer.fill(0x030405);
            } else {
                match emulator_state {
                    EmulatorState::Menu(ref mut menu) => {
                        render_menu_state_to_fb(
                            &mut menu_framebuffer,
                            menu,
                            &config,
                            &favorites_valid,
                            &recents_valid,
                            audio_volume,
                            glass_intensity,
                            &prompts,
                        );
                    }
                    EmulatorState::Game if game_ui.paused => {
                        if let Some(ref bus) = game_bus {
                            game_ui.game_left_column_blanked = bus.ppu.left_column_blanked;
                            render_pause_ui_to_fb(
                                &mut menu_framebuffer,
                                &bus.ppu.frame_data,
                                &mut game_ui,
                                &config,
                                &bus.cheats,
                                &netplay,
                                script_engine.as_ref(),
                                &achievement_engine,
                                &recorder,
                                &netplay_port_input,
                                &netplay_ip_input,
                                &current_rom_name,
                                &current_rom_path,
                                &prompts,
                            );
                        }
                    }
                    EmulatorState::Game => {}
                }
            }
            let raw_pixels: &[u32] = if tv_standby.active {
                &menu_framebuffer
            } else {
                match emulator_state {
                    EmulatorState::Menu(_) => &menu_framebuffer,
                    EmulatorState::Game if game_ui.paused => &menu_framebuffer,
                    EmulatorState::Game => game_bus
                        .as_ref()
                        .map(|b| b.ppu.frame_data.as_slice())
                        .unwrap_or(&menu_framebuffer),
                }
            };

            let crop_left_8 = !tv_standby.active
                && !is_menu
                && game_bus.as_ref().is_some_and(|b| b.ppu.left_column_blanked);
            if want_dir_capture {
                if let Some(ref dir_str) = opts.screenshot_dir {
                    let dir = Path::new(dir_str);
                    fs::create_dir_all(dir).map_err(|e| {
                        format!("failed to create --screenshot-dir '{dir_str}': {e}")
                    })?;
                    capture_headless_screenshot_target(
                        &mut screenshots,
                        frame_num,
                        raw_pixels,
                        is_menu,
                        crop_left_8,
                        opts.render_mode,
                        dir,
                        true,
                        &mut compositor,
                        &config,
                        crt_enabled,
                        barrel_distortion,
                        glass_intensity,
                        Some(&tv_standby),
                    )?;
                }
            }
            if want_final_capture {
                if let Some(ref file_str) = opts.screenshot {
                    capture_headless_screenshot_target(
                        &mut screenshots,
                        frame_num,
                        raw_pixels,
                        is_menu,
                        crop_left_8,
                        opts.render_mode,
                        Path::new(file_str),
                        false,
                        &mut compositor,
                        &config,
                        crt_enabled,
                        barrel_distortion,
                        glass_intensity,
                        Some(&tv_standby),
                    )?;
                }
            }
        }
        tv_standby.tick();
        compositor.frame_phase = compositor.frame_phase.wrapping_add(1);
    }

    if let Some(ref out_state_path) = opts.save_state_out {
        let (Some(ref bus), Some(ref cpu)) = (&game_bus, &game_cpu) else {
            return Err("--save-state-out requires a loaded ROM".to_string());
        };
        let state_bytes = encode_save_state_bytes(bus, cpu);
        if let Some(parent) = Path::new(out_state_path).parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("failed to create save-state parent dir: {e}"))?;
            }
        }
        fs::write(out_state_path, state_bytes)
            .map_err(|e| format!("failed to write --save-state-out '{out_state_path}': {e}"))?;
        let thumb_path = format!("{out_state_path}.thumb");
        let thumb = capture_thumbnail(&bus.ppu.frame_data);
        let _ = fs::write(thumb_path, thumb);
    }

    if let Some(ref sram_file) = opts.sram_path {
        if let Some(ref bus) = game_bus {
            let sram_bytes = bus.get_sram();
            if !sram_bytes.is_empty() {
                if let Some(parent) = Path::new(sram_file).parent() {
                    if !parent.as_os_str().is_empty() {
                        fs::create_dir_all(parent)
                            .map_err(|e| format!("failed to create SRAM parent dir: {e}"))?;
                    }
                }
                fs::write(sram_file, sram_bytes)
                    .map_err(|e| format!("failed to write --sram-path '{sram_file}': {e}"))?;
            }
        }
    }

    let cpu_snapshot = game_cpu.as_ref().map(|cpu| HeadlessCpuSnapshot {
        a: cpu.a,
        x: cpu.x,
        y: cpu.y,
        sp: cpu.sp,
        pc: cpu.pc,
        pc_hex: format!("0x{:04X}", cpu.pc),
        status: cpu.status,
        cycles: cpu.cycles,
    });

    let mut watched_memory = std::collections::BTreeMap::new();
    if let Some(ref mut bus) = game_bus {
        for &addr in &opts.watch_ram {
            watched_memory.insert(format!("0x{addr:04X}"), bus.cpu_read(addr));
        }
    }
    let sram_non_zero_bytes = game_bus
        .as_ref()
        .map(|bus| bus.get_sram().iter().filter(|&&b| b != 0).count())
        .unwrap_or(0);

    let report = HeadlessRunReport {
        mode: mode_label,
        rom_label,
        mapper_id,
        has_battery,
        frames_executed: opts.frames,
        final_ui_state: ui_state_label(&emulator_state),
        cpu: cpu_snapshot,
        audio: audio_acc.finish(),
        watched_memory,
        sram_non_zero_bytes,
        screenshots,
    };

    if let Some(ref report_path) = opts.report_json {
        if let Some(parent) = Path::new(report_path).parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("failed to create report parent dir: {e}"))?;
            }
        }
        let json = serde_json::to_string_pretty(&report)
            .map_err(|e| format!("failed to serialize headless report JSON: {e}"))?;
        fs::write(report_path, format!("{json}\n"))
            .map_err(|e| format!("failed to write --report-json '{report_path}': {e}"))?;
    }

    Ok(report)
}

fn step_input_rebind_capture(
    state: &mut InputSettingsState,
    window: &Window,
    gilrs: &mut Option<Gilrs>,
    config: &mut EmulatorConfig,
    explicit_config_path: Option<&Path>,
    save_default_config: bool,
    cancel_capture: bool,
) -> Option<MenuSound> {
    let mut captured = false;

    if state.tab < 2 {
        let keys = window.get_keys_pressed(KeyRepeat::No);
        if let Some(&key) = keys.first() {
            if key == Key::Escape {
                state.waiting_for_input = false;
                return Some(MenuSound::Back);
            }
            let key_string = key_to_string(key);
            let kb = if state.tab == 0 {
                &mut state.bindings.keyboard_p1
            } else {
                &mut state.bindings.keyboard_p2
            };
            let binding_names = [
                "UP", "DOWN", "LEFT", "RIGHT", "A", "B", "START", "SELECT", "TURBO A", "TURBO B",
            ];
            let slots: [&mut String; 10] = [
                &mut kb.up,
                &mut kb.down,
                &mut kb.left,
                &mut kb.right,
                &mut kb.a,
                &mut kb.b,
                &mut kb.start,
                &mut kb.select,
                &mut kb.turbo_a,
                &mut kb.turbo_b,
            ];
            if state.selected < slots.len() {
                let mut conflict_idx: Option<usize> = None;
                for (i, slot) in slots.iter().enumerate() {
                    if i != state.selected && slot.as_str() == key_string.as_str() {
                        state.conflict_message = Some(format!("Swapped with {}", binding_names[i]));
                        state.conflict_timer = 90;
                        conflict_idx = Some(i);
                        break;
                    }
                }
                let old_value = std::mem::replace(slots[state.selected], key_string);
                if let Some(ci) = conflict_idx {
                    *slots[ci] = old_value;
                }
                captured = true;
            }
        }
    } else {
        let bind_idx = state.selected.saturating_sub(1).min(5);
        if let Some(ref mut g) = gilrs {
            while let Some(event) = g.next_event() {
                if let gilrs::EventType::ButtonPressed(btn, _) = event.event {
                    let button_string = gilrs_button_to_string(btn);
                    let ctrl = if state.tab == 2 {
                        &mut state.bindings.controller_p1
                    } else {
                        &mut state.bindings.controller_p2
                    };
                    let binding_names = ["A", "B", "TURBO A", "TURBO B", "START", "SELECT"];
                    let slots: [&mut String; 6] = [
                        &mut ctrl.a,
                        &mut ctrl.b,
                        &mut ctrl.turbo_a,
                        &mut ctrl.turbo_b,
                        &mut ctrl.start,
                        &mut ctrl.select,
                    ];
                    let mut conflict_idx: Option<usize> = None;
                    for (i, slot) in slots.iter().enumerate() {
                        if i != bind_idx && slot.as_str() == button_string.as_str() {
                            state.conflict_message =
                                Some(format!("Swapped with {}", binding_names[i]));
                            state.conflict_timer = 90;
                            conflict_idx = Some(i);
                            break;
                        }
                    }
                    let old_value = std::mem::replace(slots[bind_idx], button_string);
                    if let Some(ci) = conflict_idx {
                        *slots[ci] = old_value;
                    }
                    captured = true;
                    break;
                }
            }
        }
    }

    if captured {
        state.waiting_for_input = false;
        config.input_bindings = state.bindings.clone();
        config.controller_ab_default_applied = true;
        persist_config_target(config, explicit_config_path, save_default_config);
        return Some(MenuSound::Confirm);
    }

    if cancel_capture || window.is_key_pressed(Key::Escape, KeyRepeat::No) {
        state.waiting_for_input = false;
        return Some(MenuSound::Back);
    }

    None
}

fn main() {
    // Boost Windows timer resolution for smooth frame pacing
    #[cfg(target_os = "windows")]
    {
        extern "system" {
            fn timeBeginPeriod(uPeriod: u32) -> u32;
        }
        unsafe {
            timeBeginPeriod(1);
        }
    }

    // CLI flags (handle before any initialization)
    let args: Vec<String> = std::env::args().collect();
    if args.contains(&"--help".to_string()) || args.contains(&"-h".to_string()) {
        print_cli_help();
        std::process::exit(0);
    }
    if args.contains(&"--version".to_string()) {
        println!("{}", cli_version_line());
        std::process::exit(0);
    }
    if args.iter().any(|arg| arg == "--import-roms") {
        run_rom_import_command(&args);
    } else if args.iter().any(|arg| arg == "--import-mode") {
        eprintln!("--import-mode requires --import-roms <DIR>");
        std::process::exit(2);
    }
    if args.iter().any(|arg| arg == "--discover-roms") {
        run_discover_roms_command(&args);
    }
    if args.iter().any(|arg| arg == "--clean-broken-links") {
        run_clean_broken_links_command();
    }
    if args.iter().any(|arg| arg == "--restore-dismissed-roms") {
        run_restore_dismissed_command();
    }

    let cli_opts = match parse_cli_args(&args) {
        Ok(opts) => opts,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(2);
        }
    };

    if let Some(ref export_path) = cli_opts.export_test_rom {
        let out_path = Path::new(export_path);
        if let Some(parent) = out_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            if let Err(err) = fs::create_dir_all(parent) {
                eprintln!("failed to create directory '{}': {err}", parent.display());
                std::process::exit(1);
            }
        }
        let rom_bytes = oxidenes::test_game::build_test_game_rom();
        if let Err(err) = fs::write(out_path, &rom_bytes) {
            eprintln!("failed to write '{}': {err}", out_path.display());
            std::process::exit(1);
        }
        if !cli_opts.quiet {
            println!(
                "Exported {} test ROM ({} bytes) to {}",
                oxidenes::test_game::TEST_GAME_TITLE,
                rom_bytes.len(),
                out_path.display()
            );
        }
        if !cli_opts.headless
            && !cli_opts.test_game
            && !cli_opts.three_d_demo
            && !cli_opts.diagnostic_rom
            && cli_opts.rom_path.is_none()
        {
            std::process::exit(0);
        }
    }

    if let Some(ref export_path) = cli_opts.export_3d_rom {
        let out_path = Path::new(export_path);
        if let Some(parent) = out_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            if let Err(err) = fs::create_dir_all(parent) {
                eprintln!("failed to create directory '{}': {err}", parent.display());
                std::process::exit(1);
            }
        }
        let rom_bytes = build_3d_demo_rom();
        if let Err(err) = fs::write(out_path, &rom_bytes) {
            eprintln!("failed to write '{}': {err}", out_path.display());
            std::process::exit(1);
        }
        if !cli_opts.quiet {
            println!(
                "Exported {} ROM ({} bytes) to {}",
                THREE_D_DEMO_TITLE,
                rom_bytes.len(),
                out_path.display()
            );
        }
        if !cli_opts.headless
            && !cli_opts.test_game
            && !cli_opts.three_d_demo
            && !cli_opts.diagnostic_rom
            && cli_opts.rom_path.is_none()
        {
            std::process::exit(0);
        }
    }

    if cli_opts.headless {
        run_headless_cli(&cli_opts);
    }

    let mut config = if let Some(ref cfg_path) = cli_opts.config_path {
        load_config_from_path(Path::new(cfg_path))
    } else {
        load_config()
    };
    if let Some(preset) = cli_opts.filter_override {
        config.apply_cli_filter_override(preset);
    }
    if cli_opts.no_crt {
        config.apply_cli_filter_override(VideoFilterPreset::RawPixels);
    }
    if let Some(theme) = cli_opts.tv_theme {
        config.apply_cli_tv_theme_override(theme);
    }
    let romdb = RomDatabase::new();
    let updater = Updater::new();
    if config.check_for_updates {
        updater.check_async();
    }
    let mut update_dismissed = false;

    let mut window = Window::new(
        &version_banner(),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions {
            scale: Scale::X1,
            ..WindowOptions::default()
        },
    )
    .expect("Failed to create window");

    init_platform_app(oxidenes_version());
    init_window_presenter(&mut window);

    let target_fps = if config.region == "pal" { 50 } else { 60 };
    let frame_duration_ns: u64 = 1_000_000_000 / target_fps as u64;

    // Initialize gamepad support
    let mut gilrs = Gilrs::new().ok();
    if let Some(ref g) = gilrs {
        for (_id, gamepad) in g.gamepads() {
            println!(
                "Controller: {} (connected: {})",
                gamepad.name(),
                gamepad.is_connected()
            );
        }
    }

    // Audio ring buffer - lock-free, single producer / single consumer
    let ring = HeapRb::<f32>::new(8192); // ~170ms at 48kHz
    let (mut producer, mut consumer) = ring.split();
    let power_sfx_ring = HeapRb::<f32>::new(20480); // >95ms up to 192kHz
    let (mut power_sfx_producer, mut power_sfx_consumer) = power_sfx_ring.split();
    let audio_flush_flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let audio_flush_cb = std::sync::Arc::clone(&audio_flush_flag);
    let mut actual_sample_rate = 44100u32;

    let _stream = {
        let host = cpal::default_host();
        let device = host.default_output_device();

        if let Some(device) = device {
            let supported_config = device.default_output_config();
            match supported_config {
                Ok(supported) => {
                    let sample_rate = supported.sample_rate().0;
                    actual_sample_rate = sample_rate;
                    let channels = supported.channels() as usize;

                    let config = cpal::StreamConfig {
                        channels: channels as u16,
                        sample_rate: cpal::SampleRate(sample_rate),
                        buffer_size: cpal::BufferSize::Default,
                    };

                    let mut last_sample: f32 = 0.0;
                    let stream = device.build_output_stream(
                        &config,
                        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                            if audio_flush_cb.swap(false, std::sync::atomic::Ordering::AcqRel) {
                                while consumer.try_pop().is_some() {}
                            }
                            for frame in data.chunks_mut(channels) {
                                let game_sample = if let Some(s) = consumer.try_pop() {
                                    last_sample = s;
                                    s
                                } else {
                                    last_sample *= 0.995;
                                    last_sample
                                };
                                let sfx_sample = power_sfx_consumer.try_pop().unwrap_or(0.0);
                                let sample = (game_sample + sfx_sample).clamp(-1.0, 1.0);
                                for s in frame.iter_mut() {
                                    *s = sample;
                                }
                            }
                        },
                        |err| eprintln!("Audio error: {}", err),
                        None,
                    );

                    match stream {
                        Ok(s) => {
                            let _ = s.play();
                            println!("Audio: {}Hz, {} channels", sample_rate, channels);
                            Some(s)
                        }
                        Err(e) => {
                            eprintln!("Audio disabled: {}", e);
                            None
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Audio disabled: {}", e);
                    None
                }
            }
        } else {
            eprintln!("No audio device found");
            None
        }
    };

    // Maintain a ~40ms audio cushion to eliminate macOS CoreAudio underruns
    let target_audio_fill: usize = ((actual_sample_rate as usize) * 40 / 1000).clamp(1024, 3072);
    prime_audio_cushion(&mut producer, target_audio_fill);

    let mut crt_buffer: Vec<u32> = vec![0; SCREEN_W * SCREEN_H];
    let mut padded_crt_input: Vec<u32> = vec![0; 256 * 241 + 1];
    let mut analog_padded_512: Vec<u32> = vec![0; ANALOG_PADDED_LEN];
    let mut ca_temp: Vec<u32> = vec![0; SCREEN_W * SCREEN_H];
    let mut crt_glow_scratch = CrtGlowScratch::new();
    let mut signal_frame_phase: u32 = 0;

    // Build static TV frame once at startup (zero per-frame cost)
    let mut tv_frame_bg = Vec::new();
    build_tv_frame_for_theme(&mut tv_frame_bg, config.tv_cabinet_theme);
    let mut composite_buffer = tv_frame_bg.clone();
    let bezel_glow_table = build_bezel_glow_table();
    let mut bezel_glow_state = [[0u16; 3]; BEZEL_GLOW_ZONES];

    // Pre-compute vignette lookup table (configurable strength)
    let mut vignette_table =
        build_vignette_table_with_strength(config.crt_config.vignette_strength);
    // Pre-compute fused scanline×vignette table (avoids per-pixel multiply in hot loop)
    let mut sv_table = build_sv_table(&vignette_table, config.crt_config.scanline_intensity);
    // Pre-compute barrel distortion lookup table (configurable curvature)
    let mut distortion_table =
        build_distortion_table_with_curvature(config.crt_config.curvature_strength);
    let mut packed_distortion_table =
        PackedDistortionTable::from_distortion_table(&distortion_table);
    let left8_distortion_table =
        build_left_crop8_distortion_table_with_curvature(config.crt_config.curvature_strength);
    let mut packed_distortion_left8_table =
        PackedDistortionTable::from_distortion_table(&left8_distortion_table);
    let flat_distortion_table = build_flat_distortion_table();
    let flat_packed_distortion_table =
        PackedDistortionTable::from_distortion_table(&flat_distortion_table);
    let flat_left8_distortion_table = build_flat_left_crop8_distortion_table();
    let flat_packed_distortion_left8_table =
        PackedDistortionTable::from_distortion_table(&flat_left8_distortion_table);
    let screen_curve_table = build_screen_curve_table();
    let glare_table = build_glare_table();
    let glass_thickness_table = build_glass_thickness_table();
    let composite_table =
        build_screen_composite_table(&screen_curve_table, &glass_thickness_table, &glare_table);
    let mut mask_table = build_mask_table(
        &config.crt_config.mask_mode,
        config.crt_config.mask_intensity,
    );
    let mut mask_tile = build_mask_tile(
        &config.crt_config.mask_mode,
        config.crt_config.mask_intensity,
    );
    let mut crt_enabled = config.crt_enabled;
    let mut barrel_distortion = config.barrel_distortion;
    let mut audio_volume = config.audio_volume;
    let mut muted_restore_volume = if config.audio_volume > 0 {
        config.audio_volume
    } else {
        50
    };
    let mut tv_vol_hold_frames: u32 = 0;
    let mut tv_ch_hold_frames: u32 = 0;
    let mut f7_reset_arm_timer: u32 = 0;
    let mut prompt_mode = if gilrs
        .as_ref()
        .is_some_and(|g| g.gamepads().any(|(_, gp)| gp.is_connected()))
    {
        InputPromptMode::Gamepad
    } else {
        InputPromptMode::Keyboard
    };
    let mut mouse_scroll_accum: f32 = 0.0;
    let mut mouse_hud_wake_timer: u32 = 0;
    let mut last_mouse_frame_pos: Option<(usize, usize)> = None;
    let explicit_config_path_buf = cli_opts.config_path.as_deref().map(PathBuf::from);
    let save_default_config = cli_opts.config_path.is_none();
    let mut glass_intensity = config.glass_intensity;
    let mut ca_table = build_ca_table_for_signal(
        SCREEN_W,
        SCREEN_H,
        glass_intensity,
        config.crt_config.signal_mode,
    );
    let mut ghost_alpha_table = build_ghost_alpha_table(glass_intensity);
    let mut config_save_debounce: u8 = 0;
    let mut was_active_gameplay = false;
    let mut audio_swap_buf: Vec<f32> = Vec::with_capacity(2048);
    // Menu framebuffer (256x240, same as NES PPU output)
    let mut menu_framebuffer = vec![0u32; 256 * 240];

    // State machine
    let mut initial_menu = MenuState::new();
    initial_menu.refresh_vault_count(&config);
    let mut emulator_state = EmulatorState::Menu(initial_menu);
    let mut pending_menu_load: Option<MenuAction> = None;
    let mut game_bus: Option<Bus> = None;
    let mut game_cpu: Option<Cpu> = None;
    let mut frame_counter: u32 = 0;
    let mut repeat_tracker = RepeatTracker::new();
    let mut overlay_message: Option<String> = None;
    let mut overlay_timer: u32 = 0;
    let mut osd_type: OsdType = OsdType::None;
    let mut osd_value: i32 = 0;
    let mut osd_timer: u32 = 0;
    let mut tv_standby = TvStandbyState::default();
    let mut standby_led_dirty = false;
    let mut sound_cooldown: u32 = 0;
    let mut cached_net_text: String = String::new();
    let mut cached_net_ping: u32 = u32::MAX;

    // Fullscreen state
    let mut is_fullscreen: bool = false;
    let mut window_title: String = format!("OxideNES v{}", env!("OXIDENES_VERSION"));

    // Analog stick state for hysteresis
    let mut stick_state_p1 = AnalogStickState::default();
    let mut stick_state_p2 = AnalogStickState::default();
    let mut stick_state_menu = AnalogStickState::default();

    // Unified pause, help, and eject UI state
    let mut game_ui = GameUiState::new();
    let mut prev_mouse_left = false;
    let mut prev_mouse_right = false;
    let mut last_mouse_nes_tile: Option<(usize, usize)> = None;
    let mut rewind_buffer = RewindBuffer::new();
    let mut is_rewinding = false;

    // Netplay state
    let mut netplay = NetplaySession::new();
    let mut netplay_ip_input: String = "127.0.0.1:7777".to_string();
    let mut netplay_port_input: String = "7777".to_string();

    // Lua scripting state
    let mut script_engine: Option<ScriptEngine> = None;

    let mut overlay_level = PerfOverlayLevel::Off;
    let mut fps_timer = std::time::Instant::now();
    let mut fps_frames: u32 = 0;
    let mut fps_display: String = String::new();
    let mut detail_display: String = String::new();
    let mut perf_snapshot = PerfSnapshot::default();
    let mut detail_tick: u32 = 0;
    let mut frame_start = std::time::Instant::now();

    // Achievement, recording, and ROM identity state
    let mut achievement_engine = AchievementEngine::new();
    let mut recorder = InputRecording::new([0u8; 32]);
    let mut rom_sha256 = [0u8; 32];
    let mut current_rom_name = String::new();
    let mut current_rom_path = String::new();

    // Check command-line argument for direct ROM load
    let initial_rom = if cli_opts.diagnostic_rom {
        match oxidenes::diagnostic::build_diagnostic_cartridge() {
            Ok(bytes) => Some(("oxidenes-diagnostic".to_string(), bytes, false)),
            Err(e) => {
                eprintln!("Error building diagnostic cartridge: {e}");
                None
            }
        }
    } else if cli_opts.test_game {
        Some((
            oxidenes::test_game::TEST_GAME_VIRTUAL_PATH.to_string(),
            oxidenes::test_game::build_test_game_rom(),
            false,
        ))
    } else if cli_opts.three_d_demo {
        Some((
            THREE_D_DEMO_VIRTUAL_PATH.to_string(),
            build_3d_demo_rom(),
            false,
        ))
    } else if let Some(ref rom_path) = cli_opts.rom_path {
        if oxidenes::test_game::is_builtin_test_game_path(rom_path) {
            Some((
                oxidenes::test_game::TEST_GAME_VIRTUAL_PATH.to_string(),
                oxidenes::test_game::build_test_game_rom(),
                false,
            ))
        } else if is_builtin_3d_demo_path(rom_path) {
            Some((
                THREE_D_DEMO_VIRTUAL_PATH.to_string(),
                build_3d_demo_rom(),
                false,
            ))
        } else {
            let lib_dir = default_rom_library_dir();
            let mut effective_path =
                auto_ingest_rom_or_pack_for_open(Path::new(rom_path), &mut config, &lib_dir)
                    .ok()
                    .and_then(|paths| paths.into_iter().next())
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|| rom_path.clone());
            match read_rom_bytes(Path::new(&effective_path)) {
                Ok(bytes) => Some((effective_path, bytes, true)),
                Err(e) => {
                    if let Some(healed) = try_heal_broken_rom_link(
                        Path::new(&effective_path),
                        &config,
                        &lib_dir,
                        &romdb,
                    ) {
                        effective_path = healed.to_string_lossy().to_string();
                        match read_rom_bytes(Path::new(&effective_path)) {
                            Ok(bytes) => Some((effective_path, bytes, true)),
                            Err(heal_err) => {
                                eprintln!(
                                    "Error reading healed file '{}': {}",
                                    effective_path, heal_err
                                );
                                None
                            }
                        }
                    } else {
                        eprintln!("Error reading file '{}': {}", rom_path, e);
                        None
                    }
                }
            }
        }
    } else {
        None
    };

    if let Some((rom_path, rom_data, record_recent)) = initial_rom {
        match Cartridge::new_with_romdb(&rom_data, Some(&romdb)) {
            Ok(cart) => {
                let rom_title = cart.rom_title.clone();
                let mut bus = Bus::new(cart);
                bus.set_apu_sample_rate(actual_sample_rate);
                if config.region == "pal" {
                    bus.ppu.set_region(Region::Pal);
                }
                let mut cpu = Cpu::new();
                cpu.reset(&mut bus);
                if record_recent {
                    add_recent_game(&mut config, &rom_path);
                    persist_config_target(
                        &config,
                        explicit_config_path_buf.as_deref(),
                        save_default_config,
                    );
                    auto_load_sram(&mut bus, &config);
                }
                rewind_buffer.clear();
                game_bus = Some(bus);
                game_cpu = Some(cpu);
                emulator_state = EmulatorState::Game;
                println!("Loaded: {}", rom_path);
                let game_name = rom_title.unwrap_or_else(|| {
                    if oxidenes::test_game::is_builtin_test_game_path(&rom_path) {
                        oxidenes::test_game::TEST_GAME_TITLE.to_string()
                    } else if is_builtin_3d_demo_path(&rom_path) {
                        THREE_D_DEMO_TITLE.to_string()
                    } else {
                        Path::new(&rom_path)
                            .file_stem()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| "Unknown".to_string())
                    }
                });
                window_title = format!("OxideNES — {}", game_name);
                window.set_title(&window_title);
                // Initialize achievements & recording for this ROM
                let rom_md5 = md5_hex(&rom_data);
                achievement_engine = AchievementEngine::load_for_rom(&rom_md5);
                let rom_sha = sha256(&rom_data);
                rom_sha256 = rom_sha;
                recorder = InputRecording::new(rom_sha);
                current_rom_name = game_name;
                current_rom_path = rom_path;
                game_ui.reset_for_eject();
                (game_ui.prev_pad_l_held, game_ui.prev_pad_r_held) = poll_connected_gamepad_lr(
                    &mut gilrs,
                    &config.input_bindings.controller_p1,
                    true,
                );
                game_ui.sync_slots_for_loaded_rom(
                    &save_state_dir(),
                    &current_rom_path,
                    &config,
                    None,
                );
                // Load persisted Game Genie cheats for this ROM
                if let Some(ref mut bus) = game_bus {
                    bus.cheats = load_cheats(&current_rom_name);
                    bus.update_cheats_cache();
                }
            }
            Err(e) => {
                eprintln!("Error loading ROM: {}", e);
            }
        }
    }

    // Load script from --script arg (after ROM is loaded)
    if let Some(ref spath) = cli_opts.script_path {
        let mut engine = ScriptEngine::init();
        match engine.load_script(spath) {
            Ok(()) => {
                eprintln!("[scripting] Script loaded from --script arg: {}", spath);
                script_engine = Some(engine);
            }
            Err(e) => {
                eprintln!("[scripting] Failed to load script: {}", e);
            }
        }
    }

    // Cached validity for favorites/recents — avoids Path::exists() syscalls per frame
    let mut favorites_valid = Vec::new();
    let mut recents_valid = Vec::new();
    refresh_valid_lists(&config, &mut favorites_valid, &mut recents_valid);

    let mut discovery_worker = DiscoveryWorker::new();
    if config.auto_discover_roms
        || std::env::var_os("OXIDENES_AUTO_DISCOVER").is_some_and(|v| v == "1" || v == "true")
    {
        discovery_worker.trigger_scan(&config);
    }

    while window.is_open() {
        let mut next_state: Option<EmulatorState> = None;
        let mut should_quit = false;

        if config_save_debounce > 0 {
            config_save_debounce -= 1;
            if config_save_debounce == 0 {
                persist_config_target(
                    &config,
                    cli_opts.config_path.as_deref().map(Path::new),
                    cli_opts.config_path.is_none(),
                );
            }
        }

        sound_cooldown = sound_cooldown.saturating_sub(1);
        signal_frame_phase = signal_frame_phase.wrapping_add(1);

        let ctrl_held = window.is_key_down(Key::LeftCtrl) || window.is_key_down(Key::RightCtrl);
        let super_held = window.is_key_down(Key::LeftSuper) || window.is_key_down(Key::RightSuper);
        let alt_held = window.is_key_down(Key::LeftAlt) || window.is_key_down(Key::RightAlt);
        let shift_held = window.is_key_down(Key::LeftShift) || window.is_key_down(Key::RightShift);
        let mod_held = ctrl_held || super_held;

        let mut frame_actions = poll_platform_events();
        let mut push_unique_action = |act: DesktopMenuAction| {
            if !frame_actions.contains(&act) {
                frame_actions.push(act);
            }
        };

        let fullscreen_shortcut = window.is_key_pressed(Key::F11, KeyRepeat::No)
            || (alt_held && window.is_key_pressed(Key::Enter, KeyRepeat::No))
            || (ctrl_held && super_held && window.is_key_pressed(Key::F, KeyRepeat::No));
        if fullscreen_shortcut {
            push_unique_action(DesktopMenuAction::ToggleFullscreen);
        }

        let in_game_text_entry = matches!(emulator_state, EmulatorState::Game)
            && game_ui.paused
            && (game_ui.pause_vkb.open
                || game_ui.is_rebinding_input()
                || matches!(game_ui.input_context(), MenuInputContext::TextEntry));
        let in_menu_text_entry = match &emulator_state {
            EmulatorState::Menu(menu) => {
                matches!(&menu.submenu, Some(SubMenu::RomShelf(s)) if s.vkb.open)
                    || matches!(&menu.submenu, Some(SubMenu::InputSettings(s)) if s.waiting_for_input)
                    || matches!(menu.input_context(), MenuInputContext::TextEntry)
            }
            EmulatorState::Game => false,
        };

        if mod_held && alt_held && !shift_held && window.is_key_pressed(Key::P, KeyRepeat::No) {
            push_unique_action(DesktopMenuAction::ToggleTvPower);
        }

        if !tv_standby.active
            && !mod_held
            && !alt_held
            && shift_held
            && !in_game_text_entry
            && !in_menu_text_entry
            && window.is_key_pressed(Key::F1, KeyRepeat::No)
        {
            config.set_tv_cabinet_theme_persisted(config.tv_cabinet_theme.next());
            rebuild_tv_frame_bg(
                &mut tv_frame_bg,
                &mut composite_buffer,
                &mut bezel_glow_state,
                config.tv_cabinet_theme,
            );
            standby_led_dirty = false;
            config_save_debounce = 30;
            play_menu_sound(
                &mut producer,
                MenuSound::Cursor,
                actual_sample_rate,
                audio_volume as f32 / 100.0,
            );
            overlay_message = Some(format!("TV: {}", config.tv_cabinet_theme.full_label()));
            overlay_timer = 90;
        } else if !tv_standby.active
            && !mod_held
            && !alt_held
            && !shift_held
            && !in_game_text_entry
            && !in_menu_text_entry
            && window.is_key_pressed(Key::F1, KeyRepeat::No)
        {
            let next_preset = cycle_video_filter_preset(
                &mut config,
                &mut crt_enabled,
                glass_intensity,
                &mut ca_table,
            );
            config_save_debounce = 30;
            play_menu_sound(
                &mut producer,
                MenuSound::Cursor,
                actual_sample_rate,
                audio_volume as f32 / 100.0,
            );
            osd_type = OsdType::FilterPreset(next_preset);
            osd_value = 0;
            osd_timer = 120;
        }

        if mod_held && !alt_held && !in_game_text_entry && !in_menu_text_entry {
            if window.is_key_pressed(Key::O, KeyRepeat::No) {
                if shift_held {
                    push_unique_action(DesktopMenuAction::OpenRomFolder);
                } else {
                    push_unique_action(DesktopMenuAction::OpenRomFile);
                }
            }
            if window.is_key_pressed(Key::T, KeyRepeat::No) {
                push_unique_action(DesktopMenuAction::PlayOxideRunner);
            }
            if !shift_held && window.is_key_pressed(Key::D, KeyRepeat::No) {
                push_unique_action(DesktopMenuAction::PlayOxide3d);
            }
            if window.is_key_pressed(Key::L, KeyRepeat::No) {
                if shift_held {
                    push_unique_action(DesktopMenuAction::RevealRomLibrary);
                } else {
                    push_unique_action(DesktopMenuAction::OpenRomShelf);
                }
            }
            if (!shift_held && window.is_key_pressed(Key::E, KeyRepeat::No))
                || window.is_key_pressed(Key::W, KeyRepeat::No)
            {
                push_unique_action(DesktopMenuAction::CloseRomToMetaOs);
            }
            if window.is_key_pressed(Key::P, KeyRepeat::No) {
                if shift_held {
                    push_unique_action(DesktopMenuAction::SaveScreenshot);
                } else {
                    push_unique_action(DesktopMenuAction::TogglePause);
                }
            }
            if window.is_key_pressed(Key::R, KeyRepeat::No) {
                if shift_held {
                    push_unique_action(DesktopMenuAction::ScanRomLibrary);
                } else {
                    push_unique_action(DesktopMenuAction::ResetCartridge);
                }
            }
            if window.is_key_pressed(Key::S, KeyRepeat::No) {
                if shift_held {
                    push_unique_action(DesktopMenuAction::QuickLoadLastState);
                } else {
                    push_unique_action(DesktopMenuAction::QuickSaveState);
                }
            }
            if window.is_key_pressed(Key::Comma, KeyRepeat::No) {
                push_unique_action(DesktopMenuAction::OpenSettings);
            }
            if window.is_key_pressed(Key::Q, KeyRepeat::No) {
                push_unique_action(DesktopMenuAction::QuitApp);
            }
        }

        if !tv_standby.active
            && matches!(emulator_state, EmulatorState::Game)
            && !in_game_text_entry
            && !shift_held
            && !alt_held
        {
            let mut chosen_slot: Option<u8> = None;
            for (key, slot) in [
                (Key::Key1, 1u8),
                (Key::Key2, 2u8),
                (Key::Key3, 3u8),
                (Key::Key4, 4u8),
                (Key::Key5, 5u8),
            ] {
                if window.is_key_pressed(key, KeyRepeat::No)
                    && (mod_held || !is_key_bound_to_any_joypad(&config.input_bindings, key))
                {
                    chosen_slot = Some(slot);
                }
            }
            if !mod_held {
                for (key, slot) in [
                    (Key::F2, 1u8),
                    (Key::F3, 2u8),
                    (Key::F4, 3u8),
                    (Key::F6, 4u8),
                ] {
                    if window.is_key_pressed(key, KeyRepeat::No)
                        && !is_key_bound_to_any_joypad(&config.input_bindings, key)
                    {
                        chosen_slot = Some(slot);
                    }
                }
            }
            if let Some(slot) = chosen_slot {
                game_ui.current_save_slot = slot;
                osd_type = OsdType::ChannelSlot { slot };
                osd_value = slot as i32;
                osd_timer = 105;
                play_menu_sound(
                    &mut producer,
                    MenuSound::Cursor,
                    actual_sample_rate,
                    audio_volume as f32 / 100.0,
                );
            }
        }

        f7_reset_arm_timer = f7_reset_arm_timer.saturating_sub(1);
        if !window.get_keys().is_empty() {
            prompt_mode = InputPromptMode::Keyboard;
        } else if let Some(ref g) = gilrs {
            if g.gamepads()
                .filter(|(_, gp)| gp.is_connected())
                .any(|(_, gp)| {
                    [
                        Button::South,
                        Button::East,
                        Button::West,
                        Button::North,
                        Button::Start,
                        Button::Select,
                        Button::DPadUp,
                        Button::DPadDown,
                        Button::DPadLeft,
                        Button::DPadRight,
                    ]
                    .iter()
                    .any(|&b| gp.is_pressed(b))
                        || gp.value(Axis::LeftStickX).abs() > 0.5
                        || gp.value(Axis::LeftStickY).abs() > 0.5
                })
            {
                prompt_mode = InputPromptMode::Gamepad;
            }
        }

        let mouse_left_down = window.get_mouse_down(MouseButton::Left);
        let mouse_right_down = window.get_mouse_down(MouseButton::Right);
        let mut mouse_left_click = mouse_left_down && !prev_mouse_left;
        prev_mouse_left = mouse_left_down;
        let mouse_right_click = mouse_right_down && !prev_mouse_right;
        prev_mouse_right = mouse_right_down;

        let mut wheel_input = MenuInput::default();
        if let Some((_, scroll_y)) = window.get_scroll_wheel() {
            if scroll_y.abs() > 0.01 {
                mouse_scroll_accum += scroll_y;
                if mouse_scroll_accum >= 1.0 {
                    wheel_input.up = true;
                    mouse_scroll_accum = 0.0;
                } else if mouse_scroll_accum <= -1.0 {
                    wheel_input.down = true;
                    mouse_scroll_accum = 0.0;
                }
            }
        }

        let win_size = window.get_size();
        let mouse_frame_pos = window
            .get_mouse_pos(MouseMode::Discard)
            .and_then(|(mx, my)| window_pos_to_frame_coords(mx, my, win_size.0, win_size.1));
        if mouse_frame_pos != last_mouse_frame_pos {
            last_mouse_frame_pos = mouse_frame_pos;
            if let Some((fx, fy)) = mouse_frame_pos {
                if (SCREEN_X..SCREEN_X + SCREEN_W).contains(&fx)
                    && (SCREEN_Y..SCREEN_Y + SCREEN_H).contains(&fy)
                {
                    mouse_hud_wake_timer = 150;
                }
            }
        } else {
            mouse_hud_wake_timer = mouse_hud_wake_timer.saturating_sub(1);
        }
        let mouse_nes_pos = mouse_frame_pos.and_then(|(fx, fy)| {
            let active_dt = if barrel_distortion {
                &distortion_table
            } else {
                &flat_distortion_table
            };
            window_to_nes_coords(fx, fy, active_dt, &screen_curve_table)
        });
        let current_nes_tile = mouse_nes_pos.map(|(nx, ny)| (nx / 8, ny / 8));
        let hover_moved = current_nes_tile.is_some() && current_nes_tile != last_mouse_nes_tile;
        if current_nes_tile.is_some() {
            last_mouse_nes_tile = current_nes_tile;
        }

        let mut tv_panel_nav: Option<MenuInput> = None;
        let hovered_panel_btn =
            mouse_frame_pos.and_then(|(fx, fy)| hit_test_tv_panel(config.tv_cabinet_theme, fx, fy));
        let pressed_panel_btn = if mouse_left_down {
            hovered_panel_btn
        } else {
            None
        };
        if mouse_left_click {
            if let Some(panel_btn) = hovered_panel_btn {
                mouse_left_click = false;
                if panel_btn == TvPanelButton::Power {
                    push_unique_action(DesktopMenuAction::ToggleTvPower);
                } else if !tv_standby.active {
                    match panel_btn {
                        TvPanelButton::Power => unreachable!(),
                        TvPanelButton::Av => {
                            let next_preset = cycle_video_filter_preset(
                                &mut config,
                                &mut crt_enabled,
                                glass_intensity,
                                &mut ca_table,
                            );
                            config_save_debounce = 30;
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Cursor,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            osd_type = OsdType::FilterPreset(next_preset);
                            osd_value = 0;
                            osd_timer = 120;
                        }
                        TvPanelButton::VolDown | TvPanelButton::VolUp => {
                            let delta: i32 = if matches!(panel_btn, TvPanelButton::VolUp) {
                                5
                            } else {
                                -5
                            };
                            tv_vol_hold_frames = 0;
                            audio_volume = (audio_volume as i32 + delta).clamp(0, 100) as u32;
                            if audio_volume > 0 {
                                muted_restore_volume = audio_volume;
                            }
                            config.audio_volume = audio_volume;
                            config_save_debounce = 30;
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Cursor,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            osd_type = OsdType::Volume {
                                muted: audio_volume == 0,
                            };
                            osd_value = audio_volume as i32;
                            osd_timer = 120;
                        }
                        TvPanelButton::ChDown | TvPanelButton::ChUp => {
                            tv_ch_hold_frames = 0;
                            if matches!(emulator_state, EmulatorState::Menu(_)) || game_ui.paused {
                                let mut mi = MenuInput::default();
                                if matches!(panel_btn, TvPanelButton::ChDown) {
                                    mi.down = true;
                                } else {
                                    mi.up = true;
                                }
                                tv_panel_nav = Some(mi);
                            } else if matches!(emulator_state, EmulatorState::Game) {
                                game_ui.cycle_save_slot(
                                    if matches!(panel_btn, TvPanelButton::ChDown) {
                                        -1
                                    } else {
                                        1
                                    },
                                );
                                play_menu_sound(
                                    &mut producer,
                                    MenuSound::Cursor,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                                osd_type = OsdType::ChannelSlot {
                                    slot: game_ui.current_save_slot,
                                };
                                osd_value = game_ui.current_save_slot as i32;
                                osd_timer = 105;
                            }
                        }
                    }
                }
            }
        } else if !tv_standby.active && mouse_left_down {
            if let Some(panel_btn @ (TvPanelButton::VolDown | TvPanelButton::VolUp)) =
                hovered_panel_btn
            {
                tv_ch_hold_frames = 0;
                tv_vol_hold_frames += 1;
                if tv_vol_hold_frames >= 18 && (tv_vol_hold_frames - 18).is_multiple_of(3) {
                    let delta: i32 = if matches!(panel_btn, TvPanelButton::VolUp) {
                        2
                    } else {
                        -2
                    };
                    audio_volume = (audio_volume as i32 + delta).clamp(0, 100) as u32;
                    if audio_volume > 0 {
                        muted_restore_volume = audio_volume;
                    }
                    config.audio_volume = audio_volume;
                    config_save_debounce = 30;
                    osd_type = OsdType::Volume {
                        muted: audio_volume == 0,
                    };
                    osd_value = audio_volume as i32;
                    osd_timer = 120;
                }
            } else if let Some(panel_btn @ (TvPanelButton::ChDown | TvPanelButton::ChUp)) =
                hovered_panel_btn
            {
                tv_vol_hold_frames = 0;
                tv_ch_hold_frames += 1;
                if tv_ch_hold_frames >= 18 && (tv_ch_hold_frames - 18).is_multiple_of(6) {
                    if matches!(emulator_state, EmulatorState::Menu(_)) || game_ui.paused {
                        let mut mi = MenuInput::default();
                        if matches!(panel_btn, TvPanelButton::ChDown) {
                            mi.down = true;
                        } else {
                            mi.up = true;
                        }
                        tv_panel_nav = Some(mi);
                    } else if matches!(emulator_state, EmulatorState::Game) {
                        game_ui.cycle_save_slot(if matches!(panel_btn, TvPanelButton::ChDown) {
                            -1
                        } else {
                            1
                        });
                        play_menu_sound(
                            &mut producer,
                            MenuSound::Cursor,
                            actual_sample_rate,
                            audio_volume as f32 / 100.0,
                        );
                        osd_type = OsdType::ChannelSlot {
                            slot: game_ui.current_save_slot,
                        };
                        osd_value = game_ui.current_save_slot as i32;
                        osd_timer = 105;
                    }
                }
            } else {
                tv_vol_hold_frames = 0;
                tv_ch_hold_frames = 0;
            }
        } else {
            tv_vol_hold_frames = 0;
            tv_ch_hold_frames = 0;
        }

        let mut toggled_tv_power_this_frame = false;
        for &act in &frame_actions {
            match act {
                DesktopMenuAction::QuitApp => {
                    if config_save_debounce > 0 {
                        persist_config_target(
                            &config,
                            explicit_config_path_buf.as_deref(),
                            save_default_config,
                        );
                        config_save_debounce = 0;
                    }
                    if let Some(ref bus) = game_bus {
                        auto_save_sram(bus, &config);
                    }
                    should_quit = true;
                }
                DesktopMenuAction::ToggleFullscreen => {
                    toggle_fullscreen_window(&mut window, &mut is_fullscreen, &window_title);
                    if !tv_standby.active && matches!(emulator_state, EmulatorState::Game) {
                        overlay_message = Some(
                            if is_fullscreen {
                                "FULLSCREEN"
                            } else {
                                "WINDOWED"
                            }
                            .to_string(),
                        );
                        overlay_timer = 60;
                    }
                }
                DesktopMenuAction::ToggleTvPower => {
                    toggled_tv_power_this_frame = true;
                    if tv_standby.active {
                        tv_standby.wake();
                        osd_type = OsdType::ChannelWake;
                        osd_value = 0;
                        osd_timer = 95;
                        play_tv_power_sound(
                            &mut power_sfx_producer,
                            true,
                            actual_sample_rate,
                            audio_volume as f32 / 100.0,
                        );
                    } else {
                        if let Some(ref bus) = game_bus {
                            auto_save_sram(bus, &config);
                        }
                        tv_standby.enter();
                        audio_flush_flag.store(true, std::sync::atomic::Ordering::Release);
                        osd_timer = 0;
                        overlay_timer = 0;
                        overlay_message = None;
                        is_rewinding = false;
                        play_tv_power_sound(
                            &mut power_sfx_producer,
                            false,
                            actual_sample_rate,
                            audio_volume as f32 / 100.0,
                        );
                    }
                }
                _ => {}
            }
        }
        if tv_standby.active || toggled_tv_power_this_frame {
            frame_actions.retain(|act| {
                matches!(
                    act,
                    DesktopMenuAction::QuitApp | DesktopMenuAction::ToggleFullscreen
                )
            });
            mouse_left_click = false;
            if let Some(ref mut g) = gilrs {
                while g.next_event().is_some() {}
            }
        }

        let queued_paths = drain_open_paths();

        let is_active_gameplay =
            !tv_standby.active && matches!(emulator_state, EmulatorState::Game) && !game_ui.paused;
        discovery_worker.set_gameplay_active(is_active_gameplay);
        if is_active_gameplay && !was_active_gameplay {
            frame_start = std::time::Instant::now();
            prime_audio_cushion(&mut producer, target_audio_fill);
        }
        was_active_gameplay = is_active_gameplay;

        match emulator_state {
            EmulatorState::Menu(ref mut menu) => {
                // Update cursor blink (~500ms at 60fps)
                menu.cursor_timer += 1;
                if menu.cursor_timer >= 30 {
                    menu.cursor_timer = 0;
                    menu.cursor_visible = !menu.cursor_visible;
                }
                menu.tick_home_status();
                menu.is_scanning = discovery_worker.is_scanning();

                let saves_dir = save_state_dir();
                if discovery_worker.poll_watched_changes(&config) {
                    refresh_valid_lists(&config, &mut favorites_valid, &mut recents_valid);
                    if let Some(SubMenu::RomShelf(ref mut shelf)) = menu.submenu {
                        shelf.refresh_entries(&config, &romdb, &saves_dir);
                    }
                    if config.auto_discover_roms {
                        discovery_worker.trigger_scan(&config);
                        menu.is_scanning = discovery_worker.is_scanning();
                    }
                }
                if let Some(summary) = discovery_worker.poll_completed() {
                    menu.is_scanning = false;
                    menu.refresh_vault_count(&config);
                    refresh_valid_lists(&config, &mut favorites_valid, &mut recents_valid);
                    if let Some(SubMenu::RomShelf(ref mut shelf)) = menu.submenu {
                        shelf.refresh_entries(&config, &romdb, &saves_dir);
                        shelf.set_status(format!(
                            "+{} LINKED ({} HEALED)",
                            summary.newly_linked, summary.healed_links
                        ));
                    } else if let Some(SubMenu::RomLibrary(ref mut lib_state)) = menu.submenu {
                        lib_state.status_message = Some(format!(
                            "+{} LINKED, {} BROKEN",
                            summary.newly_linked, summary.broken_links
                        ));
                        lib_state.status_timer = 300;
                    } else if menu.submenu.is_none()
                        && (summary.newly_linked > 0
                            || summary.healed_links > 0
                            || menu
                                .home_status
                                .as_deref()
                                .is_some_and(|s| s.starts_with("SCANNING")))
                    {
                        menu.set_home_status(
                            format!(
                                "+{} LINKED ({} HEALED)",
                                summary.newly_linked, summary.healed_links
                            ),
                            240,
                        );
                    }
                }
                let mut action: Option<MenuAction> = None;
                let mut handled_open_dialog = false;

                if !tv_standby.active {
                    if let Some(queued_path) = queued_paths.into_iter().next() {
                        match resolve_picked_or_dropped_path(
                            queued_path,
                            &mut config,
                            explicit_config_path_buf.as_deref(),
                            save_default_config,
                            &romdb,
                            &saves_dir,
                            Some(&mut discovery_worker),
                        ) {
                            SubMenuStepResult::Action(act) => {
                                play_menu_sound(
                                    &mut producer,
                                    MenuSound::Confirm,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                                action = Some(act);
                            }
                            SubMenuStepResult::ToSubMenu(sub) => {
                                play_menu_sound(
                                    &mut producer,
                                    MenuSound::Confirm,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                                menu.submenu = Some(sub);
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                menu.transition_timer = 6;
                                menu.transition_out = false;
                            }
                            SubMenuStepResult::ToHome => {
                                play_menu_sound(
                                    &mut producer,
                                    MenuSound::Back,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                                menu.submenu = None;
                                menu.transition_timer = 6;
                            }
                            SubMenuStepResult::Stay => {}
                        }
                    }
                }

                for act in &frame_actions {
                    match act {
                        DesktopMenuAction::OpenRomFile => {
                            handled_open_dialog = true;
                            if action.is_none() {
                                match open_rom_dialog_or_browser(
                                    &mut config,
                                    explicit_config_path_buf.as_deref(),
                                    save_default_config,
                                    true,
                                    &romdb,
                                    &saves_dir,
                                    Some(&mut discovery_worker),
                                ) {
                                    SubMenuStepResult::Action(load_act) => {
                                        play_menu_sound(
                                            &mut producer,
                                            MenuSound::Confirm,
                                            actual_sample_rate,
                                            audio_volume as f32 / 100.0,
                                        );
                                        action = Some(load_act);
                                    }
                                    SubMenuStepResult::ToSubMenu(sub) => {
                                        play_menu_sound(
                                            &mut producer,
                                            MenuSound::Confirm,
                                            actual_sample_rate,
                                            audio_volume as f32 / 100.0,
                                        );
                                        menu.submenu = Some(sub);
                                        menu.cursor_timer = 0;
                                        menu.cursor_visible = true;
                                        menu.transition_timer = 6;
                                        menu.transition_out = false;
                                    }
                                    SubMenuStepResult::ToHome => {
                                        play_menu_sound(
                                            &mut producer,
                                            MenuSound::Back,
                                            actual_sample_rate,
                                            audio_volume as f32 / 100.0,
                                        );
                                        menu.submenu = None;
                                        menu.transition_timer = 6;
                                    }
                                    SubMenuStepResult::Stay => {}
                                }
                            }
                        }
                        DesktopMenuAction::OpenRomFolder => {
                            if let Some(folder) =
                                pick_rom_folder(config.rom_directory.as_deref().map(Path::new))
                            {
                                config.rom_directory = Some(folder.to_string_lossy().to_string());
                                let lib_dir = default_rom_library_dir();
                                let is_vault = is_path_inside_library(&folder, &lib_dir)
                                    || fs::canonicalize(&folder).ok()
                                        == fs::canonicalize(&lib_dir).ok();
                                if !is_vault {
                                    add_watch_directory_and_persist(
                                        &mut config,
                                        &folder,
                                        explicit_config_path_buf.as_deref(),
                                        save_default_config,
                                    );
                                    discovery_worker.trigger_scan(&config);
                                    menu.is_scanning = discovery_worker.is_scanning();
                                }
                                persist_config_target(
                                    &config,
                                    explicit_config_path_buf.as_deref(),
                                    save_default_config,
                                );
                                let mut shelf = RomShelfState::open(&config, &romdb, &saves_dir);
                                if menu.is_scanning {
                                    shelf.set_status("SCANNING FOLDER...".to_string());
                                }
                                menu.submenu = Some(SubMenu::RomShelf(shelf));
                            } else {
                                menu.submenu = Some(SubMenu::FolderSetup {
                                    browser: FileBrowser::new(config.rom_directory.as_deref()),
                                    return_to: FolderSetupReturn::RomLibrary,
                                });
                            }
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Confirm,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                            menu.transition_timer = 6;
                            menu.transition_out = false;
                        }
                        DesktopMenuAction::PlayOxideRunner => {
                            if action.is_none() {
                                play_menu_sound(
                                    &mut producer,
                                    MenuSound::Confirm,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                                if !discover_save_slots(&saves_dir, TEST_GAME_VIRTUAL_PATH)
                                    .is_empty()
                                {
                                    if let Ok(inspector) = CartridgeInspectorState::open(
                                        TEST_GAME_VIRTUAL_PATH,
                                        None,
                                        &config,
                                        &romdb,
                                        &saves_dir,
                                    ) {
                                        menu.submenu = Some(SubMenu::CartridgeInspector(inspector));
                                        menu.cursor_timer = 0;
                                        menu.cursor_visible = true;
                                        menu.transition_timer = 6;
                                        menu.transition_out = false;
                                    }
                                } else {
                                    action = Some(MenuAction::LoadRom {
                                        path: TEST_GAME_VIRTUAL_PATH.to_string(),
                                        resume_slot: None,
                                    });
                                }
                            }
                        }
                        DesktopMenuAction::PlayOxide3d => {
                            if action.is_none() {
                                play_menu_sound(
                                    &mut producer,
                                    MenuSound::Confirm,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                                if !discover_save_slots(&saves_dir, THREE_D_DEMO_VIRTUAL_PATH)
                                    .is_empty()
                                {
                                    if let Ok(inspector) = CartridgeInspectorState::open(
                                        THREE_D_DEMO_VIRTUAL_PATH,
                                        None,
                                        &config,
                                        &romdb,
                                        &saves_dir,
                                    ) {
                                        menu.submenu = Some(SubMenu::CartridgeInspector(inspector));
                                        menu.cursor_timer = 0;
                                        menu.cursor_visible = true;
                                        menu.transition_timer = 6;
                                        menu.transition_out = false;
                                    }
                                } else {
                                    action = Some(MenuAction::LoadRom {
                                        path: THREE_D_DEMO_VIRTUAL_PATH.to_string(),
                                        resume_slot: None,
                                    });
                                }
                            }
                        }
                        DesktopMenuAction::OpenRomShelf => {
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Confirm,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            menu.submenu = Some(SubMenu::RomShelf(RomShelfState::open(
                                &config, &romdb, &saves_dir,
                            )));
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                            menu.transition_timer = 6;
                            menu.transition_out = false;
                        }
                        DesktopMenuAction::CloseRomToMetaOs => {
                            if menu.submenu.is_some() {
                                play_menu_sound(
                                    &mut producer,
                                    MenuSound::Back,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                                menu.submenu = None;
                                menu.transition_timer = 6;
                            }
                        }
                        DesktopMenuAction::OpenSettings | DesktopMenuAction::ToggleHelp => {
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Confirm,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            menu.submenu = Some(SubMenu::Settings {
                                selected: 0,
                                value_flash: 0,
                            });
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                            menu.transition_timer = 6;
                            menu.transition_out = false;
                        }
                        DesktopMenuAction::SaveScreenshot => {
                            let ok = save_screenshot(&menu_framebuffer).is_some();
                            play_menu_sound(
                                &mut producer,
                                if ok {
                                    MenuSound::Confirm
                                } else {
                                    MenuSound::Error
                                },
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                        }
                        DesktopMenuAction::ScanRomLibrary => {
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Confirm,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            let started = discovery_worker.trigger_manual_scan(&config);
                            menu.is_scanning = discovery_worker.is_scanning();
                            let msg = if started {
                                "SCANNING ALL FOLDERS...".to_string()
                            } else {
                                "SCAN IN PROGRESS...".to_string()
                            };
                            match menu.submenu {
                                Some(SubMenu::RomShelf(ref mut shelf)) => {
                                    shelf.set_status(msg);
                                }
                                Some(SubMenu::RomLibrary(ref mut st)) => {
                                    st.status_message = Some(msg);
                                    st.status_timer = 180;
                                }
                                None => {
                                    let mut shelf =
                                        RomShelfState::open(&config, &romdb, &saves_dir);
                                    shelf.set_status(msg);
                                    menu.submenu = Some(SubMenu::RomShelf(shelf));
                                    menu.cursor_timer = 0;
                                    menu.cursor_visible = true;
                                    menu.transition_timer = 6;
                                    menu.transition_out = false;
                                }
                                _ => {}
                            }
                        }
                        DesktopMenuAction::RevealRomLibrary => {
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Confirm,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            let lib_dir = default_rom_library_dir();
                            let _ = fs::create_dir_all(&lib_dir);
                            let _ = reveal_local_folder(&lib_dir);
                            match menu.submenu {
                                Some(SubMenu::RomShelf(ref mut shelf)) => {
                                    shelf.set_status("OPENED ROM VAULT".to_string());
                                }
                                Some(SubMenu::RomLibrary(ref mut st)) => {
                                    st.status_message = Some("OPENED ROM VAULT".to_string());
                                    st.status_timer = 180;
                                }
                                _ => {}
                            }
                        }
                        DesktopMenuAction::TogglePause
                        | DesktopMenuAction::ResetCartridge
                        | DesktopMenuAction::QuickSaveState
                        | DesktopMenuAction::QuickLoadLastState
                        | DesktopMenuAction::ToggleFullscreen
                        | DesktopMenuAction::QuitApp
                        | DesktopMenuAction::ToggleTvPower => {}
                    }
                }

                let vkb_open = matches!(&menu.submenu, Some(SubMenu::RomShelf(s)) if s.vkb.open);
                let menu_input_capturing = matches!(
                    &menu.submenu,
                    Some(SubMenu::InputSettings(s)) if s.waiting_for_input
                );
                if !tv_standby.active
                    && !mod_held
                    && !alt_held
                    && !vkb_open
                    && !menu_input_capturing
                    && matches!(menu.input_context(), MenuInputContext::Standard)
                {
                    if window.is_key_pressed(Key::Minus, KeyRepeat::Yes)
                        && !is_key_bound_to_any_joypad(&config.input_bindings, Key::Minus)
                    {
                        if shift_held {
                            config.crt_config.brightness =
                                (config.crt_config.brightness as i16 - 5).clamp(-50, 50) as i8;
                            osd_type = OsdType::Brightness;
                            osd_value = config.crt_config.brightness as i32;
                        } else {
                            audio_volume = audio_volume.saturating_sub(5);
                            if audio_volume > 0 {
                                muted_restore_volume = audio_volume;
                            }
                            config.audio_volume = audio_volume;
                            osd_type = OsdType::Volume {
                                muted: audio_volume == 0,
                            };
                            osd_value = audio_volume as i32;
                        }
                        config_save_debounce = 30;
                        osd_timer = 120;
                    }
                    if window.is_key_pressed(Key::Equal, KeyRepeat::Yes)
                        && !is_key_bound_to_any_joypad(&config.input_bindings, Key::Equal)
                    {
                        if shift_held {
                            config.crt_config.brightness =
                                (config.crt_config.brightness as i16 + 5).clamp(-50, 50) as i8;
                            osd_type = OsdType::Brightness;
                            osd_value = config.crt_config.brightness as i32;
                        } else {
                            audio_volume = (audio_volume + 5).min(100);
                            muted_restore_volume = audio_volume.max(1);
                            config.audio_volume = audio_volume;
                            osd_type = OsdType::Volume { muted: false };
                            osd_value = audio_volume as i32;
                        }
                        config_save_debounce = 30;
                        osd_timer = 120;
                    }
                }
                let mut input = if tv_standby.active {
                    // Drain any queued key presses while powered off without waking the TV.
                    let _ = window.get_keys_pressed(KeyRepeat::No);
                    MenuInput::default()
                } else if menu_input_capturing {
                    MenuInput::default()
                } else {
                    poll_menu_input(
                        &window,
                        &mut gilrs,
                        &mut repeat_tracker,
                        &config.input_bindings,
                        menu.input_context(),
                        &mut stick_state_menu,
                        vkb_open,
                    )
                };
                if tv_standby.active {
                    input = MenuInput::default();
                    action = None;
                } else {
                    let pre_mouse_key = selected_marquee_key(menu, &config, &favorites_valid);
                    let pre_mouse_vkb = if let Some(SubMenu::RomShelf(ref s)) = menu.submenu {
                        Some((s.vkb.open, s.vkb.row, s.vkb.col))
                    } else {
                        None
                    };
                    let mouse_input = apply_menu_mouse_interaction(
                        menu,
                        &config,
                        &favorites_valid,
                        mouse_nes_pos,
                        hover_moved,
                        mouse_left_click,
                        mouse_left_down,
                        mouse_right_click,
                    );
                    let post_mouse_key = selected_marquee_key(menu, &config, &favorites_valid);
                    let post_mouse_vkb = if let Some(SubMenu::RomShelf(ref s)) = menu.submenu {
                        Some((s.vkb.open, s.vkb.row, s.vkb.col))
                    } else {
                        None
                    };
                    if let (Some((was_open, r0, c0)), Some((now_open, r1, c1))) =
                        (pre_mouse_vkb, post_mouse_vkb)
                    {
                        if !was_open && now_open {
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Confirm,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                        } else if was_open && !now_open && !mouse_input.confirm {
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Back,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                        } else if now_open && !mouse_left_click && (r0, c0) != (r1, c1) {
                            play_pause_sound_event(
                                &mut producer,
                                PauseSoundEvent::Cursor,
                                &mut sound_cooldown,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                        }
                    }
                    let direct_mouse_nav = post_mouse_key != pre_mouse_key
                        && (!mouse_left_click
                            || (!mouse_input.confirm
                                && !mouse_input.left
                                && !mouse_input.right
                                && !mouse_input.back
                                && !mouse_input.select));
                    if direct_mouse_nav {
                        menu.cursor_timer = 0;
                        menu.cursor_visible = true;
                        play_pause_sound_event(
                            &mut producer,
                            PauseSoundEvent::Cursor,
                            &mut sound_cooldown,
                            actual_sample_rate,
                            audio_volume as f32 / 100.0,
                        );
                    }
                    input.merge(&mouse_input);
                    input.merge(&wheel_input);
                    if let Some(ref panel_mi) = tv_panel_nav {
                        input.merge(panel_mi);
                    }
                }

                if !tv_standby.active
                    && action.is_none()
                    && input.open_dialog
                    && !handled_open_dialog
                {
                    match open_rom_dialog_or_browser(
                        &mut config,
                        explicit_config_path_buf.as_deref(),
                        save_default_config,
                        true,
                        &romdb,
                        &saves_dir,
                        Some(&mut discovery_worker),
                    ) {
                        SubMenuStepResult::Action(act) => {
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Confirm,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            action = Some(act);
                        }
                        SubMenuStepResult::ToSubMenu(sub) => {
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Confirm,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            menu.submenu = Some(sub);
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                            menu.transition_timer = 6;
                            menu.transition_out = false;
                        }
                        SubMenuStepResult::ToHome => {
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Back,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            menu.submenu = None;
                            menu.transition_timer = 6;
                        }
                        SubMenuStepResult::Stay => {}
                    }
                }

                match menu.submenu {
                    None => {
                        let prev_selected = menu.selected;
                        let prev_page = menu.favorites_page;
                        let (step, sound) = step_home_menu_input(
                            menu,
                            &input,
                            &mut config,
                            explicit_config_path_buf.as_deref(),
                            save_default_config,
                            &mut favorites_valid,
                            &mut recents_valid,
                            &romdb,
                            &saves_dir,
                            Some(&mut discovery_worker),
                        );
                        if menu.selected != prev_selected || menu.favorites_page != prev_page {
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                        }
                        if let Some(ev) = sound {
                            play_pause_sound_event(
                                &mut producer,
                                ev,
                                &mut sound_cooldown,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                        }
                        match step {
                            SubMenuStepResult::Stay => {}
                            SubMenuStepResult::ToHome => {
                                menu.submenu = None;
                                menu.transition_timer = 6;
                            }
                            SubMenuStepResult::ToSubMenu(sub) => {
                                menu.submenu = Some(sub);
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                menu.transition_timer = 6;
                                menu.transition_out = false;
                            }
                            SubMenuStepResult::Action(act) => {
                                action = Some(act);
                            }
                        }
                        // Handle update banner: U or click row 23 to open download URL, Esc to dismiss
                        if !update_dismissed {
                            if let Some(info) = updater.get_update() {
                                let clicked_banner = mouse_left_click
                                    && mouse_nes_pos.is_some_and(|(nx, ny)| {
                                        ny / 8 == 23 && (3..29).contains(&(nx / 8))
                                    });
                                if window.is_key_pressed(Key::U, KeyRepeat::No) || clicked_banner {
                                    let url = if info.download_url.is_empty() {
                                        format!("https://github.com/deaddeadbeef/OxideNES/releases/tag/{}", info.version)
                                    } else {
                                        info.download_url.clone()
                                    };
                                    open_external_url(&url);
                                    update_dismissed = true;
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Confirm,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                } else if input.back {
                                    update_dismissed = true;
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Back,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                }
                            }
                        }
                    }
                    Some(SubMenu::RomShelf(ref mut shelf)) => {
                        let prev_sel = shelf.selected;
                        let prev_focus = shelf.search_focused;
                        let (step, sound) = step_rom_shelf_input(
                            shelf,
                            &input,
                            &mut config,
                            explicit_config_path_buf.as_deref(),
                            save_default_config,
                            &mut favorites_valid,
                            &mut recents_valid,
                            &romdb,
                            &saves_dir,
                            Some(&mut discovery_worker),
                        );
                        if shelf.selected != prev_sel || shelf.search_focused != prev_focus {
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                        }
                        if let Some(ev) = sound {
                            play_pause_sound_event(
                                &mut producer,
                                ev,
                                &mut sound_cooldown,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                        }
                        menu.is_scanning = discovery_worker.is_scanning();
                        menu.refresh_vault_count(&config);
                        match step {
                            SubMenuStepResult::Stay => {}
                            SubMenuStepResult::ToHome => {
                                menu.submenu = None;
                                menu.transition_timer = 6;
                            }
                            SubMenuStepResult::ToSubMenu(sub) => {
                                menu.submenu = Some(sub);
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                menu.transition_timer = 6;
                                menu.transition_out = false;
                            }
                            SubMenuStepResult::Action(act) => {
                                action = Some(act);
                            }
                        }
                    }
                    Some(SubMenu::CartridgeInspector(ref mut state)) => {
                        let prev_sel = state.selected_action;
                        let prev_slot = state.slot_index;
                        let (step, sound) = step_cartridge_inspector_input(
                            state,
                            &input,
                            &mut config,
                            explicit_config_path_buf.as_deref(),
                            save_default_config,
                            &mut favorites_valid,
                            &mut recents_valid,
                            &romdb,
                            &saves_dir,
                        );
                        if state.selected_action != prev_sel || state.slot_index != prev_slot {
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                        }
                        if let Some(ev) = sound {
                            play_pause_sound_event(
                                &mut producer,
                                ev,
                                &mut sound_cooldown,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                        }
                        match step {
                            SubMenuStepResult::Stay => {}
                            SubMenuStepResult::ToHome => {
                                menu.submenu = None;
                                menu.transition_timer = 6;
                            }
                            SubMenuStepResult::ToSubMenu(sub) => {
                                menu.submenu = Some(sub);
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                menu.transition_timer = 6;
                                menu.transition_out = false;
                            }
                            SubMenuStepResult::Action(act) => {
                                action = Some(act);
                            }
                        }
                    }
                    Some(SubMenu::Settings {
                        ref mut selected,
                        ref mut value_flash,
                    }) => {
                        let prev_sel = *selected;
                        let prev_tv_theme = config.tv_cabinet_theme;
                        let mut crt_tables = CrtTableRefs {
                            vignette_table: &mut vignette_table,
                            sv_table: &mut sv_table,
                            distortion_table: &mut distortion_table,
                            packed_distortion_table: &mut packed_distortion_table,
                            packed_distortion_left8_table: &mut packed_distortion_left8_table,
                            mask_table: &mut mask_table,
                            mask_tile: &mut mask_tile,
                            ca_table: &mut ca_table,
                            ghost_alpha_table: &mut ghost_alpha_table,
                        };
                        let (step, sound, osd) = step_settings_input(
                            selected,
                            value_flash,
                            &input,
                            &mut config,
                            explicit_config_path_buf.as_deref(),
                            save_default_config,
                            &mut crt_enabled,
                            &mut barrel_distortion,
                            &mut audio_volume,
                            &mut glass_intensity,
                            Some(&mut crt_tables),
                            false,
                        );
                        if config.tv_cabinet_theme != prev_tv_theme {
                            rebuild_tv_frame_bg(
                                &mut tv_frame_bg,
                                &mut composite_buffer,
                                &mut bezel_glow_state,
                                config.tv_cabinet_theme,
                            );
                        }
                        if audio_volume > 0 {
                            muted_restore_volume = audio_volume;
                        }
                        if let Some((kind, value)) = osd {
                            osd_type = kind;
                            osd_value = value;
                            osd_timer = 120;
                        }
                        if *selected != prev_sel {
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                        }
                        if let Some(ev) = sound {
                            match ev {
                                PauseSoundEvent::Cursor => {
                                    if sound_cooldown == 0 {
                                        play_menu_sound(
                                            &mut producer,
                                            MenuSound::Cursor,
                                            actual_sample_rate,
                                            audio_volume as f32 / 100.0,
                                        );
                                        sound_cooldown = 3;
                                    }
                                }
                                PauseSoundEvent::Confirm => play_menu_sound(
                                    &mut producer,
                                    MenuSound::Confirm,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                ),
                                PauseSoundEvent::Back => play_menu_sound(
                                    &mut producer,
                                    MenuSound::Back,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                ),
                                PauseSoundEvent::Error => play_menu_sound(
                                    &mut producer,
                                    MenuSound::Error,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                ),
                            }
                        }
                        match step {
                            SubMenuStepResult::ToHome => {
                                menu.submenu = None;
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                menu.transition_timer = 6;
                                menu.transition_out = false;
                            }
                            SubMenuStepResult::ToSubMenu(sub) => {
                                menu.submenu = Some(sub);
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                menu.transition_timer = 6;
                                menu.transition_out = false;
                            }
                            SubMenuStepResult::Action(act) => action = Some(act),
                            SubMenuStepResult::Stay => {}
                        }
                    }
                    Some(SubMenu::CrtSettings {
                        ref mut selected,
                        ref mut tables_dirty,
                        ref mut value_flash,
                    }) => {
                        let prev_sel = *selected;
                        let mut crt_tables = CrtTableRefs {
                            vignette_table: &mut vignette_table,
                            sv_table: &mut sv_table,
                            distortion_table: &mut distortion_table,
                            packed_distortion_table: &mut packed_distortion_table,
                            packed_distortion_left8_table: &mut packed_distortion_left8_table,
                            mask_table: &mut mask_table,
                            mask_tile: &mut mask_tile,
                            ca_table: &mut ca_table,
                            ghost_alpha_table: &mut ghost_alpha_table,
                        };
                        let (step, sound, osd) = step_crt_settings_input(
                            selected,
                            tables_dirty,
                            value_flash,
                            &input,
                            &mut config,
                            explicit_config_path_buf.as_deref(),
                            save_default_config,
                            &mut crt_enabled,
                            &mut barrel_distortion,
                            &mut glass_intensity,
                            Some(&mut crt_tables),
                        );
                        if *selected != prev_sel {
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                        }
                        if let Some((kind, value)) = osd {
                            osd_type = kind;
                            osd_value = value;
                            osd_timer = 120;
                        }
                        if let Some(ev) = sound {
                            match ev {
                                PauseSoundEvent::Cursor => {
                                    if sound_cooldown == 0 {
                                        play_menu_sound(
                                            &mut producer,
                                            MenuSound::Cursor,
                                            actual_sample_rate,
                                            audio_volume as f32 / 100.0,
                                        );
                                        sound_cooldown = 3;
                                    }
                                }
                                PauseSoundEvent::Confirm => play_menu_sound(
                                    &mut producer,
                                    MenuSound::Adjust,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                ),
                                PauseSoundEvent::Back => play_menu_sound(
                                    &mut producer,
                                    MenuSound::Back,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                ),
                                PauseSoundEvent::Error => play_menu_sound(
                                    &mut producer,
                                    MenuSound::Error,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                ),
                            }
                        }
                        if let SubMenuStepResult::ToSubMenu(sub) = step {
                            menu.submenu = Some(sub);
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                            menu.transition_timer = 6;
                            menu.transition_out = false;
                        }
                    }
                    Some(SubMenu::FileBrowser(ref mut browser)) => {
                        // Update error timer
                        if browser.error_timer > 0 {
                            browser.error_timer -= 1;
                            if browser.error_timer == 0 {
                                browser.error_message = None;
                            }
                        }
                        if input.select {
                            cycle_file_browser_bookmark(browser, &config);
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Cursor,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                        }

                        let mut pending_submenu: Option<SubMenu> = None;
                        let count = browser.entries.len();
                        if count > 0 {
                            if input.up && browser.selected > 0 {
                                browser.selected -= 1;
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                if sound_cooldown == 0 {
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Cursor,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                    sound_cooldown = 3;
                                }
                                if browser.selected < browser.scroll_offset {
                                    browser.scroll_offset = browser.selected;
                                }
                            }
                            if input.down && browser.selected < count - 1 {
                                browser.selected += 1;
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                if sound_cooldown == 0 {
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Cursor,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                    sound_cooldown = 3; // skip 3 frames between beeps
                                }
                                if browser.selected >= browser.scroll_offset + 20 {
                                    browser.scroll_offset = browser.selected - 19;
                                }
                            }
                            if (input.page_up || input.left) && browser.selected > 0 {
                                browser.selected = browser.selected.saturating_sub(10);
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                if sound_cooldown == 0 {
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Cursor,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                    sound_cooldown = 3; // skip 3 frames between beeps
                                }
                                if browser.selected < browser.scroll_offset {
                                    browser.scroll_offset = browser.selected;
                                }
                            }
                            if (input.page_down || input.right) && count > 0 {
                                browser.selected = (browser.selected + 10).min(count - 1);
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                if sound_cooldown == 0 {
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Cursor,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                    sound_cooldown = 3; // skip 3 frames between beeps
                                }
                                if browser.selected >= browser.scroll_offset + 20 {
                                    browser.scroll_offset = browser.selected.saturating_sub(19);
                                }
                            }
                            if input.confirm {
                                let entry_is_dir = browser.entries[browser.selected].is_dir;
                                let entry_path =
                                    browser.entries[browser.selected].full_path.clone();
                                if entry_is_dir {
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Confirm,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                    browser.navigate_to(&entry_path);
                                    menu.cursor_timer = 0;
                                    menu.cursor_visible = true;
                                } else {
                                    match confirm_file_browser_file_entry(
                                        browser,
                                        entry_path,
                                        &mut config,
                                        explicit_config_path_buf.as_deref(),
                                        save_default_config,
                                        &mut favorites_valid,
                                        &mut recents_valid,
                                        &romdb,
                                        &saves_dir,
                                    ) {
                                        SubMenuStepResult::Action(act) => {
                                            play_menu_sound(
                                                &mut producer,
                                                MenuSound::Confirm,
                                                actual_sample_rate,
                                                audio_volume as f32 / 100.0,
                                            );
                                            action = Some(act);
                                        }
                                        SubMenuStepResult::ToSubMenu(sub) => {
                                            play_menu_sound(
                                                &mut producer,
                                                MenuSound::Confirm,
                                                actual_sample_rate,
                                                audio_volume as f32 / 100.0,
                                            );
                                            pending_submenu = Some(sub);
                                        }
                                        SubMenuStepResult::ToHome | SubMenuStepResult::Stay => {
                                            play_menu_sound(
                                                &mut producer,
                                                MenuSound::Error,
                                                actual_sample_rate,
                                                audio_volume as f32 / 100.0,
                                            );
                                        }
                                    }
                                    menu.vault_rom_count = count_user_library_roms(&config);
                                }
                            }
                            if input.favorite {
                                if let Some(entry) = browser.entries.get(browser.selected) {
                                    if !entry.is_dir {
                                        let path_str =
                                            entry.full_path.to_string_lossy().to_string();
                                        let added = toggle_favorite(&mut config, &path_str);
                                        persist_config_target(
                                            &config,
                                            explicit_config_path_buf.as_deref(),
                                            save_default_config,
                                        );
                                        refresh_valid_lists(
                                            &config,
                                            &mut favorites_valid,
                                            &mut recents_valid,
                                        );
                                        if added {
                                            play_menu_sound(
                                                &mut producer,
                                                MenuSound::Confirm,
                                                actual_sample_rate,
                                                audio_volume as f32 / 100.0,
                                            );
                                        } else {
                                            play_menu_sound(
                                                &mut producer,
                                                MenuSound::Back,
                                                actual_sample_rate,
                                                audio_volume as f32 / 100.0,
                                            );
                                        }
                                    }
                                }
                            }
                            if input.link_rom {
                                let linked_ok = link_selected_file_browser_entry(
                                    browser,
                                    &mut config,
                                    explicit_config_path_buf.as_deref(),
                                    save_default_config,
                                    &mut favorites_valid,
                                    &mut recents_valid,
                                    &romdb,
                                );
                                play_menu_sound(
                                    &mut producer,
                                    if linked_ok {
                                        MenuSound::Confirm
                                    } else {
                                        MenuSound::Error
                                    },
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                            }
                        }
                        if input.back {
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Back,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            menu.submenu = None;
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                            menu.transition_timer = 6;
                            menu.transition_out = false;
                        } else if input.backspace {
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Back,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            let parent = browser.current_dir.parent().map(|p| p.to_path_buf());
                            if let Some(parent) = parent {
                                if !parent.as_os_str().is_empty() {
                                    browser.navigate_to(&parent);
                                    menu.cursor_timer = 0;
                                    menu.cursor_visible = true;
                                } else {
                                    menu.submenu = None;
                                    menu.cursor_timer = 0;
                                    menu.cursor_visible = true;
                                    menu.transition_timer = 6;
                                    menu.transition_out = false;
                                }
                            } else {
                                menu.submenu = None;
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                menu.transition_timer = 6;
                                menu.transition_out = false;
                            }
                        }
                        if let Some(sub) = pending_submenu {
                            menu.submenu = Some(sub);
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                            menu.transition_timer = 6;
                            menu.transition_out = false;
                        }
                    }
                    Some(SubMenu::InputSettings(ref mut state)) => {
                        // Handle conflict timer
                        if state.conflict_timer > 0 {
                            state.conflict_timer -= 1;
                            if state.conflict_timer == 0 {
                                state.conflict_message = None;
                            }
                        }

                        if state.waiting_for_input {
                            if let Some(snd) = step_input_rebind_capture(
                                state,
                                &window,
                                &mut gilrs,
                                &mut config,
                                explicit_config_path_buf.as_deref(),
                                save_default_config,
                                input.back,
                            ) {
                                play_menu_sound(
                                    &mut producer,
                                    snd,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                            }
                        } else {
                            let mut nav_input = input.clone();
                            if window.is_key_pressed(Key::Tab, KeyRepeat::No) {
                                nav_input.select = true;
                            }
                            let prev_selected = state.selected;
                            let prev_tab = state.tab;
                            let (outcome, sound) = step_input_settings_nav(
                                state,
                                &nav_input,
                                &mut config,
                                explicit_config_path_buf.as_deref(),
                                save_default_config,
                            );
                            if state.selected != prev_selected || state.tab != prev_tab {
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                            }
                            if let Some(ev) = sound {
                                match ev {
                                    PauseSoundEvent::Cursor => {
                                        if sound_cooldown == 0 {
                                            play_menu_sound(
                                                &mut producer,
                                                MenuSound::Cursor,
                                                actual_sample_rate,
                                                audio_volume as f32 / 100.0,
                                            );
                                            sound_cooldown = 3;
                                        }
                                    }
                                    PauseSoundEvent::Confirm => play_menu_sound(
                                        &mut producer,
                                        MenuSound::Confirm,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    ),
                                    PauseSoundEvent::Back => play_menu_sound(
                                        &mut producer,
                                        MenuSound::Back,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    ),
                                    PauseSoundEvent::Error => play_menu_sound(
                                        &mut producer,
                                        MenuSound::Error,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    ),
                                }
                            }
                            match outcome {
                                InputSettingsStepOutcome::Stay => {}
                                InputSettingsStepOutcome::StartRebind => {
                                    state.waiting_for_input = true;
                                }
                                InputSettingsStepOutcome::ExitToSettings => {
                                    menu.submenu = Some(SubMenu::Settings {
                                        selected: SETTINGS_IDX_INPUT,
                                        value_flash: 0,
                                    });
                                    menu.cursor_timer = 0;
                                    menu.cursor_visible = true;
                                    menu.transition_timer = 6;
                                    menu.transition_out = false;
                                }
                            }
                        }
                    }
                    Some(SubMenu::RomLibrary(ref mut state)) => {
                        let prev_selected = state.selected;
                        let step = step_rom_library_input(
                            state,
                            &input,
                            &mut config,
                            explicit_config_path_buf.as_deref(),
                            save_default_config,
                            &romdb,
                            Some(&mut discovery_worker),
                        );
                        if state.selected != prev_selected {
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                            if sound_cooldown == 0 {
                                play_menu_sound(
                                    &mut producer,
                                    MenuSound::Cursor,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                                sound_cooldown = 3;
                            }
                        }
                        match step {
                            SubMenuStepResult::Stay => {
                                if (input.confirm || (input.delete && prev_selected == 2))
                                    && sound_cooldown == 0
                                {
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Confirm,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                }
                            }
                            SubMenuStepResult::ToSubMenu(next_submenu) => {
                                play_menu_sound(
                                    &mut producer,
                                    if input.back
                                        || matches!(next_submenu, SubMenu::Settings { .. })
                                    {
                                        MenuSound::Back
                                    } else {
                                        MenuSound::Confirm
                                    },
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                                menu.submenu = Some(next_submenu);
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                menu.transition_timer = 6;
                                menu.transition_out = false;
                            }
                            SubMenuStepResult::ToHome => {
                                play_menu_sound(
                                    &mut producer,
                                    MenuSound::Back,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                                menu.submenu = None;
                                menu.transition_timer = 6;
                            }
                            SubMenuStepResult::Action(act) => action = Some(act),
                        }
                    }
                    Some(SubMenu::RomImport {
                        ref mut browser,
                        mode,
                    }) => {
                        if browser.error_timer > 0 {
                            browser.error_timer -= 1;
                            if browser.error_timer == 0 {
                                browser.error_message = None;
                            }
                        }

                        let count = browser.entries.len();
                        let mut selection_moved = false;
                        if count > 0 {
                            if input.up && browser.selected > 0 {
                                browser.selected -= 1;
                                selection_moved = true;
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                if browser.selected < browser.scroll_offset {
                                    browser.scroll_offset = browser.selected;
                                }
                            }
                            if input.down && browser.selected < count - 1 {
                                browser.selected += 1;
                                selection_moved = true;
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                if browser.selected >= browser.scroll_offset + 14 {
                                    browser.scroll_offset = browser.selected.saturating_sub(13);
                                }
                            }
                            if input.confirm {
                                let entry = &browser.entries[browser.selected];
                                if entry.is_dir {
                                    let entry_path = entry.full_path.clone();
                                    browser.navigate_to(&entry_path);
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Confirm,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                    menu.cursor_timer = 0;
                                    menu.cursor_visible = true;
                                }
                            }
                        }
                        if selection_moved && sound_cooldown == 0 {
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Cursor,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            sound_cooldown = 3;
                        }

                        let mut import_source = None;
                        let mut cancel_import = false;
                        if input.select {
                            import_source = Some(browser.current_dir.clone());
                        } else if input.back {
                            cancel_import = true;
                        } else if input.backspace {
                            if let Some(parent) =
                                browser.current_dir.parent().map(Path::to_path_buf)
                            {
                                if !parent.as_os_str().is_empty() {
                                    browser.navigate_to(&parent);
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Back,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                    menu.cursor_timer = 0;
                                    menu.cursor_visible = true;
                                }
                            }
                        }

                        if let Some(source_dir) = import_source {
                            match import_rom_folder_and_configure_library(
                                &mut config,
                                &source_dir,
                                mode,
                            ) {
                                Ok(summary) => {
                                    persist_config_target(
                                        &config,
                                        explicit_config_path_buf.as_deref(),
                                        save_default_config,
                                    );
                                    let verb = match mode {
                                        RomImportMode::Copy => "COPIED",
                                        RomImportMode::Symlink => "LINKED",
                                    };
                                    let skipped =
                                        summary.skipped_existing + summary.skipped_entries;
                                    let message = format!(
                                        "{} {} ROMS, {} SKIPPED",
                                        verb, summary.imported, skipped
                                    );
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Confirm,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                    let return_sel = match mode {
                                        RomImportMode::Symlink => 3,
                                        RomImportMode::Copy => 4,
                                    };
                                    menu.submenu = Some(SubMenu::RomLibrary(
                                        RomLibraryState::with_status(return_sel, message),
                                    ));
                                    menu.transition_timer = 6;
                                    menu.transition_out = false;
                                }
                                Err(error) => {
                                    eprintln!(
                                        "ROM import failed for {}: {}",
                                        source_dir.display(),
                                        error
                                    );
                                    browser.error_message = Some("IMPORT FAILED".to_string());
                                    browser.error_timer = 300;
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Error,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                }
                            }
                        } else if cancel_import {
                            play_menu_sound(
                                &mut producer,
                                MenuSound::Back,
                                actual_sample_rate,
                                audio_volume as f32 / 100.0,
                            );
                            menu.submenu =
                                Some(SubMenu::RomLibrary(RomLibraryState::new(match mode {
                                    RomImportMode::Symlink => 3,
                                    RomImportMode::Copy => 4,
                                })));
                            menu.transition_timer = 6;
                            menu.transition_out = false;
                        }
                    }
                    Some(SubMenu::FolderSetup {
                        ref mut browser,
                        return_to,
                    }) => {
                        if browser.error_timer > 0 {
                            browser.error_timer -= 1;
                            if browser.error_timer == 0 {
                                browser.error_message = None;
                            }
                        }
                        let prev_selected = browser.selected;
                        let prev_dir = browser.current_dir.clone();
                        let (step, sound) = step_folder_setup_input(
                            browser,
                            return_to,
                            &input,
                            &mut config,
                            explicit_config_path_buf.as_deref(),
                            save_default_config,
                            &romdb,
                            Some(&mut discovery_worker),
                        );
                        if browser.selected != prev_selected || browser.current_dir != prev_dir {
                            menu.cursor_timer = 0;
                            menu.cursor_visible = true;
                        }
                        if let Some(ev) = sound {
                            match ev {
                                PauseSoundEvent::Cursor => {
                                    if sound_cooldown == 0 {
                                        play_menu_sound(
                                            &mut producer,
                                            MenuSound::Cursor,
                                            actual_sample_rate,
                                            audio_volume as f32 / 100.0,
                                        );
                                        sound_cooldown = 3;
                                    }
                                }
                                PauseSoundEvent::Confirm => play_menu_sound(
                                    &mut producer,
                                    MenuSound::Confirm,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                ),
                                PauseSoundEvent::Back => play_menu_sound(
                                    &mut producer,
                                    MenuSound::Back,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                ),
                                PauseSoundEvent::Error => play_menu_sound(
                                    &mut producer,
                                    MenuSound::Error,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                ),
                            }
                        }
                        match step {
                            SubMenuStepResult::ToHome => {
                                menu.submenu = None;
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                menu.transition_timer = 6;
                                menu.transition_out = false;
                            }
                            SubMenuStepResult::ToSubMenu(sub) => {
                                menu.submenu = Some(sub);
                                menu.cursor_timer = 0;
                                menu.cursor_visible = true;
                                menu.transition_timer = 6;
                                menu.transition_out = false;
                            }
                            SubMenuStepResult::Action(act) => action = Some(act),
                            SubMenuStepResult::Stay => {}
                        }
                    }
                }

                // Process actions
                if action.is_none() {
                    if let Some(pending) = pending_menu_load.take() {
                        action = Some(pending);
                    }
                }
                match action {
                    Some(MenuAction::LoadRom {
                        path: mut path_str,
                        resume_slot,
                    }) => {
                        let loaded_bytes = if is_builtin_test_game_path(&path_str) {
                            Ok(build_test_game_rom())
                        } else if is_builtin_3d_demo_path(&path_str) {
                            Ok(build_3d_demo_rom())
                        } else {
                            match read_rom_bytes(Path::new(&path_str)) {
                                Ok(bytes) => Ok(bytes),
                                Err(orig_err) => {
                                    let lib_dir = default_rom_library_dir();
                                    if let Some(healed) = try_heal_broken_rom_link(
                                        Path::new(&path_str),
                                        &config,
                                        &lib_dir,
                                        &romdb,
                                    ) {
                                        path_str = healed.to_string_lossy().to_string();
                                        read_rom_bytes(Path::new(&path_str))
                                    } else {
                                        Err(orig_err)
                                    }
                                }
                            }
                        };
                        match loaded_bytes {
                            Ok(rom_data) => {
                                // Show loading indicator
                                draw_text_centered_8x8(
                                    &mut menu_framebuffer,
                                    "LOADING...",
                                    15,
                                    0xF8D878,
                                );
                                let pdt = if barrel_distortion {
                                    &packed_distortion_table
                                } else {
                                    &flat_packed_distortion_table
                                };
                                execute_crt_display_pipeline(
                                    &menu_framebuffer,
                                    &mut padded_crt_input,
                                    &mut analog_padded_512,
                                    &mut crt_buffer,
                                    &mut ca_temp,
                                    &mut crt_glow_scratch,
                                    &vignette_table,
                                    pdt,
                                    &config.crt_config,
                                    &mask_tile,
                                    &ca_table,
                                    glass_intensity,
                                    crt_enabled,
                                    true,
                                    false,
                                    signal_frame_phase,
                                    None,
                                );
                                let loading_glass = glass_intensity.min(MENU_GLASS_INTENSITY_CAP);
                                composite_screen_with_glass(
                                    &mut composite_buffer,
                                    &tv_frame_bg,
                                    &crt_buffer,
                                    &composite_table,
                                    WINDOW_WIDTH,
                                    loading_glass,
                                    crt_enabled && loading_glass > 0,
                                );
                                apply_bezel_ambient_glow(
                                    &mut composite_buffer,
                                    &tv_frame_bg,
                                    &crt_buffer,
                                    &bezel_glow_table,
                                    &mut bezel_glow_state,
                                    if crt_enabled {
                                        config.crt_config.glow_intensity
                                    } else {
                                        0
                                    },
                                );
                                let _ = present_window_buffer(&mut window, &composite_buffer);

                                match Cartridge::new_with_romdb(&rom_data, Some(&romdb)) {
                                    Ok(cart) => {
                                        let rom_title = cart.rom_title.clone();
                                        let mut bus = Bus::new(cart);
                                        bus.set_apu_sample_rate(actual_sample_rate);
                                        if config.region == "pal" {
                                            bus.ppu.set_region(Region::Pal);
                                        }
                                        let mut cpu = Cpu::new();
                                        cpu.reset(&mut bus);
                                        add_recent_game(&mut config, &path_str);
                                        persist_config_target(
                                            &config,
                                            explicit_config_path_buf.as_deref(),
                                            save_default_config,
                                        );
                                        refresh_valid_lists(
                                            &config,
                                            &mut favorites_valid,
                                            &mut recents_valid,
                                        );
                                        auto_load_sram(&mut bus, &config);
                                        if let Some(slot) = resume_slot {
                                            if let Some(slot_path) = save_state_slot_path(
                                                &save_state_dir(),
                                                &path_str,
                                                slot,
                                            ) {
                                                match fs::read(&slot_path) {
                                                    Ok(data) => {
                                                        if load_state_from_bytes(
                                                            &mut bus, &mut cpu, &data,
                                                        ) {
                                                            println!(
                                                                "Resumed slot {} from {}",
                                                                slot,
                                                                slot_path.display()
                                                            );
                                                        } else {
                                                            eprintln!(
                                                                "Failed to restore save slot {}: {}",
                                                                slot,
                                                                slot_path.display()
                                                            );
                                                        }
                                                    }
                                                    Err(e) => {
                                                        eprintln!(
                                                            "Failed to read save slot {}: {}",
                                                            slot_path.display(),
                                                            e
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                        rewind_buffer.clear();
                                        game_bus = Some(bus);
                                        game_cpu = Some(cpu);
                                        next_state = Some(EmulatorState::Game);
                                        println!("Loaded: {}", path_str);
                                        let game_name = rom_title.unwrap_or_else(|| {
                                            if is_builtin_test_game_path(&path_str) {
                                                TEST_GAME_TITLE.to_string()
                                            } else if is_builtin_3d_demo_path(&path_str) {
                                                THREE_D_DEMO_TITLE.to_string()
                                            } else {
                                                Path::new(&path_str)
                                                    .file_stem()
                                                    .map(|s| s.to_string_lossy().to_string())
                                                    .unwrap_or_else(|| "Unknown".to_string())
                                            }
                                        });
                                        window_title = format!("OxideNES — {}", game_name);
                                        window.set_title(&window_title);
                                        // Initialize achievements & recording for this ROM
                                        let rom_md5 = md5_hex(&rom_data);
                                        achievement_engine =
                                            AchievementEngine::load_for_rom(&rom_md5);
                                        let rom_sha = sha256(&rom_data);
                                        rom_sha256 = rom_sha;
                                        recorder = InputRecording::new(rom_sha);
                                        current_rom_name = game_name;
                                        current_rom_path = path_str.clone();
                                        game_ui.reset_for_eject();
                                        (game_ui.prev_pad_l_held, game_ui.prev_pad_r_held) =
                                            poll_connected_gamepad_lr(
                                                &mut gilrs,
                                                &config.input_bindings.controller_p1,
                                                true,
                                            );
                                        game_ui.sync_slots_for_loaded_rom(
                                            &saves_dir,
                                            &current_rom_path,
                                            &config,
                                            resume_slot,
                                        );
                                        // Load persisted Game Genie cheats for this ROM
                                        if let Some(ref mut bus) = game_bus {
                                            bus.cheats = load_cheats(&current_rom_name);
                                            bus.update_cheats_cache();
                                        }
                                        osd_type = OsdType::ChannelBoot;
                                        osd_value = 0;
                                        osd_timer = 110;
                                    }
                                    Err(e) => {
                                        let msg = e.to_string();
                                        if let Some(SubMenu::FileBrowser(ref mut browser)) =
                                            menu.submenu
                                        {
                                            browser.error_message = Some(msg.clone());
                                            browser.error_timer = 180;
                                        }
                                        eprintln!("ROM Error: {}", msg);
                                    }
                                }
                            }
                            Err(e) => {
                                play_menu_sound(
                                    &mut producer,
                                    MenuSound::Error,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                                let msg = format!("READ ERROR: {}", e);
                                if let Some(SubMenu::FileBrowser(ref mut browser)) = menu.submenu {
                                    browser.error_message = Some(msg.clone());
                                    browser.error_timer = 180;
                                }
                                eprintln!("{}", msg);
                            }
                        }
                    }
                    None => {}
                }

                // Apply state transition immediately (don't fall through to menu render)
                if let Some(new_state) = next_state.take() {
                    emulator_state = new_state;
                    continue;
                }

                let marquee_key = selected_marquee_key(menu, &config, &favorites_valid);
                if marquee_key == menu.marquee_key {
                    menu.marquee_frame = menu.marquee_frame.wrapping_add(1);
                } else {
                    menu.marquee_key = marquee_key;
                    menu.marquee_frame = 0;
                }

                // Render menu to 256x240 framebuffer (or CRT Standby smoked glass tube)
                if tv_standby.active {
                    render_standby_to_composite(
                        &mut tv_standby,
                        &mut crt_buffer,
                        &mut composite_buffer,
                        &tv_frame_bg,
                        &composite_table,
                        &bezel_glow_table,
                        &mut bezel_glow_state,
                        config.tv_cabinet_theme,
                        crt_enabled,
                        glass_intensity,
                        config.crt_config.glow_intensity,
                    );
                    standby_led_dirty = true;
                } else {
                    if standby_led_dirty {
                        restore_tv_panel_led(
                            &mut composite_buffer,
                            &tv_frame_bg,
                            config.tv_cabinet_theme,
                        );
                        standby_led_dirty = false;
                    }
                    let prompts = MenuPromptLabels::for_config(&config, prompt_mode);
                    let update_ver = if !update_dismissed {
                        updater.get_update().map(|info| info.version)
                    } else {
                        None
                    };
                    match menu.submenu {
                        None => {
                            render_home_screen(
                                &mut menu_framebuffer,
                                menu,
                                &config,
                                menu.cursor_visible,
                                &favorites_valid,
                                &recents_valid,
                                &prompts,
                                update_ver.as_deref(),
                            );
                        }
                        Some(SubMenu::Settings {
                            selected,
                            ref mut value_flash,
                        }) => {
                            render_settings(
                                &mut menu_framebuffer,
                                &config,
                                selected,
                                menu.cursor_visible,
                                audio_volume,
                                glass_intensity,
                                *value_flash,
                                false,
                                &prompts,
                            );
                            if *value_flash > 0 {
                                *value_flash -= 1;
                            }
                        }
                        Some(SubMenu::RomShelf(ref shelf)) => {
                            render_rom_shelf(
                                &mut menu_framebuffer,
                                shelf,
                                menu.cursor_visible,
                                menu.marquee_frame,
                                discovery_worker.is_scanning(),
                                &prompts,
                            );
                        }
                        Some(SubMenu::CartridgeInspector(ref state)) => {
                            render_cartridge_inspector(
                                &mut menu_framebuffer,
                                state,
                                menu.cursor_visible,
                                menu.marquee_frame,
                                &prompts,
                            );
                        }
                        Some(SubMenu::FileBrowser(ref browser)) => {
                            render_file_browser(
                                &mut menu_framebuffer,
                                browser,
                                menu.cursor_visible,
                                &config,
                                menu.marquee_frame,
                                &prompts,
                            );
                        }
                        Some(SubMenu::InputSettings(ref state)) => {
                            render_input_settings(
                                &mut menu_framebuffer,
                                state,
                                menu.cursor_visible,
                                false,
                                &prompts,
                            );
                        }
                        Some(SubMenu::CrtSettings {
                            selected,
                            ref mut value_flash,
                            ..
                        }) => {
                            render_crt_settings(
                                &mut menu_framebuffer,
                                &config,
                                selected,
                                menu.cursor_visible,
                                *value_flash,
                                &prompts,
                            );
                            if *value_flash > 0 {
                                *value_flash -= 1;
                            }
                        }
                        Some(SubMenu::RomLibrary(ref state)) => {
                            render_rom_library(
                                &mut menu_framebuffer,
                                &config,
                                state,
                                menu.cursor_visible,
                                discovery_worker.is_scanning(),
                                &prompts,
                            );
                        }
                        Some(SubMenu::RomImport { ref browser, mode }) => {
                            render_rom_import(
                                &mut menu_framebuffer,
                                browser,
                                mode,
                                menu.cursor_visible,
                                menu.marquee_frame,
                                &prompts,
                            );
                        }
                        Some(SubMenu::FolderSetup { ref browser, .. }) => {
                            render_folder_setup(
                                &mut menu_framebuffer,
                                browser,
                                menu.cursor_visible,
                                menu.marquee_frame,
                                &prompts,
                            );
                        }
                    }

                    // Apply screen transition fade
                    if menu.transition_timer > 0 {
                        apply_menu_fade(&mut menu_framebuffer, 256, 240, menu.transition_timer);
                        menu.transition_timer -= 1;
                    }

                    // Keep menu text crisp while retaining the cabinet's CRT character.
                    let pdt = if barrel_distortion {
                        &packed_distortion_table
                    } else {
                        &flat_packed_distortion_table
                    };
                    execute_crt_display_pipeline(
                        &menu_framebuffer,
                        &mut padded_crt_input,
                        &mut analog_padded_512,
                        &mut crt_buffer,
                        &mut ca_temp,
                        &mut crt_glow_scratch,
                        &vignette_table,
                        pdt,
                        &config.crt_config,
                        &mask_tile,
                        &ca_table,
                        glass_intensity,
                        crt_enabled,
                        true,
                        false,
                        signal_frame_phase,
                        None,
                    );
                    tv_standby.apply_warmup_ramp(&mut crt_buffer);
                    let menu_glass_intensity = glass_intensity.min(MENU_GLASS_INTENSITY_CAP);
                    composite_screen_with_glass(
                        &mut composite_buffer,
                        &tv_frame_bg,
                        &crt_buffer,
                        &composite_table,
                        WINDOW_WIDTH,
                        menu_glass_intensity,
                        crt_enabled && menu_glass_intensity > 0,
                    );
                    apply_bezel_ambient_glow(
                        &mut composite_buffer,
                        &tv_frame_bg,
                        &crt_buffer,
                        &bezel_glow_table,
                        &mut bezel_glow_state,
                        if crt_enabled {
                            config.crt_config.glow_intensity
                        } else {
                            0
                        },
                    );
                    tv_standby.tick();
                    if overlay_timer > 0 {
                        overlay_timer -= 1;
                        if let Some(ref msg) = overlay_message {
                            draw_overlay_message_toast(&mut composite_buffer, msg);
                        }
                        if overlay_timer == 0 {
                            overlay_message = None;
                        }
                    }
                    if osd_timer > 0 {
                        render_90s_tv_osd(
                            &mut composite_buffer,
                            osd_type,
                            osd_value,
                            &mut osd_timer,
                        );
                    }
                }

                apply_tv_panel_button_visual_state(
                    &mut composite_buffer,
                    &tv_frame_bg,
                    config.tv_cabinet_theme,
                    hovered_panel_btn,
                    pressed_panel_btn,
                );
                present_window_buffer(&mut window, &composite_buffer)
                    .expect("Failed to update window");
            }

            EmulatorState::Game => {
                if tv_standby.active {
                    let _ = window.get_keys_pressed(KeyRepeat::No);
                    render_standby_to_composite(
                        &mut tv_standby,
                        &mut crt_buffer,
                        &mut composite_buffer,
                        &tv_frame_bg,
                        &composite_table,
                        &bezel_glow_table,
                        &mut bezel_glow_state,
                        config.tv_cabinet_theme,
                        crt_enabled,
                        glass_intensity,
                        config.crt_config.glow_intensity,
                    );
                    standby_led_dirty = true;
                    apply_tv_panel_button_visual_state(
                        &mut composite_buffer,
                        &tv_frame_bg,
                        config.tv_cabinet_theme,
                        hovered_panel_btn,
                        pressed_panel_btn,
                    );
                    present_window_buffer(&mut window, &composite_buffer)
                        .expect("Failed to update window");
                } else {
                    if standby_led_dirty {
                        restore_tv_panel_led(
                            &mut composite_buffer,
                            &tv_frame_bg,
                            config.tv_cabinet_theme,
                        );
                        standby_led_dirty = false;
                    }
                    let mut exit_game_for_menu: Option<MenuState> = None;
                    let saves_dir = save_state_dir();

                    if game_ui.paused && discovery_worker.poll_completed().is_some() {
                        refresh_valid_lists(&config, &mut favorites_valid, &mut recents_valid);
                    }

                    if let Some(queued_path) = queued_paths.into_iter().next() {
                        let mut m = MenuState::new();
                        match resolve_picked_or_dropped_path(
                            queued_path,
                            &mut config,
                            explicit_config_path_buf.as_deref(),
                            save_default_config,
                            &romdb,
                            &saves_dir,
                            Some(&mut discovery_worker),
                        ) {
                            SubMenuStepResult::Action(act) => {
                                pending_menu_load = Some(act);
                            }
                            SubMenuStepResult::ToSubMenu(sub) => {
                                m.submenu = Some(sub);
                            }
                            SubMenuStepResult::ToHome | SubMenuStepResult::Stay => {}
                        }
                        exit_game_for_menu = Some(m);
                    }

                    if exit_game_for_menu.is_none() {
                        for act in &frame_actions {
                            match act {
                                DesktopMenuAction::OpenRomFile => {
                                    if let Some(picked) = pick_rom_file(
                                        config.rom_directory.as_deref().map(Path::new),
                                    ) {
                                        let mut m = MenuState::new();
                                        match resolve_picked_or_dropped_path(
                                            picked,
                                            &mut config,
                                            explicit_config_path_buf.as_deref(),
                                            save_default_config,
                                            &romdb,
                                            &saves_dir,
                                            Some(&mut discovery_worker),
                                        ) {
                                            SubMenuStepResult::Action(load_act) => {
                                                pending_menu_load = Some(load_act);
                                            }
                                            SubMenuStepResult::ToSubMenu(sub) => {
                                                m.submenu = Some(sub);
                                            }
                                            SubMenuStepResult::ToHome | SubMenuStepResult::Stay => {
                                            }
                                        }
                                        m.is_scanning = discovery_worker.is_scanning();
                                        exit_game_for_menu = Some(m);
                                        break;
                                    } else {
                                        frame_start = std::time::Instant::now();
                                        prime_audio_cushion(&mut producer, target_audio_fill);
                                    }
                                }
                                DesktopMenuAction::OpenRomFolder => {
                                    if let Some(folder) = pick_rom_folder(
                                        config.rom_directory.as_deref().map(Path::new),
                                    ) {
                                        config.rom_directory =
                                            Some(folder.to_string_lossy().to_string());
                                        let lib_dir = default_rom_library_dir();
                                        let is_vault = is_path_inside_library(&folder, &lib_dir)
                                            || fs::canonicalize(&folder).ok()
                                                == fs::canonicalize(&lib_dir).ok();
                                        if !is_vault {
                                            add_watch_directory_and_persist(
                                                &mut config,
                                                &folder,
                                                explicit_config_path_buf.as_deref(),
                                                save_default_config,
                                            );
                                            discovery_worker.trigger_scan(&config);
                                        }
                                        persist_config_target(
                                            &config,
                                            explicit_config_path_buf.as_deref(),
                                            save_default_config,
                                        );
                                        let mut m = MenuState::new();
                                        m.is_scanning = discovery_worker.is_scanning();
                                        let mut shelf =
                                            RomShelfState::open(&config, &romdb, &saves_dir);
                                        if m.is_scanning {
                                            shelf.set_status("SCANNING FOLDER...".to_string());
                                        }
                                        m.submenu = Some(SubMenu::RomShelf(shelf));
                                        exit_game_for_menu = Some(m);
                                        break;
                                    } else {
                                        frame_start = std::time::Instant::now();
                                        prime_audio_cushion(&mut producer, target_audio_fill);
                                    }
                                }
                                DesktopMenuAction::PlayOxideRunner => {
                                    let mut m = MenuState::new();
                                    if !discover_save_slots(&saves_dir, TEST_GAME_VIRTUAL_PATH)
                                        .is_empty()
                                    {
                                        if let Ok(inspector) = CartridgeInspectorState::open(
                                            TEST_GAME_VIRTUAL_PATH,
                                            None,
                                            &config,
                                            &romdb,
                                            &saves_dir,
                                        ) {
                                            m.submenu =
                                                Some(SubMenu::CartridgeInspector(inspector));
                                        } else {
                                            pending_menu_load = Some(MenuAction::LoadRom {
                                                path: TEST_GAME_VIRTUAL_PATH.to_string(),
                                                resume_slot: None,
                                            });
                                        }
                                    } else {
                                        pending_menu_load = Some(MenuAction::LoadRom {
                                            path: TEST_GAME_VIRTUAL_PATH.to_string(),
                                            resume_slot: None,
                                        });
                                    }
                                    exit_game_for_menu = Some(m);
                                    break;
                                }
                                DesktopMenuAction::PlayOxide3d => {
                                    let mut m = MenuState::new();
                                    if !discover_save_slots(&saves_dir, THREE_D_DEMO_VIRTUAL_PATH)
                                        .is_empty()
                                    {
                                        if let Ok(inspector) = CartridgeInspectorState::open(
                                            THREE_D_DEMO_VIRTUAL_PATH,
                                            None,
                                            &config,
                                            &romdb,
                                            &saves_dir,
                                        ) {
                                            m.submenu =
                                                Some(SubMenu::CartridgeInspector(inspector));
                                        } else {
                                            pending_menu_load = Some(MenuAction::LoadRom {
                                                path: THREE_D_DEMO_VIRTUAL_PATH.to_string(),
                                                resume_slot: None,
                                            });
                                        }
                                    } else {
                                        pending_menu_load = Some(MenuAction::LoadRom {
                                            path: THREE_D_DEMO_VIRTUAL_PATH.to_string(),
                                            resume_slot: None,
                                        });
                                    }
                                    exit_game_for_menu = Some(m);
                                    break;
                                }
                                DesktopMenuAction::OpenRomShelf => {
                                    let mut m = MenuState::new();
                                    m.submenu = Some(SubMenu::RomShelf(RomShelfState::open(
                                        &config, &romdb, &saves_dir,
                                    )));
                                    exit_game_for_menu = Some(m);
                                    break;
                                }
                                DesktopMenuAction::ScanRomLibrary => {
                                    if discovery_worker.trigger_manual_scan(&config) {
                                        overlay_message =
                                            Some("SCANNING .NES & .ZIP...".to_string());
                                    } else {
                                        overlay_message = Some("SCAN IN PROGRESS".to_string());
                                    }
                                    overlay_timer = 120;
                                }
                                DesktopMenuAction::RevealRomLibrary => {
                                    let lib_dir = default_rom_library_dir();
                                    let _ = fs::create_dir_all(&lib_dir);
                                    let _ = reveal_local_folder(&lib_dir);
                                    overlay_message = Some("OPENED ROM VAULT".to_string());
                                    overlay_timer = 90;
                                }
                                DesktopMenuAction::CloseRomToMetaOs => {
                                    exit_game_for_menu = Some(MenuState::new());
                                    break;
                                }
                                DesktopMenuAction::OpenSettings => {
                                    let mut m = MenuState::new();
                                    m.submenu = Some(SubMenu::Settings {
                                        selected: 0,
                                        value_flash: 0,
                                    });
                                    exit_game_for_menu = Some(m);
                                    break;
                                }
                                DesktopMenuAction::TogglePause
                                | DesktopMenuAction::ResetCartridge
                                | DesktopMenuAction::QuickSaveState
                                | DesktopMenuAction::QuickLoadLastState
                                | DesktopMenuAction::SaveScreenshot
                                | DesktopMenuAction::ToggleFullscreen
                                | DesktopMenuAction::QuitApp
                                | DesktopMenuAction::ToggleHelp
                                | DesktopMenuAction::ToggleTvPower => {}
                            }
                        }
                    }

                    if let Some(mut menu_state) = exit_game_for_menu {
                        if config_save_debounce > 0 {
                            persist_config_target(
                                &config,
                                explicit_config_path_buf.as_deref(),
                                save_default_config,
                            );
                            config_save_debounce = 0;
                        }
                        let _ = eject_game_to_metaos(
                            &mut game_bus,
                            &mut game_cpu,
                            &config,
                            &mut favorites_valid,
                            &mut recents_valid,
                            &mut netplay,
                            &mut script_engine,
                            &mut game_ui,
                            &mut repeat_tracker,
                            &mut achievement_engine,
                            &mut recorder,
                            &mut rom_sha256,
                            &mut current_rom_name,
                            &mut current_rom_path,
                            true,
                        );
                        menu_state.refresh_vault_count(&config);
                        emulator_state = EmulatorState::Menu(menu_state);
                        window_title = version_banner();
                        window.set_title(&window_title);
                        continue;
                    }

                    if let (Some(ref mut bus), Some(ref mut cpu)) = (&mut game_bus, &mut game_cpu) {
                        let saves_dir = save_state_dir();
                        let mut toggled_help_via_menu = false;

                        for act in &frame_actions {
                            match act {
                                DesktopMenuAction::TogglePause => {
                                    if game_ui.paused {
                                        game_ui.paused = false;
                                        game_ui.submenu = PauseSubMenu::None;
                                        game_ui.confirm_reset = false;
                                        overlay_message = Some("RESUMED".to_string());
                                    } else {
                                        game_ui.open_pause(&config, &saves_dir, &current_rom_path);
                                        overlay_message = Some("PAUSED".to_string());
                                    }
                                    overlay_timer = 45;
                                }
                                DesktopMenuAction::ResetCartridge => {
                                    rewind_buffer.push_immediate(bus, cpu);
                                    cpu.reset(bus);
                                    game_ui.paused = false;
                                    game_ui.submenu = PauseSubMenu::None;
                                    game_ui.confirm_reset = false;
                                    overlay_message = Some("GAME RESET (BKSP:UNDO)".to_string());
                                    overlay_timer = 90;
                                }
                                DesktopMenuAction::QuickSaveState => {
                                    match execute_quick_save(
                                        &mut game_ui,
                                        bus,
                                        cpu,
                                        &saves_dir,
                                        &current_rom_path,
                                        &config,
                                    ) {
                                        Ok(slot) => {
                                            game_ui.paused = false;
                                            game_ui.submenu = PauseSubMenu::None;
                                            game_ui.confirm_reset = false;
                                            overlay_message = Some(format!("STATE {slot} SAVED"));
                                            play_menu_sound(
                                                &mut producer,
                                                MenuSound::Confirm,
                                                actual_sample_rate,
                                                audio_volume as f32 / 100.0,
                                            );
                                        }
                                        Err(()) => {
                                            overlay_message = Some("SAVE FAILED".to_string());
                                            play_menu_sound(
                                                &mut producer,
                                                MenuSound::Error,
                                                actual_sample_rate,
                                                audio_volume as f32 / 100.0,
                                            );
                                        }
                                    }
                                    overlay_timer = 90;
                                }
                                DesktopMenuAction::QuickLoadLastState => {
                                    match execute_quick_load_preferred(
                                        &mut game_ui,
                                        bus,
                                        cpu,
                                        &saves_dir,
                                        &current_rom_path,
                                        &config,
                                    ) {
                                        Ok(slot) => {
                                            rewind_buffer.clear();
                                            game_ui.paused = false;
                                            game_ui.submenu = PauseSubMenu::None;
                                            game_ui.confirm_reset = false;
                                            overlay_message = Some(format!("STATE {slot} LOADED"));
                                            play_menu_sound(
                                                &mut producer,
                                                MenuSound::Confirm,
                                                actual_sample_rate,
                                                audio_volume as f32 / 100.0,
                                            );
                                        }
                                        Err(()) => {
                                            overlay_message = Some("NO SAVED STATE".to_string());
                                            play_menu_sound(
                                                &mut producer,
                                                MenuSound::Error,
                                                actual_sample_rate,
                                                audio_volume as f32 / 100.0,
                                            );
                                        }
                                    }
                                    overlay_timer = 90;
                                }
                                DesktopMenuAction::SaveScreenshot => {
                                    if save_screenshot(&bus.ppu.frame_data).is_some() {
                                        overlay_message = Some("SCREENSHOT SAVED".to_string());
                                    } else {
                                        overlay_message = Some("SCREENSHOT FAILED".to_string());
                                    }
                                    overlay_timer = 90;
                                }
                                DesktopMenuAction::ToggleHelp => {
                                    if game_ui.paused {
                                        if matches!(game_ui.submenu, PauseSubMenu::Controls) {
                                            game_ui.submenu = PauseSubMenu::None;
                                        } else {
                                            game_ui.submenu = PauseSubMenu::Controls;
                                        }
                                    } else {
                                        game_ui.show_help = !game_ui.show_help;
                                        toggled_help_via_menu = game_ui.show_help;
                                    }
                                }
                                _ => {}
                            }
                        }

                        // Handle pause menu input
                        if game_ui.paused {
                            let input_ctx = game_ui.input_context();
                            let pause_input_capturing = game_ui.is_rebinding_input();
                            let text_entry_active = game_ui.pause_vkb.open
                                || pause_input_capturing
                                || matches!(input_ctx, MenuInputContext::TextEntry);
                            let text_keys = if matches!(input_ctx, MenuInputContext::TextEntry) {
                                window.get_keys_pressed(KeyRepeat::Yes)
                            } else {
                                Vec::new()
                            };
                            let mut input = if pause_input_capturing {
                                MenuInput::default()
                            } else {
                                poll_menu_input(
                                    &window,
                                    &mut gilrs,
                                    &mut repeat_tracker,
                                    &config.input_bindings,
                                    input_ctx,
                                    &mut stick_state_menu,
                                    game_ui.pause_vkb.open,
                                )
                            };
                            let (pad_l_held, pad_r_held) = poll_connected_gamepad_lr(
                                &mut gilrs,
                                &config.input_bindings.controller_p1,
                                false,
                            );
                            let lr_action = resolve_in_game_lr_state_action(
                                pad_l_held,
                                pad_r_held,
                                game_ui.prev_pad_l_held,
                                game_ui.prev_pad_r_held,
                                window.is_key_pressed(Key::L, KeyRepeat::No),
                                window.is_key_pressed(Key::R, KeyRepeat::No),
                                mod_held,
                                shift_held,
                                alt_held,
                                text_entry_active,
                                &config.input_bindings,
                            );
                            game_ui.prev_pad_l_held = pad_l_held;
                            game_ui.prev_pad_r_held = pad_r_held;
                            game_ui.prev_pad_pause_combo = false;

                            if let Some(hotkey) = lr_action {
                                match hotkey {
                                    InGameStateHotkey::SaveState => {
                                        match execute_quick_save(
                                            &mut game_ui,
                                            bus,
                                            cpu,
                                            &saves_dir,
                                            &current_rom_path,
                                            &config,
                                        ) {
                                            Ok(slot) => {
                                                game_ui.paused = false;
                                                game_ui.submenu = PauseSubMenu::None;
                                                game_ui.confirm_reset = false;
                                                overlay_message =
                                                    Some(format!("STATE {slot} SAVED"));
                                                play_menu_sound(
                                                    &mut producer,
                                                    MenuSound::Confirm,
                                                    actual_sample_rate,
                                                    audio_volume as f32 / 100.0,
                                                );
                                            }
                                            Err(()) => {
                                                overlay_message = Some("SAVE FAILED".to_string());
                                                play_menu_sound(
                                                    &mut producer,
                                                    MenuSound::Error,
                                                    actual_sample_rate,
                                                    audio_volume as f32 / 100.0,
                                                );
                                            }
                                        }
                                        overlay_timer = 90;
                                    }
                                    InGameStateHotkey::LoadState => {
                                        match execute_quick_load_preferred(
                                            &mut game_ui,
                                            bus,
                                            cpu,
                                            &saves_dir,
                                            &current_rom_path,
                                            &config,
                                        ) {
                                            Ok(slot) => {
                                                rewind_buffer.clear();
                                                game_ui.paused = false;
                                                game_ui.submenu = PauseSubMenu::None;
                                                game_ui.confirm_reset = false;
                                                overlay_message =
                                                    Some(format!("STATE {slot} LOADED"));
                                                play_menu_sound(
                                                    &mut producer,
                                                    MenuSound::Confirm,
                                                    actual_sample_rate,
                                                    audio_volume as f32 / 100.0,
                                                );
                                            }
                                            Err(()) => {
                                                overlay_message =
                                                    Some("NO SAVED STATE".to_string());
                                                play_menu_sound(
                                                    &mut producer,
                                                    MenuSound::Error,
                                                    actual_sample_rate,
                                                    audio_volume as f32 / 100.0,
                                                );
                                            }
                                        }
                                        overlay_timer = 90;
                                    }
                                }
                            } else {
                                if !text_entry_active {
                                    input.page_up = false;
                                    input.page_down = false;
                                }
                                if !mod_held && !alt_held && !text_entry_active {
                                    if window.is_key_pressed(Key::Minus, KeyRepeat::Yes)
                                        && !is_key_bound_to_any_joypad(
                                            &config.input_bindings,
                                            Key::Minus,
                                        )
                                    {
                                        if shift_held {
                                            config.crt_config.brightness =
                                                (config.crt_config.brightness as i16 - 5)
                                                    .clamp(-50, 50)
                                                    as i8;
                                            osd_type = OsdType::Brightness;
                                            osd_value = config.crt_config.brightness as i32;
                                        } else {
                                            audio_volume = audio_volume.saturating_sub(5);
                                            if audio_volume > 0 {
                                                muted_restore_volume = audio_volume;
                                            }
                                            config.audio_volume = audio_volume;
                                            osd_type = OsdType::Volume {
                                                muted: audio_volume == 0,
                                            };
                                            osd_value = audio_volume as i32;
                                        }
                                        config_save_debounce = 30;
                                        osd_timer = 120;
                                    }
                                    if window.is_key_pressed(Key::Equal, KeyRepeat::Yes)
                                        && !is_key_bound_to_any_joypad(
                                            &config.input_bindings,
                                            Key::Equal,
                                        )
                                    {
                                        if shift_held {
                                            config.crt_config.brightness =
                                                (config.crt_config.brightness as i16 + 5)
                                                    .clamp(-50, 50)
                                                    as i8;
                                            osd_type = OsdType::Brightness;
                                            osd_value = config.crt_config.brightness as i32;
                                        } else {
                                            audio_volume = (audio_volume + 5).min(100);
                                            muted_restore_volume = audio_volume.max(1);
                                            config.audio_volume = audio_volume;
                                            osd_type = OsdType::Volume { muted: false };
                                            osd_value = audio_volume as i32;
                                        }
                                        config_save_debounce = 30;
                                        osd_timer = 120;
                                    }
                                }
                                let pre_pause_hover = (
                                    game_ui.pause_selected,
                                    game_ui.submenu.clone(),
                                    game_ui.pause_vkb.row,
                                    game_ui.pause_vkb.col,
                                );
                                let mouse_input = apply_pause_mouse_interaction(
                                    &mut game_ui,
                                    bus.cheats.len(),
                                    mouse_nes_pos,
                                    hover_moved,
                                    mouse_left_click,
                                    mouse_left_down,
                                    mouse_right_click,
                                );
                                let post_pause_hover = (
                                    game_ui.pause_selected,
                                    game_ui.submenu.clone(),
                                    game_ui.pause_vkb.row,
                                    game_ui.pause_vkb.col,
                                );
                                if !mouse_left_click
                                    && !mouse_right_click
                                    && post_pause_hover != pre_pause_hover
                                {
                                    game_ui.pause_cursor_timer = 0;
                                    game_ui.pause_cursor_visible = true;
                                    play_pause_sound_event(
                                        &mut producer,
                                        PauseSoundEvent::Cursor,
                                        &mut sound_cooldown,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                }
                                let mut skip_pause_step = false;
                                if let PauseSubMenu::Settings(PauseSettingsScreen::Input(
                                    ref mut state,
                                )) = game_ui.submenu
                                {
                                    if state.waiting_for_input {
                                        if let Some(snd) = step_input_rebind_capture(
                                            state,
                                            &window,
                                            &mut gilrs,
                                            &mut config,
                                            explicit_config_path_buf.as_deref(),
                                            save_default_config,
                                            mouse_input.back,
                                        ) {
                                            play_menu_sound(
                                                &mut producer,
                                                snd,
                                                actual_sample_rate,
                                                audio_volume as f32 / 100.0,
                                            );
                                        }
                                        skip_pause_step = true;
                                    } else if window.is_key_pressed(Key::Tab, KeyRepeat::No) {
                                        input.select = true;
                                    }
                                }
                                if !skip_pause_step {
                                    input.merge(&mouse_input);
                                    input.merge(&wheel_input);
                                    if let Some(ref panel_mi) = tv_panel_nav {
                                        input.merge(panel_mi);
                                    }

                                    let step_res = step_pause_ui_interaction(
                                        &mut game_ui,
                                        &input,
                                        &text_keys,
                                        bus,
                                        cpu,
                                        &mut config,
                                        &mut favorites_valid,
                                        &mut recents_valid,
                                        &mut netplay,
                                        &mut script_engine,
                                        cli_opts.script_path.as_deref(),
                                        &mut recorder,
                                        &mut netplay_port_input,
                                        &mut netplay_ip_input,
                                        &current_rom_name,
                                        &current_rom_path,
                                        &saves_dir,
                                        explicit_config_path_buf.as_deref(),
                                        save_default_config,
                                        Some(&mut rewind_buffer),
                                    );
                                    if step_res.clear_rewind {
                                        rewind_buffer.clear();
                                    }
                                    if let Some(c) = step_res.sync_crt_enabled {
                                        crt_enabled = c;
                                    }
                                    if let Some(b) = step_res.sync_barrel_distortion {
                                        barrel_distortion = b;
                                    }
                                    if let Some(g) = step_res.sync_glass_intensity {
                                        glass_intensity = g;
                                    }
                                    if let Some(pal) = step_res.sync_region_pal {
                                        bus.ppu.set_region(if pal {
                                            Region::Pal
                                        } else {
                                            Region::Ntsc
                                        });
                                    }
                                    if step_res.rebuild_crt_tables || step_res.reset_crt_defaults {
                                        let mut crt_tables = CrtTableRefs {
                                            vignette_table: &mut vignette_table,
                                            sv_table: &mut sv_table,
                                            distortion_table: &mut distortion_table,
                                            packed_distortion_table: &mut packed_distortion_table,
                                            packed_distortion_left8_table:
                                                &mut packed_distortion_left8_table,
                                            mask_table: &mut mask_table,
                                            mask_tile: &mut mask_tile,
                                            ca_table: &mut ca_table,
                                            ghost_alpha_table: &mut ghost_alpha_table,
                                        };
                                        rebuild_all_crt_tables(
                                            &config,
                                            glass_intensity,
                                            &mut crt_tables,
                                        );
                                    } else if let Some(sig) = step_res.sync_signal_mode {
                                        ca_table = build_ca_table_for_signal(
                                            SCREEN_W,
                                            SCREEN_H,
                                            glass_intensity,
                                            sig,
                                        );
                                    }
                                    if let Some(theme) = step_res.sync_tv_cabinet_theme {
                                        rebuild_tv_frame_bg(
                                            &mut tv_frame_bg,
                                            &mut composite_buffer,
                                            &mut bezel_glow_state,
                                            theme,
                                        );
                                    }
                                    if let Some(v) = step_res.sync_audio_volume {
                                        audio_volume = v;
                                        if v > 0 {
                                            muted_restore_volume = v;
                                        }
                                    }
                                    if let Some((kind, val)) = step_res.trigger_osd {
                                        osd_type = kind;
                                        osd_value = val;
                                        osd_timer = 120;
                                    }
                                    if let Some((msg, frames)) = step_res.overlay_message {
                                        overlay_message = Some(msg);
                                        overlay_timer = frames;
                                    }
                                    if let Some(ev) = step_res.sound {
                                        play_pause_sound_event(
                                            &mut producer,
                                            ev,
                                            &mut sound_cooldown,
                                            actual_sample_rate,
                                            audio_volume as f32 / 100.0,
                                        );
                                    }
                                    if !step_res.eject_to_metaos && !mod_held && !text_entry_active
                                    {
                                        if window.is_key_pressed(Key::F5, KeyRepeat::No) {
                                            match execute_quick_save(
                                                &mut game_ui,
                                                bus,
                                                cpu,
                                                &saves_dir,
                                                &current_rom_path,
                                                &config,
                                            ) {
                                                Ok(slot) => {
                                                    game_ui.paused = false;
                                                    game_ui.submenu = PauseSubMenu::None;
                                                    overlay_message =
                                                        Some(format!("STATE {slot} SAVED"));
                                                    play_menu_sound(
                                                        &mut producer,
                                                        MenuSound::Confirm,
                                                        actual_sample_rate,
                                                        audio_volume as f32 / 100.0,
                                                    );
                                                }
                                                Err(()) => {
                                                    overlay_message =
                                                        Some("SAVE FAILED".to_string());
                                                    play_menu_sound(
                                                        &mut producer,
                                                        MenuSound::Error,
                                                        actual_sample_rate,
                                                        audio_volume as f32 / 100.0,
                                                    );
                                                }
                                            }
                                            overlay_timer = 90;
                                        } else if window.is_key_pressed(Key::F9, KeyRepeat::No) {
                                            match execute_quick_load_preferred(
                                                &mut game_ui,
                                                bus,
                                                cpu,
                                                &saves_dir,
                                                &current_rom_path,
                                                &config,
                                            ) {
                                                Ok(slot) => {
                                                    rewind_buffer.clear();
                                                    game_ui.paused = false;
                                                    game_ui.submenu = PauseSubMenu::None;
                                                    overlay_message =
                                                        Some(format!("STATE {slot} LOADED"));
                                                    play_menu_sound(
                                                        &mut producer,
                                                        MenuSound::Confirm,
                                                        actual_sample_rate,
                                                        audio_volume as f32 / 100.0,
                                                    );
                                                }
                                                Err(()) => {
                                                    overlay_message =
                                                        Some("NO SAVED STATE".to_string());
                                                    play_menu_sound(
                                                        &mut producer,
                                                        MenuSound::Error,
                                                        actual_sample_rate,
                                                        audio_volume as f32 / 100.0,
                                                    );
                                                }
                                            }
                                            overlay_timer = 90;
                                        }
                                    }
                                    if step_res.eject_to_metaos {
                                        if config_save_debounce > 0 {
                                            persist_config_target(
                                                &config,
                                                explicit_config_path_buf.as_deref(),
                                                save_default_config,
                                            );
                                            config_save_debounce = 0;
                                        }
                                        let menu = eject_game_to_metaos(
                                            &mut game_bus,
                                            &mut game_cpu,
                                            &config,
                                            &mut favorites_valid,
                                            &mut recents_valid,
                                            &mut netplay,
                                            &mut script_engine,
                                            &mut game_ui,
                                            &mut repeat_tracker,
                                            &mut achievement_engine,
                                            &mut recorder,
                                            &mut rom_sha256,
                                            &mut current_rom_name,
                                            &mut current_rom_path,
                                            step_res.save_sram_on_eject,
                                        );
                                        emulator_state = EmulatorState::Menu(menu);
                                        window_title = version_banner();
                                        window.set_title(&window_title);
                                        continue;
                                    }
                                }
                            }
                        } else {
                            let mut help_dismissed_this_frame = false;
                            if game_ui.show_help && !toggled_help_via_menu {
                                let keys_pressed = window.get_keys_pressed(KeyRepeat::No);
                                let p1_b_key = minifb_key_from_binding_name(
                                    &config.input_bindings.keyboard_p1.b,
                                );
                                if should_dismiss_help_overlay(
                                    &keys_pressed,
                                    p1_b_key,
                                    mouse_left_click,
                                    mouse_right_click,
                                ) {
                                    game_ui.show_help = false;
                                    help_dismissed_this_frame = true;
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Back,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                }
                            }
                            // Normal game emulation when not paused
                            {
                                let rewinding = window.is_key_down(Key::Backspace);
                                is_rewinding = rewinding;

                                if rewinding {
                                    // Rewind: pop snapshots and render them
                                    // Pop 2 frames for visible speed (since we only save every 2nd frame)
                                    let _rewound = rewind_buffer.pop_frame(bus, cpu);
                                } else {
                                    let fast_forward = window.is_key_down(Key::Tab);
                                    let frame_count = if fast_forward { 4 } else { 1 };
                                    let base_clock = if config.region == "pal" {
                                        1_662_607.0
                                    } else {
                                        1_789_773.0
                                    };
                                    if fast_forward {
                                        bus.set_apu_clock_and_sample_rate(
                                            base_clock,
                                            actual_sample_rate,
                                        );
                                    } else {
                                        let occupied = producer.occupied_len();
                                        if occupied == 0 {
                                            prime_audio_cushion(
                                                &mut producer,
                                                target_audio_fill / 2,
                                            );
                                        }
                                        let error = (occupied as f64 - target_audio_fill as f64)
                                            / (target_audio_fill as f64);
                                        let adj = (error * 0.004).clamp(-0.005, 0.005);
                                        bus.set_apu_clock_and_sample_rate(
                                            base_clock * (1.0 + adj),
                                            actual_sample_rate,
                                        );
                                    }

                                    for ff in 0..frame_count {
                                        // Run one frame of emulation
                                        loop {
                                            cpu.clock(bus);
                                            bus.tick(1);
                                            bus.tick_apu();
                                            let _ = bus.service_dmc_dma(cpu.is_odd_cycle());

                                            if bus.ppu.frame_complete() {
                                                break;
                                            }
                                        }

                                        // End APU frame
                                        bus.apu.end_frame();

                                        if ff == frame_count - 1 {
                                            std::mem::swap(
                                                &mut audio_swap_buf,
                                                &mut bus.apu.sample_buffer,
                                            );
                                            let vol = audio_volume as f32 / 100.0;
                                            for &sample in &audio_swap_buf {
                                                let _ = producer.try_push(sample * vol);
                                            }
                                            audio_swap_buf.clear();
                                        } else {
                                            bus.apu.sample_buffer.clear();
                                        }
                                    }

                                    // Save snapshot for rewind (only during normal play, not fast-forward)
                                    if !fast_forward {
                                        rewind_buffer.push_frame(bus, cpu);
                                    }

                                    // Fast forward overlay
                                    if fast_forward {
                                        if overlay_message.is_none() {
                                            overlay_message = Some(">> FAST FORWARD".to_string());
                                        }
                                        overlay_timer = 2;
                                    }

                                    // Lua scripting: run per-frame callback
                                    if let Some(ref mut script) = script_engine {
                                        if let Err(e) =
                                            script.on_frame(bus.cpu_ram(), frame_counter as u64)
                                        {
                                            eprintln!("[scripting] {}", e);
                                        }
                                        // Apply overlay pixels onto PPU frame
                                        for (x, y, color) in script.overlay_pixels.drain(..) {
                                            if x < 256 && y < 240 {
                                                bus.ppu.frame_data[y * 256 + x] = color;
                                            }
                                        }
                                        // Show script messages as overlay
                                        for (msg, _frames) in script.messages.drain(..) {
                                            overlay_message = Some(msg);
                                            overlay_timer = 2;
                                        }
                                    }

                                    // Achievement system: check RAM conditions each frame
                                    {
                                        achievement_engine.check_frame(bus.cpu_ram());
                                        achievement_engine.tick_notifications();
                                    }
                                }
                            }

                            // Handle input when not paused
                            frame_counter = frame_counter.wrapping_add(1);
                            let pad = handle_input(
                                &window,
                                bus,
                                &mut gilrs,
                                frame_counter,
                                &config.input_bindings,
                                &mut stick_state_p1,
                                &mut stick_state_p2,
                                &mut game_ui.p2_keyboard_active,
                                netplay.is_connected(),
                            );

                            // Recording: capture current joypad state after input handling
                            if recorder.is_recording() {
                                let p1 = joypad_to_byte(bus, 1);
                                let p2 = joypad_to_byte(bus, 2);
                                recorder.record_frame(p1, p2);
                            }

                            // Playback: override joypad input from recording
                            if recorder.is_playing() {
                                if let Some((p1, p2)) = recorder.next_frame() {
                                    byte_to_joypad(bus, 1, p1);
                                    byte_to_joypad(bus, 2, p2);
                                } else {
                                    overlay_message = Some("PLAYBACK FINISHED".to_string());
                                    overlay_timer = 90;
                                }
                            }

                            // Netplay: exchange inputs with remote peer
                            if netplay.is_connected() {
                                if netplay.should_send_keepalive() {
                                    netplay.send_keepalive();
                                }
                                netplay.frame_num = netplay.frame_num.wrapping_add(1);

                                // Encode local input (from whichever player we are)
                                let local_bits = if netplay.local_player == 0 {
                                    // We're P1 - encode our P1 joypad state
                                    NetplaySession::encode_input(
                                        bus.joypad1.get_button(JoypadButton::A),
                                        bus.joypad1.get_button(JoypadButton::B),
                                        bus.joypad1.get_button(JoypadButton::Select),
                                        bus.joypad1.get_button(JoypadButton::Start),
                                        bus.joypad1.get_button(JoypadButton::Up),
                                        bus.joypad1.get_button(JoypadButton::Down),
                                        bus.joypad1.get_button(JoypadButton::Left),
                                        bus.joypad1.get_button(JoypadButton::Right),
                                    )
                                } else {
                                    // We're P2 - encode our local input (read from P1 keys, applied to P2 remotely)
                                    NetplaySession::encode_input(
                                        bus.joypad1.get_button(JoypadButton::A),
                                        bus.joypad1.get_button(JoypadButton::B),
                                        bus.joypad1.get_button(JoypadButton::Select),
                                        bus.joypad1.get_button(JoypadButton::Start),
                                        bus.joypad1.get_button(JoypadButton::Up),
                                        bus.joypad1.get_button(JoypadButton::Down),
                                        bus.joypad1.get_button(JoypadButton::Left),
                                        bus.joypad1.get_button(JoypadButton::Right),
                                    )
                                };

                                // Simple checksum of frame state
                                let checksum = netplay.frame_num as u32 ^ (local_bits as u32);
                                netplay.send_input(netplay.frame_num, local_bits, checksum);

                                // Receive remote input
                                let remote_bits = netplay
                                    .receive_input()
                                    .unwrap_or(netplay.last_remote_input());
                                let (ra, rb, rsel, rst, rup, rdn, rlt, rrt) =
                                    NetplaySession::decode_input(remote_bits);

                                // Apply remote input to the other player's joypad
                                if netplay.local_player == 0 {
                                    // We're P1, remote controls P2
                                    bus.joypad2.set_button_pressed(JoypadButton::A, ra);
                                    bus.joypad2.set_button_pressed(JoypadButton::B, rb);
                                    bus.joypad2.set_button_pressed(JoypadButton::Select, rsel);
                                    bus.joypad2.set_button_pressed(JoypadButton::Start, rst);
                                    bus.joypad2.set_button_pressed(JoypadButton::Up, rup);
                                    bus.joypad2.set_button_pressed(JoypadButton::Down, rdn);
                                    bus.joypad2.set_button_pressed(JoypadButton::Left, rlt);
                                    bus.joypad2.set_button_pressed(JoypadButton::Right, rrt);
                                } else {
                                    // We're P2: our local input goes to P2 joypad, remote goes to P1
                                    // First, move our local input from joypad1 to joypad2
                                    let (la, lb, lsel, lst, lup, ldn, llt, lrt) =
                                        NetplaySession::decode_input(local_bits);
                                    bus.joypad2.set_button_pressed(JoypadButton::A, la);
                                    bus.joypad2.set_button_pressed(JoypadButton::B, lb);
                                    bus.joypad2.set_button_pressed(JoypadButton::Select, lsel);
                                    bus.joypad2.set_button_pressed(JoypadButton::Start, lst);
                                    bus.joypad2.set_button_pressed(JoypadButton::Up, lup);
                                    bus.joypad2.set_button_pressed(JoypadButton::Down, ldn);
                                    bus.joypad2.set_button_pressed(JoypadButton::Left, llt);
                                    bus.joypad2.set_button_pressed(JoypadButton::Right, lrt);
                                    // Remote (host) controls P1
                                    bus.joypad1.set_button_pressed(JoypadButton::A, ra);
                                    bus.joypad1.set_button_pressed(JoypadButton::B, rb);
                                    bus.joypad1.set_button_pressed(JoypadButton::Select, rsel);
                                    bus.joypad1.set_button_pressed(JoypadButton::Start, rst);
                                    bus.joypad1.set_button_pressed(JoypadButton::Up, rup);
                                    bus.joypad1.set_button_pressed(JoypadButton::Down, rdn);
                                    bus.joypad1.set_button_pressed(JoypadButton::Left, rlt);
                                    bus.joypad1.set_button_pressed(JoypadButton::Right, rrt);
                                }
                            } else if netplay.state != NetplayState::Disconnected {
                                // Still hosting/connecting - poll for handshake packets
                                if netplay.should_send_keepalive() {
                                    netplay.send_keepalive();
                                }
                                let _ = netplay.receive_input();
                                if netplay.is_connected() {
                                    overlay_message = Some(format!(
                                        "NETPLAY CONNECTED (P{})",
                                        netplay.local_player + 1
                                    ));
                                    overlay_timer = 120;
                                }
                            }

                            // Gamepad combos:
                            // - Quick tap Start+Select (1..30 frames): Open Pause & Quick Actions Menu
                            // - Hold Start+Select (>=60 frames): Eject cartridge -> MetaOS
                            if pad.start_held && pad.select_held {
                                game_ui.quit_hold_frames += 1;
                                game_ui.start_select_tap_frames += 1;
                                if game_ui.quit_hold_frames >= 60 {
                                    if config_save_debounce > 0 {
                                        persist_config_target(
                                            &config,
                                            explicit_config_path_buf.as_deref(),
                                            save_default_config,
                                        );
                                        config_save_debounce = 0;
                                    }
                                    let menu = eject_game_to_metaos(
                                        &mut game_bus,
                                        &mut game_cpu,
                                        &config,
                                        &mut favorites_valid,
                                        &mut recents_valid,
                                        &mut netplay,
                                        &mut script_engine,
                                        &mut game_ui,
                                        &mut repeat_tracker,
                                        &mut achievement_engine,
                                        &mut recorder,
                                        &mut rom_sha256,
                                        &mut current_rom_name,
                                        &mut current_rom_path,
                                        true,
                                    );
                                    emulator_state = EmulatorState::Menu(menu);
                                    window_title = version_banner();
                                    window.set_title(&window_title);
                                    continue;
                                }
                            } else {
                                if (1..=30).contains(&game_ui.start_select_tap_frames) {
                                    game_ui.open_pause(&config, &saves_dir, &current_rom_path);
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Confirm,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                }
                                game_ui.quit_hold_frames = 0;
                                game_ui.start_select_tap_frames = 0;
                            }

                            // F5 quick save, F9 load selected/last saved state
                            if !mod_held && window.is_key_pressed(Key::F5, KeyRepeat::No) {
                                match execute_quick_save(
                                    &mut game_ui,
                                    bus,
                                    cpu,
                                    &saves_dir,
                                    &current_rom_path,
                                    &config,
                                ) {
                                    Ok(slot) => {
                                        overlay_message = Some(format!("STATE {slot} SAVED"));
                                        play_menu_sound(
                                            &mut producer,
                                            MenuSound::Confirm,
                                            actual_sample_rate,
                                            audio_volume as f32 / 100.0,
                                        );
                                    }
                                    Err(()) => {
                                        overlay_message = Some("SAVE FAILED".to_string());
                                        play_menu_sound(
                                            &mut producer,
                                            MenuSound::Error,
                                            actual_sample_rate,
                                            audio_volume as f32 / 100.0,
                                        );
                                    }
                                }
                                overlay_timer = 90;
                            }
                            if !mod_held && window.is_key_pressed(Key::F9, KeyRepeat::No) {
                                match execute_quick_load_preferred(
                                    &mut game_ui,
                                    bus,
                                    cpu,
                                    &saves_dir,
                                    &current_rom_path,
                                    &config,
                                ) {
                                    Ok(slot) => {
                                        rewind_buffer.clear();
                                        overlay_message = Some(format!("STATE {slot} LOADED"));
                                        play_menu_sound(
                                            &mut producer,
                                            MenuSound::Confirm,
                                            actual_sample_rate,
                                            audio_volume as f32 / 100.0,
                                        );
                                    }
                                    Err(()) => {
                                        overlay_message = Some("NO SAVED STATE".to_string());
                                        play_menu_sound(
                                            &mut producer,
                                            MenuSound::Error,
                                            actual_sample_rate,
                                            audio_volume as f32 / 100.0,
                                        );
                                    }
                                }
                                overlay_timer = 90;
                            }

                            // F8 screenshot
                            if window.is_key_pressed(Key::F8, KeyRepeat::No) {
                                if let Some(_path) = save_screenshot(&bus.ppu.frame_data) {
                                    overlay_message = Some("SCREENSHOT SAVED".to_string());
                                    overlay_timer = 90;
                                } else {
                                    overlay_message = Some("SCREENSHOT FAILED".to_string());
                                    overlay_timer = 90;
                                }
                            }

                            // F10 perf overlay cycle: Off -> Basic -> Detailed -> Off
                            if window.is_key_pressed(Key::F10, KeyRepeat::No) {
                                let prev_level = overlay_level;
                                overlay_level = overlay_level.next();
                                if overlay_level == PerfOverlayLevel::Off {
                                    fps_display.clear();
                                    detail_display.clear();
                                }
                                if should_prime_detail_sampling(prev_level, overlay_level) {
                                    detail_tick = 59;
                                    detail_display.clear();
                                }
                                // Reset fps state when enabling from Off so the first
                                // displayed measurement window starts fresh, not with
                                // stale elapsed time from when the overlay was hidden.
                                if should_reset_fps_on_transition(prev_level, overlay_level) {
                                    fps_frames = 0;
                                    fps_timer = std::time::Instant::now();
                                }
                            }

                            // Fullscreen toggles (F11 / Alt+Enter / Ctrl+Cmd+F) are handled by frame_actions above.

                            // F12 help overlay
                            if !help_dismissed_this_frame
                                && window.is_key_pressed(Key::F12, KeyRepeat::No)
                            {
                                game_ui.show_help = !game_ui.show_help;
                            }

                            // F7 2-step reset game with rewind snapshot
                            if window.is_key_pressed(Key::F7, KeyRepeat::No) {
                                if f7_reset_arm_timer == 0 {
                                    f7_reset_arm_timer = 150;
                                    overlay_message = Some("PRESS F7 AGAIN TO RESET".to_string());
                                    overlay_timer = 90;
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Cursor,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                } else {
                                    f7_reset_arm_timer = 0;
                                    rewind_buffer.push_immediate(bus, cpu);
                                    cpu.reset(bus);
                                    overlay_message = Some("GAME RESET (BKSP:UNDO)".to_string());
                                    overlay_timer = 90;
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Confirm,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                }
                            }

                            // M mute toggle
                            if window.is_key_pressed(Key::M, KeyRepeat::No) {
                                if audio_volume > 0 {
                                    muted_restore_volume = audio_volume;
                                    config.audio_volume = audio_volume;
                                    audio_volume = 0;
                                    osd_type = OsdType::Volume { muted: true };
                                    osd_value = 0;
                                } else {
                                    audio_volume = muted_restore_volume.clamp(1, 100);
                                    config.audio_volume = audio_volume;
                                    osd_type = OsdType::Volume { muted: false };
                                    osd_value = audio_volume as i32;
                                }
                                config_save_debounce = 30;
                                osd_timer = 120;
                            }

                            // Volume (-/= by +/-5) & Brightness (Shift + -/= by +/-5) / Contrast ([/]) OSD hotkeys
                            if !mod_held && !alt_held {
                                if window.is_key_pressed(Key::Minus, KeyRepeat::Yes)
                                    && !is_key_bound_to_any_joypad(
                                        &config.input_bindings,
                                        Key::Minus,
                                    )
                                {
                                    if shift_held {
                                        config.crt_config.brightness = (config.crt_config.brightness
                                            as i16
                                            - 5)
                                        .clamp(-50, 50)
                                            as i8;
                                        osd_type = OsdType::Brightness;
                                        osd_value = config.crt_config.brightness as i32;
                                    } else {
                                        audio_volume = audio_volume.saturating_sub(5);
                                        if audio_volume > 0 {
                                            muted_restore_volume = audio_volume;
                                        }
                                        config.audio_volume = audio_volume;
                                        osd_type = OsdType::Volume {
                                            muted: audio_volume == 0,
                                        };
                                        osd_value = audio_volume as i32;
                                    }
                                    config_save_debounce = 30;
                                    osd_timer = 120;
                                }
                                if window.is_key_pressed(Key::Equal, KeyRepeat::Yes)
                                    && !is_key_bound_to_any_joypad(
                                        &config.input_bindings,
                                        Key::Equal,
                                    )
                                {
                                    if shift_held {
                                        config.crt_config.brightness = (config.crt_config.brightness
                                            as i16
                                            + 5)
                                        .clamp(-50, 50)
                                            as i8;
                                        osd_type = OsdType::Brightness;
                                        osd_value = config.crt_config.brightness as i32;
                                    } else {
                                        audio_volume = (audio_volume + 5).min(100);
                                        muted_restore_volume = audio_volume.max(1);
                                        config.audio_volume = audio_volume;
                                        osd_type = OsdType::Volume { muted: false };
                                        osd_value = audio_volume as i32;
                                    }
                                    config_save_debounce = 30;
                                    osd_timer = 120;
                                }
                            }
                            if window.is_key_pressed(Key::LeftBracket, KeyRepeat::Yes) {
                                config.crt_config.contrast =
                                    (config.crt_config.contrast as i16 - 5).clamp(-50, 50) as i8;
                                config_save_debounce = 30;
                                osd_type = OsdType::Contrast;
                                osd_value = config.crt_config.contrast as i32;
                                osd_timer = 120;
                            }
                            if window.is_key_pressed(Key::RightBracket, KeyRepeat::Yes) {
                                config.crt_config.contrast =
                                    (config.crt_config.contrast as i16 + 5).clamp(-50, 50) as i8;
                                config_save_debounce = 30;
                                osd_type = OsdType::Contrast;
                                osd_value = config.crt_config.contrast as i32;
                                osd_timer = 120;
                            }

                            // Shift+R toggle recording
                            if window.is_key_down(Key::LeftShift)
                                || window.is_key_down(Key::RightShift)
                            {
                                if window.is_key_pressed(Key::R, KeyRepeat::No) {
                                    if recorder.is_recording() {
                                        recorder.stop_recording();
                                        overlay_message = Some(format!(
                                            "REC STOPPED ({} FRAMES)",
                                            recorder.frame_count()
                                        ));
                                        overlay_timer = 90;
                                    } else {
                                        recorder.start_recording();
                                        overlay_message = Some("REC STARTED".to_string());
                                        overlay_timer = 90;
                                    }
                                }
                                // Shift+P toggle playback
                                if window.is_key_pressed(Key::P, KeyRepeat::No) {
                                    if recorder.is_playing() {
                                        recorder.stop_recording(); // stops playback (sets Idle)
                                        overlay_message = Some("PLAYBACK STOPPED".to_string());
                                        overlay_timer = 90;
                                    } else if recorder.frame_count() > 0 {
                                        recorder.start_playback();
                                        overlay_message = Some(format!(
                                            "PLAYING {} FRAMES",
                                            recorder.frame_count()
                                        ));
                                        overlay_timer = 90;
                                    } else {
                                        overlay_message = Some("NO RECORDING".to_string());
                                        overlay_timer = 90;
                                    }
                                }
                            }

                            // Direct state hotkeys (rising-edge triggered at any time in game):
                            // - R (controller R/ZR or unbound keyboard R): Quick Save current state
                            // - L (controller L/ZL or unbound keyboard L): Load selected/last saved state
                            // - Guide/Home: Open Pause & Quick Actions Menu
                            {
                                let lr_action = resolve_in_game_lr_state_action(
                                    pad.l_held,
                                    pad.r_held,
                                    game_ui.prev_pad_l_held,
                                    game_ui.prev_pad_r_held,
                                    window.is_key_pressed(Key::L, KeyRepeat::No),
                                    window.is_key_pressed(Key::R, KeyRepeat::No),
                                    mod_held,
                                    shift_held,
                                    alt_held,
                                    false,
                                    &config.input_bindings,
                                );
                                let pad_pause_combo = pad.guide_held;
                                let prev_pause_combo = game_ui.prev_pad_pause_combo;
                                game_ui.prev_pad_l_held = pad.l_held;
                                game_ui.prev_pad_r_held = pad.r_held;
                                game_ui.prev_pad_pause_combo = pad_pause_combo;

                                match lr_action {
                                    Some(InGameStateHotkey::SaveState) => {
                                        match execute_quick_save(
                                            &mut game_ui,
                                            bus,
                                            cpu,
                                            &saves_dir,
                                            &current_rom_path,
                                            &config,
                                        ) {
                                            Ok(slot) => {
                                                overlay_message =
                                                    Some(format!("STATE {slot} SAVED"));
                                                play_menu_sound(
                                                    &mut producer,
                                                    MenuSound::Confirm,
                                                    actual_sample_rate,
                                                    audio_volume as f32 / 100.0,
                                                );
                                            }
                                            Err(()) => {
                                                overlay_message = Some("SAVE FAILED".to_string());
                                                play_menu_sound(
                                                    &mut producer,
                                                    MenuSound::Error,
                                                    actual_sample_rate,
                                                    audio_volume as f32 / 100.0,
                                                );
                                            }
                                        }
                                        overlay_timer = 90;
                                    }
                                    Some(InGameStateHotkey::LoadState) => {
                                        match execute_quick_load_preferred(
                                            &mut game_ui,
                                            bus,
                                            cpu,
                                            &saves_dir,
                                            &current_rom_path,
                                            &config,
                                        ) {
                                            Ok(slot) => {
                                                rewind_buffer.clear();
                                                overlay_message =
                                                    Some(format!("STATE {slot} LOADED"));
                                                play_menu_sound(
                                                    &mut producer,
                                                    MenuSound::Confirm,
                                                    actual_sample_rate,
                                                    audio_volume as f32 / 100.0,
                                                );
                                            }
                                            Err(()) => {
                                                overlay_message =
                                                    Some("NO SAVED STATE".to_string());
                                                play_menu_sound(
                                                    &mut producer,
                                                    MenuSound::Error,
                                                    actual_sample_rate,
                                                    audio_volume as f32 / 100.0,
                                                );
                                            }
                                        }
                                        overlay_timer = 90;
                                    }
                                    None => {}
                                }
                                if pad_pause_combo && !prev_pause_combo {
                                    game_ui.open_pause(&config, &saves_dir, &current_rom_path);
                                    play_menu_sound(
                                        &mut producer,
                                        MenuSound::Confirm,
                                        actual_sample_rate,
                                        audio_volume as f32 / 100.0,
                                    );
                                }
                            }

                            let inside_crt = mouse_frame_pos.is_some_and(|(fx, fy)| {
                                (SCREEN_X..SCREEN_X + SCREEN_W).contains(&fx)
                                    && (SCREEN_Y..SCREEN_Y + SCREEN_H).contains(&fy)
                            });
                            let hovered_menu_pill = !tv_standby.active
                                && !game_ui.show_help
                                && mouse_frame_pos
                                    .is_some_and(|(fx, fy)| hit_test_mouse_menu_pill(fx, fy));
                            let mouse_open_pause = !help_dismissed_this_frame
                                && !game_ui.show_help
                                && ((hovered_menu_pill && mouse_left_click)
                                    || (mouse_right_click && inside_crt));

                            // Escape, [MENU] pill click, or CRT right-click opens pause menu
                            if !game_ui.paused
                                && (mouse_open_pause
                                    || (!help_dismissed_this_frame
                                        && window.is_key_pressed(Key::Escape, KeyRepeat::No)))
                            {
                                game_ui.open_pause(&config, &saves_dir, &current_rom_path);
                                play_menu_sound(
                                    &mut producer,
                                    MenuSound::Confirm,
                                    actual_sample_rate,
                                    audio_volume as f32 / 100.0,
                                );
                            }
                        }

                        // Detailed perf overlay: sample render-stage timings once per ~60 frames (≈1 s).
                        // The Option<Instant> pattern has zero cost when do_detail_sample is false.
                        let do_detail_sample = overlay_level == PerfOverlayLevel::Detailed && {
                            detail_tick = detail_tick.wrapping_add(1);
                            detail_tick.is_multiple_of(60)
                        };
                        // Render game frame (skip when paused — pause renders its own backdrop)
                        if !game_ui.paused {
                            let crop_left_8 = bus.ppu.left_column_blanked;
                            let pdt = match (barrel_distortion, crop_left_8) {
                                (true, true) => &packed_distortion_left8_table,
                                (true, false) => &packed_distortion_table,
                                (false, true) => &flat_packed_distortion_left8_table,
                                (false, false) => &flat_packed_distortion_table,
                            };

                            // Stages 1 & 2: signal synthesis, curved 240p scanlines, bloom, halation, convergence
                            let stage_timings = if do_detail_sample {
                                Some((&mut perf_snapshot.crt_us, &mut perf_snapshot.bloom_us))
                            } else {
                                None
                            };
                            execute_crt_display_pipeline(
                                &bus.ppu.frame_data,
                                &mut padded_crt_input,
                                &mut analog_padded_512,
                                &mut crt_buffer,
                                &mut ca_temp,
                                &mut crt_glow_scratch,
                                &vignette_table,
                                pdt,
                                &config.crt_config,
                                &mask_tile,
                                &ca_table,
                                glass_intensity,
                                crt_enabled,
                                false,
                                crop_left_8,
                                signal_frame_phase,
                                stage_timings,
                            );

                            // Stage 3 + Stage 4: Composite game output into TV frame with CRT glass effects
                            let t_composite = if do_detail_sample {
                                Some(std::time::Instant::now())
                            } else {
                                None
                            };
                            tv_standby.apply_warmup_ramp(&mut crt_buffer);
                            composite_screen_with_glass(
                                &mut composite_buffer,
                                &tv_frame_bg,
                                &crt_buffer,
                                &composite_table,
                                WINDOW_WIDTH,
                                glass_intensity,
                                crt_enabled && glass_intensity > 0,
                            );
                            apply_bezel_ambient_glow(
                                &mut composite_buffer,
                                &tv_frame_bg,
                                &crt_buffer,
                                &bezel_glow_table,
                                &mut bezel_glow_state,
                                if crt_enabled {
                                    config.crt_config.glow_intensity
                                } else {
                                    0
                                },
                            );
                            if let Some(t) = t_composite {
                                perf_snapshot.composite_us = t.elapsed().as_micros() as u32;
                                perf_snapshot.glass_us = 0;
                            }
                        } // end if !paused && !quick_overlay

                        // Latch detailed display string once per sample
                        if do_detail_sample {
                            fmt_detail_line(&mut detail_display, &perf_snapshot);
                        }
                        if is_rewinding {
                            let sx = SCREEN_X;
                            let sy = SCREEN_Y;
                            let sw = SCREEN_W;
                            let sh = SCREEN_H;
                            let fc = frame_counter as u64;

                            // Deterministic pseudo-random hash (no rand crate)
                            #[inline(always)]
                            fn vhs_hash(x: usize, y: usize, f: u64) -> u32 {
                                (x as u32).wrapping_mul(2654435761)
                                    ^ (y as u32).wrapping_mul(340573321)
                                    ^ (f as u32).wrapping_mul(1013904223)
                            }

                            // ── 5. Brightness pumping: triangle wave 0.70–0.94 ──
                            let pump = (fc % 120) as u32;
                            let pump = if pump < 60 { pump } else { 120 - pump };
                            let bright = 180 + pump; // numerator out of 256

                            // ── Scanline loop (tearing → color bleed → per-pixel) ──
                            for row in 0..sh {
                                let buf_y = sy + row;

                                // ── 2. Horizontal tearing: groups of ~12 lines shift ──
                                let tear_seed = vhs_hash(0, row / 12, fc.wrapping_mul(3));
                                let tear = (tear_seed % 47) as i32 - 23; // −23..+23 px
                                if tear > 0 {
                                    let t = tear as usize;
                                    for x in (t..sw).rev() {
                                        let d = buf_y * WINDOW_WIDTH + sx + x;
                                        let s = d - t;
                                        if d < composite_buffer.len() && s < composite_buffer.len()
                                        {
                                            composite_buffer[d] = composite_buffer[s];
                                        }
                                    }
                                    for x in 0..t.min(sw) {
                                        let i = buf_y * WINDOW_WIDTH + sx + x;
                                        if i < composite_buffer.len() {
                                            let n = vhs_hash(x, row, fc) & 0x3F;
                                            composite_buffer[i] = (n << 16) | (n << 8) | n;
                                        }
                                    }
                                } else if tear < 0 {
                                    let t = (-tear) as usize;
                                    for x in 0..sw.saturating_sub(t) {
                                        let d = buf_y * WINDOW_WIDTH + sx + x;
                                        let s = d + t;
                                        if d < composite_buffer.len() && s < composite_buffer.len()
                                        {
                                            composite_buffer[d] = composite_buffer[s];
                                        }
                                    }
                                    for x in sw.saturating_sub(t)..sw {
                                        let i = buf_y * WINDOW_WIDTH + sx + x;
                                        if i < composite_buffer.len() {
                                            let n = vhs_hash(x, row, fc) & 0x3F;
                                            composite_buffer[i] = (n << 16) | (n << 8) | n;
                                        }
                                    }
                                }

                                // ── 3. Color bleeding on ~30 % of scanlines ──
                                let bleed_h = vhs_hash(0, row, fc / 2);
                                if bleed_h % 10 < 3 {
                                    let sp = 1 + (bleed_h as usize % 2); // 1–2 px
                                                                         // Shift red channel left (source = right neighbour)
                                    for x in 0..sw.saturating_sub(sp) {
                                        let di = buf_y * WINDOW_WIDTH + sx + x;
                                        let si = di + sp;
                                        if di < composite_buffer.len()
                                            && si < composite_buffer.len()
                                        {
                                            let src_r = (composite_buffer[si] >> 16) & 0xFF;
                                            composite_buffer[di] =
                                                (src_r << 16) | (composite_buffer[di] & 0x00FFFF);
                                        }
                                    }
                                    // Shift blue channel right (source = left neighbour)
                                    for x in (sp..sw).rev() {
                                        let di = buf_y * WINDOW_WIDTH + sx + x;
                                        let si = di - sp;
                                        if di < composite_buffer.len()
                                            && si < composite_buffer.len()
                                        {
                                            let src_b = composite_buffer[si] & 0xFF;
                                            composite_buffer[di] =
                                                (composite_buffer[di] & 0xFFFF00) | src_b;
                                        }
                                    }
                                }

                                // ── Per-pixel: desaturate, pump, snow, roll bar, speed lines ──
                                for x in 0..sw {
                                    let idx = buf_y * WINDOW_WIDTH + sx + x;
                                    if idx >= composite_buffer.len() {
                                        break;
                                    }
                                    let p = composite_buffer[idx];
                                    let mut r = (p >> 16) & 0xFF;
                                    let mut g = (p >> 8) & 0xFF;
                                    let mut b = p & 0xFF;

                                    // Desaturate + blue tint
                                    let gray = (r * 77 + g * 150 + b * 29) >> 8;
                                    r = (r * 55 + gray * 45) / 100;
                                    g = (g * 55 + gray * 45) / 100;
                                    b = ((b * 55 + gray * 45) / 100) * 135 / 100;

                                    // Brightness pumping
                                    r = (r * bright) >> 8;
                                    g = (g * bright) >> 8;
                                    b = (b * bright) >> 8;

                                    // ── 4. Static / snow (heavier at top & bottom edges) ──
                                    let noise = vhs_hash(x, row, fc);
                                    let edge = if row < 40 || row + 40 > sh { 3u32 } else { 0 };
                                    if (noise & 0x07) < 1 + edge {
                                        let snow = (noise >> 3) & 0xFF;
                                        r = (r * 60 + snow * 40) / 100;
                                        g = (g * 60 + snow * 40) / 100;
                                        b = (b * 60 + snow * 40) / 100;
                                    }

                                    // ── 6. Rolling dark bar (~40 px, scrolls upward) ──
                                    let roll_y = ((fc.wrapping_mul(3)) % sh as u64) as usize;
                                    let dist = if row >= roll_y {
                                        row - roll_y
                                    } else {
                                        row + sh - roll_y
                                    };
                                    if dist < 40 {
                                        let fade = if dist < 10 {
                                            128u32
                                        } else if dist < 30 {
                                            160
                                        } else {
                                            192
                                        };
                                        r = (r * fade) >> 8;
                                        g = (g * fade) >> 8;
                                        b = (b * fade) >> 8;
                                    }

                                    // ── 8. Diagonal speed lines (3 faint, ~20 % white) ──
                                    for ln in 0..3u64 {
                                        let diag =
                                            (x as u64 + row as u64 + fc * 11 + ln * 257) % 200;
                                        if diag < 2 {
                                            r = r + (255 - r) / 5;
                                            g = g + (255 - g) / 5;
                                            b = b + (255 - b) / 5;
                                        }
                                    }

                                    composite_buffer[idx] =
                                        (r.min(255) << 16) | (g.min(255) << 8) | b.min(255);
                                }
                            }

                            // ── 1. Tracking lines: 4 bright noise bands scrolling down ──
                            for band in 0..4u64 {
                                let by = ((fc.wrapping_mul(7).wrapping_add(band * 193)) % sh as u64)
                                    as usize;
                                for dy in 0..3usize {
                                    let row = (by + dy) % sh;
                                    let buf_y = sy + row;
                                    for x in 0..sw {
                                        let idx = buf_y * WINDOW_WIDTH + sx + x;
                                        if idx < composite_buffer.len() {
                                            let n = vhs_hash(x, row, fc) & 0xFF;
                                            let v = 128 + n / 2; // bright static 128..255
                                            composite_buffer[idx] = (v << 16) | (v << 8) | v;
                                        }
                                    }
                                }
                            }
                        }

                        let has_rewind_bar =
                            !game_ui.paused && is_rewinding && !rewind_buffer.snapshots.is_empty();

                        // Rewind buffer HUD bar (VCR style, top-right)
                        if has_rewind_bar {
                            let rewind_pct =
                                (rewind_buffer.snapshots.len() * 100) / rewind_buffer.max_snapshots;
                            let bar_w: usize = 60;
                            let bar_h: usize = 4;
                            let bar_x = SCREEN_X + SCREEN_W - 70;
                            let bar_y = SCREEN_Y + 8;
                            let filled = (bar_w * rewind_pct) / 100;
                            for dy in 0..bar_h {
                                for dx in 0..bar_w {
                                    let px = bar_x + dx;
                                    let py = bar_y + dy;
                                    let idx = py * WINDOW_WIDTH + px;
                                    if idx < composite_buffer.len() {
                                        composite_buffer[idx] =
                                            if dx < filled { 0x00DDDD } else { 0x102030 };
                                    }
                                }
                            }
                        }

                        // ── 7. VCR on-screen display: "<< REW" + backward timecode ──
                        if is_rewinding {
                            let fc = frame_counter as u64;
                            let osd_x = SCREEN_X + SCREEN_W - 156;
                            let osd_y = SCREEN_Y + SCREEN_H - 60;
                            // Semi-transparent dark background box clipped inside curved CRT glass
                            for y in osd_y.saturating_sub(4)..=(osd_y + 42) {
                                for x in osd_x.saturating_sub(8)..=(osd_x + 124) {
                                    if y < WINDOW_HEIGHT && x < WINDOW_WIDTH && hud_box_in_crt(x, y)
                                    {
                                        let idx = y * WINDOW_WIDTH + x;
                                        if idx < composite_buffer.len() {
                                            let p = composite_buffer[idx];
                                            composite_buffer[idx] = ((((p >> 16) & 0xFF) / 4)
                                                << 16)
                                                | ((((p >> 8) & 0xFF) / 4) << 8)
                                                | ((p & 0xFF) / 4);
                                        }
                                    }
                                }
                            }
                            draw_crt_hud_text(
                                &mut composite_buffer,
                                "<< REW",
                                osd_x,
                                osd_y,
                                0x00FFFF,
                                255,
                            );
                            // Fake backward-counting timecode  MM:SS:FF
                            let tc_total = 36000u64.saturating_sub(fc % 36000);
                            let display_s = tc_total / 60;
                            let mm = (display_s / 60) % 100;
                            let ss = display_s % 60;
                            let ff = tc_total % 60;
                            let tc_buf: [u8; 8] = [
                                b'0' + (mm / 10) as u8,
                                b'0' + (mm % 10) as u8,
                                b':',
                                b'0' + (ss / 10) as u8,
                                b'0' + (ss % 10) as u8,
                                b':',
                                b'0' + (ff / 10) as u8,
                                b'0' + (ff % 10) as u8,
                            ];
                            // SAFETY: all bytes are ASCII digits or ':', guaranteed valid UTF-8
                            let tc = unsafe { std::str::from_utf8_unchecked(&tc_buf) };
                            draw_crt_hud_text(
                                &mut composite_buffer,
                                tc,
                                osd_x,
                                osd_y + 22,
                                0x00DDDD,
                                255,
                            );
                        }

                        // Achievement notification toasts (top-right, gold background)
                        {
                            let mut notify_y = achievement_toast_start_y(
                                has_rewind_bar,
                                overlay_level != PerfOverlayLevel::Off,
                            );
                            for notif in achievement_engine.notifications.iter() {
                                if notif.frames_remaining == 0 {
                                    continue;
                                }
                                let text = &notif.cached_text;
                                let text_w = crt_hud_text_width(text);
                                let nx = (SCREEN_X + SCREEN_W).saturating_sub(text_w + 26);
                                // Gold background bar clipped inside curved CRT glass
                                for y in
                                    notify_y.saturating_sub(4)..=(notify_y + CRT_HUD_LINE_H + 3)
                                {
                                    for x in nx.saturating_sub(8)..=(nx + text_w + 8) {
                                        if y < WINDOW_HEIGHT
                                            && x < WINDOW_WIDTH
                                            && hud_box_in_crt(x, y)
                                        {
                                            let idx = y * WINDOW_WIDTH + x;
                                            if idx < composite_buffer.len() {
                                                composite_buffer[idx] = 0x886820;
                                            }
                                        }
                                    }
                                }
                                draw_crt_hud_text(
                                    &mut composite_buffer,
                                    text,
                                    nx,
                                    notify_y,
                                    0xF8D878,
                                    255,
                                );
                                notify_y += CRT_HUD_LINE_H + 12;
                            }
                        }

                        // Recording/playback HUD indicators (top-left)
                        if !game_ui.paused {
                            if recorder.is_recording() {
                                let rec_text = "* REC";
                                let rx = SCREEN_X + 12;
                                let ry = SCREEN_Y + 34;
                                let tw = crt_hud_text_width(rec_text);
                                for y in ry.saturating_sub(3)..=(ry + CRT_HUD_LINE_H + 2) {
                                    for x in rx.saturating_sub(5)..=(rx + tw + 5) {
                                        if y < WINDOW_HEIGHT
                                            && x < WINDOW_WIDTH
                                            && hud_box_in_crt(x, y)
                                        {
                                            let idx = y * WINDOW_WIDTH + x;
                                            if idx < composite_buffer.len() {
                                                let p = composite_buffer[idx];
                                                let r = ((p >> 16) & 0xFF) / 3;
                                                let g = ((p >> 8) & 0xFF) / 3;
                                                let b = (p & 0xFF) / 3;
                                                composite_buffer[idx] = (r << 16) | (g << 8) | b;
                                            }
                                        }
                                    }
                                }
                                draw_crt_hud_text(
                                    &mut composite_buffer,
                                    rec_text,
                                    rx,
                                    ry,
                                    0xFF4444,
                                    255,
                                );
                            }
                            if recorder.is_playing() {
                                let play_text = "> PLAY";
                                let px = SCREEN_X + 12;
                                let py = SCREEN_Y + 34;
                                let tw = crt_hud_text_width(play_text);
                                for y in py.saturating_sub(3)..=(py + CRT_HUD_LINE_H + 2) {
                                    for x in px.saturating_sub(5)..=(px + tw + 5) {
                                        if y < WINDOW_HEIGHT
                                            && x < WINDOW_WIDTH
                                            && hud_box_in_crt(x, y)
                                        {
                                            let idx = y * WINDOW_WIDTH + x;
                                            if idx < composite_buffer.len() {
                                                let p = composite_buffer[idx];
                                                let r = ((p >> 16) & 0xFF) / 3;
                                                let g = ((p >> 8) & 0xFF) / 3;
                                                let b = (p & 0xFF) / 3;
                                                composite_buffer[idx] = (r << 16) | (g << 8) | b;
                                            }
                                        }
                                    }
                                }
                                draw_crt_hud_text(
                                    &mut composite_buffer,
                                    play_text,
                                    px,
                                    py,
                                    0x44FF44,
                                    255,
                                );
                            }
                        }

                        // Performance overlay (F10 cycles Off -> Basic -> Detailed -> Off)
                        if overlay_level != PerfOverlayLevel::Off {
                            let has_transport_hud = !game_ui.paused
                                && (recorder.is_recording() || recorder.is_playing());
                            fps_frames += 1;
                            let elapsed = fps_timer.elapsed().as_secs_f64();
                            if elapsed >= 1.0 {
                                let avg_ms = (elapsed * 1000.0 / fps_frames as f64) as f32;
                                fmt_basic_line(&mut fps_display, fps_frames, avg_ms);
                                fps_frames = 0;
                                fps_timer = std::time::Instant::now();
                            }
                            if !fps_display.is_empty() {
                                let fx = (SCREEN_X + SCREEN_W)
                                    .saturating_sub(crt_hud_text_width(&fps_display) + 26);
                                let fy = perf_basic_overlay_y(has_rewind_bar);
                                draw_crt_hud_text(
                                    &mut composite_buffer,
                                    &fps_display,
                                    fx,
                                    fy,
                                    0x00FF00,
                                    255,
                                );
                            }
                            // Detailed: show sampled stage breakdown below the FPS line
                            if overlay_level == PerfOverlayLevel::Detailed
                                && !detail_display.is_empty()
                            {
                                let dx = SCREEN_X + 12;
                                let dy = perf_detail_overlay_y(has_transport_hud);
                                draw_crt_hud_text(
                                    &mut composite_buffer,
                                    &detail_display,
                                    dx,
                                    dy,
                                    0xFFAA00,
                                    255,
                                );
                            }
                        }

                        // Netplay indicator (top-left during gameplay)
                        if netplay.is_connected() && !game_ui.paused {
                            if netplay.ping_ms != cached_net_ping {
                                cached_net_ping = netplay.ping_ms;
                                cached_net_text = format!("NET {}MS", netplay.ping_ms);
                            }
                            let nx = SCREEN_X + 12;
                            let ny = SCREEN_Y + 10;
                            let tw = crt_hud_text_width(&cached_net_text);
                            for y in ny.saturating_sub(3)..=(ny + CRT_HUD_LINE_H + 2) {
                                for x in nx.saturating_sub(5)..=(nx + tw + 5) {
                                    if y < WINDOW_HEIGHT && x < WINDOW_WIDTH && hud_box_in_crt(x, y)
                                    {
                                        let idx = y * WINDOW_WIDTH + x;
                                        if idx < composite_buffer.len() {
                                            let p = composite_buffer[idx];
                                            let r = ((p >> 16) & 0xFF) / 3;
                                            let g = ((p >> 8) & 0xFF) / 3;
                                            let b = (p & 0xFF) / 3;
                                            composite_buffer[idx] = (r << 16) | (g << 8) | b;
                                        }
                                    }
                                }
                            }
                            draw_crt_hud_text(
                                &mut composite_buffer,
                                &cached_net_text,
                                nx,
                                ny,
                                0x44CCFF,
                                255,
                            );
                        }

                        // Hover/wake mouse [MENU] pill in unpaused gameplay
                        let hovered_menu_pill_render = !tv_standby.active
                            && !game_ui.paused
                            && !game_ui.show_help
                            && mouse_frame_pos
                                .is_some_and(|(fx, fy)| hit_test_mouse_menu_pill(fx, fy));
                        if !tv_standby.active
                            && !game_ui.paused
                            && !game_ui.show_help
                            && (mouse_hud_wake_timer > 0 || hovered_menu_pill_render)
                        {
                            draw_mouse_menu_pill_on_composite(
                                &mut composite_buffer,
                                hovered_menu_pill_render,
                            );
                        }

                        // Help overlay
                        if game_ui.show_help {
                            render_help_overlay_on_composite(&mut composite_buffer, &config);
                        }

                        // Draw eject combo progress overlay (uses previous frame's counter)
                        if game_ui.quit_hold_frames > 0 {
                            let progress = game_ui.quit_hold_frames as f32 / 60.0;
                            let bar_w: usize = 280;
                            let bar_h: usize = 10;
                            let bar_x = SCREEN_X + (SCREEN_W - bar_w) / 2;
                            let bar_y = SCREEN_Y + SCREEN_H - 44;
                            let label = "EJECTING CARTRIDGE";
                            let text_w = crt_hud_text_width(label);
                            let text_x = SCREEN_X + SCREEN_W.saturating_sub(text_w) / 2;
                            let text_y = bar_y - 24;
                            draw_crt_hud_text(
                                &mut composite_buffer,
                                label,
                                text_x,
                                text_y,
                                0xFFFFFF,
                                255,
                            );
                            for y in bar_y..bar_y + bar_h {
                                for x in bar_x..bar_x + bar_w {
                                    if y * WINDOW_WIDTH + x < composite_buffer.len() {
                                        composite_buffer[y * WINDOW_WIDTH + x] = 0x333333;
                                    }
                                }
                            }
                            let fill_w = (bar_w as f32 * progress) as usize;
                            for y in bar_y..bar_y + bar_h {
                                for x in bar_x..bar_x + fill_w {
                                    if y * WINDOW_WIDTH + x < composite_buffer.len() {
                                        composite_buffer[y * WINDOW_WIDTH + x] = 0x00FF00;
                                    }
                                }
                            }
                        }

                        // NES-style pause menu rendering
                        if game_ui.paused {
                            game_ui.pause_cursor_timer += 1;
                            if game_ui.pause_cursor_timer >= 30 {
                                game_ui.pause_cursor_timer = 0;
                                game_ui.pause_cursor_visible = !game_ui.pause_cursor_visible;
                            }
                            game_ui.game_left_column_blanked = bus.ppu.left_column_blanked;
                            let prompts = MenuPromptLabels::for_config(&config, prompt_mode);
                            render_pause_ui_to_fb(
                                &mut menu_framebuffer,
                                &bus.ppu.frame_data,
                                &mut game_ui,
                                &config,
                                &bus.cheats,
                                &netplay,
                                script_engine.as_ref(),
                                &achievement_engine,
                                &recorder,
                                &netplay_port_input,
                                &netplay_ip_input,
                                &current_rom_name,
                                &current_rom_path,
                                &prompts,
                            );
                            let pdt = if barrel_distortion {
                                &packed_distortion_table
                            } else {
                                &flat_packed_distortion_table
                            };
                            execute_crt_display_pipeline(
                                &menu_framebuffer,
                                &mut padded_crt_input,
                                &mut analog_padded_512,
                                &mut crt_buffer,
                                &mut ca_temp,
                                &mut crt_glow_scratch,
                                &vignette_table,
                                pdt,
                                &config.crt_config,
                                &mask_tile,
                                &ca_table,
                                glass_intensity,
                                crt_enabled,
                                true,
                                false,
                                signal_frame_phase,
                                None,
                            );
                            tv_standby.apply_warmup_ramp(&mut crt_buffer);
                            let effective_glass = glass_intensity.min(MENU_GLASS_INTENSITY_CAP);
                            composite_screen_with_glass(
                                &mut composite_buffer,
                                &tv_frame_bg,
                                &crt_buffer,
                                &composite_table,
                                WINDOW_WIDTH,
                                effective_glass,
                                crt_enabled && effective_glass > 0,
                            );
                            apply_bezel_ambient_glow(
                                &mut composite_buffer,
                                &tv_frame_bg,
                                &crt_buffer,
                                &bezel_glow_table,
                                &mut bezel_glow_state,
                                if crt_enabled {
                                    config.crt_config.glow_intensity
                                } else {
                                    0
                                },
                            );
                        }
                        tv_standby.tick();

                        // Overlay message display (drawn above gameplay and Pause)
                        if overlay_timer > 0 {
                            overlay_timer -= 1;
                            if let Some(ref msg) = overlay_message {
                                draw_overlay_message_toast(&mut composite_buffer, msg);
                            }
                            if overlay_timer == 0 {
                                overlay_message = None;
                            }
                        }

                        if osd_timer > 0 {
                            render_90s_tv_osd(
                                &mut composite_buffer,
                                osd_type,
                                osd_value,
                                &mut osd_timer,
                            );
                        }

                        apply_tv_panel_button_visual_state(
                            &mut composite_buffer,
                            &tv_frame_bg,
                            config.tv_cabinet_theme,
                            hovered_panel_btn,
                            pressed_panel_btn,
                        );
                        present_window_buffer(&mut window, &composite_buffer)
                            .expect("Failed to update window");
                    } else {
                        let mut m = MenuState::new();
                        m.refresh_vault_count(&config);
                        next_state = Some(EmulatorState::Menu(m));
                        window_title = version_banner();
                        window.set_title(&window_title);
                    }
                }
            }
        }

        // Apply deferred state transitions
        if let Some(new_state) = next_state {
            emulator_state = new_state;
        }
        if should_quit {
            break;
        }

        // === Hybrid frame pacer: sleep coarse + spin-wait precise ===
        {
            #[cfg(target_os = "windows")]
            const SPIN_MARGIN: std::time::Duration = std::time::Duration::from_micros(1500);
            #[cfg(not(target_os = "windows"))]
            const SPIN_MARGIN: std::time::Duration = std::time::Duration::from_micros(500);

            let elapsed = frame_start.elapsed();
            let target = std::time::Duration::from_nanos(frame_duration_ns);
            if elapsed < target {
                let remaining = target - elapsed;
                // Sleep for most of the remaining time, leaving a short spin margin
                if remaining > SPIN_MARGIN {
                    std::thread::sleep(remaining - SPIN_MARGIN);
                }
                // Spin-wait for precise timing
                while frame_start.elapsed() < target {
                    std::hint::spin_loop();
                }
            }
            let now = std::time::Instant::now();
            let next = frame_start + target;
            frame_start = match now.checked_duration_since(next) {
                // More than 1 frame behind: reset to prevent burst catch-up
                Some(behind) if behind > target => now,
                // Normal case: advance to ideal next frame time (additive timing)
                _ => next,
            };
        }
    }
}

fn run_rom_import_command(args: &[String]) -> ! {
    let Some(source_dir) = option_value(args, "--import-roms") else {
        eprintln!("--import-roms requires a source directory");
        std::process::exit(2);
    };
    let mode = if args.iter().any(|arg| arg == "--import-mode") {
        let Some(value) = option_value(args, "--import-mode") else {
            eprintln!("--import-mode requires copy or symlink");
            std::process::exit(2);
        };
        match RomImportMode::parse(value) {
            Some(mode) => mode,
            None => {
                eprintln!("unsupported --import-mode: {value} (expected copy or symlink)");
                std::process::exit(2);
            }
        }
    } else {
        RomImportMode::Copy
    };

    let mut config = load_config();
    match import_rom_folder_and_configure_library(&mut config, source_dir, mode) {
        Ok(summary) => {
            save_config(&config);
            println!(
                "Imported {} NES ROM(s) with {} mode into {}",
                summary.imported,
                summary.mode.as_str(),
                summary.target_dir.display()
            );
            if summary.skipped_existing > 0 {
                println!(
                    "Skipped {} existing target file(s)",
                    summary.skipped_existing
                );
            }
            if summary.skipped_entries > 0 {
                println!("Skipped {} non-NES entry(s)", summary.skipped_entries);
            }
            std::process::exit(0);
        }
        Err(error) => {
            eprintln!(
                "ROM import failed for target {}: {}",
                default_rom_library_dir().display(),
                error
            );
            std::process::exit(1);
        }
    }
}

fn run_discover_roms_command(args: &[String]) -> ! {
    let config = if let Some(cfg_path) = option_value(args, "--config") {
        load_config_from_path(Path::new(cfg_path))
    } else {
        load_config()
    };
    let roots = if let Some(dir) = option_value(args, "--discover-roms") {
        let root = PathBuf::from(dir);
        if !root.is_dir() {
            eprintln!("discovery root is not a directory: {}", root.display());
            std::process::exit(1);
        }
        vec![root]
    } else {
        effective_manual_discovery_roots(&config)
    };
    let library_dir = default_rom_library_dir();
    let romdb = RomDatabase::new();
    let summary = run_discovery_scan(&roots, &library_dir, &romdb);
    println!(
        "ROM Discovery: scanned {} file(s), linked {} new, healed {}, already linked {}, skipped {} dismissed, {} broken link(s) in {}",
        summary.scanned_files,
        summary.newly_linked,
        summary.healed_links,
        summary.already_present,
        summary.skipped_dismissed,
        summary.broken_links,
        library_dir.display()
    );
    std::process::exit(0);
}

fn run_clean_broken_links_command() -> ! {
    let library_dir = default_rom_library_dir();
    let removed = prune_broken_links(&library_dir);
    println!(
        "Cleaned {} broken ROM link(s) from {}",
        removed,
        library_dir.display()
    );
    std::process::exit(0);
}

fn run_restore_dismissed_command() -> ! {
    let library_dir = default_rom_library_dir();
    let restored = restore_dismissed_roms(&library_dir);
    println!(
        "Cleared {} dismissed ROM record(s) in {}",
        restored,
        library_dir.display()
    );
    std::process::exit(0);
}

fn option_value<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .filter(|value| !value.starts_with("--"))
        .map(String::as_str)
}

#[derive(Clone, Copy, Default)]
struct InGamePadSignals {
    start_held: bool,
    select_held: bool,
    l_held: bool,
    r_held: bool,
    guide_held: bool,
}

#[allow(clippy::too_many_arguments)]
fn handle_input(
    window: &Window,
    bus: &mut Bus,
    gilrs: &mut Option<Gilrs>,
    frame_counter: u32,
    input_bindings: &InputBindings,
    stick_state_p1: &mut AnalogStickState,
    stick_state_p2: &mut AnalogStickState,
    p2_keyboard_active: &mut bool,
    netplay_connected: bool,
) -> InGamePadSignals {
    let turbo_active = (frame_counter / 2).is_multiple_of(2); // ~15Hz: ON 2 frames, OFF 2 frames

    let mut input_pair =
        keyboard_pair_from_minifb_keys(input_bindings, |key| window.is_key_down(key), turbo_active);
    let p2_turbo_down = [
        input_bindings.keyboard_p2.turbo_a.as_str(),
        input_bindings.keyboard_p2.turbo_b.as_str(),
    ]
    .iter()
    .any(|name| minifb_key_from_binding_name(name).is_some_and(|k| window.is_key_down(k)));
    if p2_turbo_down {
        *p2_keyboard_active = true;
    }
    let raw_arrows = DirectionalInput {
        up: window.is_key_down(Key::Up),
        down: window.is_key_down(Key::Down),
        left: window.is_key_down(Key::Left),
        right: window.is_key_down(Key::Right),
    };
    apply_single_player_arrow_fallback(
        &mut input_pair,
        input_bindings,
        raw_arrows,
        p2_keyboard_active,
        netplay_connected,
    );
    let mut l_trigger = false;
    let mut r_trigger = false;
    let mut guide_held = false;

    // Controllers - Poll gamepad events and read state
    if let Some(ref mut g) = gilrs {
        // Process pending events (required by gilrs)
        while let Some(_event) = g.next_event() {}

        // Get all connected gamepads
        let mut gp_iter = g.gamepads().filter(|(_, gp)| gp.is_connected());

        // Player 1 controller
        if let Some((_, gamepad)) = gp_iter.next() {
            let ctrl1 = &input_bindings.controller_p1;

            let polled = controller_state_from_gilrs_poll(
                ctrl1,
                |button| gamepad.is_pressed(button),
                gamepad.value(Axis::LeftStickX),
                gamepad.value(Axis::LeftStickY),
                stick_state_p1,
                turbo_active,
            );
            guide_held = gamepad.is_pressed(Button::Mode);
            input_pair.p1.merge(polled.state);
            l_trigger |= polled.left_trigger;
            r_trigger |= polled.right_trigger;
        }

        // Player 2 controller
        if let Some((_, gamepad)) = gp_iter.next() {
            let ctrl2 = &input_bindings.controller_p2;

            let polled = controller_state_from_gilrs_poll(
                ctrl2,
                |button| gamepad.is_pressed(button),
                gamepad.value(Axis::LeftStickX),
                gamepad.value(Axis::LeftStickY),
                stick_state_p2,
                turbo_active,
            );
            input_pair.p2.merge(polled.state);
        }
    }

    // Apply all input to joypads
    input_pair.apply_to_joypads(&mut bus.joypad1, &mut bus.joypad2);

    InGamePadSignals {
        start_held: input_pair.p1.start,
        select_held: input_pair.p1.select,
        l_held: l_trigger,
        r_held: r_trigger,
        guide_held,
    }
}

#[inline]
fn scale_pixel(pixel: u32, shade: u32) -> u32 {
    rgb(
        (((pixel >> 16) & 0xFF) * shade) >> 8,
        (((pixel >> 8) & 0xFF) * shade) >> 8,
        ((pixel & 0xFF) * shade) >> 8,
    )
}

#[inline]
fn blend_rgb_256(bg: u32, fg: u32, fg_cov: u32) -> u32 {
    let inv = 256 - fg_cov;
    let rb = ((((bg & 0x00FF00FF) * inv) + ((fg & 0x00FF00FF) * fg_cov)) >> 8) & 0x00FF00FF;
    let g = ((((bg >> 8) & 0xFF) * inv) + (((fg >> 8) & 0xFF) * fg_cov)) >> 8;
    rb | ((g & 0xFF) << 8)
}

#[cfg_attr(not(test), allow(dead_code))]
fn composite_screen_fast(
    result: &mut [u32],
    tv_frame_bg: &[u32],
    game_output: &[u32],
    screen_curve_table: &[u32],
    window_width: usize,
) {
    debug_assert!(screen_curve_table.len() >= SCREEN_W * SCREEN_H);
    debug_assert!(tv_frame_bg.len() >= (SCREEN_Y + SCREEN_H) * window_width);

    for dst_y in 0..SCREEN_H {
        let dst_row_start = (dst_y + SCREEN_Y) * window_width + SCREEN_X;
        let table_row_start = dst_y * SCREEN_W;
        for dst_x in 0..SCREEN_W {
            let src_idx = table_row_start + dst_x;
            let dst_idx = dst_row_start + dst_x;
            let sample = unsafe { *screen_curve_table.get_unchecked(src_idx) };
            let coverage = sample >> SCREEN_CURVE_COV_SHIFT;
            if coverage == 0 {
                unsafe {
                    *result.get_unchecked_mut(dst_idx) = *tv_frame_bg.get_unchecked(dst_idx);
                }
                continue;
            }
            let shade = sample & SCREEN_CURVE_SHADE_MASK;
            let pixel = unsafe { *game_output.get_unchecked(src_idx) };
            let shaded = if shade == 256 {
                pixel
            } else {
                scale_pixel(pixel, shade)
            };
            let out = if coverage >= 256 {
                shaded
            } else {
                let bg = unsafe { *tv_frame_bg.get_unchecked(dst_idx) };
                blend_rgb_256(bg, shaded, coverage)
            };
            unsafe {
                *result.get_unchecked_mut(dst_idx) = out;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ScreenCompositeCell {
    coverage: u16,
    shade: u16,
    thickness: u16,
    glare_base: u8,
    _pad: u8,
}

struct ScreenCompositeTable {
    cells: Vec<ScreenCompositeCell>,
    row_spans: Vec<(u16, u16)>,
}

fn build_screen_composite_table(
    screen_curve_table: &[u32],
    thickness_table: &[u16],
    glare_table: &[u8],
) -> ScreenCompositeTable {
    const CORNER_R: usize = SCREEN_CURVE_CORNER_R;
    const CORNER_R_SQ: usize = CORNER_R * CORNER_R;
    let corner_x_max = SCREEN_W - CORNER_R;
    let corner_y_max = SCREEN_H - CORNER_R;
    let total = SCREEN_W * SCREEN_H;
    let mut cells = Vec::with_capacity(total);
    let mut row_spans = Vec::with_capacity(SCREEN_H);

    for y in 0..SCREEN_H {
        let in_top = y < CORNER_R;
        let in_bottom = y >= corner_y_max;
        let mut first_active = usize::MAX;
        let mut last_active = 0usize;

        for x in 0..SCREEN_W {
            let idx = y * SCREEN_W + x;
            let sample = screen_curve_table[idx];
            let coverage = (sample >> SCREEN_CURVE_COV_SHIFT) as u16;
            let shade = (sample & SCREEN_CURVE_SHADE_MASK) as u16;

            let in_corner_skip = if (in_top || in_bottom) && (x < CORNER_R || x >= corner_x_max) {
                let cx = if x < CORNER_R {
                    CORNER_R
                } else {
                    SCREEN_W - 1 - CORNER_R
                };
                let cy = if in_top {
                    CORNER_R
                } else {
                    SCREEN_H - 1 - CORNER_R
                };
                sq_dist(x, y, cx, cy) > CORNER_R_SQ
            } else {
                false
            };

            let thickness = if in_corner_skip {
                u16::MAX
            } else {
                thickness_table[idx]
            };

            if coverage > 0 || thickness != u16::MAX {
                if first_active == usize::MAX {
                    first_active = x;
                }
                last_active = x;
            }

            cells.push(ScreenCompositeCell {
                coverage,
                shade,
                thickness,
                glare_base: glare_table[idx],
                _pad: 0,
            });
        }

        if first_active == usize::MAX {
            row_spans.push((0, 0));
        } else {
            row_spans.push((first_active as u16, (last_active + 1) as u16));
        }
    }

    ScreenCompositeTable { cells, row_spans }
}

#[allow(clippy::too_many_arguments)]
fn composite_screen_with_glass(
    result: &mut [u32],
    tv_frame_bg: &[u32],
    game_output: &[u32],
    comp_table: &ScreenCompositeTable,
    window_width: usize,
    glass_intensity: u8,
    apply_glass: bool,
) {
    debug_assert!(comp_table.cells.len() >= SCREEN_W * SCREEN_H);
    debug_assert!(tv_frame_bg.len() >= (SCREEN_Y + SCREEN_H) * window_width);

    let intensity_factor = glass_intensity as u32;
    let tint_strength = intensity_factor * 10 / 100;
    let do_glass = apply_glass && intensity_factor > 0;
    let apply_tint = tint_strength > 1;

    for dst_y in 0..SCREEN_H {
        let dst_row_start = (dst_y + SCREEN_Y) * window_width + SCREEN_X;
        let table_row_start = dst_y * SCREEN_W;
        let (span_start, span_end) = unsafe { *comp_table.row_spans.get_unchecked(dst_y) };
        let x_start = span_start as usize;
        let x_end = span_end as usize;

        if x_start >= x_end {
            result[dst_row_start..dst_row_start + SCREEN_W]
                .copy_from_slice(&tv_frame_bg[dst_row_start..dst_row_start + SCREEN_W]);
            continue;
        }
        if x_start > 0 {
            result[dst_row_start..dst_row_start + x_start]
                .copy_from_slice(&tv_frame_bg[dst_row_start..dst_row_start + x_start]);
        }
        if x_end < SCREEN_W {
            result[dst_row_start + x_end..dst_row_start + SCREEN_W]
                .copy_from_slice(&tv_frame_bg[dst_row_start + x_end..dst_row_start + SCREEN_W]);
        }

        for dst_x in x_start..x_end {
            let src_idx = table_row_start + dst_x;
            let dst_idx = dst_row_start + dst_x;
            let cell = unsafe { *comp_table.cells.get_unchecked(src_idx) };
            let coverage = cell.coverage as u32;

            let mut out = if coverage == 0 {
                unsafe { *tv_frame_bg.get_unchecked(dst_idx) }
            } else {
                let shade = cell.shade as u32;
                let pixel = unsafe { *game_output.get_unchecked(src_idx) };
                let shaded = if shade == 256 {
                    pixel
                } else {
                    scale_pixel(pixel, shade)
                };
                if coverage >= 256 {
                    shaded
                } else {
                    let bg = unsafe { *tv_frame_bg.get_unchecked(dst_idx) };
                    blend_rgb_256(bg, shaded, coverage)
                }
            };

            if do_glass && cell.thickness != u16::MAX {
                let mut r = (out >> 16) & 0xFF;
                let mut g = (out >> 8) & 0xFF;
                let mut b = out & 0xFF;

                let grey = ((r + g + b) * 171) >> 9;

                if apply_tint {
                    let thickness = 256 + cell.thickness as u32;
                    let tint = (tint_strength * thickness) >> 8;

                    r += (grey.saturating_sub(r) * tint * 205) >> 13;
                    g += (grey.saturating_sub(g) * tint * 182) >> 13;
                    b = b.saturating_sub((tint * 171) >> 9);
                }

                let glare_base = cell.glare_base as u32;
                let dark_mask = 224_u32.saturating_sub(grey);
                let glare = (glare_base * intensity_factor * dark_mask * dark_mask) >> 22;
                r = (r + glare).min(255);
                g = (g + glare + ((glare * 4) >> 7)).min(255);
                b = (b + glare + ((glare * 11) >> 7)).min(255);

                out = (r << 16) | (g << 8) | b;
            }

            unsafe {
                *result.get_unchecked_mut(dst_idx) = out;
            }
        }
    }
}

#[inline]
fn smoothstep_f64(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn studio_softbox_sdf(ux: f64, uy: f64) -> (f64, f64, f64) {
    // Angled upper-left studio softbox / clerestory window in reflected ray space.
    let ux0 = -0.82_f64;
    let uy0 = -1.20_f64;
    let ang = 24.0_f64.to_radians();
    let (sa, ca) = ang.sin_cos();
    let dx = ux - ux0;
    let dy = uy - uy0;
    let lx = dx * ca + dy * sa;
    let ly = -dx * sa + dy * ca;
    let hw = 0.54_f64;
    let hh = 1.22_f64;
    let corner_r = 0.08_f64;
    let qx = lx.abs() - (hw - corner_r);
    let qy = ly.abs() - (hh - corner_r);
    let sdf = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - corner_r;
    (sdf, lx, ly)
}

fn build_glare_table() -> Vec<u8> {
    let mut table = vec![0u8; SCREEN_W * SCREEN_H];
    let half_w = SCREEN_W as f64 * 0.5;
    let half_h = SCREEN_H as f64 * 0.5;

    for y in 0..SCREEN_H {
        let win_y = SCREEN_Y as f32 + y as f32 + 0.5;
        let ny = ((y as f64 + 0.5) / half_h) - 1.0;
        for x in 0..SCREEN_W {
            let win_x = SCREEN_X as f32 + x as f32 + 0.5;
            let (d_px, sdx, sdy) = crt_tube_sdf_and_grad(win_x, win_y);
            if d_px >= -0.6 {
                table[y * SCREEN_W + x] = 0;
                continue;
            }

            let nx = ((x as f64 + 0.5) / half_w) - 1.0;
            let r2 = nx * nx + ny * ny;
            let inner_d = (-d_px).max(0.0) as f64;

            // Bezel gasket overhang occludes grazing reflection right at the lip seam.
            let gasket_ao = smoothstep_f64(0.6, 5.2, inner_d);

            // 3D convex bulb normal steepened along a 34px perimeter meniscus bevel.
            let gx_dome = nx * 0.42 * (1.0 + 0.14 * r2);
            let gy_dome = ny * 0.36 * (1.0 + 0.14 * r2);
            let bevel_t = ((34.0 - inner_d) / 34.0).clamp(0.0, 1.0);
            let bevel_slope = bevel_t * bevel_t * 0.50;
            let norm_x_raw = gx_dome + sdx as f64 * bevel_slope;
            let norm_y_raw = gy_dome + sdy as f64 * bevel_slope;
            let n_inv = 1.0 / (norm_x_raw * norm_x_raw + norm_y_raw * norm_y_raw + 1.0).sqrt();
            let norm_x = norm_x_raw * n_inv;
            let norm_y = norm_y_raw * n_inv;
            let norm_z = n_inv;

            // View vector V from viewer toward curved glass pixel, and reflected ray R.
            let vx_raw = -nx * 0.16;
            let vy_raw = -ny * 0.14;
            let v_inv = 1.0 / (vx_raw * vx_raw + vy_raw * vy_raw + 1.0).sqrt();
            let vx = vx_raw * v_inv;
            let vy = vy_raw * v_inv;
            let vz = v_inv;

            let ndotv = (norm_x * vx + norm_y * vy + norm_z * vz).clamp(0.0, 1.0);
            let rx = 2.0 * ndotv * norm_x - vx;
            let ry = 2.0 * ndotv * norm_y - vy;
            let rz = 2.0 * ndotv * norm_z - vz;
            // Softly bounded room-dome projection prevents steep meniscus rays exploding.
            let denom = rz.max(0.25) + 0.18;
            let ux = rx / denom;
            let uy = ry / denom;

            // Schlick Fresnel curve for thick ~12mm CRT leaded glass.
            let one_minus = 1.0 - ndotv;
            let fresnel = 0.043 + 0.957 * one_minus.powi(4);

            // Primary curved softbox reflection with optical penumbra and subtle diffuser crossbars.
            let (sdf_primary, lx, ly) = studio_softbox_sdf(ux, uy);
            let softbox_mask = 1.0 - smoothstep_f64(-0.045, 0.055, sdf_primary);
            let softbox_grad = (0.36 + (-uy - 0.18) * 0.42).clamp(0.36, 1.05);
            let mullion_v = 1.0 - 0.09 * (-(((lx + 0.05) / 0.048).powi(2))).exp();
            let mullion_h = 1.0 - 0.09 * (-(((ly - 0.28) / 0.052).powi(2))).exp();
            let softbox = softbox_mask * softbox_grad * mullion_v * mullion_h * 78.0;

            // Thick-glass inner-surface secondary reflection shifted by parallax offset.
            let (sdf_inner, _, _) = studio_softbox_sdf(ux + 0.040, uy + 0.034);
            let inner_mask = 1.0 - smoothstep_f64(-0.045, 0.055, sdf_inner);
            let inner_ghost = inner_mask * softbox_grad * 78.0 * 0.16;

            // 3D grazing meniscus Fresnel rim sheen around the curved bulb collar.
            let dir_bias = (0.68 - 0.22 * norm_y - 0.10 * norm_x).clamp(0.40, 1.0);
            let rim_t = ((28.0 - inner_d) / 28.0).clamp(0.0, 1.0);
            let meniscus_rim = rim_t * rim_t * (1.0 - ndotv) * dir_bias * 90.0;

            // Continuous studio ceiling gradient and broad ring-free lower room bounce.
            let ceiling = (fresnel * (0.52 - 0.46 * norm_y).max(0.0) * 24.0
                + (-0.12 - uy).max(0.0) * 4.5)
                .min(20.0);
            let bounce =
                3.5 * smoothstep_f64(-0.5, 0.9, uy) * (0.65 + 0.35 * smoothstep_f64(-0.8, 0.8, ux));

            let mut ghash = (x as u32)
                .wrapping_mul(2_246_822_519)
                .wrapping_add((y as u32).wrapping_mul(3_266_489_917));
            ghash = (ghash ^ (ghash >> 15)).wrapping_mul(668_265_263);
            let dither = ((ghash >> 24) as f64 / 255.0) - 0.5;

            let total = ((softbox + inner_ghost + meniscus_rim + ceiling + bounce) * gasket_ao
                + dither)
                .clamp(0.0, 140.0) as u8;
            table[y * SCREEN_W + x] = total;
        }
    }
    table
}

// Enhanced glass overlay: tint + specular glare for realistic CRT glass
fn build_glass_thickness_table() -> Vec<u16> {
    let mut table = vec![0u16; SCREEN_W * SCREEN_H];
    for y in 0..SCREEN_H {
        let win_y = SCREEN_Y as f32 + y as f32 + 0.5;
        let fy = (y as f64 / SCREEN_H as f64) * 2.0 - 1.0;
        for x in 0..SCREEN_W {
            let win_x = SCREEN_X as f32 + x as f32 + 0.5;
            let d_px = crt_tube_sdf_px(win_x, win_y);
            if d_px >= 0.0 {
                table[y * SCREEN_W + x] = u16::MAX;
                continue;
            }
            let fx = (x as f64 / SCREEN_W as f64) * 2.0 - 1.0;
            let radial = (fx * fx * 0.45 + fy * fy * 0.55).sqrt().clamp(0.0, 1.4);
            let edge_ring = ((42.0 + d_px as f64).max(0.0) / 42.0).clamp(0.0, 1.0);
            let thickness = (radial * 150.0 + edge_ring * 106.0).clamp(0.0, 256.0) as u16;
            table[y * SCREEN_W + x] = thickness;
        }
    }
    table
}

fn build_ghost_alpha_table(glass_intensity: u8) -> Vec<u8> {
    let mut table = vec![0u8; SCREEN_W * SCREEN_H];
    if glass_intensity < 20 {
        return table;
    }
    let base_alpha = ((glass_intensity as f64) - 20.0) * 16.0 / 80.0;
    if base_alpha <= 0.0 {
        return table;
    }

    for y in 0..SCREEN_H {
        let fy = ((y as f64 / SCREEN_H as f64) * 2.0 - 1.0).abs();
        let edge_boost_y = (1.0 + (fy - 0.4).max(0.0) * 2.0).min(2.5);
        for x in 0..SCREEN_W {
            let fx = ((x as f64 / SCREEN_W as f64) * 2.0 - 1.0).abs();
            let edge_boost_x = (1.0 + (fx - 0.4).max(0.0) * 2.0).min(2.5);
            let local_alpha = base_alpha * (edge_boost_x + edge_boost_y) / 2.0;
            table[y * SCREEN_W + x] = (local_alpha as u8).min(40);
        }
    }
    table
}

/// Combined glass effects: tint + specular glare + internal ghost reflection.
/// Single pass over the screen area — eliminates one full buffer traversal.
#[cfg_attr(not(test), allow(dead_code))]
#[allow(clippy::too_many_arguments)]
fn apply_glass_effects(
    buffer: &mut [u32],
    ghost_source: &[u32],
    glare_table: &[u8],
    thickness_table: &[u16],
    ghost_alpha_table: &[u8],
    window_width: usize,
    glass_intensity: u8,
    do_ghost: bool,
    ghost_stride: usize,
) {
    if glass_intensity == 0 {
        return;
    }

    const CORNER_R: usize = SCREEN_CURVE_CORNER_R;
    let intensity_factor = glass_intensity as u32;
    let tint_strength = intensity_factor * 10 / 100;
    let corner_x_max = SCREEN_W - CORNER_R;
    let corner_y_max = SCREEN_H - CORNER_R;
    let ghost_shift_x: usize = 3;
    let ghost_shift_y: usize = 2;
    let ghost_h = SCREEN_H.saturating_sub(ghost_shift_y);
    let ghost_w = SCREEN_W.saturating_sub(ghost_shift_x);

    // Monomorphize on do_ghost so compiler eliminates dead ghost code
    if do_ghost {
        glass_inner_loop(
            buffer,
            ghost_source,
            glare_table,
            thickness_table,
            ghost_alpha_table,
            window_width,
            intensity_factor,
            tint_strength,
            true,
            corner_x_max,
            corner_y_max,
            ghost_shift_x,
            ghost_shift_y,
            ghost_h,
            ghost_w,
            ghost_stride,
        );
    } else {
        glass_inner_loop(
            buffer,
            ghost_source,
            glare_table,
            thickness_table,
            ghost_alpha_table,
            window_width,
            intensity_factor,
            tint_strength,
            false,
            corner_x_max,
            corner_y_max,
            ghost_shift_x,
            ghost_shift_y,
            ghost_h,
            ghost_w,
            ghost_stride,
        );
    }
}

/// Per-pixel CA shift offsets, precomputed once at startup (or when glass_intensity changes).
/// Each entry: (shift_x, shift_y) as i16 in sub-pixel units.
/// Positive shift means red channel shifts outward, blue inward (or vice-versa).
struct CaTable {
    /// For each pixel index (y * width + x): (shift_x, shift_y) in pixels (i16).
    shifts: Vec<(i16, i16)>,
    row_spans: Vec<(u16, u16)>,
    has_shifts: bool,
}

fn build_ca_table(width: usize, height: usize, glass_intensity: u8) -> CaTable {
    let intensity_factor = glass_intensity as f64 / 100.0;
    let cx = width as f64 / 2.0;
    let cy = height as f64 / 2.0;
    let max_shift = 1.5; // max pixel shift at full intensity at edges
    let mut shifts = vec![(0i16, 0i16); width * height];
    let mut row_spans = Vec::with_capacity(height);
    let mut has_shifts = false;

    for y in 0..height {
        let mut first_x = usize::MAX;
        let mut last_x = 0usize;
        for x in 0..width {
            let dx = (x as f64 - cx) / cx; // normalized -1..1
            let dy = (y as f64 - cy) / cy;
            let edge_sq = (dx * dx + dy * dy).min(1.0);
            let edge_factor = edge_sq.sqrt();

            if edge_factor > 0.85 {
                let strength = ((edge_factor - 0.85) / 0.15).min(1.0) * intensity_factor;
                let sx = (dx * edge_factor * max_shift * strength) as i16;
                let sy = (dy * edge_factor * max_shift * strength) as i16;
                if sx != 0 || sy != 0 {
                    shifts[y * width + x] = (sx, sy);
                    has_shifts = true;
                    if first_x == usize::MAX {
                        first_x = x;
                    }
                    last_x = x;
                }
            }
        }
        if first_x == usize::MAX {
            row_spans.push((0, 0));
        } else {
            row_spans.push((first_x as u16, (last_x + 1) as u16));
        }
    }

    CaTable {
        shifts,
        row_spans,
        has_shifts,
    }
}

fn build_ca_table_for_signal(
    width: usize,
    height: usize,
    glass_intensity: u8,
    signal_mode: CrtSignalMode,
) -> CaTable {
    let (edge_start, max_shift, base_floor) = match signal_mode {
        CrtSignalMode::RgbPvm | CrtSignalMode::SVideo => {
            return build_ca_table(width, height, glass_intensity);
        }
        CrtSignalMode::NtscComposite => (0.72, 1.35 + 0.8 * (glass_intensity as f64 / 100.0), 0.65),
        CrtSignalMode::RfChannel3 => (0.62, 1.9 + 1.0 * (glass_intensity as f64 / 100.0), 0.75),
    };
    let intensity_factor = base_floor + (1.0 - base_floor) * (glass_intensity as f64 / 100.0);
    let cx = width as f64 / 2.0;
    let cy = height as f64 / 2.0;
    let inv_edge_range = 1.0 / (1.0 - edge_start);
    let mut shifts = vec![(0i16, 0i16); width * height];
    let mut row_spans = Vec::with_capacity(height);
    let mut has_shifts = false;

    for y in 0..height {
        let mut first_x = usize::MAX;
        let mut last_x = 0usize;
        for x in 0..width {
            let dx = (x as f64 - cx) / cx;
            let dy = (y as f64 - cy) / cy;
            let edge_sq = (dx * dx + dy * dy).min(1.0);
            let edge_factor = edge_sq.sqrt();
            if edge_factor > edge_start {
                let strength =
                    ((edge_factor - edge_start) * inv_edge_range).min(1.0) * intensity_factor;
                let sx = (dx * edge_factor * max_shift * strength) as i16;
                let sy = (dy * edge_factor * max_shift * strength) as i16;
                if sx != 0 || sy != 0 {
                    shifts[y * width + x] = (sx, sy);
                    has_shifts = true;
                    if first_x == usize::MAX {
                        first_x = x;
                    }
                    last_x = x;
                }
            }
        }
        if first_x == usize::MAX {
            row_spans.push((0, 0));
        } else {
            row_spans.push((first_x as u16, (last_x + 1) as u16));
        }
    }

    CaTable {
        shifts,
        row_spans,
        has_shifts,
    }
}

#[allow(clippy::too_many_arguments)]
fn execute_crt_display_pipeline(
    source_256x240: &[u32],
    padded_crt_input: &mut Vec<u32>,
    analog_padded_512: &mut Vec<u32>,
    crt_buffer: &mut Vec<u32>,
    ca_temp: &mut Vec<u32>,
    crt_glow_scratch: &mut CrtGlowScratch,
    vignette_table: &[u16],
    pdt: &PackedDistortionTable,
    crt_cfg: &CrtConfig,
    mask_tile: &[(u16, u16, u16)],
    ca_table: &CaTable,
    glass_intensity: u8,
    crt_enabled: bool,
    is_menu: bool,
    crop_left_8: bool,
    frame_phase: u32,
    mut stage_timings: Option<(&mut u32, &mut u32)>,
) {
    let t_crt = if stage_timings.is_some() {
        Some(std::time::Instant::now())
    } else {
        None
    };
    if crt_enabled {
        crt_filter_signal_packed(
            source_256x240,
            padded_crt_input,
            analog_padded_512,
            crt_buffer,
            vignette_table,
            pdt,
            crt_cfg,
            mask_tile,
            frame_phase,
            is_menu,
        );
    } else {
        scale_simple_cropped(source_256x240, crt_buffer, crop_left_8);
    }
    if let (Some(t), Some((crt_us, _))) = (t_crt, stage_timings.as_mut()) {
        **crt_us = t.elapsed().as_micros() as u32;
    }

    let t_bloom = if stage_timings.is_some() {
        Some(std::time::Instant::now())
    } else {
        None
    };
    if crt_enabled {
        apply_phosphor_bloom(
            crt_buffer,
            SCREEN_W,
            SCREEN_H,
            crt_cfg.phosphor_warmth as u32,
        );
        apply_crt_halation_glow(crt_buffer, crt_glow_scratch, crt_cfg.glow_intensity);
        let allow_ca = ca_table.has_shifts
            && (glass_intensity > 30
                || matches!(
                    crt_cfg.signal_mode,
                    CrtSignalMode::NtscComposite | CrtSignalMode::RfChannel3
                ));
        if !is_menu && allow_ca {
            apply_chromatic_aberration(ca_temp, crt_buffer, ca_table, SCREEN_W, SCREEN_H);
            std::mem::swap(crt_buffer, ca_temp);
        }
    }
    if let (Some(t), Some((_, bloom_us))) = (t_bloom, stage_timings) {
        *bloom_us = t.elapsed().as_micros() as u32;
    }
}

// Optimized: Use unsafe for bounds-checked accesses, inline function
#[inline]
fn apply_chromatic_aberration(
    buffer: &mut [u32],
    source: &[u32],
    ca_table: &CaTable,
    width: usize,
    height: usize,
) {
    if !ca_table.has_shifts {
        let total = width * height;
        buffer[..total].copy_from_slice(&source[..total]);
        return;
    }

    let w = width as i32;
    let h = height as i32;

    for y in 0..height {
        let row = y * width;
        let (span_start, span_end) = unsafe { *ca_table.row_spans.get_unchecked(y) };
        let x_start = span_start as usize;
        let x_end = span_end as usize;

        if x_start >= x_end {
            buffer[row..row + width].copy_from_slice(&source[row..row + width]);
            continue;
        }
        if x_start > 0 {
            buffer[row..row + x_start].copy_from_slice(&source[row..row + x_start]);
        }
        if x_end < width {
            buffer[row + x_end..row + width].copy_from_slice(&source[row + x_end..row + width]);
        }

        for x in x_start..x_end {
            let (sx, sy) = unsafe { *ca_table.shifts.get_unchecked(row + x) };
            if sx == 0 && sy == 0 {
                unsafe {
                    *buffer.get_unchecked_mut(row + x) = *source.get_unchecked(row + x);
                }
                continue;
            }

            let r_x = ((x as i32) - sx as i32).clamp(0, w - 1) as usize;
            let r_y = ((y as i32) - sy as i32).clamp(0, h - 1) as usize;
            let b_x = ((x as i32) + sx as i32).clamp(0, w - 1) as usize;
            let b_y = ((y as i32) + sy as i32).clamp(0, h - 1) as usize;

            let r = unsafe { (*source.get_unchecked(r_y * width + r_x) >> 16) & 0xFF };
            let g = unsafe { (*source.get_unchecked(row + x) >> 8) & 0xFF };
            let b = unsafe { *source.get_unchecked(b_y * width + b_x) & 0xFF };

            unsafe {
                *buffer.get_unchecked_mut(row + x) = (r << 16) | (g << 8) | b;
            }
        }
    }
}

/// Read joypad state as a byte (bit layout: A=0, B=1, Select=2, Start=3, Up=4, Down=5, Left=6, Right=7)
fn joypad_to_byte(bus: &Bus, player: u8) -> u8 {
    let jp = if player == 1 {
        &bus.joypad1
    } else {
        &bus.joypad2
    };
    let mut b: u8 = 0;
    if jp.get_button(JoypadButton::A) {
        b |= 0x01;
    }
    if jp.get_button(JoypadButton::B) {
        b |= 0x02;
    }
    if jp.get_button(JoypadButton::Select) {
        b |= 0x04;
    }
    if jp.get_button(JoypadButton::Start) {
        b |= 0x08;
    }
    if jp.get_button(JoypadButton::Up) {
        b |= 0x10;
    }
    if jp.get_button(JoypadButton::Down) {
        b |= 0x20;
    }
    if jp.get_button(JoypadButton::Left) {
        b |= 0x40;
    }
    if jp.get_button(JoypadButton::Right) {
        b |= 0x80;
    }
    b
}

/// Apply a byte of button state onto a joypad
fn byte_to_joypad(bus: &mut Bus, player: u8, buttons: u8) {
    let jp = if player == 1 {
        &mut bus.joypad1
    } else {
        &mut bus.joypad2
    };
    jp.set_button_pressed(JoypadButton::A, buttons & 0x01 != 0);
    jp.set_button_pressed(JoypadButton::B, buttons & 0x02 != 0);
    jp.set_button_pressed(JoypadButton::Select, buttons & 0x04 != 0);
    jp.set_button_pressed(JoypadButton::Start, buttons & 0x08 != 0);
    jp.set_button_pressed(JoypadButton::Up, buttons & 0x10 != 0);
    jp.set_button_pressed(JoypadButton::Down, buttons & 0x20 != 0);
    jp.set_button_pressed(JoypadButton::Left, buttons & 0x40 != 0);
    jp.set_button_pressed(JoypadButton::Right, buttons & 0x80 != 0);
}

/// Get the recordings directory: ~/.nes-emulator/recordings/
fn recordings_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var("USERPROFILE")
            .ok()
            .map(|p| PathBuf::from(p).join(".nes-emulator").join("recordings"))
    }
    #[cfg(not(windows))]
    {
        std::env::var("HOME")
            .ok()
            .map(|p| PathBuf::from(p).join(".nes-emulator").join("recordings"))
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Performance overlay helpers
// ─────────────────────────────────────────────────────────────────────────────

/// Write the basic overlay line into `buf` without allocating.
/// Format: `"FPS:60 16.7ms"`
fn fmt_basic_line(buf: &mut String, fps: u32, frame_ms: f32) {
    use std::fmt::Write;
    buf.clear();
    let _ = write!(buf, "FPS:{fps} {frame_ms:.1}ms");
}

/// Write the detailed stage breakdown into `buf` without allocating.
/// Format: `"C:1234 B:567 CS:234 GL:891"` (all values in µs)
fn fmt_detail_line(buf: &mut String, snap: &PerfSnapshot) {
    use std::fmt::Write;
    buf.clear();
    let _ = write!(
        buf,
        "C:{} B:{} CS:{} GL:{}",
        snap.crt_us, snap.bloom_us, snap.composite_us, snap.glass_us,
    );
}

/// Chooses the y-position for the Basic FPS row.
///
/// When the rewind bar is visible, move the FPS line down one row so both
/// overlays remain readable.
fn perf_basic_overlay_y(has_rewind_bar: bool) -> usize {
    SCREEN_Y + if has_rewind_bar { 28 } else { 10 }
}

/// Chooses the y-position for the Detailed metrics row.
///
/// REC/PLAY already occupies the second overlay row, so Detailed metrics move
/// down one line when that transport HUD is visible.
fn perf_detail_overlay_y(has_transport_hud: bool) -> usize {
    SCREEN_Y + if has_transport_hud { 58 } else { 34 }
}

/// Starting y-position for the top-right achievement toast stack.
/// Shifts below the perf FPS line when both rewind and perf overlays are visible.
fn achievement_toast_start_y(has_rewind_bar: bool, perf_visible: bool) -> usize {
    SCREEN_Y
        + if has_rewind_bar && perf_visible {
            56
        } else {
            46
        }
}

/// True when a window pixel falls inside the curved CRT glass aperture so HUD
/// backing boxes never bleed into the inner bezel corners.
#[inline]
fn hud_box_in_crt(x: usize, y: usize) -> bool {
    crt_tube_sdf_px(x as f32 + 0.5, y as f32 + 0.5) < 0.0
}

// ─────────────────────────────────────────────────────────────────────────────
// Unit tests
// ─────────────────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    fn make_state_test_bus() -> Bus {
        let mut rom = vec![0u8; 16 + 16384 + 8192];
        rom[0] = 0x4E;
        rom[1] = 0x45;
        rom[2] = 0x53;
        rom[3] = 0x1A;
        rom[4] = 1;
        rom[5] = 1;
        Bus::new(Cartridge::new(&rom).expect("test ROM should load"))
    }

    fn save_state_bytes_for_test(bus: &Bus, cpu: &Cpu) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(b"NESSAV02");
        let cpu_state = cpu.save_state();
        data.extend_from_slice(&(cpu_state.len() as u32).to_le_bytes());
        data.extend(cpu_state);
        let bus_state = bus.save_state();
        data.extend_from_slice(&(bus_state.len() as u32).to_le_bytes());
        data.extend(bus_state);
        data
    }

    #[test]
    fn load_state_from_bytes_restores_v02_state() {
        let mut source_bus = make_state_test_bus();
        source_bus.cpu_write(0x0000, 0x42);
        let mut source_cpu = Cpu::new();
        source_cpu.a = 0x99;
        source_cpu.pc = 0x1234;
        let data = save_state_bytes_for_test(&source_bus, &source_cpu);

        let mut target_bus = make_state_test_bus();
        let mut target_cpu = Cpu::new();

        assert!(load_state_from_bytes(
            &mut target_bus,
            &mut target_cpu,
            &data
        ));
        assert_eq!(target_bus.cpu_read(0x0000), 0x42);
        assert_eq!(target_cpu.a, 0x99);
        assert_eq!(target_cpu.pc, 0x1234);
    }

    #[test]
    fn load_state_from_bytes_rejects_truncated_cpu_payload_without_panic() {
        let mut data = Vec::new();
        data.extend_from_slice(b"NESSAV02");
        data.extend_from_slice(&2u32.to_le_bytes());
        data.push(0xAA);

        let mut bus = make_state_test_bus();
        let mut cpu = Cpu::new();
        cpu.a = 0x42;

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            load_state_from_bytes(&mut bus, &mut cpu, &data)
        }));

        assert!(result.is_ok(), "truncated save state should not panic");
        assert!(!result.unwrap(), "truncated CPU payload should be rejected");
        assert_eq!(cpu.a, 0x42);
    }

    #[test]
    fn load_state_from_bytes_rejects_truncated_bus_payload_without_panic() {
        let bus_source = make_state_test_bus();
        let cpu_source = Cpu::new();
        let cpu_state = cpu_source.save_state();
        let mut data = Vec::new();
        data.extend_from_slice(b"NESSAV02");
        data.extend_from_slice(&(cpu_state.len() as u32).to_le_bytes());
        data.extend(cpu_state);
        data.extend_from_slice(&64u32.to_le_bytes());
        data.extend_from_slice(&bus_source.save_state()[..8]);

        let mut bus = make_state_test_bus();
        let mut cpu = Cpu::new();

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            load_state_from_bytes(&mut bus, &mut cpu, &data)
        }));

        assert!(result.is_ok(), "truncated save state should not panic");
        assert!(!result.unwrap(), "truncated bus payload should be rejected");
    }

    /// Helper: compute scan_muls from scanline_intensity (mirrors crt_filter logic).
    fn make_scan_muls(scanline_intensity: u8) -> [u32; 4] {
        let si = scanline_intensity as u32;
        [
            255,
            255 - (si * 15 / 100),
            255 - (si * 25 / 100),
            255 - si.min(255) * 55 / 100,
        ]
    }

    // ── TEST 1: sv_table has the correct number of entries ──────────────────
    #[test]
    fn sv_table_correct_size() {
        let vignette = build_vignette_table_with_strength(20);
        let sv = build_sv_table(&vignette, 40);
        assert_eq!(
            sv.len(),
            SCREEN_W * SCREEN_H,
            "sv_table must have exactly SCREEN_W * SCREEN_H entries"
        );
    }

    // ── TEST 2: sv_table matches (scan_mul * vig) >> 8 at sampled pixels ───
    #[test]
    fn sv_table_matches_old_formula_sampled() {
        let strength: u8 = 20;
        let scanline_intensity: u8 = 40;
        let vignette = build_vignette_table_with_strength(strength);
        let sv = build_sv_table(&vignette, scanline_intensity);
        let scan_muls = make_scan_muls(scanline_intensity);

        // Sample pixels across all 4 scanline phases and various x positions
        let right = SCREEN_W - 1;
        let mid_x = SCREEN_W / 2;
        let bottom = SCREEN_H - 1;
        let samples: &[(usize, usize)] = &[
            (0, 0),
            (0, mid_x.saturating_sub(1)),
            (0, right),
            (1, 0),
            (1, 200.min(right)),
            (1, right),
            (2, 0),
            (2, mid_x),
            (2, right),
            (3, 0),
            (3, bottom),
            (3, right),
            (100.min(bottom), 300.min(right)),
            (240.min(bottom), 500.min(right)),
            (400.min(bottom), 0),
            (bottom, right),
        ];
        for &(dst_y, dst_x) in samples {
            let idx = dst_y * SCREEN_W + dst_x;
            let vig = vignette[idx] as u32;
            let scan_mul = scan_muls[dst_y % 4];
            let expected = ((scan_mul * vig) >> 8) as u8;
            assert_eq!(
                sv[idx], expected,
                "sv_table mismatch at ({dst_y}, {dst_x}): got {}, expected {expected}",
                sv[idx]
            );
        }
    }

    // ── TEST 3: sv_table exhaustive at scanline_intensity = 0 ───────────────
    // When si=0, all scan_muls are 255; sv = (255 * vig) >> 8.
    #[test]
    fn sv_table_zero_intensity_exhaustive() {
        let vignette = build_vignette_table_with_strength(30);
        let sv = build_sv_table(&vignette, 0);
        let scan_muls = make_scan_muls(0);

        for idx in 0..SCREEN_W * SCREEN_H {
            let dst_y = idx / SCREEN_W;
            let vig = vignette[idx] as u32;
            let scan_mul = scan_muls[dst_y % 4];
            let expected = ((scan_mul * vig) >> 8) as u8;
            assert_eq!(sv[idx], expected, "mismatch at idx {idx}");
        }
    }

    // ── TEST 4: sv_table at max scanline intensity (100) ────────────────────
    #[test]
    fn sv_table_max_intensity_sampled() {
        let vignette = build_vignette_table_with_strength(50);
        let sv = build_sv_table(&vignette, 100);
        let scan_muls = make_scan_muls(100);

        for dst_y in [
            0usize,
            1,
            2,
            3,
            SCREEN_H - 4,
            SCREEN_H - 3,
            SCREEN_H - 2,
            SCREEN_H - 1,
        ] {
            for dst_x in [0usize, 1, SCREEN_W / 2, SCREEN_W - 2, SCREEN_W - 1] {
                let idx = dst_y * SCREEN_W + dst_x;
                let vig = vignette[idx] as u32;
                let scan_mul = scan_muls[dst_y % 4];
                let expected = ((scan_mul * vig) >> 8) as u8;
                assert_eq!(
                    sv[idx], expected,
                    "sv_table max-intensity mismatch at ({dst_y}, {dst_x})"
                );
            }
        }
    }

    // ── TEST: PerfOverlayLevel cycling ──────────────────────────────────────
    #[test]
    fn perf_overlay_level_cycles_correctly() {
        assert_eq!(
            PerfOverlayLevel::Off.next(),
            PerfOverlayLevel::Basic,
            "Off -> Basic"
        );
        assert_eq!(
            PerfOverlayLevel::Basic.next(),
            PerfOverlayLevel::Detailed,
            "Basic -> Detailed"
        );
        assert_eq!(
            PerfOverlayLevel::Detailed.next(),
            PerfOverlayLevel::Off,
            "Detailed -> Off (wraps)"
        );
        // Full round-trip
        let level = PerfOverlayLevel::Off;
        let level = level.next(); // Basic
        let level = level.next(); // Detailed
        let level = level.next(); // Off again
        assert_eq!(level, PerfOverlayLevel::Off, "three cycles returns to Off");
    }

    // ── TEST: fmt_basic_line formatting and string reuse ────────────────────
    #[test]
    fn fmt_basic_line_correct() {
        let mut buf = String::new();
        fmt_basic_line(&mut buf, 60, 16.7);
        assert_eq!(buf, "FPS:60 16.7ms");

        // Reuses same allocation — clears then writes
        fmt_basic_line(&mut buf, 30, 33.3);
        assert_eq!(buf, "FPS:30 33.3ms");

        // Edge: 0 fps, 0ms
        fmt_basic_line(&mut buf, 0, 0.0);
        assert_eq!(buf, "FPS:0 0.0ms");
    }

    // ── TEST: Off-to-visible overlay transition must signal fps reset ────────
    // This test was written BEFORE the fix existed.
    // Root cause: fps_timer was not reset when F10 cycled Off->Basic, causing
    // stale elapsed time to produce garbage values on first display (e.g. "FPS:1 60000.0ms").
    #[test]
    fn perf_overlay_off_to_visible_requires_fps_reset() {
        // Off -> Basic is the transition where stale time accumulates
        assert!(
            should_reset_fps_on_transition(PerfOverlayLevel::Off, PerfOverlayLevel::Basic),
            "Off->Basic must signal fps reset to prevent stale elapsed time"
        );
        // Basic -> Detailed must NOT reset: fps_timer was already running
        assert!(
            !should_reset_fps_on_transition(PerfOverlayLevel::Basic, PerfOverlayLevel::Detailed),
            "Basic->Detailed must not reset (timer was already running)"
        );
        // Turning overlay off does not require reset
        assert!(
            !should_reset_fps_on_transition(PerfOverlayLevel::Basic, PerfOverlayLevel::Off),
            "Basic->Off must not reset"
        );
        assert!(
            !should_reset_fps_on_transition(PerfOverlayLevel::Detailed, PerfOverlayLevel::Off),
            "Detailed->Off must not reset"
        );
        // Off -> Off is a no-op
        assert!(
            !should_reset_fps_on_transition(PerfOverlayLevel::Off, PerfOverlayLevel::Off),
            "Off->Off must not reset"
        );
    }

    // ── TEST: fmt_detail_line formatting and string reuse ───────────────────
    #[test]
    fn fmt_detail_line_correct() {
        let mut buf = String::new();
        let snap = PerfSnapshot {
            crt_us: 1234,
            bloom_us: 567,
            composite_us: 234,
            glass_us: 891,
        };
        fmt_detail_line(&mut buf, &snap);
        assert_eq!(buf, "C:1234 B:567 CS:234 GL:891");

        // Reuses same allocation — clears then writes
        let snap2 = PerfSnapshot::default();
        fmt_detail_line(&mut buf, &snap2);
        assert_eq!(buf, "C:0 B:0 CS:0 GL:0");
    }

    // ── TEST: entering Detailed primes an immediate detail sample ───────────
    #[test]
    fn entering_detailed_primes_detail_sampling() {
        assert!(
            should_prime_detail_sampling(PerfOverlayLevel::Basic, PerfOverlayLevel::Detailed),
            "Basic->Detailed must prime detail sampling so the first Detailed frame is not blank"
        );
        assert!(
            !should_prime_detail_sampling(PerfOverlayLevel::Detailed, PerfOverlayLevel::Off),
            "Detailed->Off must not prime detail sampling"
        );
        assert!(
            !should_prime_detail_sampling(PerfOverlayLevel::Off, PerfOverlayLevel::Basic),
            "Off->Basic must not prime detail sampling"
        );
    }

    // ── TEST: detail row moves below REC/PLAY HUD when active ────────────────
    #[test]
    fn perf_detail_overlay_row_avoids_transport_hud() {
        assert_eq!(
            perf_detail_overlay_y(false),
            SCREEN_Y + 34,
            "without REC/PLAY, detail line stays on the second row"
        );
        assert_eq!(
            perf_detail_overlay_y(true),
            SCREEN_Y + 58,
            "with REC/PLAY, detail line shifts down to avoid overlap"
        );
    }

    // ── TEST: basic row moves below rewind bar when active ────────────────────
    #[test]
    fn perf_basic_overlay_row_avoids_rewind_bar() {
        assert_eq!(
            perf_basic_overlay_y(false),
            SCREEN_Y + 10,
            "without rewind bar, basic FPS line stays on the top row"
        );
        assert_eq!(
            perf_basic_overlay_y(true),
            SCREEN_Y + 28,
            "with rewind bar, basic FPS line shifts down to avoid overlap"
        );
    }

    // ── TEST 5: live-preview regression – scanline_intensity slider ──────────
    // Before the fix, sv_table was only rebuilt on menu-exit (input.back).
    // apply_scanline_intensity_change encapsulates the immediate rebuild that
    // must happen on every slider tick.
    #[test]
    fn sv_table_live_preview_scanline_intensity_change() {
        let vignette = build_vignette_table_with_strength(20);
        let mut sv = build_sv_table(&vignette, 40); // initial state

        // Simulate slider move: 40 → 60.  The fix calls this helper immediately
        // in the slider handler instead of deferring until menu exit.
        apply_scanline_intensity_change(&mut sv, &vignette, 60);

        let expected = build_sv_table(&vignette, 60);
        assert_eq!(
            sv, expected,
            "sv_table must immediately reflect new scanline_intensity for live preview"
        );
    }

    // ── TEST 6: live-preview regression – vignette_strength slider ───────────
    // Same regression: vignette_table (and therefore sv_table) was stale during
    // live preview.  apply_vignette_strength_change must rebuild both at once.
    #[test]
    fn sv_table_live_preview_vignette_strength_change() {
        let mut vignette = build_vignette_table_with_strength(20);
        let scanline_intensity = 40u8;
        let mut sv = build_sv_table(&vignette, scanline_intensity); // initial state

        // Simulate slider move: vignette strength 20 → 50.
        apply_vignette_strength_change(&mut sv, &mut vignette, 50, scanline_intensity);

        let expected_vignette = build_vignette_table_with_strength(50);
        let expected_sv = build_sv_table(&expected_vignette, scanline_intensity);
        assert_eq!(
            sv, expected_sv,
            "sv_table must immediately reflect new vignette_strength for live preview"
        );
        assert_eq!(
            vignette, expected_vignette,
            "vignette_table must immediately reflect new vignette_strength for live preview"
        );
    }

    #[test]
    fn barrel_distortion_table_curves_convex_and_preserves_cardinal_extents() {
        assert_eq!(
            build_distortion_table_with_curvature(0),
            build_flat_distortion_table()
        );

        let curved = build_distortion_table_with_curvature(28);
        for (x, y) in [
            (SCREEN_W / 2, 0),
            (SCREEN_W / 2, SCREEN_H - 1),
            (0, SCREEN_H / 2),
            (SCREEN_W - 1, SCREEN_H / 2),
        ] {
            let entry = curved[y * SCREEN_W + x];
            assert_ne!(
                entry.0, 0xFFFFFFFF,
                "cardinal midpoint ({x}, {y}) should remain inside valid source coordinates"
            );
        }

        let top_center = curved[40 * SCREEN_W + SCREEN_W / 2];
        let top_side = curved[40 * SCREEN_W + 60];
        assert_ne!(top_side.0, 0xFFFFFFFF);
        assert!(
            top_side.1 < top_center.1,
            "convex barrel arch must pull side scanlines closer to the top edge than the center: side={} center={}",
            top_side.1,
            top_center.1
        );
    }

    #[test]
    fn screen_curve_table_arches_edges_and_composite_restores_bezel_bg() {
        let curve = build_screen_curve_table();
        let cov_at = |x: usize, y: usize| curve[y * SCREEN_W + x] >> SCREEN_CURVE_COV_SHIFT;

        assert_eq!(cov_at(SCREEN_W / 2, SCREEN_H / 2), 256);
        assert_eq!(cov_at(SCREEN_W / 2, 2), 256);
        assert_eq!(cov_at(SCREEN_W / 2, SCREEN_H - 3), 256);
        assert_eq!(cov_at(2, SCREEN_H / 2), 256);
        assert_eq!(cov_at(SCREEN_W - 3, SCREEN_H / 2), 256);

        assert_eq!(cov_at(0, 0), 0);
        assert_eq!(cov_at(36, 2), 0);
        assert_eq!(cov_at(2, 36), 0);
        assert!(
            curve
                .iter()
                .any(|&s| (1..256).contains(&(s >> SCREEN_CURVE_COV_SHIFT))),
            "curved edge should include anti-aliased transition coverage values"
        );

        let mut tv_frame_bg = Vec::new();
        build_tv_frame_for_theme(&mut tv_frame_bg, TvCabinetTheme::CharcoalXbr1990);
        let crt_buf = vec![0x00FF8040u32; SCREEN_W * SCREEN_H];
        let mut composite = vec![0x00123456u32; WINDOW_WIDTH * WINDOW_HEIGHT];

        composite_screen_fast(&mut composite, &tv_frame_bg, &crt_buf, &curve, WINDOW_WIDTH);

        for (sx, sy) in [(0usize, 0usize), (36, 2), (2, 36)] {
            let idx = (SCREEN_Y + sy) * WINDOW_WIDTH + SCREEN_X + sx;
            assert_eq!(
                composite[idx], tv_frame_bg[idx],
                "bezel background should be restored outside curved screen at ({sx}, {sy})"
            );
        }
    }

    #[test]
    fn tv_window_omits_stand_and_renders_high_contrast_border_with_shadow() {
        assert_eq!(WINDOW_WIDTH, 1092);
        assert_eq!(WINDOW_HEIGHT, 880);

        let mut frame = Vec::new();
        build_tv_frame_for_theme(&mut frame, TvCabinetTheme::CharcoalXbr1990);
        let luma_at = |x: usize, y: usize| -> u32 {
            let p = frame[y * WINDOW_WIDTH + x];
            let r = (p >> 16) & 0xFF;
            let g = (p >> 8) & 0xFF;
            let b = p & 0xFF;
            (r + g + b) / 3
        };

        let cx = WINDOW_WIDTH / 2;
        let corner_backdrop = luma_at(2, 2);
        let top_chamfer = (10..=15).map(|y| luma_at(cx, y)).max().unwrap_or(0);
        let top_casing = luma_at(cx, 24);
        let bottom_shadow = (871..WINDOW_HEIGHT)
            .map(|y| luma_at(cx, y))
            .min()
            .unwrap_or(255);
        let mut flank_min = 255u32;
        let mut flank_max = 0u32;
        for y in 200..400 {
            let l = luma_at(40, y);
            flank_min = flank_min.min(l);
            flank_max = flank_max.max(l);
        }

        assert!(
            corner_backdrop > 50,
            "expected slate corner backdrop luma > 50, got {corner_backdrop}"
        );
        assert!(
            top_chamfer > top_casing,
            "expected brighter studio top chamfer ({top_chamfer}) than charcoal casing ({top_casing})"
        );
        assert!(
            (30..=95).contains(&top_casing),
            "expected dark charcoal TV casing at y=24, got luma={top_casing}"
        );
        assert!(
            flank_max > flank_min + 3,
            "expected textured studio cabinet flank variance, got {flank_min}..{flank_max}"
        );
        assert!(
            bottom_shadow < corner_backdrop,
            "expected dark bottom drop shadow ({bottom_shadow}) below backdrop ({corner_backdrop}) with no stand"
        );
    }

    mod ui_ux_tests {
        use super::*;
        use oxidenes::achievements::{Achievement, AchievementEngine};
        use oxidenes::bus::GameGenieCode;
        use oxidenes::file_browser::{FileBrowser, FileBrowserEntry};
        use oxidenes::metaos::{CartridgeInspectorInfo, RomProvenance, ShelfEntry};
        use oxidenes::rendering::CrtMaskMode;
        use std::time::{SystemTime, UNIX_EPOCH};

        fn ui_temp_dir(label: &str) -> PathBuf {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock")
                .as_nanos();
            let dir = std::env::temp_dir().join(format!(
                "oxidenes-uiux-{label}-{}-{nanos}",
                std::process::id()
            ));
            fs::create_dir_all(&dir).expect("create ui temp dir");
            dir
        }

        fn assert_fullscreen_frame_intact(fb: &[u32], ctx: &str) {
            assert_eq!(fb.len(), 256 * 240, "{ctx}: expected 256x240 framebuffer");

            for y in 0..240usize {
                for x in (0..16usize).chain(240..256usize) {
                    assert_eq!(
                        fb[y * 256 + x],
                        MENU_BG,
                        "{ctx}: pixel leaked into horizontal outer margin at ({x}, {y})"
                    );
                }
            }
            for y in (0..8usize).chain(230..240usize) {
                for x in 0..256usize {
                    assert_eq!(
                        fb[y * 256 + x],
                        MENU_BG,
                        "{ctx}: pixel leaked into vertical outer margin at ({x}, {y})"
                    );
                }
            }

            for x in 16..240usize {
                let expected_top_outer = if x == 18 || x == 237 {
                    MENU_BORDER_DIM
                } else {
                    MENU_LIGHT_BLUE
                };
                assert_eq!(
                    fb[10 * 256 + x],
                    expected_top_outer,
                    "{ctx}: top outer border damaged at x={x}"
                );
                let expected_top_inner = if x == 16 || x == 239 {
                    MENU_LIGHT_BLUE
                } else {
                    MENU_BORDER_DIM
                };
                assert_eq!(
                    fb[12 * 256 + x],
                    expected_top_inner,
                    "{ctx}: top inner border damaged at x={x}"
                );
                assert_eq!(
                    fb[227 * 256 + x],
                    MENU_BORDER_DIM,
                    "{ctx}: bottom inner border damaged at x={x}"
                );
                assert_eq!(
                    fb[229 * 256 + x],
                    MENU_LIGHT_BLUE,
                    "{ctx}: bottom outer border damaged at x={x}"
                );
            }

            for y in 16..224usize {
                assert_eq!(
                    fb[y * 256 + 16],
                    MENU_LIGHT_BLUE,
                    "{ctx}: left outer border damaged at y={y}"
                );
                assert_eq!(
                    fb[y * 256 + 17],
                    MENU_BG,
                    "{ctx}: left gutter damaged at y={y}"
                );
                assert_eq!(
                    fb[y * 256 + 18],
                    MENU_BORDER_DIM,
                    "{ctx}: left inner border damaged at y={y}"
                );
                assert_eq!(
                    fb[y * 256 + 237],
                    MENU_BORDER_DIM,
                    "{ctx}: right inner border damaged at y={y}"
                );
                assert_eq!(
                    fb[y * 256 + 238],
                    MENU_BG,
                    "{ctx}: right gutter damaged at y={y}"
                );
                assert_eq!(
                    fb[y * 256 + 239],
                    MENU_LIGHT_BLUE,
                    "{ctx}: right outer border damaged at y={y}"
                );
            }
        }

        #[allow(clippy::too_many_arguments)]
        fn assert_modal_box_intact(
            fb: &[u32],
            box_left: usize,
            box_right: usize,
            box_top: usize,
            box_bottom: usize,
            outside_px: u32,
            border_color: u32,
            ctx: &str,
        ) {
            assert_eq!(fb.len(), 256 * 240, "{ctx}: expected 256x240 framebuffer");
            let x_start = box_left * 8;
            let x_end = box_right * 8;
            let y_start = box_top * 8;
            let y_end = box_bottom * 8;

            for y in 0..240usize {
                for x in 0..256usize {
                    let in_box = x >= x_start && x < x_end && y >= y_start && y < y_end;
                    if !in_box {
                        assert_eq!(
                            fb[y * 256 + x],
                            outside_px,
                            "{ctx}: pixel leaked outside modal at ({x}, {y})"
                        );
                    }
                }
            }

            for x in x_start..x_end {
                for &by in &[y_start, y_start + 1, y_end - 2, y_end - 1] {
                    assert_eq!(
                        fb[by * 256 + x],
                        border_color,
                        "{ctx}: horizontal modal border damaged at ({x}, {by})"
                    );
                }
            }
            for y in y_start..y_end {
                for &bx in &[x_start, x_start + 1, x_end - 2, x_end - 1] {
                    assert_eq!(
                        fb[y * 256 + bx],
                        border_color,
                        "{ctx}: vertical modal border damaged at ({bx}, {y})"
                    );
                }
            }
        }

        fn make_synthetic_shelf_entry(title: &str, path: &str, broken: bool) -> ShelfEntry {
            ShelfEntry {
                path: path.to_string(),
                display_title: title.to_string(),
                file_name: format!("{title}.nes"),
                source_folder: "synthetic".to_string(),
                origin_path: "~/Documents/ROMs/synthetic".to_string(),
                is_builtin: false,
                is_favorite: false,
                is_recent: false,
                provenance: RomProvenance::Symlink {
                    target: PathBuf::from("/tmp/synthetic_source_cart.nes"),
                    broken,
                },
                is_broken_link: broken,
                is_zip: false,
                existing_slots: vec![1, 2],
                mapper: Some(4),
                mirroring: Some("HORIZONTAL".to_string()),
                prg_kb: 256,
                chr_kb: 128,
                has_battery: true,
            }
        }

        #[test]
        fn pause_and_quick_overlay_renders_stay_within_bounds_and_change_per_selection() {
            let mut fb = vec![0u32; 256 * 240];
            let game_frame = vec![0x006090C0u32; 256 * 240];
            let cfg = EmulatorConfig::default();
            let netplay = NetplaySession::new();
            let recorder = InputRecording::new([0u8; 32]);
            let long_rom_name =
                "SYNTHETIC_LONG_HOMEBREW_CARTRIDGE_TITLE_FOR_BOUNDARY_VALIDATION_0123456789";

            let prompts = MenuPromptLabels::for_config(&cfg, InputPromptMode::Keyboard);

            // 1. Pause main menu across all 13 items + slots 1..5 + thumbnail present/empty
            let mut main_fbs = Vec::new();
            let mut ui = GameUiState::new();
            ui.paused = true;
            for idx in 0..PauseMainItem::COUNT {
                ui.pause_selected = idx;
                ui.confirm_reset = idx == PauseMainItem::ResetGame as usize;
                ui.current_save_slot = ((idx % 5) + 1) as u8;
                ui.thumbnail_cache[(ui.current_save_slot - 1) as usize] = if idx % 2 == 0 {
                    Some(vec![0x55u8; 64 * 60 * 3])
                } else {
                    None
                };
                let ach = AchievementEngine::new();
                render_pause_ui_to_fb(
                    &mut fb,
                    &game_frame,
                    &mut ui,
                    &cfg,
                    &[],
                    &netplay,
                    None,
                    &ach,
                    &recorder,
                    "7777",
                    "127.0.0.1:7777",
                    long_rom_name,
                    "/tmp/synthetic_cart.nes",
                    &prompts,
                );
                assert_modal_box_intact(
                    &fb,
                    PAUSE_MODAL_LEFT,
                    PAUSE_MODAL_RIGHT,
                    PAUSE_MODAL_TOP,
                    PAUSE_MODAL_BOTTOM,
                    0x00203040,
                    MENU_LIGHT_BLUE,
                    &format!("PauseMain[{idx}]"),
                );
                main_fbs.push(fb.clone());
            }
            ui.confirm_reset = false;
            for i in 0..main_fbs.len() {
                for j in (i + 1)..main_fbs.len() {
                    assert_ne!(main_fbs[i], main_fbs[j], "PauseMain {i} vs {j} identical");
                }
            }

            // 2. Tools & Extras across all 9 items
            let mut tools_fbs = Vec::new();
            let ach = AchievementEngine::new();
            for idx in 0..PauseToolsItem::COUNT {
                ui.submenu = PauseSubMenu::Tools { selected: idx };
                render_pause_ui_to_fb(
                    &mut fb,
                    &game_frame,
                    &mut ui,
                    &cfg,
                    &[],
                    &netplay,
                    None,
                    &ach,
                    &recorder,
                    "7777",
                    "127.0.0.1:7777",
                    long_rom_name,
                    "/tmp/synthetic_cart.nes",
                    &prompts,
                );
                assert_modal_box_intact(
                    &fb,
                    PAUSE_MODAL_LEFT,
                    PAUSE_MODAL_RIGHT,
                    PAUSE_MODAL_TOP,
                    PAUSE_MODAL_BOTTOM,
                    0x00203040,
                    MENU_LIGHT_BLUE,
                    &format!("PauseTools[{idx}]"),
                );
                tools_fbs.push(fb.clone());
            }
            for i in 0..tools_fbs.len() {
                for j in (i + 1)..tools_fbs.len() {
                    assert_ne!(
                        tools_fbs[i], tools_fbs[j],
                        "PauseTools {i} vs {j} identical"
                    );
                }
            }

            // 3. Cheats submenu (12 items + input_mode dialog)
            let cheats: Vec<GameGenieCode> = (0..12)
                .map(|i| {
                    let mut c = GameGenieCode::decode("SXIOPO").expect("valid synthetic code");
                    c.enabled = i % 2 == 0;
                    c
                })
                .collect();
            for idx in 0..(cheats.len() + 3) {
                ui.submenu = PauseSubMenu::Cheats {
                    selected: idx,
                    input_mode: idx == 0,
                    input_buffer: "AATOZE".to_string(),
                    message: Some("ADDED: SXIOPO".to_string()),
                    message_timer: 10,
                };
                render_pause_ui_to_fb(
                    &mut fb,
                    &game_frame,
                    &mut ui,
                    &cfg,
                    &cheats,
                    &netplay,
                    None,
                    &ach,
                    &recorder,
                    "7777",
                    "127.0.0.1:7777",
                    long_rom_name,
                    "/tmp/synthetic_cart.nes",
                    &prompts,
                );
                assert_modal_box_intact(
                    &fb,
                    PAUSE_MODAL_LEFT,
                    PAUSE_MODAL_RIGHT,
                    4,
                    26,
                    0x00203040,
                    MENU_LIGHT_BLUE,
                    &format!("PauseCheats[{idx}]"),
                );
            }

            // 4. Netplay submenu across all 6 rows plus editing dialogs
            let mut net_fbs = Vec::new();
            for idx in 0..PAUSE_NETPLAY_ROWS.len() {
                ui.submenu = PauseSubMenu::Netplay {
                    selected: idx,
                    editing_port: false,
                    editing_ip: false,
                };
                render_pause_ui_to_fb(
                    &mut fb,
                    &game_frame,
                    &mut ui,
                    &cfg,
                    &[],
                    &netplay,
                    None,
                    &ach,
                    &recorder,
                    "7777",
                    "127.0.0.1:7777",
                    long_rom_name,
                    "/tmp/synthetic_cart.nes",
                    &prompts,
                );
                assert_modal_box_intact(
                    &fb,
                    PAUSE_MODAL_LEFT,
                    PAUSE_MODAL_RIGHT,
                    7,
                    26,
                    0x00203040,
                    MENU_LIGHT_BLUE,
                    &format!("PauseNetplay[{idx}]"),
                );
                net_fbs.push(fb.clone());
            }
            for i in 0..net_fbs.len() {
                for j in (i + 1)..net_fbs.len() {
                    assert_ne!(net_fbs[i], net_fbs[j], "PauseNetplay {i} vs {j} identical");
                }
            }
            for (ep, ei) in [(true, false), (false, true)] {
                ui.submenu = PauseSubMenu::Netplay {
                    selected: 0,
                    editing_port: ep,
                    editing_ip: ei,
                };
                render_pause_ui_to_fb(
                    &mut fb,
                    &game_frame,
                    &mut ui,
                    &cfg,
                    &[],
                    &netplay,
                    None,
                    &ach,
                    &recorder,
                    "12345",
                    "255.255.255.255:65535_EXTRA",
                    long_rom_name,
                    "/tmp/synthetic_cart.nes",
                    &prompts,
                );
                assert_modal_box_intact(
                    &fb,
                    PAUSE_MODAL_LEFT,
                    PAUSE_MODAL_RIGHT,
                    7,
                    26,
                    0x00203040,
                    MENU_LIGHT_BLUE,
                    "PauseNetplayEditing",
                );
            }

            // 5. Achievements submenu (empty + populated with 20 long achievements)
            ui.submenu = PauseSubMenu::Achievements { scroll_offset: 0 };
            render_pause_ui_to_fb(
                &mut fb,
                &game_frame,
                &mut ui,
                &cfg,
                &[],
                &netplay,
                None,
                &ach,
                &recorder,
                "7777",
                "127.0.0.1:7777",
                long_rom_name,
                "/tmp/synthetic_cart.nes",
                &prompts,
            );
            assert_modal_box_intact(
                &fb,
                PAUSE_MODAL_LEFT,
                PAUSE_MODAL_RIGHT,
                3,
                27,
                0x00203040,
                MENU_GOLD,
                "PauseAchievementsEmpty",
            );

            let mut ach_full = AchievementEngine::new();
            ach_full.game_title = long_rom_name.to_string();
            ach_full.unlocked_count = 5;
            ach_full.total_points = 250;
            ach_full.achievements = (0..20)
                .map(|i| Achievement {
                    id: i,
                    title: format!(
                        "SYNTHETIC_MILESTONE_BADGE_NAME_LONG_{i:02}_01234567890123456789"
                    ),
                    description: "SYNTHETIC_DESCRIPTION_TEXT_FOR_UI_BOUNDARY_TESTING".to_string(),
                    points: 25,
                    conditions: "0xH0010>0".to_string(),
                    unlocked: i < 5,
                })
                .collect();
            render_pause_ui_to_fb(
                &mut fb,
                &game_frame,
                &mut ui,
                &cfg,
                &[],
                &netplay,
                None,
                &ach_full,
                &recorder,
                "7777",
                "127.0.0.1:7777",
                long_rom_name,
                "/tmp/synthetic_cart.nes",
                &prompts,
            );
            assert_modal_box_intact(
                &fb,
                PAUSE_MODAL_LEFT,
                PAUSE_MODAL_RIGHT,
                3,
                27,
                0x00203040,
                MENU_GOLD,
                "PauseAchievementsFull",
            );

            // 6. Controls & Help fullscreen page inside Pause
            ui.submenu = PauseSubMenu::Controls;
            render_pause_ui_to_fb(
                &mut fb,
                &game_frame,
                &mut ui,
                &cfg,
                &[],
                &netplay,
                None,
                &ach,
                &recorder,
                "7777",
                "127.0.0.1:7777",
                long_rom_name,
                "/tmp/synthetic_cart.nes",
                &prompts,
            );
            assert_fullscreen_frame_intact(&fb, "PauseControls");

            // 7. Pause Settings screens (Main, CRT, Input)
            for (tag, screen) in [
                (
                    "PauseSettingsMain",
                    PauseSettingsScreen::Main {
                        selected: 0,
                        value_flash: 0,
                    },
                ),
                (
                    "PauseSettingsCrt",
                    PauseSettingsScreen::Crt {
                        selected: 0,
                        tables_dirty: false,
                        value_flash: 0,
                    },
                ),
                (
                    "PauseSettingsInput",
                    PauseSettingsScreen::Input(InputSettingsState {
                        tab: 2,
                        selected: 0,
                        waiting_for_input: false,
                        bindings: InputBindings::default(),
                        conflict_message: None,
                        conflict_timer: 0,
                    }),
                ),
            ] {
                ui.submenu = PauseSubMenu::Settings(screen);
                render_pause_ui_to_fb(
                    &mut fb,
                    &game_frame,
                    &mut ui,
                    &cfg,
                    &[],
                    &netplay,
                    None,
                    &ach,
                    &recorder,
                    "7777",
                    "127.0.0.1:7777",
                    long_rom_name,
                    "/tmp/synthetic_cart.nes",
                    &prompts,
                );
                assert_fullscreen_frame_intact(&fb, tag);
            }
        }

        #[test]
        fn metaos_all_screens_respect_borders_and_render_distinct_selections() {
            let mut fb = vec![0u32; 256 * 240];

            // Home screen empty + populated
            let empty_cfg = EmulatorConfig::default();
            let prompts = MenuPromptLabels::for_config(&empty_cfg, InputPromptMode::Keyboard);
            let mut menu = MenuState::new();
            let mut home_fbs = Vec::new();
            for idx in 0..5 {
                menu.selected = idx;
                render_home_screen(&mut fb, &menu, &empty_cfg, true, &[], &[], &prompts, None);
                assert_fullscreen_frame_intact(&fb, &format!("HomeEmpty[{idx}]"));
                home_fbs.push(fb.clone());
            }
            for i in 0..home_fbs.len() {
                for j in (i + 1)..home_fbs.len() {
                    assert_ne!(home_fbs[i], home_fbs[j], "HomeEmpty {i} vs {j} identical");
                }
            }
            menu.is_scanning = true;
            render_home_screen(
                &mut fb,
                &menu,
                &empty_cfg,
                true,
                &[],
                &[],
                &prompts,
                Some("0.9.9"),
            );
            assert_fullscreen_frame_intact(&fb, "HomeScanning");
            menu.is_scanning = false;

            let pop_cfg = EmulatorConfig {
                favorite_games: vec![
                    "/tmp/SYNTHETIC_VERY_LONG_FAVORITE_CARTRIDGE_TITLE_0123456789ABCDEF.nes"
                        .to_string(),
                ],
                recent_games: vec![
                    "/tmp/SYNTHETIC_VERY_LONG_RECENT_CARTRIDGE_TITLE_0123456789ABCDEF.nes"
                        .to_string(),
                ],
                ..Default::default()
            };
            render_home_screen(
                &mut fb,
                &menu,
                &pop_cfg,
                true,
                &[true],
                &[true],
                &prompts,
                None,
            );
            assert_fullscreen_frame_intact(&fb, "HomePopulated");

            // ROM Library (shelf) populated + empty + scanning
            let mut zip_entry = make_synthetic_shelf_entry(
                "SYNTHETIC_LONG_SHELF_CARTRIDGE_ALPHA_FOR_MARQUEE_TEST",
                "/tmp/cart_alpha.zip",
                false,
            );
            zip_entry.is_zip = true;
            zip_entry.origin_path =
                "~/Downloads/VeryLongNestedOriginFolder/retro_bundle_collection.zip".to_string();
            let shelf_entries = vec![
                zip_entry,
                make_synthetic_shelf_entry(
                    "SYNTHETIC_BROKEN_SYMLINK_CARTRIDGE_ENTRY",
                    "/tmp/cart_broken.nes",
                    true,
                ),
            ];
            let shelf = RomShelfState {
                entries: shelf_entries,
                filtered: vec![0, 1],
                query: "SYNTHETIC_QUERY_STR".to_string(),
                search_focused: false,
                header_action: None,
                vkb: VirtualKeyboardState::default(),
                selected: 0,
                scroll_offset: 0,
                status_message: Some("UNLINKED (ROM KEPT)".to_string()),
                status_timer: 30,
            };
            render_rom_shelf(&mut fb, &shelf, true, 12, false, &prompts);
            assert_fullscreen_frame_intact(&fb, "RomShelfPopulated");
            render_rom_shelf(&mut fb, &shelf, true, 12, true, &prompts);
            assert_fullscreen_frame_intact(&fb, "RomShelfPopulatedScanning");
            let mut vkb_shelf = shelf.clone();
            vkb_shelf.vkb.open_with_mode(VkbMode::Search);
            render_rom_shelf(&mut fb, &vkb_shelf, true, 0, false, &prompts);
            assert_fullscreen_frame_intact(&fb, "RomShelfVkbOpen");
            let empty_shelf = RomShelfState {
                entries: Vec::new(),
                filtered: Vec::new(),
                query: String::new(),
                search_focused: false,
                header_action: None,
                vkb: VirtualKeyboardState::default(),
                selected: 0,
                scroll_offset: 0,
                status_message: None,
                status_timer: 0,
            };
            render_rom_shelf(&mut fb, &empty_shelf, true, 0, false, &prompts);
            assert_fullscreen_frame_intact(&fb, "RomShelfEmpty");

            // Cartridge Inspector across all provenance variants (play card + detail card)
            let provenances = [
                ("Builtin", RomProvenance::Builtin, false),
                ("External", RomProvenance::ExternalFile, false),
                ("VaultCopy", RomProvenance::VaultCopy, false),
                (
                    "SymlinkOk",
                    RomProvenance::Symlink {
                        target: PathBuf::from("/tmp/src.nes"),
                        broken: false,
                    },
                    false,
                ),
                (
                    "SymlinkBroken",
                    RomProvenance::Symlink {
                        target: PathBuf::from("/tmp/missing.nes"),
                        broken: true,
                    },
                    true,
                ),
            ];
            for (tag, prov, broken) in provenances {
                let mut insp = CartridgeInspectorState {
                    info: CartridgeInspectorInfo {
                        path: "/tmp/SYNTHETIC_CART_FOR_INSPECTOR.nes".to_string(),
                        display_title: "SYNTHETIC_CARTRIDGE_INSPECTOR_TITLE_LONG_0123456789"
                            .to_string(),
                        file_name: "synthetic_cart.nes".to_string(),
                        is_builtin: matches!(prov, RomProvenance::Builtin),
                        is_favorite: true,
                        provenance: prov,
                        is_broken_link: broken,
                        is_zip: false,
                        mapper: Some(4),
                        mirroring: "FOUR-SCREEN".to_string(),
                        prg_kb: 512,
                        chr_kb: 256,
                        has_battery: true,
                        region: Some("US".to_string()),
                        existing_slots: if broken { Vec::new() } else { vec![1, 2, 3] },
                    },
                    selected_action: 0,
                    slot_index: 0,
                    thumbnail: (!broken).then(|| vec![0x44u8; 64 * 60 * 3]),
                    return_to_shelf: None,
                    confirm_delete: false,
                    detail_view: false,
                    status_message: Some("STATUS OK".to_string()),
                };
                for detail_view in [false, true] {
                    insp.detail_view = detail_view;
                    let count = insp.action_count();
                    assert!(
                        count <= 6,
                        "{tag}: expected <= 6 inspector actions, got {count}"
                    );
                    for a in 0..count {
                        insp.selected_action = a;
                        render_cartridge_inspector(&mut fb, &insp, true, 5, &prompts);
                        assert_fullscreen_frame_intact(
                            &fb,
                            &format!("Inspector[{tag}:d={detail_view}:{a}]"),
                        );
                    }
                }
            }

            // Settings across 0..=10 (BACK at 10)
            let mut settings_fbs = Vec::new();
            for idx in 0..SETTING_ROWS.len() {
                render_settings(&mut fb, &empty_cfg, idx, true, 85, 60, 0, false, &prompts);
                assert_fullscreen_frame_intact(&fb, &format!("Settings[{idx}]"));
                settings_fbs.push(fb.clone());
            }
            for i in 0..settings_fbs.len() {
                for j in (i + 1)..settings_fbs.len() {
                    assert_ne!(
                        settings_fbs[i], settings_fbs[j],
                        "Settings {i} vs {j} identical"
                    );
                }
            }

            // CRT Settings across 0..=13 (ApertureGrille + negative contrast)
            let mut crt_cfg = empty_cfg.clone();
            crt_cfg.crt_config.mask_mode = CrtMaskMode::ApertureGrille;
            crt_cfg.crt_config.brightness = 15;
            crt_cfg.crt_config.contrast = -25;
            let mut crt_fbs = Vec::new();
            for idx in 0..CRT_SETTING_ROWS.len() {
                render_crt_settings(&mut fb, &crt_cfg, idx, true, 0, &prompts);
                assert_fullscreen_frame_intact(&fb, &format!("CrtSettings[{idx}]"));
                crt_fbs.push(fb.clone());
            }
            for i in 0..crt_fbs.len() {
                for j in (i + 1)..crt_fbs.len() {
                    assert_ne!(crt_fbs[i], crt_fbs[j], "CrtSettings {i} vs {j} identical");
                }
            }

            // Input Settings across all 4 tabs and all items (incl. RESET DEFAULTS, BACK & waiting_for_input)
            let mut input_state = InputSettingsState {
                tab: 0,
                selected: 0,
                waiting_for_input: false,
                bindings: InputBindings::default(),
                conflict_message: Some("CONFLICT DETECTED!".to_string()),
                conflict_timer: 60,
            };
            for tab in 0..4u8 {
                input_state.tab = tab;
                let max_sel = if tab < 2 { 11 } else { 9 };
                for sel in 0..=max_sel {
                    input_state.selected = sel;
                    input_state.waiting_for_input = if tab < 2 {
                        sel == 0 && tab % 2 == 1
                    } else {
                        sel == 1 && tab % 2 == 1
                    };
                    render_input_settings(&mut fb, &input_state, true, false, &prompts);
                    assert_fullscreen_frame_intact(&fb, &format!("InputSettings[tab={tab}:{sel}]"));
                }
            }

            // ROM Library across 0..=9
            let mut lib_fbs = Vec::new();
            for idx in 0..=9usize {
                let st = RomLibraryState::with_status(
                    idx,
                    "SYNTHETIC_STATUS_BANNER_MESSAGE_THAT_SHOULD_TRUNCATE_CLEANLY".to_string(),
                );
                render_rom_library(&mut fb, &empty_cfg, &st, true, idx % 2 == 0, &prompts);
                assert_fullscreen_frame_intact(&fb, &format!("RomLibrary[{idx}]"));
                lib_fbs.push(fb.clone());
            }
            for i in 0..lib_fbs.len() {
                for j in (i + 1)..lib_fbs.len() {
                    assert_ne!(lib_fbs[i], lib_fbs[j], "RomLibrary {i} vs {j} identical");
                }
            }

            // File Browser, Folder Setup, Rom Import
            let browser = FileBrowser {
                current_dir: PathBuf::from(
                    "/tmp/SYNTHETIC_NESTED_FOLDER_NAME/SUBFOLDER_ALPHA/ROMS_COLLECTION",
                ),
                entries: vec![
                    FileBrowserEntry {
                        name: "SYNTHETIC_LONG_FILE_BROWSER_ROM_TITLE_0123456789ABCDEF.nes"
                            .to_string(),
                        is_dir: false,
                        full_path: PathBuf::from("/tmp/cart.nes"),
                        size_kb: 512,
                    },
                    FileBrowserEntry {
                        name: "SYNTHETIC_LONG_SUBDIRECTORY_FOLDER_NAME_0123456789".to_string(),
                        is_dir: true,
                        full_path: PathBuf::from("/tmp/dir"),
                        size_kb: 0,
                    },
                ],
                selected: 0,
                scroll_offset: 0,
                error_message: Some("FAILED TO OPEN FILE".to_string()),
                error_timer: 30,
            };
            render_file_browser(&mut fb, &browser, true, &empty_cfg, 10, &prompts);
            assert_fullscreen_frame_intact(&fb, "FileBrowser");
            render_folder_setup(&mut fb, &browser, true, 10, &prompts);
            assert_fullscreen_frame_intact(&fb, "FolderSetup");
            render_rom_import(&mut fb, &browser, RomImportMode::Copy, true, 10, &prompts);
            assert_fullscreen_frame_intact(&fb, "RomImportCopy");
            render_rom_import(
                &mut fb,
                &browser,
                RomImportMode::Symlink,
                true,
                10,
                &prompts,
            );
            assert_fullscreen_frame_intact(&fb, "RomImportSymlink");
        }

        #[test]
        fn build_menu_input_from_keys_respects_all_contexts() {
            let kb = oxidenes::config::KeyboardBindings::default();

            // Standard: WASD + K/J + mod_held guard
            let mut rep = RepeatTracker::new();
            let mi = build_menu_input_from_keys(
                MenuInputContext::Standard,
                &[Key::K],
                &[Key::W],
                false,
                false,
                &kb,
                &mut rep,
            );
            assert!(mi.up && mi.confirm && !mi.back);

            let mut rep = RepeatTracker::new();
            let mi_back = build_menu_input_from_keys(
                MenuInputContext::Standard,
                &[Key::J],
                &[],
                false,
                false,
                &kb,
                &mut rep,
            );
            assert!(mi_back.back && !mi_back.confirm);

            let mut rep = RepeatTracker::new();
            let mi_mod = build_menu_input_from_keys(
                MenuInputContext::Standard,
                &[Key::K],
                &[Key::W],
                true,
                false,
                &kb,
                &mut rep,
            );
            assert!(!mi_mod.up && !mi_mod.confirm);

            // FolderBrowser: J triggers backspace, Escape triggers back, L triggers link_rom
            let mut rep = RepeatTracker::new();
            let mi_fb_j = build_menu_input_from_keys(
                MenuInputContext::FolderBrowser,
                &[Key::J, Key::L],
                &[],
                false,
                false,
                &kb,
                &mut rep,
            );
            assert!(mi_fb_j.backspace && !mi_fb_j.back && mi_fb_j.link_rom);
            let mi_fb_esc = build_menu_input_from_keys(
                MenuInputContext::FolderBrowser,
                &[Key::Escape],
                &[],
                false,
                false,
                &kb,
                &mut rep,
            );
            assert!(mi_fb_esc.back && !mi_fb_esc.backspace && !mi_fb_esc.link_rom);

            // LiveSearch: WASD/K/J and punctuation type into search instead of nav/confirm/back
            let mut rep = RepeatTracker::new();
            let mi_search = build_menu_input_from_keys(
                MenuInputContext::LiveSearch,
                &[
                    Key::W,
                    Key::K,
                    Key::J,
                    Key::Semicolon,
                    Key::Key4,
                    Key::Enter,
                ],
                &[Key::W],
                false,
                false,
                &kb,
                &mut rep,
            );
            assert_eq!(mi_search.typed_text, "WKJ:4");
            assert!(!mi_search.up && mi_search.confirm && !mi_search.back);

            let mut rep = RepeatTracker::new();
            let mi_search_shift = build_menu_input_from_keys(
                MenuInputContext::LiveSearch,
                &[Key::A, Key::Minus, Key::B],
                &[],
                false,
                true,
                &kb,
                &mut rep,
            );
            assert_eq!(mi_search_shift.typed_text, "A_B");

            let mut rep = RepeatTracker::new();
            let mi_search_arrow = build_menu_input_from_keys(
                MenuInputContext::LiveSearch,
                &[Key::Escape, Key::F5],
                &[Key::Down],
                false,
                false,
                &kb,
                &mut rep,
            );
            assert!(mi_search_arrow.down && mi_search_arrow.back && mi_search_arrow.scan_library);
            assert!(mi_search_arrow.typed_text.is_empty());

            // TextEntry: Semicolon -> ':', WASD/K/J append to typed_text without nav
            let mut rep = RepeatTracker::new();
            let mi_text = build_menu_input_from_keys(
                MenuInputContext::TextEntry,
                &[Key::W, Key::K, Key::J, Key::Semicolon],
                &[Key::W],
                false,
                false,
                &kb,
                &mut rep,
            );
            assert_eq!(mi_text.typed_text, "WKJ:");
            assert!(!mi_text.up && !mi_text.confirm && !mi_text.back);
        }

        #[test]
        fn pause_quick_and_eject_state_transitions_clean_up_correctly() {
            let root = ui_temp_dir("pause-eject");
            let mut bus = make_state_test_bus();
            let mut cpu = Cpu::new();
            let mut cfg = EmulatorConfig::default();
            let mut fav_v = Vec::new();
            let mut rec_v = Vec::new();
            let mut netplay = NetplaySession::new();
            let mut script_engine: Option<ScriptEngine> = None;
            let mut ui = GameUiState::new();
            let mut port_in = "7777".to_string();
            let mut ip_in = "127.0.0.1:7777".to_string();
            let mut recorder = InputRecording::new([0xAAu8; 32]);
            let mut rom_sha = [0xBBu8; 32];
            let mut rom_name = "SYNTH_CART".to_string();
            let mut rom_path = TEST_GAME_VIRTUAL_PATH.to_string();

            ui.open_pause(&cfg, &root, &rom_path);
            assert!(ui.paused);
            assert_eq!(ui.pause_selected, 0);

            // Open Tools & Extras (5) -> Cheats (0) -> back -> back -> unpause
            ui.pause_selected = PauseMainItem::ToolsAndExtras as usize;
            let enter = MenuInput {
                confirm: true,
                ..Default::default()
            };
            step_pause_ui_interaction(
                &mut ui,
                &enter,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                None,
                false,
                None,
            );
            assert!(matches!(ui.submenu, PauseSubMenu::Tools { selected: 0 }));

            step_pause_ui_interaction(
                &mut ui,
                &enter,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                None,
                false,
                None,
            );
            assert!(matches!(ui.submenu, PauseSubMenu::Cheats { .. }));

            let back = MenuInput {
                back: true,
                ..Default::default()
            };
            step_pause_ui_interaction(
                &mut ui,
                &back,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                None,
                false,
                None,
            );
            assert!(matches!(ui.submenu, PauseSubMenu::Tools { .. }));

            step_pause_ui_interaction(
                &mut ui,
                &back,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                None,
                false,
                None,
            );
            assert_eq!(ui.submenu, PauseSubMenu::None);

            // Up from 0 wraps cleanly to EjectCartridge, Enter requests eject + SRAM save
            ui.pause_selected = 0;
            let up = MenuInput {
                up: true,
                ..Default::default()
            };
            step_pause_ui_interaction(
                &mut ui,
                &up,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                None,
                false,
                None,
            );
            assert_eq!(ui.pause_selected, PauseMainItem::EjectCartridge as usize);

            let res = step_pause_ui_interaction(
                &mut ui,
                &enter,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                None,
                false,
                None,
            );
            assert!(res.eject_to_metaos && res.save_sram_on_eject);

            // eject_game_to_metaos resets all transient runtime & UI state
            ui.paused = true;
            ui.show_help = true;
            ui.confirm_reset = true;
            ui.quit_hold_frames = 42;
            ui.thumbnail_cache[0] = Some(vec![1, 2, 3]);
            let mut game_bus = Some(bus);
            let mut game_cpu = Some(cpu);
            let mut rep = RepeatTracker::new();
            let mut ach = AchievementEngine::new();
            let returned_menu = eject_game_to_metaos(
                &mut game_bus,
                &mut game_cpu,
                &cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                &mut ui,
                &mut rep,
                &mut ach,
                &mut recorder,
                &mut rom_sha,
                &mut rom_name,
                &mut rom_path,
                true,
            );
            assert!(game_bus.is_none() && game_cpu.is_none());
            assert!(!ui.paused && !ui.confirm_reset && !ui.show_help && ui.quit_hold_frames == 0);
            assert!(ui.thumbnail_cache.iter().all(|c| c.is_none()));
            assert_eq!(rom_sha, [0u8; 32]);
            assert!(rom_name.is_empty() && rom_path.is_empty());
            assert!(returned_menu.submenu.is_none() && returned_menu.selected == 0);

            let _ = fs::remove_dir_all(root);
        }

        #[test]
        fn left_overscan_crop8_removes_left_stripe_in_cabinet_and_simple() {
            let mut raw = vec![0x005C94FCu32; 256 * 240];
            for y in 0..240usize {
                for x in 0..8usize {
                    raw[y * 256 + x] = 0x00000000;
                }
            }

            let mut simple_out = vec![0u32; SCREEN_W * SCREEN_H];
            scale_simple_cropped(&raw, &mut simple_out, true);
            assert!(
                (0..24).all(|x| simple_out[120 * SCREEN_W + x] == 0x005C94FC),
                "simple cropped output should contain sky color at x=0..24, got {:06X}",
                simple_out[120 * SCREEN_W]
            );

            let mut dim_out = vec![0u32; 256 * 240];
            dim_game_backdrop(&mut dim_out, &raw, true, 3);
            assert_ne!(
                dim_out[120 * 256],
                0,
                "dim_game_backdrop with crop_left_8=true should eliminate black left stripe"
            );

            let cfg = EmulatorConfig::default();
            let mut compositor = CabinetCompositor::new(&cfg);
            compositor.render_cabinet(&raw, &cfg, true, true, 0, false, true);
            let cy = SCREEN_Y + SCREEN_H / 2;
            for x in (SCREEN_X + 8)..(SCREEN_X + 36) {
                let px = compositor.composite_buffer[cy * WINDOW_WIDTH + x];
                assert!(
                    (px & 0xFF) > 0x40,
                    "expected non-black sky pixel at x={x}, got 0x{px:06X}"
                );
            }
        }

        #[test]
        fn quick_save_and_load_last_work_without_recent_games() {
            let unique = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let root = std::env::temp_dir().join(format!("oxidenes_qs_test_{unique}"));
            let _ = fs::create_dir_all(&root);

            let romdb = RomDatabase::new();
            let rom_bytes = oxidenes::test_game::build_test_game_rom();
            let cart = Cartridge::new_with_romdb(&rom_bytes, Some(&romdb)).unwrap();
            let mut bus = Bus::new(cart);
            let mut cpu = Cpu::new();
            cpu.reset(&mut bus);
            cpu.pc = 0x9123;
            bus.ppu.frame_data.fill(0x00336699);

            let cfg = EmulatorConfig::default();
            assert!(cfg.recent_games.is_empty());
            let mut ui = GameUiState::new();
            ui.current_save_slot = 2;

            assert_eq!(
                execute_quick_save(&mut ui, &bus, &cpu, &root, "/tmp/no_recent_cart.nes", &cfg),
                Ok(2)
            );
            assert_eq!(ui.last_saved_slot, Some(2));
            assert!(ui.thumbnail_cache[1].is_some());

            cpu.pc = 0x8000;
            ui.current_save_slot = 5;
            assert_eq!(
                execute_quick_load_last(
                    &mut ui,
                    &mut bus,
                    &mut cpu,
                    &root,
                    "/tmp/no_recent_cart.nes",
                    &cfg,
                ),
                Ok(2)
            );
            assert_eq!(ui.current_save_slot, 2);
            assert_eq!(cpu.pc, 0x9123);

            let _ = fs::remove_dir_all(root);
        }

        #[test]
        fn pause_quick_actions_and_settings_volume_step_by_five() {
            let unique = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let root = std::env::temp_dir().join(format!("oxidenes_vol5_test_{unique}"));
            let _ = fs::create_dir_all(&root);
            let cfg_file = root.join("config.json");

            let romdb = RomDatabase::new();
            let rom_bytes = oxidenes::test_game::build_test_game_rom();
            let cart = Cartridge::new_with_romdb(&rom_bytes, Some(&romdb)).unwrap();
            let mut bus = Bus::new(cart);
            let mut cpu = Cpu::new();
            cpu.reset(&mut bus);

            let mut cfg = EmulatorConfig {
                audio_volume: 70,
                crt_enabled: true,
                ..EmulatorConfig::default()
            };
            let mut crt_en = cfg.crt_enabled;
            let mut barrel = cfg.barrel_distortion;
            let mut vol = cfg.audio_volume;
            let mut glass = cfg.glass_intensity;
            let mut compositor = CabinetCompositor::new(&cfg);
            let mut crt_tables = compositor.as_table_refs();
            let mut sel = 4usize;
            let mut flash = 0u8;
            let right = MenuInput {
                right: true,
                ..Default::default()
            };
            let left = MenuInput {
                left: true,
                ..Default::default()
            };
            let enter = MenuInput {
                confirm: true,
                ..Default::default()
            };

            let (_, _, osd) = step_settings_input(
                &mut sel,
                &mut flash,
                &right,
                &mut cfg,
                Some(&cfg_file),
                false,
                &mut crt_en,
                &mut barrel,
                &mut vol,
                &mut glass,
                Some(&mut crt_tables),
                false,
            );
            assert_eq!(vol, 75);
            assert_eq!(cfg.audio_volume, 75);
            assert_eq!(osd, Some((OsdType::Volume { muted: false }, 75)));

            let mut ui = GameUiState::new();
            ui.paused = true;
            ui.pause_selected = PauseMainItem::QuickVolume as usize;
            let mut fav_v = Vec::new();
            let mut rec_v = Vec::new();
            let mut netplay = NetplaySession::new();
            let mut script_engine = None;
            let mut recorder = InputRecording::new([0u8; 32]);
            let mut port_in = "7777".to_string();
            let mut ip_in = "127.0.0.1:7777".to_string();
            let rom_name = "Test".to_string();
            let rom_path = "/tmp/synthetic_vol_test.nes".to_string();

            let res_up = step_pause_ui_interaction(
                &mut ui,
                &right,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                Some(&cfg_file),
                false,
                None,
            );
            assert_eq!(cfg.audio_volume, 80);
            assert_eq!(res_up.sync_audio_volume, Some(80));
            assert_eq!(
                res_up.trigger_osd,
                Some((OsdType::Volume { muted: false }, 80))
            );

            let res_dn = step_pause_ui_interaction(
                &mut ui,
                &left,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                Some(&cfg_file),
                false,
                None,
            );
            assert_eq!(cfg.audio_volume, 75);
            assert_eq!(res_dn.sync_audio_volume, Some(75));

            ui.pause_selected = PauseMainItem::ToggleCrtFilter as usize;
            let res_crt = step_pause_ui_interaction(
                &mut ui,
                &enter,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                Some(&cfg_file),
                false,
                None,
            );
            assert!(cfg.crt_enabled);
            assert_eq!(cfg.video_filter_preset(), VideoFilterPreset::RfChannel3);
            assert_eq!(res_crt.sync_crt_enabled, Some(true));
            assert_eq!(res_crt.sync_signal_mode, Some(CrtSignalMode::RfChannel3));
            assert!(res_crt.overlay_message.is_none());
            assert!(matches!(
                res_crt.trigger_osd,
                Some((OsdType::FilterPreset(VideoFilterPreset::RfChannel3), 0))
            ));

            // Confirm cycles through all remaining presets down to RawPixels and back to NtscComposite.
            for expected in [
                VideoFilterPreset::SVideo,
                VideoFilterPreset::RgbPvm,
                VideoFilterPreset::RawPixels,
                VideoFilterPreset::NtscComposite,
            ] {
                ui.paused = true;
                ui.pause_selected = PauseMainItem::ToggleCrtFilter as usize;
                let res = step_pause_ui_interaction(
                    &mut ui,
                    &enter,
                    &[],
                    &mut bus,
                    &mut cpu,
                    &mut cfg,
                    &mut fav_v,
                    &mut rec_v,
                    &mut netplay,
                    &mut script_engine,
                    None,
                    &mut recorder,
                    &mut port_in,
                    &mut ip_in,
                    &rom_name,
                    &rom_path,
                    &root,
                    Some(&cfg_file),
                    false,
                    None,
                );
                assert_eq!(cfg.video_filter_preset(), expected);
                assert_eq!(
                    res.sync_crt_enabled,
                    Some(expected != VideoFilterPreset::RawPixels)
                );
                assert!(res.overlay_message.is_none());
            }

            let _ = fs::remove_dir_all(root);
        }

        #[test]
        fn metaos_steppers_help_dismiss_and_mouse_tv_panel_work() {
            let root = ui_temp_dir("steppers-mouse");
            let sub_dir = root.join("nested_roms");
            fs::create_dir_all(&sub_dir).unwrap();

            let mut cfg = EmulatorConfig::default();
            let mut compositor = CabinetCompositor::new(&cfg);
            let mut glass = cfg.glass_intensity;
            let mut crt_enabled = false;
            let mut barrel = cfg.barrel_distortion;

            // CRT Settings row 0 cycles FILTER and re-enables CRT output.
            let mut sel = 0usize;
            let mut dirty = false;
            let mut flash = 0u8;
            let right = MenuInput {
                right: true,
                ..Default::default()
            };
            let (_, _, sig_osd) = {
                let mut refs = compositor.as_table_refs();
                step_crt_settings_input(
                    &mut sel,
                    &mut dirty,
                    &mut flash,
                    &right,
                    &mut cfg,
                    None,
                    false,
                    &mut crt_enabled,
                    &mut barrel,
                    &mut glass,
                    Some(&mut refs),
                )
            };
            assert!(crt_enabled);
            assert_eq!(cfg.crt_config.signal_mode, CrtSignalMode::RfChannel3);
            assert!(matches!(
                sig_osd,
                Some((OsdType::FilterPreset(VideoFilterPreset::RfChannel3), 0))
            ));

            // CRT Settings stepper adjusts CRT GLOW (3) and CONTRAST (11), returning to Settings[6] on BACK (13)
            sel = 3;
            let (_, _, glow_osd) = {
                let mut refs = compositor.as_table_refs();
                step_crt_settings_input(
                    &mut sel,
                    &mut dirty,
                    &mut flash,
                    &right,
                    &mut cfg,
                    None,
                    false,
                    &mut crt_enabled,
                    &mut barrel,
                    &mut glass,
                    Some(&mut refs),
                )
            };
            assert_eq!(cfg.crt_config.glow_intensity, 50);
            assert!(matches!(glow_osd, Some((OsdType::CrtGlow, 50))));

            sel = 11;
            let (_, _, osd) = {
                let mut refs = compositor.as_table_refs();
                step_crt_settings_input(
                    &mut sel,
                    &mut dirty,
                    &mut flash,
                    &right,
                    &mut cfg,
                    None,
                    false,
                    &mut crt_enabled,
                    &mut barrel,
                    &mut glass,
                    Some(&mut refs),
                )
            };
            assert_eq!(cfg.crt_config.contrast, 5);
            assert!(matches!(osd, Some((OsdType::Contrast, 5))));

            sel = CRT_IDX_BACK;
            let enter = MenuInput {
                confirm: true,
                ..Default::default()
            };
            let (crt_res, _, _) = {
                let mut refs = compositor.as_table_refs();
                step_crt_settings_input(
                    &mut sel,
                    &mut dirty,
                    &mut flash,
                    &enter,
                    &mut cfg,
                    None,
                    false,
                    &mut crt_enabled,
                    &mut barrel,
                    &mut glass,
                    Some(&mut refs),
                )
            };
            assert!(matches!(
                crt_res,
                SubMenuStepResult::ToSubMenu(SubMenu::Settings {
                    selected: SETTINGS_IDX_CRT_SETTINGS,
                    ..
                })
            ));

            // Input Settings index 0 toggles DirectAb -> AltBy and index 9 (BACK) exits to Settings[7]
            let mut menu = MenuState::new();
            menu.submenu = Some(SubMenu::InputSettings(InputSettingsState {
                tab: 2,
                selected: 0, // LAYOUT preset row on controller tab
                waiting_for_input: false,
                bindings: cfg.input_bindings.clone(),
                conflict_message: None,
                conflict_timer: 0,
            }));
            let mut fav_v = Vec::new();
            let mut rec_v = Vec::new();
            let mut crt_en = cfg.crt_enabled;
            let mut barrel = cfg.barrel_distortion;
            let mut vol = cfg.audio_volume;
            let romdb = RomDatabase::new();
            step_headless_menu_frame(
                &mut menu,
                &[HeadlessMenuEvent::Confirm],
                &mut cfg,
                None,
                &mut fav_v,
                &mut rec_v,
                &mut crt_en,
                &mut barrel,
                &mut vol,
                &mut glass,
                &mut compositor,
                &romdb,
            );
            assert_eq!(
                cfg.input_bindings.controller_p1.layout_preset(),
                ControllerLayoutPreset::AltBy
            );
            if let Some(SubMenu::InputSettings(ref mut is_state)) = menu.submenu {
                is_state.selected = 9; // BACK on controller tab
            }
            step_headless_menu_frame(
                &mut menu,
                &[HeadlessMenuEvent::Confirm],
                &mut cfg,
                None,
                &mut fav_v,
                &mut rec_v,
                &mut crt_en,
                &mut barrel,
                &mut vol,
                &mut glass,
                &mut compositor,
                &romdb,
            );
            assert!(matches!(
                menu.submenu,
                Some(SubMenu::Settings {
                    selected: SETTINGS_IDX_INPUT,
                    ..
                })
            ));

            // FolderSetup: Backspace moves to parent and stays; Back cancels immediately
            let mut fb_browser = FileBrowser::new(Some(sub_dir.to_string_lossy().as_ref()));
            let bs = MenuInput {
                backspace: true,
                ..Default::default()
            };
            let (bs_res, _) = step_folder_setup_input(
                &mut fb_browser,
                FolderSetupReturn::RomLibrary,
                &bs,
                &mut cfg,
                None,
                false,
                &romdb,
                None,
            );
            assert!(matches!(bs_res, SubMenuStepResult::Stay));
            assert_eq!(fb_browser.current_dir, root);

            let esc = MenuInput {
                back: true,
                ..Default::default()
            };
            let (esc_res, _) = step_folder_setup_input(
                &mut fb_browser,
                FolderSetupReturn::RomLibrary,
                &esc,
                &mut cfg,
                None,
                false,
                &romdb,
                None,
            );
            assert!(matches!(
                esc_res,
                SubMenuStepResult::ToSubMenu(SubMenu::RomLibrary(_))
            ));

            // Help dismissal rules
            assert!(should_dismiss_help_overlay(
                &[Key::Escape],
                Some(Key::J),
                false,
                false
            ));
            assert!(should_dismiss_help_overlay(
                &[Key::Enter],
                Some(Key::J),
                false,
                false
            ));
            assert!(should_dismiss_help_overlay(
                &[Key::F12],
                Some(Key::J),
                false,
                false
            ));
            assert!(should_dismiss_help_overlay(
                &[Key::J],
                Some(Key::J),
                false,
                false
            ));
            assert!(should_dismiss_help_overlay(&[], Some(Key::J), true, false));
            assert!(should_dismiss_help_overlay(&[], Some(Key::J), false, true));
            assert!(!should_dismiss_help_overlay(
                &[Key::W],
                Some(Key::J),
                false,
                false
            ));

            // TV bezel button hit testing
            let layout_1a = tv_cabinet_layout(TvCabinetTheme::CharcoalXbr1990);
            for btn in TvPanelButton::ALL {
                let r = layout_1a.rect_for(btn);
                assert_eq!(
                    hit_test_tv_panel(TvCabinetTheme::CharcoalXbr1990, r.cx(), r.cy()),
                    Some(btn)
                );
            }
            assert_eq!(
                hit_test_tv_panel(TvCabinetTheme::CharcoalXbr1990, 500, 790),
                None
            );

            // Coordinate transforms (1:1, letterboxed 1920x1080, CRT inverse mapping)
            assert_eq!(
                window_pos_to_frame_coords(546.0, 440.0, WINDOW_WIDTH, WINDOW_HEIGHT),
                Some((546, 440))
            );
            let scale = 1080.0f32 / WINDOW_HEIGHT as f32;
            let off_x = (1920.0f32 - WINDOW_WIDTH as f32 * scale) * 0.5;
            assert_eq!(
                window_pos_to_frame_coords(off_x + 546.5 * scale, 440.5 * scale, 1920, 1080),
                Some((546, 440))
            );
            assert_eq!(window_pos_to_frame_coords(10.0, 10.0, 1920, 1080), None);

            let center_nes = window_to_nes_coords(
                SCREEN_X + SCREEN_W / 2,
                SCREEN_Y + SCREEN_H / 2,
                &compositor.distortion_table,
                &compositor.screen_curve_table,
            )
            .expect("center screen pixel maps to NES tile");
            assert!((120..=136).contains(&center_nes.0));
            assert!((112..=128).contains(&center_nes.1));
            assert_eq!(
                window_to_nes_coords(
                    0,
                    0,
                    &compositor.distortion_table,
                    &compositor.screen_curve_table,
                ),
                None
            );

            // Pause mouse hover / left-click / right-click / outside-modal click
            let mut ui = GameUiState::new();
            ui.paused = true;
            let hover_eject = apply_pause_mouse_interaction(
                &mut ui,
                0,
                Some((
                    8 * 8,
                    PAUSE_MAIN_ROWS[PauseMainItem::EjectCartridge as usize] * 8,
                )),
                true,
                false,
                false,
                false,
            );
            assert_eq!(ui.pause_selected, PauseMainItem::EjectCartridge as usize);
            assert!(!hover_eject.confirm);

            let click_eject = apply_pause_mouse_interaction(
                &mut ui,
                0,
                Some((
                    8 * 8,
                    PAUSE_MAIN_ROWS[PauseMainItem::EjectCartridge as usize] * 8,
                )),
                false,
                true,
                false,
                false,
            );
            assert!(click_eject.confirm);

            let right_back =
                apply_pause_mouse_interaction(&mut ui, 0, None, false, false, false, true);
            assert!(right_back.back);

            let outside_back =
                apply_pause_mouse_interaction(&mut ui, 0, Some((8, 8)), false, true, false, false);
            assert!(outside_back.back);

            let _ = fs::remove_dir_all(root);
        }

        #[test]
        fn composite_screen_with_glass_matches_two_pass_reference() {
            let mut tv_frame_bg = Vec::new();
            build_tv_frame_for_theme(&mut tv_frame_bg, TvCabinetTheme::default());
            let curve = build_screen_curve_table();
            let glare = build_glare_table();
            let thickness = build_glass_thickness_table();
            let comp_table = build_screen_composite_table(&curve, &thickness, &glare);
            let ghost_alpha = build_ghost_alpha_table(60);

            let game_output: Vec<u32> = (0..SCREEN_W * SCREEN_H)
                .map(|i| {
                    (((i * 17) & 0xFF) << 16 | ((i * 31) & 0xFF) << 8 | ((i * 7) & 0xFF)) as u32
                })
                .collect();

            let mut ref_buf = tv_frame_bg.clone();
            let mut fused_buf = tv_frame_bg.clone();

            for intensity in [0u8, 35, 60, 100] {
                composite_screen_fast(
                    &mut ref_buf,
                    &tv_frame_bg,
                    &game_output,
                    &curve,
                    WINDOW_WIDTH,
                );
                if intensity > 0 {
                    apply_glass_effects(
                        &mut ref_buf,
                        &game_output,
                        &glare,
                        &thickness,
                        &ghost_alpha,
                        WINDOW_WIDTH,
                        intensity,
                        false,
                        SCREEN_W,
                    );
                }

                composite_screen_with_glass(
                    &mut fused_buf,
                    &tv_frame_bg,
                    &game_output,
                    &comp_table,
                    WINDOW_WIDTH,
                    intensity,
                    intensity > 0,
                );

                assert_eq!(
                    fused_buf, ref_buf,
                    "fused compositor diverged at glass_intensity={intensity}"
                );
            }
        }

        #[test]
        fn glare_table_exhibits_upper_left_softbox_and_zero_outside_aperture() {
            let glare = build_glare_table();
            let crown = glare[20 * SCREEN_W + 264];
            let diag = glare[110 * SCREEN_W + 184];
            let center = glare[338 * SCREEN_W + 450];
            assert_eq!(glare[0], 0, "corner outside CRT aperture must have 0 glare");
            assert!(
                crown > center + 50,
                "expected upper-left softbox crown glare > center + 50 (crown={crown}, center={center})"
            );
            assert!(
                diag > center + 25,
                "expected upper-left diagonal softbox glare > center + 25 (diag={diag}, center={center})"
            );
        }

        #[test]
        fn tv_standby_three_stage_collapse_and_warmup_ramp() {
            let mut standby = TvStandbyState::default();
            assert!(!standby.active);
            assert_eq!(standby.warmup_frame, STANDBY_WARMUP_FRAMES);

            standby.enter();
            let mut buf = vec![0u32; SCREEN_W * SCREEN_H];
            // Stage 1: vertical squeeze band (frame 0..6)
            standby.render_standby_crt(&mut buf);
            let bed = standby_phosphor_bed();
            let s1_center = buf[(SCREEN_H / 2) * SCREEN_W + SCREEN_W / 2];
            let bed_center = bed[(SCREEN_H / 2) * SCREEN_W + SCREEN_W / 2];
            assert!(s1_center > bed_center);
            assert!(standby.bezel_glow_intensity(60, true) > 0);

            // Stage 2: horizontal flyback line (frame 8)
            standby.collapse_frame = 8;
            standby.render_standby_crt(&mut buf);
            assert!(buf[(SCREEN_H / 2) * SCREEN_W + SCREEN_W / 2] > bed_center);
            assert!(standby.bezel_glow_intensity(60, true) > 0);

            // Stage 3: center phosphor spot decay (frame 13)
            standby.collapse_frame = 13;
            standby.render_standby_crt(&mut buf);
            assert!(buf[(SCREEN_H / 2) * SCREEN_W + SCREEN_W / 2] > bed_center);
            assert_eq!(standby.bezel_glow_intensity(60, true), 0);

            // Settled powered-off smoked phosphor bed (frame 16)
            standby.collapse_frame = STANDBY_COLLAPSE_FRAMES;
            standby.render_standby_crt(&mut buf);
            assert_eq!(buf.as_slice(), bed);

            // Wake starts warm-up ramp and finishes at full brightness
            standby.wake();
            assert!(!standby.active);
            assert_eq!(standby.warmup_frame, 0);
            let mut warm = vec![0xD0D0D0u32; SCREEN_W * SCREEN_H];
            standby.apply_warmup_ramp(&mut warm);
            assert!((warm[0] & 0xFF) < 0xD0);

            for _ in 0..STANDBY_WARMUP_FRAMES {
                standby.tick();
            }
            assert_eq!(standby.warmup_frame, STANDBY_WARMUP_FRAMES);
            let mut full = vec![0xD0D0D0u32; SCREEN_W * SCREEN_H];
            standby.apply_warmup_ramp(&mut full);
            assert_eq!(full[0], 0xD0D0D0u32);
        }

        #[test]
        fn ca_table_gates_zero_shift_default_and_recovers_high_intensity() {
            let ca_default = build_ca_table(SCREEN_W, SCREEN_H, 60);
            assert!(
                !ca_default.has_shifts,
                "default glass_intensity=60 should have zero integer CA shifts"
            );

            let ca_high = build_ca_table(SCREEN_W, SCREEN_H, 85);
            assert!(ca_high.has_shifts);

            let src: Vec<u32> = (0..SCREEN_W * SCREEN_H)
                .map(|i| {
                    ((((i * 13) & 0xFF) << 16) | (((i * 29) & 0xFF) << 8) | ((i * 41) & 0xFF))
                        as u32
                })
                .collect();
            let mut out = vec![0u32; SCREEN_W * SCREEN_H];
            apply_chromatic_aberration(&mut out, &src, &ca_high, SCREEN_W, SCREEN_H);

            for y in 0..SCREEN_H {
                for x in 0..SCREEN_W {
                    let (sx, sy) = ca_high.shifts[y * SCREEN_W + x];
                    if sx == 0 && sy == 0 {
                        assert_eq!(out[y * SCREEN_W + x], src[y * SCREEN_W + x]);
                    }
                }
            }

            let ca_comp =
                build_ca_table_for_signal(SCREEN_W, SCREEN_H, 60, CrtSignalMode::NtscComposite);
            let ca_rf =
                build_ca_table_for_signal(SCREEN_W, SCREEN_H, 60, CrtSignalMode::RfChannel3);
            let ca_sv = build_ca_table_for_signal(SCREEN_W, SCREEN_H, 60, CrtSignalMode::SVideo);
            let ca_rgb = build_ca_table_for_signal(SCREEN_W, SCREEN_H, 60, CrtSignalMode::RgbPvm);
            assert!(ca_comp.has_shifts);
            assert!(ca_rf.has_shifts);
            assert!(!ca_sv.has_shifts);
            assert!(!ca_rgb.has_shifts);
        }

        #[test]
        fn settings_filter_row_cycles_all_presets_and_updates_ca_table() {
            let mut cfg = EmulatorConfig::default();
            let mut compositor = CabinetCompositor::new(&cfg);
            let mut crt_enabled = cfg.crt_enabled;
            let mut barrel = cfg.barrel_distortion;
            let mut vol = cfg.audio_volume;
            let mut glass = cfg.glass_intensity;
            let mut sel = 1usize;
            let mut flash = 0u8;
            let right = MenuInput {
                right: true,
                ..Default::default()
            };

            for expected in [
                VideoFilterPreset::RfChannel3,
                VideoFilterPreset::SVideo,
                VideoFilterPreset::RgbPvm,
                VideoFilterPreset::RawPixels,
                VideoFilterPreset::NtscComposite,
            ] {
                let (_, _, osd) = {
                    let mut refs = compositor.as_table_refs();
                    step_settings_input(
                        &mut sel,
                        &mut flash,
                        &right,
                        &mut cfg,
                        None,
                        false,
                        &mut crt_enabled,
                        &mut barrel,
                        &mut vol,
                        &mut glass,
                        Some(&mut refs),
                        false,
                    )
                };
                assert_eq!(cfg.video_filter_preset(), expected);
                assert_eq!(crt_enabled, expected != VideoFilterPreset::RawPixels);
                assert_eq!(osd, Some((OsdType::FilterPreset(expected), 0)));
                let expect_ca = matches!(
                    expected,
                    VideoFilterPreset::NtscComposite | VideoFilterPreset::RfChannel3
                );
                if expected != VideoFilterPreset::RawPixels {
                    assert_eq!(compositor.ca_table.has_shifts, expect_ca);
                }
            }
        }

        #[test]
        fn rewind_buffer_recycling_preserves_cpu_bus_and_ppu_frame_state() {
            let rom = oxidenes::test_game::build_test_game_rom();
            let cart = Cartridge::new(&rom).unwrap();
            let mut bus = Bus::new(cart);
            let mut cpu = Cpu::new();
            cpu.reset(&mut bus);

            let mut rewind = RewindBuffer::new();
            rewind.max_snapshots = 3;
            rewind.frame_skip = 1;

            for step in 0..6u32 {
                bus.ppu.frame_data[0] = 0x1122_0000 + step;
                cpu.pc = 0x8000 + step as u16;
                rewind.push_frame(&bus, &cpu);
            }
            assert_eq!(rewind.snapshots.len(), 3);
            assert!(
                !rewind.recycle_pool.is_empty(),
                "evicted snapshots should populate recycle_pool"
            );

            bus.ppu.frame_data[0] = 0xDEAD_BEEF;
            cpu.pc = 0xFFFF;
            assert!(rewind.pop_frame(&mut bus, &mut cpu));
            assert_eq!(cpu.pc, 0x8005);
            assert_eq!(bus.ppu.frame_data[0], 0x1122_0005);
            assert!(rewind.pop_frame(&mut bus, &mut cpu));
            assert_eq!(cpu.pc, 0x8004);
            assert_eq!(bus.ppu.frame_data[0], 0x1122_0004);
        }

        #[test]
        fn controller_menu_mapping_matches_configured_face_bindings_across_presets() {
            let direct = ControllerBindings::direct_ab();
            assert_eq!(
                map_menu_gamepad_button(Button::East, &direct, false),
                MenuGamepadAction::Confirm
            );
            assert_eq!(
                map_menu_gamepad_button(Button::South, &direct, false),
                MenuGamepadAction::Back
            );
            assert_eq!(
                map_menu_gamepad_button(Button::North, &direct, false),
                MenuGamepadAction::ToggleVkb
            );
            assert_eq!(
                map_menu_gamepad_button(Button::West, &direct, false),
                MenuGamepadAction::Favorite
            );
            assert_eq!(
                map_menu_gamepad_button(Button::North, &direct, true),
                MenuGamepadAction::VkbSpace
            );
            assert_eq!(
                map_menu_gamepad_button(Button::West, &direct, true),
                MenuGamepadAction::Backspace
            );
            assert_eq!(
                map_menu_gamepad_button(Button::Start, &direct, true),
                MenuGamepadAction::VkbSubmit
            );

            // Alt B/Y (Modern) maps South -> Confirm and East -> Back to match visible A/B labels.
            let alt = ControllerBindings::alt_by();
            assert_eq!(
                map_menu_gamepad_button(Button::South, &alt, false),
                MenuGamepadAction::Confirm
            );
            assert_eq!(
                map_menu_gamepad_button(Button::East, &alt, false),
                MenuGamepadAction::Back
            );
            assert_eq!(
                map_menu_gamepad_button(Button::South, &alt, true),
                MenuGamepadAction::Confirm
            );
            assert_eq!(
                map_menu_gamepad_button(Button::East, &alt, true),
                MenuGamepadAction::Back
            );

            // Custom preset respects custom A/B face bindings.
            let custom = ControllerBindings {
                a: "West".to_string(),
                b: "North".to_string(),
                ..ControllerBindings::direct_ab()
            };
            assert_eq!(custom.layout_preset(), ControllerLayoutPreset::Custom);
            assert_eq!(
                map_menu_gamepad_button(Button::West, &custom, false),
                MenuGamepadAction::Confirm
            );
            assert_eq!(
                map_menu_gamepad_button(Button::North, &custom, false),
                MenuGamepadAction::Back
            );
        }

        #[test]
        fn tv_osd_90s_renders_phosphor_pipes_mute_and_channel_slot() {
            let mut buf = vec![0x121418u32; WINDOW_WIDTH * WINDOW_HEIGHT];
            let mut timer = 100u32;
            render_90s_tv_osd(&mut buf, OsdType::Volume { muted: false }, 65, &mut timer);
            assert_eq!(timer, 99);
            let has_phosphor_green = buf.contains(&0x28FF3C);
            let has_blanking = buf.contains(&0x020402);
            assert!(
                has_phosphor_green,
                "expected 90s electric lime-green OSD pixels"
            );
            assert!(
                has_blanking,
                "expected black OSD character-blanking outline"
            );
            assert_eq!(
                buf[5 * WINDOW_WIDTH + 5],
                0x121418,
                "OSD must not draw onto outer TV cabinet margins"
            );

            buf.fill(0x121418);
            render_90s_tv_osd(&mut buf, OsdType::Volume { muted: true }, 0, &mut timer);
            assert!(
                buf.contains(&0xFF3820),
                "expected red-amber MUTE OSD accent when muted"
            );

            buf.fill(0x121418);
            render_90s_tv_osd(&mut buf, OsdType::ChannelSlot { slot: 3 }, 3, &mut timer);
            let mut found_top_right_slot = false;
            for y in SCREEN_Y..SCREEN_Y + SCREEN_H / 2 {
                for x in (SCREEN_X + SCREEN_W / 2)..(SCREEN_X + SCREEN_W) {
                    if buf[y * WINDOW_WIDTH + x] == 0x28FF3C {
                        found_top_right_slot = true;
                        break;
                    }
                }
            }
            assert!(
                found_top_right_slot,
                "expected VIDEO 1 / SLOT 03 OSD in upper-right screen quadrant"
            );
        }

        #[test]
        fn bezel_ambient_glow_casts_universal_aura_and_directional_reflections() {
            let mut tv_bg = Vec::new();
            build_tv_frame_for_theme(&mut tv_bg, TvCabinetTheme::CharcoalXbr1990);
            let table = build_bezel_glow_table();
            assert!(!table.cells.is_empty());
            assert!(!table.zone_samples.is_empty());

            // 1. Pitch-black screen still casts universal CRT phosphor aura onto the bezel.
            let dark_space_crt = vec![0u32; SCREEN_W * SCREEN_H];
            let mut comp_dark = tv_bg.clone();
            let mut state_dark = [[0u16; 3]; BEZEL_GLOW_ZONES];
            apply_bezel_ambient_glow(
                &mut comp_dark,
                &tv_bg,
                &dark_space_crt,
                &table,
                &mut state_dark,
                80,
            );
            assert_ne!(
                comp_dark, tv_bg,
                "powered CRT tube must cast universal ambient phosphor light onto curved bezel even on pitch-black frames"
            );

            // 2. Split sky-blue top / amber-orange bottom scene casts distinct directional reflections.
            let mut split_crt = vec![0u32; SCREEN_W * SCREEN_H];
            for y in 0..SCREEN_H {
                let color = if y < SCREEN_H / 2 {
                    0x0044AAFFu32
                } else {
                    0x00FF8822u32
                };
                split_crt[y * SCREEN_W..(y + 1) * SCREEN_W].fill(color);
            }
            let mut comp_split = tv_bg.clone();
            let mut state_split = [[0u16; 3]; BEZEL_GLOW_ZONES];
            apply_bezel_ambient_glow(
                &mut comp_split,
                &tv_bg,
                &split_crt,
                &table,
                &mut state_split,
                85,
            );
            let top_idx = (SCREEN_Y - 10) * WINDOW_WIDTH + SCREEN_X + SCREEN_W / 2;
            let bot_idx = (SCREEN_Y + SCREEN_H + 10) * WINDOW_WIDTH + SCREEN_X + SCREEN_W / 2;
            let top_p = comp_split[top_idx];
            let bot_p = comp_split[bot_idx];
            let top_b_minus_r = (top_p & 0xFF) as i32 - ((top_p >> 16) & 0xFF) as i32;
            let bot_r_minus_b = ((bot_p >> 16) & 0xFF) as i32 - (bot_p & 0xFF) as i32;
            assert!(
                top_b_minus_r > 12,
                "expected sky-blue top bezel reflection (b-r={top_b_minus_r}, top={top_p:#08X})"
            );
            assert!(
                bot_r_minus_b > 12,
                "expected warm amber bottom bezel reflection (r-b={bot_r_minus_b}, bot={bot_p:#08X})"
            );

            // 3. Setting glow_intensity to 0 restores exact unlit tv_frame_bg.
            apply_bezel_ambient_glow(
                &mut comp_split,
                &tv_bg,
                &split_crt,
                &table,
                &mut state_split,
                0,
            );
            assert_eq!(comp_split, tv_bg);
            assert!(state_split.iter().all(|rgb| *rgb == [0, 0, 0]));
        }

        #[test]
        fn tv_theme_switches_via_settings_and_pause_menu() {
            let mut cfg = EmulatorConfig::default();
            let mut compositor = CabinetCompositor::new(&cfg);
            let mut crt_en = cfg.crt_enabled;
            let mut barrel = cfg.barrel_distortion;
            let mut vol = cfg.audio_volume;
            let mut glass = cfg.glass_intensity;
            let mut sel = SETTINGS_IDX_TV_STYLE;
            let mut flash = 0u8;

            let right = MenuInput {
                right: true,
                ..Default::default()
            };
            let left = MenuInput {
                left: true,
                ..Default::default()
            };
            let enter = MenuInput {
                confirm: true,
                ..Default::default()
            };

            // Settings row 0 cycles forward through all 6 themes and wraps cleanly.
            for expected in TvCabinetTheme::ALL.into_iter().skip(1) {
                let mut refs = compositor.as_table_refs();
                let (_, sound, _) = step_settings_input(
                    &mut sel,
                    &mut flash,
                    &right,
                    &mut cfg,
                    None,
                    false,
                    &mut crt_en,
                    &mut barrel,
                    &mut vol,
                    &mut glass,
                    Some(&mut refs),
                    false,
                );
                assert_eq!(cfg.tv_cabinet_theme, expected);
                assert_eq!(sound, Some(PauseSoundEvent::Confirm));
                assert_eq!(flash, 8);
            }
            {
                let mut refs = compositor.as_table_refs();
                step_settings_input(
                    &mut sel,
                    &mut flash,
                    &enter,
                    &mut cfg,
                    None,
                    false,
                    &mut crt_en,
                    &mut barrel,
                    &mut vol,
                    &mut glass,
                    Some(&mut refs),
                    false,
                );
            }
            assert_eq!(cfg.tv_cabinet_theme, TvCabinetTheme::CharcoalXbr1990);
            {
                let mut refs = compositor.as_table_refs();
                step_settings_input(
                    &mut sel,
                    &mut flash,
                    &left,
                    &mut cfg,
                    None,
                    false,
                    &mut crt_en,
                    &mut barrel,
                    &mut vol,
                    &mut glass,
                    Some(&mut refs),
                    false,
                );
            }
            assert_eq!(cfg.tv_cabinet_theme, TvCabinetTheme::AnthraciteVisor1992);

            // PauseMainItem::TvCabinet cycles forward/back and persists strictly to explicit config path.
            let root = ui_temp_dir("pause-tv-theme");
            fs::create_dir_all(&root).unwrap();
            let cfg_file = root.join("pause_config.json");
            save_config_to_path(&cfg, &cfg_file);
            let mut ui = GameUiState::new();
            ui.paused = true;
            ui.pause_selected = PauseMainItem::TvCabinet as usize;
            let mut bus = make_state_test_bus();
            let mut cpu = Cpu::new();
            let mut fav_v = Vec::new();
            let mut rec_v = Vec::new();
            let mut netplay = NetplaySession::new();
            let mut script_engine = None;
            let mut recorder = InputRecording::new([0u8; 32]);
            let mut port_in = String::new();
            let mut ip_in = String::new();
            let rom_name = "test".to_string();
            let rom_path = String::new();
            let res_prev = step_pause_ui_interaction(
                &mut ui,
                &left,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                Some(&cfg_file),
                false,
                None,
            );
            assert_eq!(cfg.tv_cabinet_theme, TvCabinetTheme::Stereo91Wings);
            assert_eq!(
                res_prev.sync_tv_cabinet_theme,
                Some(TvCabinetTheme::Stereo91Wings)
            );
            assert_eq!(
                load_config_from_path(&cfg_file).tv_cabinet_theme,
                TvCabinetTheme::Stereo91Wings,
                "pause menu must persist TvCabinet change to explicit --config path"
            );
            let res_next = step_pause_ui_interaction(
                &mut ui,
                &right,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                Some(&cfg_file),
                false,
                None,
            );
            assert_eq!(cfg.tv_cabinet_theme, TvCabinetTheme::AnthraciteVisor1992);
            assert_eq!(
                res_next.sync_tv_cabinet_theme,
                Some(TvCabinetTheme::AnthraciteVisor1992)
            );
            assert_eq!(
                load_config_from_path(&cfg_file).tv_cabinet_theme,
                TvCabinetTheme::AnthraciteVisor1992
            );
            assert!(ui.paused);

            // R3 HUD layout checks: toast #0 clears perf FPS line during rewind, corners clip to tube SDF.
            let fps_bottom = perf_basic_overlay_y(true) + CRT_HUD_LINE_H + 2;
            let toast_top = achievement_toast_start_y(true, true).saturating_sub(4);
            assert!(
                toast_top > fps_bottom,
                "toast top ({toast_top}) must clear rewind FPS bottom ({fps_bottom})"
            );
            assert!(!hud_box_in_crt(SCREEN_X + 2, SCREEN_Y + 2));
            assert!(hud_box_in_crt(
                SCREEN_X + SCREEN_W / 2,
                SCREEN_Y + SCREEN_H / 2
            ));

            let _ = fs::remove_dir_all(root);
        }

        #[test]
        fn home_menu_lists_oxide_3d_front_and_center_and_emits_sound_events() {
            let mut cfg = EmulatorConfig::default();
            let mut fav_valid = Vec::new();
            let mut rec_valid = Vec::new();
            let romdb = RomDatabase::new();
            let root =
                std::env::temp_dir().join(format!("oxidenes-home-3d-unit-{}", std::process::id()));
            let _ = fs::create_dir_all(&root);

            let layout = compute_home_layout(&cfg, 0, &fav_valid);
            assert_eq!(layout.actions.len(), HOME_LAUNCHER_ROW_COUNT);
            assert_eq!(layout.actions[0], HomeActionKind::PlayTestGame);
            assert_eq!(layout.actions[1], HomeActionKind::PlayOxide3d);
            assert_eq!(layout.actions[2], HomeActionKind::OpenRomShelf);

            let mut menu = MenuState::new();
            let down = MenuInput {
                down: true,
                ..Default::default()
            };
            let (step_down, sfx_down) = step_home_menu_input(
                &mut menu,
                &down,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &root,
                None,
            );
            assert!(matches!(step_down, SubMenuStepResult::Stay));
            assert_eq!(menu.selected, 1);
            assert_eq!(sfx_down, Some(PauseSoundEvent::Cursor));

            let fav = MenuInput {
                favorite: true,
                ..Default::default()
            };
            let (_, sfx_fav_add) = step_home_menu_input(
                &mut menu,
                &fav,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &root,
                None,
            );
            assert_eq!(sfx_fav_add, Some(PauseSoundEvent::Confirm));
            assert!(cfg
                .favorite_games
                .contains(&THREE_D_DEMO_VIRTUAL_PATH.to_string()));
            cfg.favorite_games.clear();
            fav_valid.clear();
            menu.selected = 1;

            let confirm = MenuInput {
                confirm: true,
                ..Default::default()
            };
            let (step_play, sfx_play) = step_home_menu_input(
                &mut menu,
                &confirm,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &root,
                None,
            );
            assert_eq!(sfx_play, Some(PauseSoundEvent::Confirm));
            match step_play {
                SubMenuStepResult::Action(MenuAction::LoadRom { path, resume_slot }) => {
                    assert_eq!(path, THREE_D_DEMO_VIRTUAL_PATH);
                    assert_eq!(resume_slot, None);
                }
                _ => panic!("expected PLAY OXIDE 3D to emit LoadRom(THREE_D_DEMO_VIRTUAL_PATH)"),
            }

            let _ = fs::remove_dir_all(&root);
        }

        #[test]
        fn rom_shelf_and_inspector_emit_ui_sound_events_for_every_interaction() {
            let root = std::env::temp_dir()
                .join(format!("oxidenes-shelf-sfx-unit-{}", std::process::id()));
            let saves = root.join("saves");
            let empty_dir = root.join("empty");
            let _ = fs::create_dir_all(&saves);
            let _ = fs::create_dir_all(&empty_dir);

            let mut cfg = EmulatorConfig {
                rom_directory: Some(empty_dir.to_string_lossy().to_string()),
                auto_discover_roms: false,
                ..Default::default()
            };
            let mut fav_valid = Vec::new();
            let mut rec_valid = Vec::new();
            let romdb = RomDatabase::new();

            let mut shelf = RomShelfState::open(&cfg, &romdb, &saves);
            assert!(
                shelf.filtered.len() >= 2,
                "All Games must always include OXIDE 3D and OXIDE RUNNER"
            );

            // Down emits Cursor
            let down = MenuInput {
                down: true,
                ..Default::default()
            };
            let (res, sfx) = step_rom_shelf_input(
                &mut shelf,
                &down,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
                None,
            );
            assert!(matches!(res, SubMenuStepResult::Stay));
            assert_eq!(sfx, Some(PauseSoundEvent::Cursor));

            // Up to row 0 then Up again focuses SEARCH: bar with Cursor
            let up = MenuInput {
                up: true,
                ..Default::default()
            };
            let (_, sfx_up1) = step_rom_shelf_input(
                &mut shelf,
                &up,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
                None,
            );
            assert_eq!(sfx_up1, Some(PauseSoundEvent::Cursor));
            let (_, sfx_focus) = step_rom_shelf_input(
                &mut shelf,
                &up,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
                None,
            );
            assert!(shelf.search_focused);
            assert_eq!(sfx_focus, Some(PauseSoundEvent::Cursor));

            // Confirm on focused SEARCH: opens VKB with Confirm; VKB D-Pad emits Cursor; toggle_vkb closes with Back
            let confirm = MenuInput {
                confirm: true,
                ..Default::default()
            };
            let (_, sfx_vkb_open) = step_rom_shelf_input(
                &mut shelf,
                &confirm,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
                None,
            );
            assert!(shelf.vkb.open);
            assert_eq!(sfx_vkb_open, Some(PauseSoundEvent::Confirm));

            let (_, sfx_vkb_move) = step_rom_shelf_input(
                &mut shelf,
                &down,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
                None,
            );
            assert_eq!(sfx_vkb_move, Some(PauseSoundEvent::Cursor));

            let (_, sfx_vkb_edit) = step_rom_shelf_input(
                &mut shelf,
                &confirm,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
                None,
            );
            assert_eq!(sfx_vkb_edit, Some(PauseSoundEvent::Cursor));
            assert!(!shelf.query.is_empty());

            let toggle_vkb = MenuInput {
                toggle_vkb: true,
                ..Default::default()
            };
            let (_, sfx_vkb_close) = step_rom_shelf_input(
                &mut shelf,
                &toggle_vkb,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
                None,
            );
            assert!(!shelf.vkb.open);
            assert_eq!(sfx_vkb_close, Some(PauseSoundEvent::Back));

            // Back clears non-empty query with Back, then second Back exits to Home with Back
            let back = MenuInput {
                back: true,
                ..Default::default()
            };
            let (res_clear, sfx_clear) = step_rom_shelf_input(
                &mut shelf,
                &back,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
                None,
            );
            assert!(matches!(res_clear, SubMenuStepResult::Stay));
            assert!(shelf.query.is_empty());
            assert_eq!(sfx_clear, Some(PauseSoundEvent::Back));

            // Delete on built-in cartridge emits Error
            let del = MenuInput {
                delete: true,
                ..Default::default()
            };
            let (_, sfx_del_builtin) = step_rom_shelf_input(
                &mut shelf,
                &del,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
                None,
            );
            assert_eq!(sfx_del_builtin, Some(PauseSoundEvent::Error));

            // Favorite add emits Confirm, remove emits Back
            let fav = MenuInput {
                favorite: true,
                ..Default::default()
            };
            let (_, sfx_fav1) = step_rom_shelf_input(
                &mut shelf,
                &fav,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
                None,
            );
            assert_eq!(sfx_fav1, Some(PauseSoundEvent::Confirm));
            let (_, sfx_fav2) = step_rom_shelf_input(
                &mut shelf,
                &fav,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
                None,
            );
            assert_eq!(sfx_fav2, Some(PauseSoundEvent::Back));

            // Right opens CartridgeInspector with Confirm, and Inspector navigation/back emit Cursor & Back
            let right = MenuInput {
                right: true,
                ..Default::default()
            };
            let (res_insp, sfx_insp_open) = step_rom_shelf_input(
                &mut shelf,
                &right,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
                None,
            );
            assert_eq!(sfx_insp_open, Some(PauseSoundEvent::Confirm));
            let SubMenuStepResult::ToSubMenu(SubMenu::CartridgeInspector(mut inspector)) = res_insp
            else {
                panic!("expected ToSubMenu(CartridgeInspector)");
            };
            let (_, sfx_insp_down) = step_cartridge_inspector_input(
                &mut inspector,
                &down,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
            );
            assert_eq!(sfx_insp_down, Some(PauseSoundEvent::Cursor));
            let (res_insp_back, sfx_insp_back) = step_cartridge_inspector_input(
                &mut inspector,
                &back,
                &mut cfg,
                None,
                false,
                &mut fav_valid,
                &mut rec_valid,
                &romdb,
                &saves,
            );
            assert!(matches!(
                res_insp_back,
                SubMenuStepResult::ToSubMenu(SubMenu::RomShelf(_))
            ));
            assert_eq!(sfx_insp_back, Some(PauseSoundEvent::Back));

            let _ = fs::remove_dir_all(&root);
        }

        #[test]
        fn in_game_lr_state_hotkeys_work_anytime_and_respect_modifiers_vkb_and_custom_bindings() {
            let default_bindings = InputBindings::default();
            assert!(!is_key_bound_to_any_joypad(&default_bindings, Key::L));
            assert!(!is_key_bound_to_any_joypad(&default_bindings, Key::R));

            // Direct gamepad L loads state and R saves state on rising edge without needing Select
            assert_eq!(
                resolve_in_game_lr_state_action(
                    true,
                    false,
                    false,
                    false,
                    false,
                    false,
                    false,
                    false,
                    false,
                    false,
                    &default_bindings,
                ),
                Some(InGameStateHotkey::LoadState)
            );
            assert_eq!(
                resolve_in_game_lr_state_action(
                    false,
                    true,
                    false,
                    false,
                    false,
                    false,
                    false,
                    false,
                    false,
                    false,
                    &default_bindings,
                ),
                Some(InGameStateHotkey::SaveState)
            );
            // Holding gamepad L or R across frames does not auto-repeat
            assert_eq!(
                resolve_in_game_lr_state_action(
                    true,
                    false,
                    true,
                    false,
                    false,
                    false,
                    false,
                    false,
                    false,
                    false,
                    &default_bindings,
                ),
                None
            );
            // Simultaneous rising L+R cancels out instead of colliding
            assert_eq!(
                resolve_in_game_lr_state_action(
                    true,
                    true,
                    false,
                    false,
                    false,
                    false,
                    false,
                    false,
                    false,
                    false,
                    &default_bindings,
                ),
                None
            );

            // Direct keyboard L loads state and R saves state when unmodified & unbound
            assert_eq!(
                resolve_in_game_lr_state_action(
                    false,
                    false,
                    false,
                    false,
                    true,
                    false,
                    false,
                    false,
                    false,
                    false,
                    &default_bindings,
                ),
                Some(InGameStateHotkey::LoadState)
            );
            assert_eq!(
                resolve_in_game_lr_state_action(
                    false,
                    false,
                    false,
                    false,
                    false,
                    true,
                    false,
                    false,
                    false,
                    false,
                    &default_bindings,
                ),
                Some(InGameStateHotkey::SaveState)
            );

            // Modifiers (Ctrl/Cmd+R reset, Shift+R record, Ctrl/Cmd+L shelf, Alt) suppress bare L/R
            assert_eq!(
                resolve_in_game_lr_state_action(
                    false,
                    false,
                    false,
                    false,
                    false,
                    true,
                    true,
                    false,
                    false,
                    false,
                    &default_bindings,
                ),
                None
            );
            assert_eq!(
                resolve_in_game_lr_state_action(
                    false,
                    false,
                    false,
                    false,
                    false,
                    true,
                    false,
                    true,
                    false,
                    false,
                    &default_bindings,
                ),
                None
            );

            // Active Pause VKB / text entry suppresses both keyboard and controller L/R
            assert_eq!(
                resolve_in_game_lr_state_action(
                    true,
                    false,
                    false,
                    false,
                    true,
                    false,
                    false,
                    false,
                    false,
                    true,
                    &default_bindings,
                ),
                None
            );

            // Custom joypad binding using L on P2 suppresses keyboard L state-load while preserving gamepad L
            let mut custom_bindings = default_bindings;
            custom_bindings.keyboard_p2.right = "L".to_string();
            assert!(is_key_bound_to_any_joypad(&custom_bindings, Key::L));
            assert_eq!(
                resolve_in_game_lr_state_action(
                    false,
                    false,
                    false,
                    false,
                    true,
                    false,
                    false,
                    false,
                    false,
                    false,
                    &custom_bindings,
                ),
                None
            );
            assert_eq!(
                resolve_in_game_lr_state_action(
                    true,
                    false,
                    false,
                    false,
                    true,
                    false,
                    false,
                    false,
                    false,
                    false,
                    &custom_bindings,
                ),
                Some(InGameStateHotkey::LoadState)
            );
        }

        #[test]
        fn headless_menu_l_routes_folder_browser_link_search_typing_and_custom_nav_cleanly() {
            let kb_default = oxidenes::config::KeyboardBindings::default();
            let events = [HeadlessMenuEvent::KeyL];

            // In SubMenu::FileBrowser (FolderBrowser) with default bindings, menu:l links ROM
            let browser_mi = MenuInput::from_headless_events(
                &events,
                MenuInputContext::FolderBrowser,
                &kb_default,
            );
            assert!(browser_mi.link_rom);
            assert!(browser_mi.typed_text.is_empty());

            // In RomShelf live search (LiveSearch) or Pause VKB (TextEntry), menu:l types 'L'
            let search_mi =
                MenuInput::from_headless_events(&events, MenuInputContext::LiveSearch, &kb_default);
            assert!(!search_mi.link_rom);
            assert_eq!(search_mi.typed_text, "L");
            let text_mi =
                MenuInput::from_headless_events(&events, MenuInputContext::TextEntry, &kb_default);
            assert_eq!(text_mi.typed_text, "L");

            // In Standard menu with default bindings, menu:l is inert
            let std_mi =
                MenuInput::from_headless_events(&events, MenuInputContext::Standard, &kb_default);
            assert_eq!(std_mi, MenuInput::default());

            // If P1 custom-binds Key::L to Right, FolderBrowser suppresses link_rom and moves right
            let mut kb_custom = kb_default;
            kb_custom.right = "L".to_string();
            let custom_browser_mi = MenuInput::from_headless_events(
                &events,
                MenuInputContext::FolderBrowser,
                &kb_custom,
            );
            assert!(!custom_browser_mi.link_rom);
            assert!(custom_browser_mi.right);
        }

        #[test]
        fn menu_prompt_labels_match_device_and_preset_within_26_cols() {
            let assert_all_fit = |label: &str, p: &MenuPromptLabels| {
                let fields = [
                    ("ok", p.ok),
                    ("back", p.back),
                    ("fav", p.fav),
                    ("next", p.next),
                    ("search", p.search),
                    ("search_active", p.search_active),
                    ("home_footer_1", p.home_footer_1),
                    ("home_footer_2", p.home_footer_2),
                    ("home_footer_3", p.home_footer_3),
                    ("shelf_footer_1", p.shelf_footer_1),
                    ("shelf_footer_2", p.shelf_footer_2),
                    ("shelf_footer_3", p.shelf_footer_3),
                    ("insp_footer_1", p.insp_footer_1),
                    ("insp_footer_2", p.insp_footer_2),
                    ("settings_footer_1", p.settings_footer_1),
                    ("settings_footer_2", p.settings_footer_2),
                    ("crt_footer_1", p.crt_footer_1),
                    ("crt_footer_2", p.crt_footer_2),
                    ("input_footer_1", p.input_footer_1),
                    ("input_footer_2", p.input_footer_2),
                    ("lib_footer_1", p.lib_footer_1),
                    ("lib_footer_2", p.lib_footer_2),
                    ("lib_footer_3", p.lib_footer_3),
                    ("browser_footer_1", p.browser_footer_1),
                    ("browser_footer_2", p.browser_footer_2),
                    ("folder_nav_hint", p.folder_nav_hint),
                    ("folder_use_hint", p.folder_use_hint),
                    ("import_use_hint", p.import_use_hint),
                    ("pause_footer", p.pause_footer),
                ];
                for (name, text) in fields {
                    let limit = if name == "pause_footer" { 24 } else { 26 };
                    assert!(
                        text.len() <= limit,
                        "{label}.{name} exceeds {limit} columns ({} chars): {text:?}",
                        text.len()
                    );
                }
            };

            let mut cfg = EmulatorConfig::default();
            let kb = MenuPromptLabels::for_config(&cfg, InputPromptMode::Keyboard);
            assert_all_fit("keyboard", &kb);
            assert_eq!(kb.ok, "ENT");
            assert_eq!(kb.back, "ESC");
            assert_eq!(kb.fav, "F");
            assert_eq!(kb.next, "TAB");

            cfg.input_bindings
                .controller_p1
                .apply_layout_preset(ControllerLayoutPreset::DirectAb);
            let direct = MenuPromptLabels::for_config(&cfg, InputPromptMode::Gamepad);
            assert_all_fit("direct_ab", &direct);
            assert_eq!(direct.ok, "A");
            assert_eq!(direct.back, "B");
            assert_eq!(direct.fav, "Y");
            assert_eq!(direct.next, "SEL");
            assert_eq!(direct.search, "SEARCH: X OR UP+A");

            cfg.input_bindings
                .controller_p1
                .apply_layout_preset(ControllerLayoutPreset::AltBy);
            let alt = MenuPromptLabels::for_config(&cfg, InputPromptMode::Gamepad);
            assert_all_fit("alt_by", &alt);
            assert_eq!(alt.ok, "A");
            assert_eq!(alt.back, "B");
            assert_eq!(alt.fav, "X");
            assert_eq!(alt.next, "SEL");
            assert_eq!(alt.search, "SEARCH: Y OR UP+A");
        }

        #[test]
        fn pause_settings_submenu_edits_crt_resets_defaults_and_blocks_vault() {
            let root = ui_temp_dir("pause-settings-submenu");
            let _ = fs::create_dir_all(&root);
            let cfg_file = root.join("config.json");
            let mut cfg = EmulatorConfig::default();
            save_config_to_path(&cfg, &cfg_file);
            let mut ui = GameUiState::new();
            ui.paused = true;
            ui.pause_selected = PauseMainItem::SettingsAndControls as usize;
            let mut bus = make_state_test_bus();
            let mut cpu = Cpu::new();
            let mut fav_v = Vec::new();
            let mut rec_v = Vec::new();
            let mut netplay = NetplaySession::new();
            let mut script_engine = None;
            let mut recorder = InputRecording::new([0u8; 32]);
            let mut port_in = String::new();
            let mut ip_in = String::new();
            let rom_name = "test".to_string();
            let rom_path = String::new();
            let confirm = MenuInput {
                confirm: true,
                ..Default::default()
            };
            let right = MenuInput {
                right: true,
                ..Default::default()
            };

            let mut step = |ui: &mut GameUiState,
                            input: &MenuInput,
                            cfg: &mut EmulatorConfig,
                            bus: &mut Bus,
                            cpu: &mut Cpu| {
                step_pause_ui_interaction(
                    ui,
                    input,
                    &[],
                    bus,
                    cpu,
                    cfg,
                    &mut fav_v,
                    &mut rec_v,
                    &mut netplay,
                    &mut script_engine,
                    None,
                    &mut recorder,
                    &mut port_in,
                    &mut ip_in,
                    &rom_name,
                    &rom_path,
                    &root,
                    Some(&cfg_file),
                    false,
                    None,
                )
            };

            let open_res = step(&mut ui, &confirm, &mut cfg, &mut bus, &mut cpu);
            assert_eq!(open_res.sound, Some(PauseSoundEvent::Confirm));
            assert!(matches!(
                ui.submenu,
                PauseSubMenu::Settings(PauseSettingsScreen::Main { selected: 0, .. })
            ));

            // Vault row is blocked from in-game pause settings.
            if let PauseSubMenu::Settings(PauseSettingsScreen::Main { selected, .. }) =
                &mut ui.submenu
            {
                *selected = SETTINGS_IDX_VAULT;
            }
            let vault_res = step(&mut ui, &confirm, &mut cfg, &mut bus, &mut cpu);
            assert_eq!(vault_res.sound, Some(PauseSoundEvent::Error));
            assert!(matches!(
                ui.submenu,
                PauseSubMenu::Settings(PauseSettingsScreen::Main { .. })
            ));

            // Open CRT settings, cycle through all 5 filter modes, then reset defaults.
            if let PauseSubMenu::Settings(PauseSettingsScreen::Main { selected, .. }) =
                &mut ui.submenu
            {
                *selected = SETTINGS_IDX_CRT_SETTINGS;
            }
            step(&mut ui, &confirm, &mut cfg, &mut bus, &mut cpu);
            assert!(matches!(
                ui.submenu,
                PauseSubMenu::Settings(PauseSettingsScreen::Crt { selected: 0, .. })
            ));
            let expected_filters = [
                VideoFilterPreset::RfChannel3,
                VideoFilterPreset::SVideo,
                VideoFilterPreset::RgbPvm,
                VideoFilterPreset::RawPixels,
                VideoFilterPreset::NtscComposite,
            ];
            for expected in expected_filters {
                let res = step(&mut ui, &right, &mut cfg, &mut bus, &mut cpu);
                assert_eq!(cfg.video_filter_preset(), expected);
                assert_eq!(res.sound, Some(PauseSoundEvent::Confirm));
            }
            cfg.crt_config.scanline_intensity = 90;
            cfg.glass_intensity = 95;
            if let PauseSubMenu::Settings(PauseSettingsScreen::Crt { selected, .. }) =
                &mut ui.submenu
            {
                *selected = CRT_IDX_RESET;
            }
            let reset_res = step(&mut ui, &confirm, &mut cfg, &mut bus, &mut cpu);
            assert!(reset_res.reset_crt_defaults);
            assert!(reset_res.rebuild_crt_tables);
            assert_eq!(
                cfg.crt_config.scanline_intensity,
                EmulatorConfig::default().crt_config.scanline_intensity
            );

            // Return to Main, enter Input settings, mutate P1 A key, then hit RESET DEFAULTS.
            let back = MenuInput {
                back: true,
                ..Default::default()
            };
            step(&mut ui, &back, &mut cfg, &mut bus, &mut cpu);
            if let PauseSubMenu::Settings(PauseSettingsScreen::Main { selected, .. }) =
                &mut ui.submenu
            {
                *selected = SETTINGS_IDX_INPUT;
            }
            step(&mut ui, &confirm, &mut cfg, &mut bus, &mut cpu);
            if let PauseSubMenu::Settings(PauseSettingsScreen::Input(ref mut st)) = ui.submenu {
                st.tab = 0;
                st.bindings.keyboard_p1.a = "Q".to_string();
                st.selected = 10; // RESET DEFAULTS on keyboard tab
            } else {
                panic!("expected PauseSettingsScreen::Input");
            }
            let input_reset_res = step(&mut ui, &confirm, &mut cfg, &mut bus, &mut cpu);
            assert_eq!(input_reset_res.sound, Some(PauseSoundEvent::Confirm));
            if let PauseSubMenu::Settings(PauseSettingsScreen::Input(ref st)) = ui.submenu {
                assert_eq!(
                    st.bindings.keyboard_p1.a,
                    oxidenes::config::KeyboardBindings::default().a
                );
            } else {
                panic!("expected PauseSettingsScreen::Input to stay open after reset");
            }

            let _ = fs::remove_dir_all(root);
        }

        #[test]
        fn pause_load_state_keeps_pause_on_empty_slot_and_two_step_reset_snapshots_rewind() {
            let root = ui_temp_dir("pause-load-reset-safety");
            let _ = fs::create_dir_all(&root);
            let mut cfg = EmulatorConfig::default();
            let mut ui = GameUiState::new();
            ui.paused = true;
            ui.current_save_slot = 3;
            ui.pause_selected = PauseMainItem::LoadState as usize;
            let mut bus = make_state_test_bus();
            let mut cpu = Cpu::new();
            let mut fav_v = Vec::new();
            let mut rec_v = Vec::new();
            let mut netplay = NetplaySession::new();
            let mut script_engine = None;
            let mut recorder = InputRecording::new([0u8; 32]);
            let mut port_in = String::new();
            let mut ip_in = String::new();
            let rom_name = "oxide-test".to_string();
            let rom_path = TEST_GAME_VIRTUAL_PATH.to_string();
            let confirm = MenuInput {
                confirm: true,
                ..Default::default()
            };

            // Loading empty slot 3 stays paused and reports SLOT 3 EMPTY.
            let empty_res = step_pause_ui_interaction(
                &mut ui,
                &confirm,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                None,
                false,
                None,
            );
            assert!(ui.paused);
            assert_eq!(empty_res.sound, Some(PauseSoundEvent::Error));
            assert_eq!(
                empty_res.overlay_message.as_ref().map(|(m, _)| m.as_str()),
                Some("SLOT 3 EMPTY")
            );

            // Save distinct marker to slot 3, then a different marker to slot 1.
            cpu.a = 0x33;
            assert!(save_state_for_rom(&bus, &cpu, &root, &rom_path, &cfg, 3));
            cpu.a = 0x11;
            assert!(save_state_for_rom(&bus, &cpu, &root, &rom_path, &cfg, 1));
            ui.last_saved_slot = Some(1);
            ui.current_save_slot = 3;
            cpu.a = 0x00;

            let load_res = step_pause_ui_interaction(
                &mut ui,
                &confirm,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                None,
                false,
                None,
            );
            assert!(!ui.paused);
            assert_eq!(load_res.sound, Some(PauseSoundEvent::Confirm));
            assert_eq!(
                cpu.a, 0x33,
                "Pause LoadState must load the selected slot, not last_saved_slot"
            );

            // Two-step ResetGame: first confirm arms confirm_reset, second pushes rewind snapshot & resets.
            ui.paused = true;
            ui.pause_selected = PauseMainItem::ResetGame as usize;
            let mut rewind = RewindBuffer::new();
            assert!(rewind.snapshots.is_empty());

            let arm_res = step_pause_ui_interaction(
                &mut ui,
                &confirm,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                None,
                false,
                Some(&mut rewind),
            );
            assert!(ui.paused);
            assert!(ui.confirm_reset);
            assert_eq!(arm_res.sound, Some(PauseSoundEvent::Cursor));
            assert!(rewind.snapshots.is_empty());

            let reset_res = step_pause_ui_interaction(
                &mut ui,
                &confirm,
                &[],
                &mut bus,
                &mut cpu,
                &mut cfg,
                &mut fav_v,
                &mut rec_v,
                &mut netplay,
                &mut script_engine,
                None,
                &mut recorder,
                &mut port_in,
                &mut ip_in,
                &rom_name,
                &rom_path,
                &root,
                None,
                false,
                Some(&mut rewind),
            );
            assert!(!ui.paused);
            assert!(!ui.confirm_reset);
            assert_eq!(reset_res.sound, Some(PauseSoundEvent::Confirm));
            assert_eq!(
                rewind.snapshots.len(),
                1,
                "confirmed reset must snapshot state to RewindBuffer before resetting CPU"
            );

            let _ = fs::remove_dir_all(root);
        }

        #[test]
        fn mouse_sliders_and_header_hit_targets_work_across_menus() {
            assert_eq!(slider_pct_from_nes_x(120), Some(0));
            assert_eq!(slider_pct_from_nes_x(147), Some(50));
            assert_eq!(slider_pct_from_nes_x(174), Some(100));
            assert_eq!(slider_pct_from_nes_x(177), Some(100));
            assert_eq!(slider_pct_from_nes_x(180), Some(100));
            assert_eq!(slider_pct_from_nes_x(100), None);

            let cfg = EmulatorConfig::default();
            let fav_v = Vec::new();
            let mut menu = MenuState::new();

            // Dragging the VOLUME slider row (index 3 -> SETTING_ROWS[3] = 11) emits slider_set_pct.
            menu.submenu = Some(SubMenu::Settings {
                selected: 0,
                value_flash: 0,
            });
            let vol_mi = apply_menu_mouse_interaction(
                &mut menu,
                &cfg,
                &fav_v,
                Some((147, SETTING_ROWS[3] * 8 + 4)),
                false,
                false,
                true,
                false,
            );
            assert_eq!(vol_mi.slider_set_pct, Some(50));

            // Right-clicking or clicking outside during InputSettings rebinding emits mi.back
            // without silently clearing waiting_for_input (lets step_input_rebind_capture own cancel).
            let mut rebind_state = InputSettingsState {
                tab: 0,
                selected: 0,
                waiting_for_input: true,
                bindings: cfg.input_bindings.clone(),
                conflict_message: None,
                conflict_timer: 0,
            };
            let mut rebind_mi = MenuInput::default();
            apply_input_settings_mouse_interaction(
                &mut rebind_state,
                10,
                10,
                false,
                false,
                true,
                &mut rebind_mi,
            );
            assert!(rebind_mi.back);
            assert!(rebind_state.waiting_for_input);

            let mut ui = GameUiState::new();
            assert!(!ui.is_rebinding_input());
            ui.submenu = PauseSubMenu::Settings(PauseSettingsScreen::Input(rebind_state));
            assert!(ui.is_rebinding_input());
            ui.p2_keyboard_active = true;
            ui.reset_for_eject();
            assert!(!ui.p2_keyboard_active);

            // Clicking < BACK header on Settings emits back.
            let back_mi = apply_menu_mouse_interaction(
                &mut menu,
                &cfg,
                &fav_v,
                Some((4 * 8, 2 * 8 + 4)),
                false,
                true,
                true,
                false,
            );
            assert!(back_mi.back);

            // Clicking [X] clear button in RomShelf row 3 clears query and refilters.
            let root = ui_temp_dir("mouse-shelf-clear");
            let _ = fs::create_dir_all(&root);
            let romdb = RomDatabase::new();
            let mut shelf = RomShelfState::open(&cfg, &romdb, &root);
            let total = shelf.entries.len();
            shelf.query = "OXIDE".to_string();
            shelf.refilter();
            let count_len = format!("{}/{}", shelf.filtered.len(), total).len();
            let clear_col = 29usize.saturating_sub(count_len).saturating_sub(4);
            menu.submenu = Some(SubMenu::RomShelf(shelf));
            let _ = apply_menu_mouse_interaction(
                &mut menu,
                &cfg,
                &fav_v,
                Some((clear_col * 8 + 4, 3 * 8 + 4)),
                false,
                true,
                true,
                false,
            );
            match &menu.submenu {
                Some(SubMenu::RomShelf(s)) => {
                    assert!(s.query.is_empty());
                    assert_eq!(s.filtered.len(), total);
                }
                _ => panic!("expected RomShelf"),
            }

            // Clicking [UP ..] in FileBrowser row 3 emits backspace.
            menu.submenu = Some(SubMenu::FileBrowser(FileBrowser::new(Some(
                &root.to_string_lossy(),
            ))));
            let up_mi = apply_menu_mouse_interaction(
                &mut menu,
                &cfg,
                &fav_v,
                Some((4 * 8, 3 * 8 + 4)),
                false,
                true,
                true,
                false,
            );
            assert!(up_mi.backspace);

            let _ = fs::remove_dir_all(root);
        }
    }
}
