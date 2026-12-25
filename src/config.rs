use crate::rendering::{CrtConfig, CrtSignalMode};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn default_region() -> String {
    "ntsc".to_string()
}

fn default_glass_intensity() -> u8 {
    60
}

fn default_true() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct KeyBindings {
    pub up: String,
    pub down: String,
    pub left: String,
    pub right: String,
    pub a: String,
    pub b: String,
    pub start: String,
    pub select: String,
    pub turbo_a: String,
    pub turbo_b: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct KeyboardBindings {
    pub up: String,
    pub down: String,
    pub left: String,
    pub right: String,
    pub a: String,
    pub b: String,
    pub start: String,
    pub select: String,
    pub turbo_a: String,
    pub turbo_b: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardLayoutPreset {
    WasdJk,
    ArrowsZx,
    Custom,
}

impl KeyboardLayoutPreset {
    pub fn badge_label(self) -> &'static str {
        match self {
            Self::WasdJk => "[WASD + J/K]",
            Self::ArrowsZx => "[ARROWS+Z/X]",
            Self::Custom => "[CUSTOM]",
        }
    }

    pub fn settings_row_label(self) -> &'static str {
        match self {
            Self::WasdJk => "CONTROLS [WASD+J/K] >",
            Self::ArrowsZx => "CONTROLS [ARROWS+ZX] >",
            Self::Custom => "CONTROLS [CUSTOM] >",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardP2LayoutPreset {
    ArrowsPeriodComma,
    IjklPeriodComma,
    Custom,
}

impl KeyboardP2LayoutPreset {
    pub fn badge_label(self) -> &'static str {
        match self {
            Self::ArrowsPeriodComma => "[ARROWS+./,]",
            Self::IjklPeriodComma => "[IJKL + ./,]",
            Self::Custom => "[CUSTOM]",
        }
    }
}

impl KeyboardBindings {
    pub fn wasd_jk() -> Self {
        Self {
            up: "W".to_string(),
            down: "S".to_string(),
            left: "A".to_string(),
            right: "D".to_string(),
            a: "K".to_string(),
            b: "J".to_string(),
            start: "Enter".to_string(),
            select: "RightShift".to_string(),
            turbo_a: "I".to_string(),
            turbo_b: "U".to_string(),
        }
    }

    pub fn arrows_zx() -> Self {
        Self {
            up: "Up".to_string(),
            down: "Down".to_string(),
            left: "Left".to_string(),
            right: "Right".to_string(),
            a: "X".to_string(),
            b: "Z".to_string(),
            start: "Enter".to_string(),
            select: "RightShift".to_string(),
            turbo_a: "S".to_string(),
            turbo_b: "A".to_string(),
        }
    }

    pub fn p2_arrows() -> Self {
        Self {
            up: "Up".to_string(),
            down: "Down".to_string(),
            left: "Left".to_string(),
            right: "Right".to_string(),
            a: "Period".to_string(),
            b: "Comma".to_string(),
            start: "Slash".to_string(),
            select: "RightCtrl".to_string(),
            turbo_a: "Semicolon".to_string(),
            turbo_b: "Apostrophe".to_string(),
        }
    }

    pub fn p2_ijkl() -> Self {
        Self {
            up: "I".to_string(),
            down: "K".to_string(),
            left: "J".to_string(),
            right: "L".to_string(),
            a: "Period".to_string(),
            b: "Comma".to_string(),
            start: "Slash".to_string(),
            select: "RightCtrl".to_string(),
            turbo_a: "Semicolon".to_string(),
            turbo_b: "Apostrophe".to_string(),
        }
    }

    pub fn p1_layout_preset(&self) -> KeyboardLayoutPreset {
        match (
            self.up.as_str(),
            self.down.as_str(),
            self.left.as_str(),
            self.right.as_str(),
            self.a.as_str(),
            self.b.as_str(),
            self.turbo_a.as_str(),
            self.turbo_b.as_str(),
        ) {
            ("W", "S", "A", "D", "K", "J", "I", "U") => KeyboardLayoutPreset::WasdJk,
            ("Up", "Down", "Left", "Right", "X", "Z", "S", "A") => KeyboardLayoutPreset::ArrowsZx,
            _ => KeyboardLayoutPreset::Custom,
        }
    }

    pub fn apply_p1_layout_preset(&mut self, preset: KeyboardLayoutPreset) {
        let template = match preset {
            KeyboardLayoutPreset::WasdJk => Self::wasd_jk(),
            KeyboardLayoutPreset::ArrowsZx => Self::arrows_zx(),
            KeyboardLayoutPreset::Custom => return,
        };
        self.up = template.up;
        self.down = template.down;
        self.left = template.left;
        self.right = template.right;
        self.a = template.a;
        self.b = template.b;
        self.turbo_a = template.turbo_a;
        self.turbo_b = template.turbo_b;
        if self.start.trim().is_empty() {
            self.start = template.start;
        }
        if self.select.trim().is_empty() {
            self.select = template.select;
        }
    }

    pub fn p2_layout_preset(&self) -> KeyboardP2LayoutPreset {
        match (
            self.up.as_str(),
            self.down.as_str(),
            self.left.as_str(),
            self.right.as_str(),
            self.a.as_str(),
            self.b.as_str(),
            self.turbo_a.as_str(),
            self.turbo_b.as_str(),
        ) {
            ("Up", "Down", "Left", "Right", "Period", "Comma", "Semicolon", "Apostrophe") => {
                KeyboardP2LayoutPreset::ArrowsPeriodComma
            }
            ("I", "K", "J", "L", "Period", "Comma", "Semicolon", "Apostrophe") => {
                KeyboardP2LayoutPreset::IjklPeriodComma
            }
            _ => KeyboardP2LayoutPreset::Custom,
        }
    }

    pub fn apply_p2_layout_preset(&mut self, preset: KeyboardP2LayoutPreset) {
        let template = match preset {
            KeyboardP2LayoutPreset::ArrowsPeriodComma => Self::p2_arrows(),
            KeyboardP2LayoutPreset::IjklPeriodComma => Self::p2_ijkl(),
            KeyboardP2LayoutPreset::Custom => return,
        };
        self.up = template.up;
        self.down = template.down;
        self.left = template.left;
        self.right = template.right;
        self.a = template.a;
        self.b = template.b;
        self.turbo_a = template.turbo_a;
        self.turbo_b = template.turbo_b;
        if self.start.trim().is_empty() {
            self.start = template.start;
        }
        if self.select.trim().is_empty() {
            self.select = template.select;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControllerLayoutPreset {
    DirectAb,
    AltBy,
    Custom,
}

impl ControllerLayoutPreset {
    pub fn badge_label(self) -> &'static str {
        match self {
            Self::DirectAb => "[NINTENDO B/A]",
            Self::AltBy => "[MODERN A/X]",
            Self::Custom => "[CUSTOM]",
        }
    }

    pub fn settings_row_label(self) -> &'static str {
        match self {
            Self::DirectAb => "CONTROLS [NINTENDO] >",
            Self::AltBy => "CONTROLS [MODERN] >",
            Self::Custom => "CONTROLS [CUSTOM] >",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ControllerBindings {
    pub a: String,
    pub b: String,
    pub turbo_a: String,
    pub turbo_b: String,
    pub start: String,
    pub select: String,
    pub deadzone: f32,
}

impl ControllerBindings {
    pub fn direct_ab() -> Self {
        Self {
            a: "East".to_string(),
            b: "South".to_string(),
            turbo_a: "North".to_string(),
            turbo_b: "West".to_string(),
            start: "Start".to_string(),
            select: "Select".to_string(),
            deadzone: 0.3,
        }
    }

    pub fn alt_by() -> Self {
        Self {
            a: "South".to_string(),
            b: "West".to_string(),
            turbo_a: "East".to_string(),
            turbo_b: "North".to_string(),
            start: "Start".to_string(),
            select: "Select".to_string(),
            deadzone: 0.3,
        }
    }

    pub fn layout_preset(&self) -> ControllerLayoutPreset {
        match (
            self.a.as_str(),
            self.b.as_str(),
            self.turbo_a.as_str(),
            self.turbo_b.as_str(),
        ) {
            ("East", "South", "North", "West") => ControllerLayoutPreset::DirectAb,
            ("South", "West", "East", "North") => ControllerLayoutPreset::AltBy,
            _ => ControllerLayoutPreset::Custom,
        }
    }

    pub fn apply_layout_preset(&mut self, preset: ControllerLayoutPreset) {
        let template = match preset {
            ControllerLayoutPreset::DirectAb => Self::direct_ab(),
            ControllerLayoutPreset::AltBy => Self::alt_by(),
            ControllerLayoutPreset::Custom => return,
        };
        self.a = template.a;
        self.b = template.b;
        self.turbo_a = template.turbo_a;
        self.turbo_b = template.turbo_b;
        if self.start.trim().is_empty() {
            self.start = template.start;
        }
        if self.select.trim().is_empty() {
            self.select = template.select;
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct InputBindings {
    pub keyboard_p1: KeyboardBindings,
    pub keyboard_p2: KeyboardBindings,
    pub controller_p1: ControllerBindings,
    pub controller_p2: ControllerBindings,
}

impl InputBindings {
    pub fn reset_tab_defaults(&mut self, tab: u8) {
        match tab {
            0 => self.keyboard_p1 = KeyboardBindings::wasd_jk(),
            1 => self.keyboard_p2 = KeyboardBindings::p2_arrows(),
            2 => self.controller_p1 = ControllerBindings::direct_ab(),
            3 => self.controller_p2 = ControllerBindings::direct_ab(),
            _ => {}
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoFilterPreset {
    NtscComposite,
    RfChannel3,
    SVideo,
    RgbPvm,
    VhsTape,
    ArcadeRgb,
    Bw1970sTv,
    GreenPhosphor,
    AmberPhosphor,
    RawPixels,
}

impl VideoFilterPreset {
    pub const ALL: [VideoFilterPreset; 10] = [
        Self::NtscComposite,
        Self::RfChannel3,
        Self::SVideo,
        Self::RgbPvm,
        Self::VhsTape,
        Self::ArcadeRgb,
        Self::Bw1970sTv,
        Self::GreenPhosphor,
        Self::AmberPhosphor,
        Self::RawPixels,
    ];

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&p| p == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&p| p == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn parse_cli(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "composite" | "ntsc" | "ntsc-composite" | "ntsc_composite" | "av" => {
                Some(Self::NtscComposite)
            }
            "rf" | "ch3" | "ch03" | "rf-ch3" | "rf_ch3" | "rf-channel-3" | "rf_channel_3" => {
                Some(Self::RfChannel3)
            }
            "svideo" | "s-video" | "s_video" | "yc" => Some(Self::SVideo),
            "rgb" | "pvm" | "rgb-pvm" | "rgb_pvm" | "studio" => Some(Self::RgbPvm),
            "vhs" | "vhs-tape" | "vhs_tape" | "vcr" => Some(Self::VhsTape),
            "arcade" | "arcade-rgb" | "arcade_rgb" | "jamma" => Some(Self::ArcadeRgb),
            "bw" | "b&w" | "bw-70s" | "bw_70s" | "bw1970s" | "bw-1970s" | "bw_1970s" | "70s-bw"
            | "mono" | "monochrome" => Some(Self::Bw1970sTv),
            "green" | "p1" | "green-p1" | "green_p1" | "green-phosphor" | "green_phosphor"
            | "terminal" => Some(Self::GreenPhosphor),
            "amber" | "p3" | "amber-p3" | "amber_p3" | "amber-phosphor" | "amber_phosphor" => {
                Some(Self::AmberPhosphor)
            }
            "off" | "raw" | "none" | "pixels" | "raw-pixels" | "raw_pixels" => {
                Some(Self::RawPixels)
            }
            _ => None,
        }
    }

    pub fn settings_menu_label(self) -> &'static str {
        match self {
            Self::NtscComposite => "FILTER: <AV COMPOSITE>",
            Self::RfChannel3 => "FILTER: <RF CH.03 87>",
            Self::SVideo => "FILTER: <S-VIDEO Y/C>",
            Self::RgbPvm => "FILTER: <RGB STUDIO>",
            Self::VhsTape => "FILTER: <VHS VCR DECK>",
            Self::ArcadeRgb => "FILTER: <ARCADE RGB>",
            Self::Bw1970sTv => "FILTER: <70S B&W TV>",
            Self::GreenPhosphor => "FILTER: <GREEN P1 CRT>",
            Self::AmberPhosphor => "FILTER: <AMBER P3 CRT>",
            Self::RawPixels => "FILTER: <RAW PIXELS>",
        }
    }

    pub fn pause_label(self) -> &'static str {
        match self {
            Self::NtscComposite => "CRT: <AV COMP>",
            Self::RfChannel3 => "CRT: <RF CH03>",
            Self::SVideo => "CRT: <S-VIDEO>",
            Self::RgbPvm => "CRT: <RGB PVM>",
            Self::VhsTape => "CRT: <VHS VCR>",
            Self::ArcadeRgb => "CRT: <ARC RGB>",
            Self::Bw1970sTv => "CRT: <70S B&W>",
            Self::GreenPhosphor => "CRT: <GRN  P1>",
            Self::AmberPhosphor => "CRT: <AMB  P3>",
            Self::RawPixels => "CRT: <  OFF  >",
        }
    }

    pub fn toast_label(self) -> &'static str {
        match self {
            Self::NtscComposite => "FILTER: NTSC COMPOSITE",
            Self::RfChannel3 => "FILTER: RF CH.03 (87 TV)",
            Self::SVideo => "FILTER: S-VIDEO CRT",
            Self::RgbPvm => "FILTER: RGB STUDIO PVM",
            Self::VhsTape => "FILTER: VHS VCR DECK",
            Self::ArcadeRgb => "FILTER: ARCADE RGB CAB",
            Self::Bw1970sTv => "FILTER: 70S B&W TV",
            Self::GreenPhosphor => "FILTER: GREEN P1 PHOSPHOR",
            Self::AmberPhosphor => "FILTER: AMBER P3 PHOSPHOR",
            Self::RawPixels => "FILTER: RAW PIXELS (OFF)",
        }
    }

    pub fn osd_lines(self) -> (&'static str, &'static str) {
        match self {
            Self::NtscComposite => ("VIDEO 1", "AV COMP"),
            Self::RfChannel3 => ("CH 03", "RF ANT"),
            Self::SVideo => ("VIDEO 2", "S-VIDEO"),
            Self::RgbPvm => ("RGB IN", "PVM 240P"),
            Self::VhsTape => ("VCR SP", "VHS TAPE"),
            Self::ArcadeRgb => ("JAMMA", "ARC RGB"),
            Self::Bw1970sTv => ("CH 04", "B&W 1977"),
            Self::GreenPhosphor => ("MON P1", "GRN CRT"),
            Self::AmberPhosphor => ("MON P3", "AMB CRT"),
            Self::RawPixels => ("DIRECT", "CRT OFF"),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum CrtScreenPreset {
    #[default]
    LivingRoom89,
    Trinitron90,
    Bedroom13Rf86,
    BasementWood82,
    VhsVcrDeck91,
    ArcadeCab83,
    SonyPvm20M2,
    BwPortable77,
    GreenTerminal84,
    AmberMonitor85,
}

impl CrtScreenPreset {
    pub const ALL: [CrtScreenPreset; 10] = [
        Self::LivingRoom89,
        Self::Trinitron90,
        Self::Bedroom13Rf86,
        Self::BasementWood82,
        Self::VhsVcrDeck91,
        Self::ArcadeCab83,
        Self::SonyPvm20M2,
        Self::BwPortable77,
        Self::GreenTerminal84,
        Self::AmberMonitor85,
    ];

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&p| p == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&p| p == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn parse_cli(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "living-room-89" | "living_room_89" | "living-room" | "living_room" | "living89"
            | "default" => Some(Self::LivingRoom89),
            "trinitron-90" | "trinitron_90" | "trinitron" | "xbr90" => Some(Self::Trinitron90),
            "bedroom-13-rf-86" | "bedroom_13_rf_86" | "bedroom-rf" | "bedroom_rf" | "bedroom13"
            | "bedroom" | "13in" => Some(Self::Bedroom13Rf86),
            "basement-wood-82" | "basement_wood_82" | "basement" | "woodgrain" | "wood82" => {
                Some(Self::BasementWood82)
            }
            "vhs-vcr-deck-91" | "vhs_vcr_deck_91" | "vhs-deck" | "vhs_deck" | "vhs" | "vcr" => {
                Some(Self::VhsVcrDeck91)
            }
            "arcade-cab-83" | "arcade_cab_83" | "arcade-cab" | "arcade_cab" | "arcade"
            | "cab83" => Some(Self::ArcadeCab83),
            "sony-pvm-20m2" | "sony_pvm_20m2" | "pvm-20m2" | "pvm_20m2" | "pvm" | "studio" => {
                Some(Self::SonyPvm20M2)
            }
            "bw-portable-77" | "bw_portable_77" | "bw-77" | "bw_77" | "bw77" | "bw" | "b&w" => {
                Some(Self::BwPortable77)
            }
            "green-terminal-84" | "green_terminal_84" | "green-p1" | "green_p1" | "green"
            | "p1" | "terminal" => Some(Self::GreenTerminal84),
            "amber-monitor-85" | "amber_monitor_85" | "amber-p3" | "amber_p3" | "amber" | "p3" => {
                Some(Self::AmberMonitor85)
            }
            _ => None,
        }
    }

    pub fn crt_settings_label(self) -> &'static str {
        match self {
            Self::LivingRoom89 => "<LIVING RM 89>",
            Self::Trinitron90 => "<TRINITRON 90>",
            Self::Bedroom13Rf86 => "<BEDROOM 13IN>",
            Self::BasementWood82 => "<BASEMENT  82>",
            Self::VhsVcrDeck91 => "<VHS VCR DECK>",
            Self::ArcadeCab83 => "<ARCADE CAB83>",
            Self::SonyPvm20M2 => "<SONY PVM 20M>",
            Self::BwPortable77 => "<70S B&W PORT>",
            Self::GreenTerminal84 => "<GREEN P1 MON>",
            Self::AmberMonitor85 => "<AMBER P3 MON>",
        }
    }

    pub fn settings_row_label(self) -> &'static str {
        match self {
            Self::LivingRoom89 => "PRESET: <LIVING RM 89>",
            Self::Trinitron90 => "PRESET: <TRINITRON 90>",
            Self::Bedroom13Rf86 => "PRESET: <BEDROOM 13IN>",
            Self::BasementWood82 => "PRESET: <BASEMENT  82>",
            Self::VhsVcrDeck91 => "PRESET: <VHS VCR DECK>",
            Self::ArcadeCab83 => "PRESET: <ARCADE CAB83>",
            Self::SonyPvm20M2 => "PRESET: <SONY PVM 20M>",
            Self::BwPortable77 => "PRESET: <70S B&W PORT>",
            Self::GreenTerminal84 => "PRESET: <GREEN P1 MON>",
            Self::AmberMonitor85 => "PRESET: <AMBER P3 MON>",
        }
    }

    pub fn osd_lines(self) -> (&'static str, &'static str) {
        match self {
            Self::LivingRoom89 => ("PRESET 1", "LIV RM89"),
            Self::Trinitron90 => ("PRESET 2", "TRINIT90"),
            Self::Bedroom13Rf86 => ("PRESET 3", "BED 13IN"),
            Self::BasementWood82 => ("PRESET 4", "BSMNT 82"),
            Self::VhsVcrDeck91 => ("PRESET 5", "VHS DECK"),
            Self::ArcadeCab83 => ("PRESET 6", "ARCD CAB"),
            Self::SonyPvm20M2 => ("PRESET 7", "PVM 20M2"),
            Self::BwPortable77 => ("PRESET 8", "B&W 1977"),
            Self::GreenTerminal84 => ("PRESET 9", "GREEN P1"),
            Self::AmberMonitor85 => ("PRESET 0", "AMBER P3"),
        }
    }

    /// Returns `(barrel_distortion, glass_intensity, crt_config)` for this preset.
    pub fn recipe(self) -> (bool, u8, CrtConfig) {
        use crate::rendering::{CrtMaskMode, CrtSignalMode};
        match self {
            Self::LivingRoom89 => (true, 60, CrtConfig::default()),
            Self::Trinitron90 => (
                true,
                70,
                CrtConfig {
                    signal_mode: CrtSignalMode::SVideo,
                    mask_mode: CrtMaskMode::ApertureGrille,
                    mask_intensity: 50,
                    scanline_intensity: 50,
                    phosphor_warmth: 40,
                    glow_intensity: 45,
                    afterglow: 10,
                    blur_amount: 30,
                    rgb_fringe: 10,
                    curvature_strength: 45,
                    vignette_strength: 10,
                    color_saturation: 10,
                    brightness: -5,
                    contrast: 10,
                },
            ),
            Self::Bedroom13Rf86 => (
                true,
                70,
                CrtConfig {
                    signal_mode: CrtSignalMode::RfChannel3,
                    mask_mode: CrtMaskMode::CoarseSlot,
                    mask_intensity: 75,
                    scanline_intensity: 45,
                    phosphor_warmth: 45,
                    glow_intensity: 55,
                    afterglow: 5,
                    blur_amount: 20,
                    rgb_fringe: 35,
                    curvature_strength: 48,
                    vignette_strength: 30,
                    color_saturation: 5,
                    brightness: 0,
                    contrast: 5,
                },
            ),
            Self::BasementWood82 => (
                true,
                65,
                CrtConfig {
                    signal_mode: CrtSignalMode::NtscComposite,
                    mask_mode: CrtMaskMode::CoarseSlot,
                    mask_intensity: 70,
                    scanline_intensity: 50,
                    phosphor_warmth: 70,
                    glow_intensity: 60,
                    afterglow: 15,
                    blur_amount: 25,
                    rgb_fringe: 25,
                    curvature_strength: 42,
                    vignette_strength: 35,
                    color_saturation: -10,
                    brightness: -5,
                    contrast: 8,
                },
            ),
            Self::VhsVcrDeck91 => (
                true,
                65,
                CrtConfig {
                    signal_mode: CrtSignalMode::VhsTape,
                    mask_mode: CrtMaskMode::SlotMask,
                    mask_intensity: 55,
                    scanline_intensity: 40,
                    phosphor_warmth: 45,
                    glow_intensity: 50,
                    afterglow: 20,
                    blur_amount: 35,
                    rgb_fringe: 20,
                    curvature_strength: 36,
                    vignette_strength: 26,
                    color_saturation: 15,
                    brightness: -2,
                    contrast: 6,
                },
            ),
            Self::ArcadeCab83 => (
                true,
                75,
                CrtConfig {
                    signal_mode: CrtSignalMode::ArcadeRgb,
                    mask_mode: CrtMaskMode::ArcadeDot,
                    mask_intensity: 80,
                    scanline_intensity: 65,
                    phosphor_warmth: 30,
                    glow_intensity: 70,
                    afterglow: 10,
                    blur_amount: 10,
                    rgb_fringe: 25,
                    curvature_strength: 46,
                    vignette_strength: 32,
                    color_saturation: 20,
                    brightness: -4,
                    contrast: 18,
                },
            ),
            Self::SonyPvm20M2 => (
                true,
                40,
                CrtConfig {
                    signal_mode: CrtSignalMode::RgbPvm,
                    mask_mode: CrtMaskMode::ApertureGrille,
                    mask_intensity: 70,
                    scanline_intensity: 70,
                    phosphor_warmth: 15,
                    glow_intensity: 35,
                    afterglow: 0,
                    blur_amount: 0,
                    rgb_fringe: 0,
                    curvature_strength: 16,
                    vignette_strength: 12,
                    color_saturation: 5,
                    brightness: 0,
                    contrast: 12,
                },
            ),
            Self::BwPortable77 => (
                true,
                75,
                CrtConfig {
                    signal_mode: CrtSignalMode::Bw1970sTv,
                    mask_mode: CrtMaskMode::Off,
                    mask_intensity: 0,
                    scanline_intensity: 55,
                    phosphor_warmth: 15,
                    glow_intensity: 55,
                    afterglow: 20,
                    blur_amount: 25,
                    rgb_fringe: 0,
                    curvature_strength: 50,
                    vignette_strength: 38,
                    color_saturation: 0,
                    brightness: -3,
                    contrast: 22,
                },
            ),
            Self::GreenTerminal84 => (
                true,
                65,
                CrtConfig {
                    signal_mode: CrtSignalMode::GreenPhosphor,
                    mask_mode: CrtMaskMode::Off,
                    mask_intensity: 0,
                    scanline_intensity: 65,
                    phosphor_warmth: 0,
                    glow_intensity: 75,
                    afterglow: 75,
                    blur_amount: 15,
                    rgb_fringe: 0,
                    curvature_strength: 40,
                    vignette_strength: 32,
                    color_saturation: 0,
                    brightness: -4,
                    contrast: 20,
                },
            ),
            Self::AmberMonitor85 => (
                true,
                65,
                CrtConfig {
                    signal_mode: CrtSignalMode::AmberPhosphor,
                    mask_mode: CrtMaskMode::Off,
                    mask_intensity: 0,
                    scanline_intensity: 60,
                    phosphor_warmth: 0,
                    glow_intensity: 70,
                    afterglow: 60,
                    blur_amount: 10,
                    rgb_fringe: 0,
                    curvature_strength: 38,
                    vignette_strength: 30,
                    color_saturation: 0,
                    brightness: -2,
                    contrast: 18,
                },
            ),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TvCabinetTheme {
    #[default]
    CharcoalXbr1990,
    TitaniumHifi1991,
    WalnutSilver1987,
    RosewoodBrass1988,
    Stereo91Wings,
    AnthraciteVisor1992,
}

impl TvCabinetTheme {
    pub const ALL: [TvCabinetTheme; 6] = [
        Self::CharcoalXbr1990,
        Self::TitaniumHifi1991,
        Self::WalnutSilver1987,
        Self::RosewoodBrass1988,
        Self::Stereo91Wings,
        Self::AnthraciteVisor1992,
    ];

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&t| t == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&t| t == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn parse_cli(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "1a" | "charcoal-xbr" | "charcoal_xbr" | "charcoal_xbr1990" | "charcoal_xbr_1990" => {
                Some(Self::CharcoalXbr1990)
            }
            "1b" | "titanium-hifi" | "titanium_hifi" | "titanium_hifi1991"
            | "titanium_hifi_1991" => Some(Self::TitaniumHifi1991),
            "2a" | "walnut-silver" | "walnut_silver" | "walnut_silver1987"
            | "walnut_silver_1987" => Some(Self::WalnutSilver1987),
            "2b"
            | "rosewood-brass"
            | "rosewood_brass"
            | "rosewood_brass1988"
            | "rosewood_brass_1988" => Some(Self::RosewoodBrass1988),
            "3a" | "stereo91-wings" | "stereo91_wings" => Some(Self::Stereo91Wings),
            "3b"
            | "anthracite-visor"
            | "anthracite_visor"
            | "anthracite_visor1992"
            | "anthracite_visor_1992" => Some(Self::AnthraciteVisor1992),
            _ => None,
        }
    }

    pub fn short_menu_label(self) -> &'static str {
        match self {
            Self::CharcoalXbr1990 => "90 CHARCOAL XBR",
            Self::TitaniumHifi1991 => "91 TITANIUM HIFI",
            Self::WalnutSilver1987 => "87 WALNUT SILVER",
            Self::RosewoodBrass1988 => "88 ROSEWD BRASS",
            Self::Stereo91Wings => "91 STEREO WINGS",
            Self::AnthraciteVisor1992 => "92 ANTHRAC VISOR",
        }
    }

    pub fn pause_short_label(self) -> &'static str {
        match self {
            Self::CharcoalXbr1990 => "90 XBR",
            Self::TitaniumHifi1991 => "91 HIFI",
            Self::WalnutSilver1987 => "87 WOOD",
            Self::RosewoodBrass1988 => "88 ROSE",
            Self::Stereo91Wings => "91 ST91",
            Self::AnthraciteVisor1992 => "92 VISR",
        }
    }

    pub fn full_label(self) -> &'static str {
        match self {
            Self::CharcoalXbr1990 => "1990 CHARCOAL XBR",
            Self::TitaniumHifi1991 => "1991 TITANIUM HI-FI",
            Self::WalnutSilver1987 => "1987 WALNUT & SILVER",
            Self::RosewoodBrass1988 => "1988 ROSEWOOD & BRASS",
            Self::Stereo91Wings => "1991 STEREO91 WINGS",
            Self::AnthraciteVisor1992 => "1992 ANTHRACITE VISOR",
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct EmulatorConfig {
    pub recent_games: Vec<String>,
    pub crt_enabled: bool,
    pub barrel_distortion: bool,
    pub audio_volume: u32,
    #[serde(default)]
    pub key_bindings: Option<KeyBindings>,
    #[serde(default = "default_region")]
    pub region: String,
    #[serde(default)]
    pub input_bindings: InputBindings,
    #[serde(default = "default_glass_intensity")]
    pub glass_intensity: u8,
    #[serde(default)]
    pub config_version: u32,
    #[serde(default)]
    pub crt_config: CrtConfig,
    #[serde(default = "default_true")]
    pub check_for_updates: bool,
    #[serde(default)]
    pub favorite_games: Vec<String>,
    #[serde(default)]
    pub rom_directory: Option<String>,
    #[serde(default)]
    pub auto_discover_roms: bool,
    #[serde(default)]
    pub auto_discover_default_applied: bool,
    #[serde(default)]
    pub watch_directories: Vec<String>,
    #[serde(default)]
    pub tv_curved_default_applied: bool,
    #[serde(default)]
    pub controller_ab_default_applied: bool,
    #[serde(default)]
    pub keyboard_turbo_ui_default_applied: bool,
    #[serde(default)]
    pub analog_crt_default_applied: bool,
    #[serde(default)]
    pub last_crt_screen_preset: CrtScreenPreset,
    #[serde(default)]
    pub tv_cabinet_theme: TvCabinetTheme,
    /// When `--tv-theme` overrides the cabinet in memory, stores the persisted
    /// theme so unrelated saves never overwrite disk until the user explicitly
    /// changes the theme in UI.
    #[serde(skip)]
    pub unsaved_tv_theme_persisted: Option<TvCabinetTheme>,
    /// When `--filter` overrides the video filter in memory, stores the persisted
    /// `(crt_enabled, signal_mode)` so unrelated saves never overwrite disk until
    /// the user explicitly changes the filter or signal mode in UI.
    #[serde(skip)]
    pub unsaved_filter_persisted: Option<(bool, CrtSignalMode)>,
    /// When `--crt-preset` overrides the full CRT screen state in memory, stores
    /// the persisted `(crt_enabled, barrel_distortion, glass_intensity, crt_config,
    /// last_crt_screen_preset)` so unrelated saves never overwrite disk until the
    /// user explicitly edits CRT settings in UI.
    #[serde(skip)]
    pub unsaved_crt_preset_persisted: Option<(bool, bool, u8, CrtConfig, CrtScreenPreset)>,
}

impl EmulatorConfig {
    pub fn apply_cli_tv_theme_override(&mut self, theme: TvCabinetTheme) {
        if self.unsaved_tv_theme_persisted.is_none() {
            self.unsaved_tv_theme_persisted = Some(self.tv_cabinet_theme);
        }
        self.tv_cabinet_theme = theme;
    }

    pub fn set_tv_cabinet_theme_persisted(&mut self, theme: TvCabinetTheme) {
        self.tv_cabinet_theme = theme;
        self.unsaved_tv_theme_persisted = None;
    }

    pub fn video_filter_preset(&self) -> VideoFilterPreset {
        if !self.crt_enabled {
            VideoFilterPreset::RawPixels
        } else {
            match self.crt_config.signal_mode {
                CrtSignalMode::NtscComposite => VideoFilterPreset::NtscComposite,
                CrtSignalMode::RfChannel3 => VideoFilterPreset::RfChannel3,
                CrtSignalMode::SVideo => VideoFilterPreset::SVideo,
                CrtSignalMode::RgbPvm => VideoFilterPreset::RgbPvm,
                CrtSignalMode::VhsTape => VideoFilterPreset::VhsTape,
                CrtSignalMode::ArcadeRgb => VideoFilterPreset::ArcadeRgb,
                CrtSignalMode::Bw1970sTv => VideoFilterPreset::Bw1970sTv,
                CrtSignalMode::GreenPhosphor => VideoFilterPreset::GreenPhosphor,
                CrtSignalMode::AmberPhosphor => VideoFilterPreset::AmberPhosphor,
            }
        }
    }

    fn apply_video_filter_fields(&mut self, preset: VideoFilterPreset) {
        match preset {
            VideoFilterPreset::NtscComposite => {
                self.crt_enabled = true;
                self.crt_config.signal_mode = CrtSignalMode::NtscComposite;
            }
            VideoFilterPreset::RfChannel3 => {
                self.crt_enabled = true;
                self.crt_config.signal_mode = CrtSignalMode::RfChannel3;
            }
            VideoFilterPreset::SVideo => {
                self.crt_enabled = true;
                self.crt_config.signal_mode = CrtSignalMode::SVideo;
            }
            VideoFilterPreset::RgbPvm => {
                self.crt_enabled = true;
                self.crt_config.signal_mode = CrtSignalMode::RgbPvm;
            }
            VideoFilterPreset::VhsTape => {
                self.crt_enabled = true;
                self.crt_config.signal_mode = CrtSignalMode::VhsTape;
            }
            VideoFilterPreset::ArcadeRgb => {
                self.crt_enabled = true;
                self.crt_config.signal_mode = CrtSignalMode::ArcadeRgb;
            }
            VideoFilterPreset::Bw1970sTv => {
                self.crt_enabled = true;
                self.crt_config.signal_mode = CrtSignalMode::Bw1970sTv;
            }
            VideoFilterPreset::GreenPhosphor => {
                self.crt_enabled = true;
                self.crt_config.signal_mode = CrtSignalMode::GreenPhosphor;
            }
            VideoFilterPreset::AmberPhosphor => {
                self.crt_enabled = true;
                self.crt_config.signal_mode = CrtSignalMode::AmberPhosphor;
            }
            VideoFilterPreset::RawPixels => {
                self.crt_enabled = false;
            }
        }
    }

    pub fn apply_cli_filter_override(&mut self, preset: VideoFilterPreset) {
        if self.unsaved_filter_persisted.is_none() {
            let persisted = match self.unsaved_crt_preset_persisted {
                Some((crt_enabled, _, _, ref crt_cfg, _)) => (crt_enabled, crt_cfg.signal_mode),
                None => (self.crt_enabled, self.crt_config.signal_mode),
            };
            self.unsaved_filter_persisted = Some(persisted);
        }
        self.apply_video_filter_fields(preset);
    }

    pub fn set_video_filter_preset_persisted(&mut self, preset: VideoFilterPreset) {
        self.apply_video_filter_fields(preset);
        self.unsaved_filter_persisted = None;
        self.unsaved_crt_preset_persisted = None;
    }

    pub fn set_signal_mode_persisted(&mut self, mode: CrtSignalMode) {
        self.crt_enabled = true;
        self.crt_config.signal_mode = mode;
        self.unsaved_filter_persisted = None;
        self.unsaved_crt_preset_persisted = None;
    }

    pub fn active_crt_screen_preset(&self) -> Option<CrtScreenPreset> {
        if !self.crt_enabled {
            return None;
        }
        CrtScreenPreset::ALL.into_iter().find(|&preset| {
            let (barrel, glass, cfg) = preset.recipe();
            self.barrel_distortion == barrel
                && self.glass_intensity == glass
                && self.crt_config == cfg
        })
    }

    pub fn crt_screen_preset_settings_label(&self) -> &'static str {
        match self.active_crt_screen_preset() {
            Some(preset) => preset.settings_row_label(),
            None => "PRESET: <CUSTOM>",
        }
    }

    pub fn crt_screen_preset_value_label(&self) -> &'static str {
        match self.active_crt_screen_preset() {
            Some(preset) => preset.crt_settings_label(),
            None => "<CUSTOM>",
        }
    }

    pub fn apply_crt_screen_preset(&mut self, preset: CrtScreenPreset) {
        let (barrel, glass, cfg) = preset.recipe();
        self.crt_enabled = true;
        self.barrel_distortion = barrel;
        self.glass_intensity = glass;
        self.crt_config = cfg;
        self.last_crt_screen_preset = preset;
    }

    pub fn apply_cli_crt_preset_override(&mut self, preset: CrtScreenPreset) {
        if self.unsaved_crt_preset_persisted.is_none() {
            self.unsaved_crt_preset_persisted = Some((
                self.crt_enabled,
                self.barrel_distortion,
                self.glass_intensity,
                self.crt_config.clone(),
                self.last_crt_screen_preset,
            ));
        }
        self.apply_crt_screen_preset(preset);
    }

    pub fn set_crt_screen_preset_persisted(&mut self, preset: CrtScreenPreset) {
        self.apply_crt_screen_preset(preset);
        self.unsaved_filter_persisted = None;
        self.unsaved_crt_preset_persisted = None;
    }

    pub fn step_crt_screen_preset(&mut self, forward: bool) -> CrtScreenPreset {
        let base = self
            .active_crt_screen_preset()
            .unwrap_or(self.last_crt_screen_preset);
        let next = if forward { base.next() } else { base.prev() };
        self.set_crt_screen_preset_persisted(next);
        next
    }

    pub fn reset_crt_defaults(&mut self) {
        self.set_crt_screen_preset_persisted(CrtScreenPreset::LivingRoom89);
    }
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            up: "W".to_string(),
            down: "S".to_string(),
            left: "A".to_string(),
            right: "D".to_string(),
            a: "K".to_string(),
            b: "J".to_string(),
            start: "Enter".to_string(),
            select: "RightShift".to_string(),
            turbo_a: "I".to_string(),
            turbo_b: "U".to_string(),
        }
    }
}

impl Default for KeyboardBindings {
    fn default() -> Self {
        Self::wasd_jk()
    }
}

impl Default for ControllerBindings {
    fn default() -> Self {
        Self::direct_ab()
    }
}

impl Default for InputBindings {
    fn default() -> Self {
        Self {
            keyboard_p1: KeyboardBindings::wasd_jk(),
            keyboard_p2: KeyboardBindings::p2_arrows(),
            controller_p1: ControllerBindings::default(),
            controller_p2: ControllerBindings::default(),
        }
    }
}

impl Default for EmulatorConfig {
    fn default() -> Self {
        Self {
            recent_games: Vec::new(),
            crt_enabled: true,
            barrel_distortion: true,
            audio_volume: 100,
            key_bindings: None,
            region: "ntsc".to_string(),
            input_bindings: InputBindings::default(),
            glass_intensity: 60,
            config_version: 3,
            crt_config: CrtConfig::default(),
            check_for_updates: true,
            favorite_games: Vec::new(),
            rom_directory: None,
            auto_discover_roms: false,
            auto_discover_default_applied: true,
            watch_directories: Vec::new(),
            tv_curved_default_applied: true,
            controller_ab_default_applied: true,
            keyboard_turbo_ui_default_applied: true,
            analog_crt_default_applied: true,
            last_crt_screen_preset: CrtScreenPreset::default(),
            tv_cabinet_theme: TvCabinetTheme::default(),
            unsaved_tv_theme_persisted: None,
            unsaved_filter_persisted: None,
            unsaved_crt_preset_persisted: None,
        }
    }
}

pub fn config_dir() -> PathBuf {
    let home = env::var("USERPROFILE")
        .or_else(|_| env::var("HOME"))
        .unwrap_or_else(|_| ".".to_string());
    Path::new(&home).join(".nes-emulator")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

pub fn load_config() -> EmulatorConfig {
    let path = config_path();
    let mut cfg = load_config_from_path(&path);
    if apply_user_auto_discover_default(&mut cfg) {
        save_config_to_path(&cfg, &path);
    }
    cfg
}

pub fn apply_user_auto_discover_default(cfg: &mut EmulatorConfig) -> bool {
    if !cfg.auto_discover_default_applied {
        cfg.auto_discover_roms = true;
        cfg.auto_discover_default_applied = true;
        return true;
    }
    false
}

pub fn load_config_from_path(path: &Path) -> EmulatorConfig {
    if path.exists() {
        if let Ok(data) = fs::read_to_string(path) {
            if let Ok(cfg) = serde_json::from_str::<EmulatorConfig>(&data) {
                let (cfg, migrated) = migrate_config(cfg);
                if migrated {
                    save_config_to_path(&cfg, path);
                }
                return cfg;
            }
        }
    }

    let mut cfg = EmulatorConfig::default();
    if !path.exists() {
        cfg.auto_discover_roms = true;
        cfg.auto_discover_default_applied = true;
    }
    save_config_to_path(&cfg, path);
    cfg
}

fn migrate_config(mut cfg: EmulatorConfig) -> (EmulatorConfig, bool) {
    let mut migrated = false;

    if cfg.config_version < 2 {
        if let Some(old) = &cfg.key_bindings {
            cfg.input_bindings.keyboard_p1 = KeyboardBindings {
                up: old.up.clone(),
                down: old.down.clone(),
                left: old.left.clone(),
                right: old.right.clone(),
                a: old.a.clone(),
                b: old.b.clone(),
                start: old.start.clone(),
                select: old.select.clone(),
                turbo_a: old.turbo_a.clone(),
                turbo_b: old.turbo_b.clone(),
            };
            cfg.key_bindings = None;
        }
        cfg.config_version = 2;
        migrated = true;
    }

    if cfg.config_version < 3 {
        cfg.config_version = 3;
        migrated = true;
    }

    if !cfg.tv_curved_default_applied {
        cfg.barrel_distortion = true;
        if cfg.crt_config.curvature_strength <= 15 {
            cfg.crt_config.curvature_strength = 28;
        }
        cfg.tv_curved_default_applied = true;
        migrated = true;
    }

    if !cfg.controller_ab_default_applied {
        if cfg.input_bindings.controller_p1.layout_preset() == ControllerLayoutPreset::AltBy {
            cfg.input_bindings
                .controller_p1
                .apply_layout_preset(ControllerLayoutPreset::DirectAb);
        }
        if cfg.input_bindings.controller_p2.layout_preset() == ControllerLayoutPreset::AltBy {
            cfg.input_bindings
                .controller_p2
                .apply_layout_preset(ControllerLayoutPreset::DirectAb);
        }
        cfg.controller_ab_default_applied = true;
        migrated = true;
    }

    if !cfg.keyboard_turbo_ui_default_applied {
        let p1 = &mut cfg.input_bindings.keyboard_p1;
        if p1.up == "W"
            && p1.down == "S"
            && p1.left == "A"
            && p1.right == "D"
            && p1.a == "K"
            && p1.b == "J"
            && p1.start == "Enter"
            && p1.select == "RightShift"
            && p1.turbo_a == "Z"
            && p1.turbo_b == "X"
        {
            p1.turbo_a = "I".to_string();
            p1.turbo_b = "U".to_string();
        }
        cfg.keyboard_turbo_ui_default_applied = true;
        migrated = true;
    }

    if !cfg.analog_crt_default_applied {
        cfg.crt_config.signal_mode = CrtSignalMode::NtscComposite;
        if cfg.crt_config.scanline_intensity == 40 {
            cfg.crt_config.scanline_intensity = 55;
        }
        if cfg.crt_config.mask_intensity == 50 {
            cfg.crt_config.mask_intensity = 65;
        }
        cfg.analog_crt_default_applied = true;
        migrated = true;
    }

    (cfg, migrated)
}

pub fn save_config(cfg: &EmulatorConfig) {
    save_config_to_path(cfg, &config_path());
}

pub fn save_config_to_path(cfg: &EmulatorConfig, path: &Path) {
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let persisted_copy;
    let to_write = if cfg.unsaved_tv_theme_persisted.is_some()
        || cfg.unsaved_filter_persisted.is_some()
        || cfg.unsaved_crt_preset_persisted.is_some()
    {
        let mut copy = cfg.clone();
        if let Some(persisted) = cfg.unsaved_tv_theme_persisted {
            copy.tv_cabinet_theme = persisted;
            copy.unsaved_tv_theme_persisted = None;
        }
        if let Some((crt_enabled, signal_mode)) = cfg.unsaved_filter_persisted {
            copy.crt_enabled = crt_enabled;
            copy.crt_config.signal_mode = signal_mode;
            copy.unsaved_filter_persisted = None;
        }
        if let Some((crt_enabled, barrel, glass, ref crt_cfg, last_preset)) =
            cfg.unsaved_crt_preset_persisted
        {
            copy.crt_enabled = crt_enabled;
            copy.barrel_distortion = barrel;
            copy.glass_intensity = glass;
            copy.crt_config = crt_cfg.clone();
            copy.last_crt_screen_preset = last_preset;
            copy.unsaved_crt_preset_persisted = None;
        }
        persisted_copy = copy;
        &persisted_copy
    } else {
        cfg
    };
    if let Ok(data) = serde_json::to_string_pretty(to_write) {
        let _ = fs::write(path, data);
    }
}

pub fn add_recent_game(cfg: &mut EmulatorConfig, path: &str) {
    cfg.recent_games.retain(|p| p != path);
    cfg.recent_games.insert(0, path.to_string());
    cfg.recent_games.truncate(10);
}

pub fn promote_rom_reference(
    cfg: &mut EmulatorConfig,
    source_path: &Path,
    vault_link_path: &Path,
) -> bool {
    let vault_str = vault_link_path.to_string_lossy().to_string();
    let source_str = source_path.to_string_lossy().to_string();
    let source_canon = fs::canonicalize(source_path).ok();
    let vault_canon = fs::canonicalize(vault_link_path).ok();

    let matches_target = |entry: &str| -> bool {
        if entry == source_str || entry == vault_str {
            return true;
        }
        let Ok(entry_canon) = fs::canonicalize(entry) else {
            return false;
        };
        source_canon
            .as_ref()
            .is_some_and(|canon| canon == &entry_canon)
            || vault_canon
                .as_ref()
                .is_some_and(|canon| canon == &entry_canon)
    };

    let promote_list = |list: &mut Vec<String>| -> bool {
        let mut updated = Vec::with_capacity(list.len());
        let mut inserted_vault = false;
        let mut changed = false;

        for entry in list.iter() {
            if matches_target(entry) {
                if !inserted_vault {
                    if entry != &vault_str {
                        changed = true;
                    }
                    updated.push(vault_str.clone());
                    inserted_vault = true;
                } else {
                    changed = true;
                }
            } else {
                updated.push(entry.clone());
            }
        }

        if changed {
            *list = updated;
        }
        changed
    };

    let changed_recent = promote_list(&mut cfg.recent_games);
    let changed_fav = promote_list(&mut cfg.favorite_games);
    changed_recent || changed_fav
}

pub fn toggle_favorite(config: &mut EmulatorConfig, path: &str) -> bool {
    if let Some(pos) = config.favorite_games.iter().position(|g| g == path) {
        config.favorite_games.remove(pos);
        false
    } else {
        config.favorite_games.push(path.to_string());
        true
    }
}

pub fn is_favorite(config: &EmulatorConfig, path: &str) -> bool {
    config.favorite_games.iter().any(|g| g == path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_config_path(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time")
            .as_nanos();
        env::temp_dir()
            .join(format!("oxidenes_config_{name}_{nonce}"))
            .join("config.json")
    }

    #[test]
    fn add_recent_game_deduplicates_and_caps_history() {
        let mut cfg = EmulatorConfig::default();
        for i in 0..12 {
            add_recent_game(&mut cfg, &format!("rom_{i}.nes"));
        }
        add_recent_game(&mut cfg, "rom_5.nes");

        assert_eq!(
            cfg.recent_games.first().map(String::as_str),
            Some("rom_5.nes")
        );
        assert_eq!(cfg.recent_games.len(), 10);
        assert_eq!(
            cfg.recent_games
                .iter()
                .filter(|p| p.as_str() == "rom_5.nes")
                .count(),
            1
        );
    }

    #[test]
    fn toggle_favorite_adds_and_removes_path() {
        let mut cfg = EmulatorConfig::default();

        assert!(toggle_favorite(&mut cfg, "test.nes"));
        assert!(is_favorite(&cfg, "test.nes"));
        assert!(!toggle_favorite(&mut cfg, "test.nes"));
        assert!(!is_favorite(&cfg, "test.nes"));
    }

    #[test]
    fn load_config_migrates_v1_key_bindings_and_persists_v3() {
        let path = temp_config_path("migration");
        let dir = path.parent().expect("config dir").to_path_buf();
        fs::create_dir_all(&dir).unwrap();
        let old = r#"{
            "recent_games": [],
            "crt_enabled": true,
            "barrel_distortion": false,
            "audio_volume": 100,
            "key_bindings": {
                "up": "I", "down": "K", "left": "J", "right": "L",
                "a": "A", "b": "B", "start": "Enter", "select": "Space",
                "turbo_a": "T", "turbo_b": "Y"
            },
            "config_version": 1
        }"#;
        fs::write(&path, old).unwrap();

        let cfg = load_config_from_path(&path);

        assert_eq!(cfg.config_version, 3);
        assert_eq!(cfg.input_bindings.keyboard_p1.up, "I");
        assert_eq!(cfg.input_bindings.keyboard_p1.select, "Space");
        assert!(cfg.key_bindings.is_none());
        let saved = fs::read_to_string(&path).unwrap();
        assert!(saved.contains("\"config_version\": 3"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn load_config_writes_default_when_missing() {
        let path = temp_config_path("missing");
        let dir = path.parent().expect("config dir").to_path_buf();

        let cfg = load_config_from_path(&path);

        assert_eq!(cfg.config_version, 3);
        assert!(cfg.auto_discover_roms);
        assert!(path.exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn discovery_fields_default_on_old_json_and_round_trip() {
        let path = temp_config_path("discovery_roundtrip");
        let dir = path.parent().expect("config dir").to_path_buf();
        fs::create_dir_all(&dir).unwrap();

        let legacy_json = r#"{
            "recent_games": [],
            "crt_enabled": true,
            "barrel_distortion": false,
            "audio_volume": 80,
            "config_version": 3
        }"#;
        fs::write(&path, legacy_json).unwrap();
        let loaded = load_config_from_path(&path);
        assert!(!loaded.auto_discover_roms);
        assert!(loaded.watch_directories.is_empty());

        let mut updated = loaded;
        updated.auto_discover_roms = true;
        updated.watch_directories = vec!["/tmp/homebrew".to_string()];
        save_config_to_path(&updated, &path);

        let reloaded = load_config_from_path(&path);
        assert!(reloaded.auto_discover_roms);
        assert_eq!(
            reloaded.watch_directories,
            vec!["/tmp/homebrew".to_string()]
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn legacy_config_enables_curved_tv_once_and_respects_later_toggle() {
        let path = temp_config_path("curved_tv_migration");
        let dir = path.parent().expect("config dir").to_path_buf();
        fs::create_dir_all(&dir).unwrap();

        let legacy_json = r#"{
            "recent_games": [],
            "crt_enabled": true,
            "barrel_distortion": false,
            "audio_volume": 100,
            "config_version": 3
        }"#;
        fs::write(&path, legacy_json).unwrap();

        let migrated = load_config_from_path(&path);
        assert!(migrated.barrel_distortion);
        assert!(migrated.tv_curved_default_applied);
        assert_eq!(migrated.crt_config.curvature_strength, 28);

        let mut manual_flat = migrated;
        manual_flat.barrel_distortion = false;
        save_config_to_path(&manual_flat, &path);

        let reloaded = load_config_from_path(&path);
        assert!(!reloaded.barrel_distortion);
        assert!(reloaded.tv_curved_default_applied);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn promote_rom_reference_upgrades_and_deduplicates() {
        let dir = temp_config_path("promote").parent().unwrap().to_path_buf();
        let src_dir = dir.join("downloads");
        let vault_dir = dir.join("vault");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&vault_dir).unwrap();

        let src = src_dir.join("quest.nes");
        let link = vault_dir.join("quest.nes");
        fs::write(&src, b"dummy").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&src, &link).unwrap();
        #[cfg(not(unix))]
        fs::write(&link, b"dummy").unwrap();

        let src_s = src.to_string_lossy().to_string();
        let link_s = link.to_string_lossy().to_string();
        let mut cfg = EmulatorConfig {
            recent_games: vec![
                "/other/one.nes".to_string(),
                src_s.clone(),
                link_s.clone(),
                "/other/two.nes".to_string(),
            ],
            favorite_games: vec![src_s, "/other/fav.nes".to_string()],
            ..EmulatorConfig::default()
        };

        assert!(promote_rom_reference(&mut cfg, &src, &link));
        assert_eq!(
            cfg.recent_games,
            vec![
                "/other/one.nes".to_string(),
                link_s.clone(),
                "/other/two.nes".to_string(),
            ]
        );
        assert_eq!(
            cfg.favorite_games,
            vec![link_s.clone(), "/other/fav.nes".to_string()]
        );
        assert!(!promote_rom_reference(&mut cfg, &src, &link));

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn apply_user_auto_discover_default_runs_once_and_respects_manual_disable() {
        let legacy_json = r#"{
            "recent_games": [],
            "crt_enabled": true,
            "barrel_distortion": true,
            "audio_volume": 100,
            "config_version": 3,
            "tv_curved_default_applied": true
        }"#;
        let path = temp_config_path("auto_discover_default_once");
        let dir = path.parent().unwrap().to_path_buf();
        fs::create_dir_all(&dir).unwrap();
        fs::write(&path, legacy_json).unwrap();

        let mut cfg = load_config_from_path(&path);
        assert!(!cfg.auto_discover_default_applied);
        assert!(apply_user_auto_discover_default(&mut cfg));
        assert!(cfg.auto_discover_roms);
        assert!(cfg.auto_discover_default_applied);
        save_config_to_path(&cfg, &path);

        // User disables auto-discover manually -> migration does not re-enable it.
        cfg.auto_discover_roms = false;
        save_config_to_path(&cfg, &path);

        let mut reloaded = load_config_from_path(&path);
        assert!(!apply_user_auto_discover_default(&mut reloaded));
        assert!(!reloaded.auto_discover_roms);
        assert!(reloaded.auto_discover_default_applied);

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn controller_presets_default_to_direct_ab_and_support_alt_by() {
        let def = ControllerBindings::default();
        assert_eq!(def.layout_preset(), ControllerLayoutPreset::DirectAb);
        assert_eq!(def.a, "East");
        assert_eq!(def.b, "South");
        assert_eq!(def.turbo_a, "North");
        assert_eq!(def.turbo_b, "West");

        let alt = ControllerBindings::alt_by();
        assert_eq!(alt.layout_preset(), ControllerLayoutPreset::AltBy);
        assert_eq!(alt.a, "South");
        assert_eq!(alt.b, "West");
        assert_eq!(alt.turbo_a, "East");
        assert_eq!(alt.turbo_b, "North");

        let mut custom = def.clone();
        custom.deadzone = 0.45;
        custom.start = "Mode".to_string();
        custom.apply_layout_preset(ControllerLayoutPreset::AltBy);
        assert_eq!(custom.layout_preset(), ControllerLayoutPreset::AltBy);
        assert!((custom.deadzone - 0.45).abs() < f32::EPSILON);
        assert_eq!(custom.start, "Mode");

        let mut hand_edited = def;
        hand_edited.a = "RightTrigger".to_string();
        assert_eq!(hand_edited.layout_preset(), ControllerLayoutPreset::Custom);
    }

    #[test]
    fn legacy_v3_alt_by_controller_migrates_once_and_respects_manual_choice() {
        let path = temp_config_path("controller_ab_migration");
        let dir = path.parent().unwrap().to_path_buf();
        fs::create_dir_all(&dir).unwrap();

        let legacy_json = r#"{
            "recent_games": [],
            "crt_enabled": true,
            "barrel_distortion": true,
            "audio_volume": 100,
            "config_version": 3,
            "tv_curved_default_applied": true,
            "auto_discover_default_applied": true,
            "input_bindings": {
                "keyboard_p1": {
                    "up": "W", "down": "S", "left": "A", "right": "D",
                    "a": "K", "b": "J", "start": "Enter", "select": "RightShift",
                    "turbo_a": "Z", "turbo_b": "X"
                },
                "keyboard_p2": {
                    "up": "Up", "down": "Down", "left": "Left", "right": "Right",
                    "a": "Period", "b": "Comma", "start": "Slash", "select": "RightCtrl",
                    "turbo_a": "Semicolon", "turbo_b": "Apostrophe"
                },
                "controller_p1": {
                    "a": "South", "b": "West", "turbo_a": "East", "turbo_b": "North",
                    "start": "Start", "select": "Select", "deadzone": 0.3
                },
                "controller_p2": {
                    "a": "RightTrigger", "b": "West", "turbo_a": "East", "turbo_b": "North",
                    "start": "Start", "select": "Select", "deadzone": 0.35
                }
            }
        }"#;
        fs::write(&path, legacy_json).unwrap();

        let mut migrated = load_config_from_path(&path);
        assert!(migrated.controller_ab_default_applied);
        assert_eq!(
            migrated.input_bindings.controller_p1.layout_preset(),
            ControllerLayoutPreset::DirectAb
        );
        // Custom P2 mapping must remain untouched.
        assert_eq!(migrated.input_bindings.controller_p2.a, "RightTrigger");

        // Switching manually to AltBy stays persisted across reloads.
        migrated
            .input_bindings
            .controller_p1
            .apply_layout_preset(ControllerLayoutPreset::AltBy);
        save_config_to_path(&migrated, &path);

        let reloaded = load_config_from_path(&path);
        assert_eq!(
            reloaded.input_bindings.controller_p1.layout_preset(),
            ControllerLayoutPreset::AltBy
        );
        assert!(reloaded.controller_ab_default_applied);

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn keyboard_presets_and_legacy_turbo_migration_respect_custom_bindings() {
        let p1 = KeyboardBindings::default();
        assert_eq!(p1.p1_layout_preset(), KeyboardLayoutPreset::WasdJk);
        assert_eq!(p1.turbo_a, "I");
        assert_eq!(p1.turbo_b, "U");

        let mut switched = p1.clone();
        switched.start = "Space".to_string();
        switched.apply_p1_layout_preset(KeyboardLayoutPreset::ArrowsZx);
        assert_eq!(switched.p1_layout_preset(), KeyboardLayoutPreset::ArrowsZx);
        assert_eq!(switched.start, "Space");
        assert_eq!(switched.a, "X");
        assert_eq!(switched.b, "Z");
        assert_eq!(switched.turbo_a, "S");
        assert_eq!(switched.turbo_b, "A");

        switched.a = "Q".to_string();
        assert_eq!(switched.p1_layout_preset(), KeyboardLayoutPreset::Custom);

        let p2 = InputBindings::default().keyboard_p2;
        assert_eq!(
            p2.p2_layout_preset(),
            KeyboardP2LayoutPreset::ArrowsPeriodComma
        );
        let mut p2_switched = p2.clone();
        p2_switched.apply_p2_layout_preset(KeyboardP2LayoutPreset::IjklPeriodComma);
        assert_eq!(
            p2_switched.p2_layout_preset(),
            KeyboardP2LayoutPreset::IjklPeriodComma
        );
        assert_eq!(p2_switched.up, "I");
        assert_eq!(p2_switched.right, "L");

        // Legacy untouched WASD+J/K+Z/X migrates once to U/I and stays customizable afterwards.
        let path = temp_config_path("kb_turbo_ui_migration");
        let dir = path.parent().unwrap().to_path_buf();
        fs::create_dir_all(&dir).unwrap();
        let legacy_json = r#"{
            "recent_games": [],
            "crt_enabled": true,
            "barrel_distortion": true,
            "audio_volume": 100,
            "config_version": 3,
            "tv_curved_default_applied": true,
            "auto_discover_default_applied": true,
            "controller_ab_default_applied": true,
            "analog_crt_default_applied": true,
            "input_bindings": {
                "keyboard_p1": {
                    "up": "W", "down": "S", "left": "A", "right": "D",
                    "a": "K", "b": "J", "start": "Enter", "select": "RightShift",
                    "turbo_a": "Z", "turbo_b": "X"
                },
                "keyboard_p2": {
                    "up": "Up", "down": "Down", "left": "Left", "right": "Right",
                    "a": "Period", "b": "Comma", "start": "Slash", "select": "RightCtrl",
                    "turbo_a": "Semicolon", "turbo_b": "Apostrophe"
                },
                "controller_p1": {
                    "a": "East", "b": "South", "turbo_a": "North", "turbo_b": "West",
                    "start": "Start", "select": "Select", "deadzone": 0.3
                },
                "controller_p2": {
                    "a": "East", "b": "South", "turbo_a": "North", "turbo_b": "West",
                    "start": "Start", "select": "Select", "deadzone": 0.3
                }
            }
        }"#;
        fs::write(&path, legacy_json).unwrap();
        let mut migrated = load_config_from_path(&path);
        assert!(migrated.keyboard_turbo_ui_default_applied);
        assert_eq!(migrated.input_bindings.keyboard_p1.turbo_a, "I");
        assert_eq!(migrated.input_bindings.keyboard_p1.turbo_b, "U");

        // User explicitly choosing Z/X stays persisted on reload.
        migrated.input_bindings.keyboard_p1.turbo_a = "Z".to_string();
        migrated.input_bindings.keyboard_p1.turbo_b = "X".to_string();
        save_config_to_path(&migrated, &path);
        let reloaded = load_config_from_path(&path);
        assert_eq!(reloaded.input_bindings.keyboard_p1.turbo_a, "Z");
        assert_eq!(reloaded.input_bindings.keyboard_p1.turbo_b, "X");

        // Custom legacy bindings are untouched by the migration.
        let custom_json = legacy_json.replace("\"turbo_a\": \"Z\"", "\"turbo_a\": \"O\"");
        fs::write(&path, custom_json).unwrap();
        let custom_loaded = load_config_from_path(&path);
        assert!(custom_loaded.keyboard_turbo_ui_default_applied);
        assert_eq!(custom_loaded.input_bindings.keyboard_p1.turbo_a, "O");
        assert_eq!(custom_loaded.input_bindings.keyboard_p1.turbo_b, "X");

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn tv_cabinet_theme_cycles_parses_and_round_trips_serde() {
        let mut t = TvCabinetTheme::default();
        assert_eq!(t, TvCabinetTheme::CharcoalXbr1990);
        for expected in TvCabinetTheme::ALL {
            assert_eq!(t, expected);
            t = t.next();
        }
        assert_eq!(t, TvCabinetTheme::CharcoalXbr1990);
        for expected in TvCabinetTheme::ALL.into_iter().rev() {
            t = t.prev();
            assert_eq!(t, expected);
        }

        let cases = [
            ("1a", TvCabinetTheme::CharcoalXbr1990),
            ("charcoal-xbr", TvCabinetTheme::CharcoalXbr1990),
            ("1B", TvCabinetTheme::TitaniumHifi1991),
            ("titanium-hifi", TvCabinetTheme::TitaniumHifi1991),
            ("2a", TvCabinetTheme::WalnutSilver1987),
            ("walnut-silver", TvCabinetTheme::WalnutSilver1987),
            ("2b", TvCabinetTheme::RosewoodBrass1988),
            ("rosewood-brass", TvCabinetTheme::RosewoodBrass1988),
            ("3a", TvCabinetTheme::Stereo91Wings),
            ("stereo91-wings", TvCabinetTheme::Stereo91Wings),
            ("3b", TvCabinetTheme::AnthraciteVisor1992),
            ("anthracite-visor", TvCabinetTheme::AnthraciteVisor1992),
        ];
        for (raw, expected) in cases {
            assert_eq!(TvCabinetTheme::parse_cli(raw), Some(expected), "raw={raw}");
        }
        assert_eq!(TvCabinetTheme::parse_cli("unknown"), None);

        let path = temp_config_path("tv_theme_roundtrip");
        let dir = path.parent().unwrap().to_path_buf();
        fs::create_dir_all(&dir).unwrap();
        let legacy_json = r#"{
            "recent_games": [],
            "crt_enabled": true,
            "barrel_distortion": true,
            "audio_volume": 100,
            "config_version": 3,
            "tv_curved_default_applied": true,
            "auto_discover_default_applied": true,
            "controller_ab_default_applied": true
        }"#;
        fs::write(&path, legacy_json).unwrap();
        let loaded = load_config_from_path(&path);
        assert_eq!(loaded.tv_cabinet_theme, TvCabinetTheme::CharcoalXbr1990);

        for theme in TvCabinetTheme::ALL {
            let mut cfg = loaded.clone();
            cfg.tv_cabinet_theme = theme;
            save_config_to_path(&cfg, &path);
            let reloaded = load_config_from_path(&path);
            assert_eq!(reloaded.tv_cabinet_theme, theme);
        }

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn cli_tv_theme_override_preserves_persisted_theme_until_user_changes_it() {
        let path = temp_config_path("cli_tv_override");
        let dir = path.parent().unwrap().to_path_buf();
        fs::create_dir_all(&dir).unwrap();

        let mut cfg = EmulatorConfig {
            tv_cabinet_theme: TvCabinetTheme::WalnutSilver1987,
            audio_volume: 65,
            ..EmulatorConfig::default()
        };
        save_config_to_path(&cfg, &path);

        // Apply CLI override and save an unrelated setting (volume change).
        cfg.apply_cli_tv_theme_override(TvCabinetTheme::Stereo91Wings);
        assert_eq!(cfg.tv_cabinet_theme, TvCabinetTheme::Stereo91Wings);
        cfg.audio_volume = 40;
        save_config_to_path(&cfg, &path);

        let after_unrelated = load_config_from_path(&path);
        assert_eq!(after_unrelated.audio_volume, 40);
        assert_eq!(
            after_unrelated.tv_cabinet_theme,
            TvCabinetTheme::WalnutSilver1987,
            "unrelated save must keep persisted tv_cabinet_theme untouched"
        );
        assert_eq!(cfg.tv_cabinet_theme, TvCabinetTheme::Stereo91Wings);

        // Explicit user TV theme change clears override and persists new theme.
        cfg.set_tv_cabinet_theme_persisted(TvCabinetTheme::RosewoodBrass1988);
        save_config_to_path(&cfg, &path);

        let after_explicit = load_config_from_path(&path);
        assert_eq!(
            after_explicit.tv_cabinet_theme,
            TvCabinetTheme::RosewoodBrass1988
        );

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn video_filter_preset_cycles_parses_and_migrates_once() {
        let mut p = VideoFilterPreset::NtscComposite;
        for expected in VideoFilterPreset::ALL {
            assert_eq!(p, expected);
            assert_eq!(expected.pause_label().len(), 14);
            assert_eq!(expected.pause_label().as_bytes()[5], b'<');
            assert_eq!(expected.pause_label().as_bytes()[13], b'>');
            assert!(expected.settings_menu_label().len() <= 22);
            p = p.next();
        }
        assert_eq!(p, VideoFilterPreset::NtscComposite);
        for expected in VideoFilterPreset::ALL.into_iter().rev() {
            p = p.prev();
            assert_eq!(p, expected);
        }

        for (raw, expected) in [
            ("composite", VideoFilterPreset::NtscComposite),
            ("ntsc", VideoFilterPreset::NtscComposite),
            ("av", VideoFilterPreset::NtscComposite),
            ("rf", VideoFilterPreset::RfChannel3),
            ("ch03", VideoFilterPreset::RfChannel3),
            ("rf-channel-3", VideoFilterPreset::RfChannel3),
            ("svideo", VideoFilterPreset::SVideo),
            ("s-video", VideoFilterPreset::SVideo),
            ("rgb", VideoFilterPreset::RgbPvm),
            ("pvm", VideoFilterPreset::RgbPvm),
            ("vhs", VideoFilterPreset::VhsTape),
            ("vcr", VideoFilterPreset::VhsTape),
            ("arcade", VideoFilterPreset::ArcadeRgb),
            ("jamma", VideoFilterPreset::ArcadeRgb),
            ("bw", VideoFilterPreset::Bw1970sTv),
            ("70s-bw", VideoFilterPreset::Bw1970sTv),
            ("green", VideoFilterPreset::GreenPhosphor),
            ("p1", VideoFilterPreset::GreenPhosphor),
            ("amber", VideoFilterPreset::AmberPhosphor),
            ("p3", VideoFilterPreset::AmberPhosphor),
            ("off", VideoFilterPreset::RawPixels),
            ("raw", VideoFilterPreset::RawPixels),
        ] {
            assert_eq!(
                VideoFilterPreset::parse_cli(raw),
                Some(expected),
                "raw={raw}"
            );
        }
        assert_eq!(VideoFilterPreset::parse_cli("unknown"), None);

        let path = temp_config_path("analog_crt_migration");
        let dir = path.parent().unwrap().to_path_buf();
        fs::create_dir_all(&dir).unwrap();
        let legacy_json = r#"{
            "recent_games": [],
            "crt_enabled": true,
            "barrel_distortion": true,
            "audio_volume": 100,
            "config_version": 3,
            "tv_curved_default_applied": true,
            "auto_discover_default_applied": true,
            "controller_ab_default_applied": true,
            "crt_config": {
                "scanline_intensity": 40,
                "phosphor_warmth": 30,
                "vignette_strength": 20,
                "blur_amount": 0,
                "curvature_strength": 28,
                "mask_mode": "SlotMask",
                "mask_intensity": 50,
                "brightness": 0,
                "contrast": 0,
                "glow_intensity": 45
            }
        }"#;
        fs::write(&path, legacy_json).unwrap();

        let mut migrated = load_config_from_path(&path);
        assert!(migrated.analog_crt_default_applied);
        assert_eq!(
            migrated.crt_config.signal_mode,
            CrtSignalMode::NtscComposite
        );
        assert_eq!(migrated.crt_config.scanline_intensity, 55);
        assert_eq!(migrated.crt_config.mask_intensity, 65);

        // User switching manually to RgbPvm stays persisted across reloads.
        migrated.set_video_filter_preset_persisted(VideoFilterPreset::RgbPvm);
        migrated.crt_config.scanline_intensity = 40;
        save_config_to_path(&migrated, &path);

        let reloaded = load_config_from_path(&path);
        assert_eq!(reloaded.video_filter_preset(), VideoFilterPreset::RgbPvm);
        assert_eq!(reloaded.crt_config.scanline_intensity, 40);
        assert!(reloaded.analog_crt_default_applied);

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn crt_screen_preset_applies_all_ten_recipes_and_detects_custom() {
        let mut p = CrtScreenPreset::default();
        assert_eq!(p, CrtScreenPreset::LivingRoom89);
        for expected in CrtScreenPreset::ALL {
            assert_eq!(p, expected);
            assert!(expected.crt_settings_label().len() <= 14);
            assert!(expected.settings_row_label().len() <= 24);
            p = p.next();
        }
        assert_eq!(p, CrtScreenPreset::LivingRoom89);
        for expected in CrtScreenPreset::ALL.into_iter().rev() {
            p = p.prev();
            assert_eq!(p, expected);
        }

        // Default EmulatorConfig matches LivingRoom89 exactly.
        let mut cfg = EmulatorConfig::default();
        assert_eq!(
            cfg.active_crt_screen_preset(),
            Some(CrtScreenPreset::LivingRoom89)
        );

        // Verify all 10 recipes apply and round-trip active detection uniquely.
        for preset in CrtScreenPreset::ALL {
            cfg.set_crt_screen_preset_persisted(preset);
            assert_eq!(cfg.active_crt_screen_preset(), Some(preset));
            assert_eq!(cfg.last_crt_screen_preset, preset);
            assert_eq!(
                cfg.crt_screen_preset_value_label(),
                preset.crt_settings_label()
            );
            assert_eq!(
                cfg.crt_screen_preset_settings_label(),
                preset.settings_row_label()
            );
        }

        // Verify Trinitron90 matches the exact screenshot sliders.
        cfg.set_crt_screen_preset_persisted(CrtScreenPreset::Trinitron90);
        assert_eq!(cfg.crt_config.signal_mode, CrtSignalMode::SVideo);
        assert_eq!(
            cfg.crt_config.mask_mode,
            crate::rendering::CrtMaskMode::ApertureGrille
        );
        assert_eq!(cfg.crt_config.mask_intensity, 50);
        assert_eq!(cfg.crt_config.scanline_intensity, 50);
        assert_eq!(cfg.crt_config.phosphor_warmth, 40);
        assert_eq!(cfg.crt_config.glow_intensity, 45);
        assert_eq!(cfg.crt_config.afterglow, 10);
        assert_eq!(cfg.crt_config.blur_amount, 30);
        assert_eq!(cfg.crt_config.rgb_fringe, 10);
        assert_eq!(cfg.crt_config.curvature_strength, 45);
        assert_eq!(cfg.crt_config.vignette_strength, 10);
        assert_eq!(cfg.glass_intensity, 70);
        assert_eq!(cfg.crt_config.color_saturation, 10);
        assert_eq!(cfg.crt_config.brightness, -5);
        assert_eq!(cfg.crt_config.contrast, 10);

        // Tweaking a single slider triggers <CUSTOM> and stepping resumes from last preset.
        cfg.crt_config.afterglow = 25;
        assert_eq!(cfg.active_crt_screen_preset(), None);
        assert_eq!(cfg.crt_screen_preset_value_label(), "<CUSTOM>");
        assert_eq!(cfg.crt_screen_preset_settings_label(), "PRESET: <CUSTOM>");
        let stepped = cfg.step_crt_screen_preset(true);
        assert_eq!(stepped, CrtScreenPreset::Bedroom13Rf86);

        // CLI preset override + optional CLI filter override preserves true on-disk state.
        let path = temp_config_path("cli_crt_preset_override");
        let dir = path.parent().unwrap().to_path_buf();
        fs::create_dir_all(&dir).unwrap();
        let mut disk = EmulatorConfig::default();
        disk.set_crt_screen_preset_persisted(CrtScreenPreset::BasementWood82);
        disk.audio_volume = 70;
        save_config_to_path(&disk, &path);

        disk.apply_cli_crt_preset_override(CrtScreenPreset::GreenTerminal84);
        disk.apply_cli_filter_override(VideoFilterPreset::RawPixels);
        disk.audio_volume = 35;
        save_config_to_path(&disk, &path);

        let after_unrelated = load_config_from_path(&path);
        assert_eq!(after_unrelated.audio_volume, 35);
        assert!(after_unrelated.crt_enabled);
        assert_eq!(
            after_unrelated.active_crt_screen_preset(),
            Some(CrtScreenPreset::BasementWood82)
        );
        assert_eq!(
            after_unrelated.last_crt_screen_preset,
            CrtScreenPreset::BasementWood82
        );

        // Editing a non-filter CRT control under dual overrides clears only the preset snapshot
        // and must preserve the original on-disk filter (not the transient preset or --no-crt).
        disk.glass_intensity = 80;
        disk.unsaved_crt_preset_persisted = None;
        save_config_to_path(&disk, &path);
        let after_glass_edit = load_config_from_path(&path);
        assert_eq!(after_glass_edit.glass_intensity, 80);
        assert!(after_glass_edit.crt_enabled);
        assert_eq!(
            after_glass_edit.crt_config.signal_mode,
            CrtSignalMode::NtscComposite
        );

        // Explicit UI reset clears overrides and persists LivingRoom89.
        disk.reset_crt_defaults();
        save_config_to_path(&disk, &path);
        let after_reset = load_config_from_path(&path);
        assert_eq!(
            after_reset.active_crt_screen_preset(),
            Some(CrtScreenPreset::LivingRoom89)
        );

        // CLI aliases parse cleanly.
        for (raw, expected) in [
            ("living-room-89", CrtScreenPreset::LivingRoom89),
            ("trinitron-90", CrtScreenPreset::Trinitron90),
            ("bedroom-rf", CrtScreenPreset::Bedroom13Rf86),
            ("basement", CrtScreenPreset::BasementWood82),
            ("vhs", CrtScreenPreset::VhsVcrDeck91),
            ("arcade-cab", CrtScreenPreset::ArcadeCab83),
            ("pvm-20m2", CrtScreenPreset::SonyPvm20M2),
            ("bw-77", CrtScreenPreset::BwPortable77),
            ("green-p1", CrtScreenPreset::GreenTerminal84),
            ("amber-p3", CrtScreenPreset::AmberMonitor85),
        ] {
            assert_eq!(CrtScreenPreset::parse_cli(raw), Some(expected), "raw={raw}");
        }
        assert_eq!(CrtScreenPreset::parse_cli("nope"), None);

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn cli_filter_override_preserves_persisted_filter_until_changed() {
        let path = temp_config_path("cli_filter_override");
        let dir = path.parent().unwrap().to_path_buf();
        fs::create_dir_all(&dir).unwrap();

        let mut cfg = EmulatorConfig::default();
        cfg.set_video_filter_preset_persisted(VideoFilterPreset::SVideo);
        save_config_to_path(&cfg, &path);

        cfg.apply_cli_filter_override(VideoFilterPreset::RfChannel3);
        assert_eq!(cfg.video_filter_preset(), VideoFilterPreset::RfChannel3);
        cfg.audio_volume = 55;
        save_config_to_path(&cfg, &path);

        let after_unrelated = load_config_from_path(&path);
        assert_eq!(after_unrelated.audio_volume, 55);
        assert_eq!(
            after_unrelated.video_filter_preset(),
            VideoFilterPreset::SVideo,
            "unrelated save must preserve persisted video filter"
        );

        cfg.set_signal_mode_persisted(CrtSignalMode::RgbPvm);
        save_config_to_path(&cfg, &path);
        let after_explicit = load_config_from_path(&path);
        assert_eq!(
            after_explicit.video_filter_preset(),
            VideoFilterPreset::RgbPvm
        );

        let _ = fs::remove_dir_all(dir);
    }
}
