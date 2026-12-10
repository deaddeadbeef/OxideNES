use crate::rendering::CrtConfig;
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

#[derive(Serialize, Deserialize, Clone)]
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

#[derive(Serialize, Deserialize, Clone)]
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

#[derive(Serialize, Deserialize, Clone)]
pub struct ControllerBindings {
    pub a: String,
    pub b: String,
    pub turbo_a: String,
    pub turbo_b: String,
    pub start: String,
    pub select: String,
    pub deadzone: f32,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct InputBindings {
    pub keyboard_p1: KeyboardBindings,
    pub keyboard_p2: KeyboardBindings,
    pub controller_p1: ControllerBindings,
    pub controller_p2: ControllerBindings,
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
            turbo_a: "Z".to_string(),
            turbo_b: "X".to_string(),
        }
    }
}

impl Default for KeyboardBindings {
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
            turbo_a: "Z".to_string(),
            turbo_b: "X".to_string(),
        }
    }
}

impl Default for ControllerBindings {
    fn default() -> Self {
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
}

impl Default for InputBindings {
    fn default() -> Self {
        Self {
            keyboard_p1: KeyboardBindings::default(),
            keyboard_p2: KeyboardBindings {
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
            },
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

    (cfg, migrated)
}

pub fn save_config(cfg: &EmulatorConfig) {
    save_config_to_path(cfg, &config_path());
}

pub fn save_config_to_path(cfg: &EmulatorConfig, path: &Path) {
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(data) = serde_json::to_string_pretty(cfg) {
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
}
