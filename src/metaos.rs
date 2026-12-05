use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::config::EmulatorConfig;
use crate::file_browser::home_dir;
use crate::rom_discovery::{is_path_inside_library, LibraryIndex};
use crate::rom_library::{
    default_rom_library_dir, is_nes_link_file, is_nes_or_link_file, read_rom_bytes,
    resolve_rom_target, strip_nes_suffix,
};
use crate::romdb::RomDatabase;
use crate::test_game::{
    build_test_game_rom, is_builtin_test_game_path, TEST_GAME_FILE_STEM, TEST_GAME_TITLE,
    TEST_GAME_VIRTUAL_PATH,
};

pub const MAX_SHELF_SCAN_DEPTH: usize = 4;
pub const MAX_SHELF_SCAN_ENTRIES: usize = 2000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RomProvenance {
    Builtin,
    Symlink { target: PathBuf, broken: bool },
    VaultCopy,
    ExternalFile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InesSummary {
    pub mapper: u16,
    pub mirroring: String,
    pub prg_kb: usize,
    pub chr_kb: usize,
    pub has_battery: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfEntry {
    pub path: String,
    pub display_title: String,
    pub file_name: String,
    pub is_builtin: bool,
    pub is_favorite: bool,
    pub is_recent: bool,
    pub provenance: RomProvenance,
    pub is_broken_link: bool,
    pub existing_slots: Vec<u8>,
    pub mapper: Option<u16>,
    pub mirroring: Option<String>,
    pub prg_kb: usize,
    pub chr_kb: usize,
    pub has_battery: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CartridgeInspectorInfo {
    pub path: String,
    pub display_title: String,
    pub file_name: String,
    pub is_builtin: bool,
    pub is_favorite: bool,
    pub provenance: RomProvenance,
    pub is_broken_link: bool,
    pub mapper: Option<u16>,
    pub mirroring: String,
    pub prg_kb: usize,
    pub chr_kb: usize,
    pub has_battery: bool,
    pub region: Option<String>,
    pub existing_slots: Vec<u8>,
}

pub fn classify_rom_provenance(rom_path: &str, library_dir: &Path) -> RomProvenance {
    if is_builtin_test_game_path(rom_path) {
        return RomProvenance::Builtin;
    }
    let p = Path::new(rom_path);
    if let Some((target, broken)) = resolve_rom_target(p) {
        return RomProvenance::Symlink { target, broken };
    }
    if is_path_inside_library(p, library_dir) {
        RomProvenance::VaultCopy
    } else {
        RomProvenance::ExternalFile
    }
}

pub fn is_valid_rom_reference(path: &str) -> bool {
    if is_builtin_test_game_path(path) {
        return true;
    }
    let p = Path::new(path);
    if is_nes_link_file(p) {
        return resolve_rom_target(p).is_some_and(|(_, broken)| !broken);
    }
    p.is_file()
}

pub fn rom_save_stem(rom_path: &str) -> Option<String> {
    if is_builtin_test_game_path(rom_path) {
        Some(TEST_GAME_FILE_STEM.to_string())
    } else {
        Path::new(rom_path)
            .file_name()
            .and_then(|s| s.to_str())
            .map(strip_nes_suffix)
            .map(ToString::to_string)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                Path::new(rom_path)
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .filter(|s| !s.is_empty())
            })
    }
}

pub fn rom_display_label(rom_path: &str) -> String {
    if is_builtin_test_game_path(rom_path) {
        TEST_GAME_TITLE.to_string()
    } else {
        let filename = Path::new(rom_path)
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_else(|| rom_path.to_string());
        let upper = filename.to_uppercase();
        strip_nes_suffix(&upper).to_string()
    }
}

pub fn save_state_slot_path(saves_dir: &Path, rom_path: &str, slot: u8) -> Option<PathBuf> {
    let stem = rom_save_stem(rom_path)?;
    if slot <= 1 {
        Some(saves_dir.join(format!("{stem}.sav")))
    } else {
        Some(saves_dir.join(format!("{stem}.sav{slot}")))
    }
}

pub fn save_state_thumb_path(saves_dir: &Path, rom_path: &str, slot: u8) -> Option<PathBuf> {
    let path = save_state_slot_path(saves_dir, rom_path, slot)?;
    Some(PathBuf::from(format!("{}.thumb", path.display())))
}

pub fn discover_save_slots(saves_dir: &Path, rom_path: &str) -> Vec<u8> {
    let mut slots = Vec::new();
    for slot in 1u8..=5u8 {
        if let Some(p) = save_state_slot_path(saves_dir, rom_path, slot) {
            if p.exists() {
                slots.push(slot);
            }
        }
    }
    slots
}

pub fn load_rom_slot_thumbnail(saves_dir: &Path, rom_path: &str, slot: u8) -> Option<Vec<u8>> {
    let thumb_path = save_state_thumb_path(saves_dir, rom_path, slot)?;
    let data = fs::read(thumb_path).ok()?;
    if data.len() == 64 * 60 * 3 {
        Some(data)
    } else {
        None
    }
}

pub fn parse_ines_header(header: &[u8]) -> Option<InesSummary> {
    if header.len() < 16 || &header[0..4] != b"NES\x1A" {
        return None;
    }
    let prg_banks = header[4] as usize;
    let chr_banks = header[5] as usize;
    let flags6 = header[6];
    let flags7 = header[7];
    let is_nes2 = (flags7 & 0x0C) == 0x08;
    let mapper = if is_nes2 {
        (((header[8] & 0x0F) as u16) << 8) | ((flags7 & 0xF0) as u16) | ((flags6 >> 4) as u16)
    } else {
        ((flags7 & 0xF0) as u16) | ((flags6 >> 4) as u16)
    };
    let mirroring = if (flags6 & 0x08) != 0 {
        "FOUR-SCREEN".to_string()
    } else if (flags6 & 0x01) != 0 {
        "VERTICAL".to_string()
    } else {
        "HORIZONTAL".to_string()
    };
    let has_battery = (flags6 & 0x02) != 0;
    Some(InesSummary {
        mapper,
        mirroring,
        prg_kb: prg_banks * 16,
        chr_kb: chr_banks * 8,
        has_battery,
    })
}

fn read_ines_header_from_file(path: &Path) -> Option<InesSummary> {
    let actual = if is_nes_link_file(path) {
        crate::rom_library::read_pointer_link_target(path).ok()?
    } else {
        path.to_path_buf()
    };
    let mut file = File::open(actual).ok()?;
    let mut buf = [0u8; 16];
    if file.read_exact(&mut buf).is_err() {
        return None;
    }
    parse_ines_header(&buf)
}

fn canonical_dedup_key(path: &str) -> String {
    if is_builtin_test_game_path(path) {
        return TEST_GAME_VIRTUAL_PATH.to_string();
    }
    let p = Path::new(path);
    if let Some((target, broken)) = resolve_rom_target(p) {
        if !broken && !target.as_os_str().is_empty() {
            return fs::canonicalize(&target)
                .map(|t| t.to_string_lossy().to_string())
                .unwrap_or_else(|_| target.to_string_lossy().to_string());
        }
        return format!("broken:{path}");
    }
    fs::canonicalize(p)
        .map(|cp| cp.to_string_lossy().to_string())
        .unwrap_or_else(|_| path.to_string())
}

fn collect_nes_files_recursive(
    dir: &Path,
    depth: usize,
    visited_dirs: &mut HashSet<PathBuf>,
    out_files: &mut Vec<PathBuf>,
) {
    if depth > MAX_SHELF_SCAN_DEPTH || out_files.len() >= MAX_SHELF_SCAN_ENTRIES || !dir.exists() {
        return;
    }
    let canon = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    if !visited_dirs.insert(canon) {
        return;
    }
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    let mut subdirs = Vec::new();
    let mut files = Vec::new();
    for entry in read_dir.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            subdirs.push(path);
        } else if is_nes_or_link_file(&path) {
            files.push(path);
        }
    }
    files.sort();
    subdirs.sort();
    for file in files {
        if out_files.len() >= MAX_SHELF_SCAN_ENTRIES {
            break;
        }
        out_files.push(file);
    }
    if depth < MAX_SHELF_SCAN_DEPTH {
        for sub in subdirs {
            if out_files.len() >= MAX_SHELF_SCAN_ENTRIES {
                break;
            }
            collect_nes_files_recursive(&sub, depth + 1, visited_dirs, out_files);
        }
    }
}

pub fn scan_rom_shelf(
    config: &EmulatorConfig,
    romdb: &RomDatabase,
    saves_dir: &Path,
) -> Vec<ShelfEntry> {
    let mut entries = Vec::new();
    let mut seen_keys = HashSet::new();
    let default_lib = default_rom_library_dir();
    let library_index = LibraryIndex::load(&default_lib);

    let fav_keys: HashSet<String> = config
        .favorite_games
        .iter()
        .map(|p| canonical_dedup_key(p))
        .collect();
    let recent_keys: HashSet<String> = config
        .recent_games
        .iter()
        .map(|p| canonical_dedup_key(p))
        .collect();

    let mut push_candidate = |raw_path: String, allow_broken: bool| {
        let provenance = classify_rom_provenance(&raw_path, &default_lib);
        let is_broken_link = matches!(provenance, RomProvenance::Symlink { broken: true, .. });
        if !is_valid_rom_reference(&raw_path) && !(allow_broken && is_broken_link) {
            return;
        }
        let key = canonical_dedup_key(&raw_path);
        if !seen_keys.insert(key.clone()) {
            return;
        }
        let is_builtin = is_builtin_test_game_path(&raw_path);
        let is_favorite = fav_keys.contains(&key)
            || config
                .favorite_games
                .iter()
                .any(|p| p == &raw_path || (is_builtin && is_builtin_test_game_path(p)));
        let is_recent = recent_keys.contains(&key)
            || config
                .recent_games
                .iter()
                .any(|p| p == &raw_path || (is_builtin && is_builtin_test_game_path(p)));
        let existing_slots = discover_save_slots(saves_dir, &raw_path);

        if is_builtin {
            let summary = parse_ines_header(&build_test_game_rom());
            entries.push(ShelfEntry {
                path: TEST_GAME_VIRTUAL_PATH.to_string(),
                display_title: TEST_GAME_TITLE.to_string(),
                file_name: "OXIDE RUNNER [BUILT-IN]".to_string(),
                is_builtin: true,
                is_favorite,
                is_recent,
                provenance: RomProvenance::Builtin,
                is_broken_link: false,
                existing_slots,
                mapper: summary.as_ref().map(|s| s.mapper),
                mirroring: summary.as_ref().map(|s| s.mirroring.clone()),
                prg_kb: summary.as_ref().map_or(32, |s| s.prg_kb),
                chr_kb: summary.as_ref().map_or(8, |s| s.chr_kb),
                has_battery: summary.as_ref().is_none_or(|s| s.has_battery),
            });
            return;
        }

        let p = Path::new(&raw_path);
        let file_name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| raw_path.clone());
        let mut display_title = rom_display_label(&raw_path);
        let mut summary = if is_broken_link {
            None
        } else {
            read_ines_header_from_file(p)
        };

        // Quick CRC title lookup for small/typical NES cartridges (<= 2 MB)
        if !is_broken_link {
            let target_path = if is_nes_link_file(p) {
                crate::rom_library::read_pointer_link_target(p).unwrap_or_else(|_| p.to_path_buf())
            } else {
                p.to_path_buf()
            };
            if let Ok(meta) = fs::metadata(&target_path) {
                if meta.len() > 16 && meta.len() <= 2 * 1024 * 1024 {
                    if let Ok(bytes) = read_rom_bytes(p) {
                        if summary.is_none() {
                            summary = parse_ines_header(&bytes);
                        }
                        let payload = if bytes.len() > 16 && &bytes[0..4] == b"NES\x1A" {
                            &bytes[16..]
                        } else {
                            &bytes[..]
                        };
                        let crc = crc32fast::hash(payload);
                        if let Some(db_entry) = romdb.lookup(crc) {
                            display_title = db_entry.title.to_uppercase();
                        }
                    }
                }
            }
        }

        entries.push(ShelfEntry {
            path: raw_path,
            display_title,
            file_name,
            is_builtin: false,
            is_favorite,
            is_recent,
            provenance,
            is_broken_link,
            existing_slots,
            mapper: summary.as_ref().map(|s| s.mapper),
            mirroring: summary.as_ref().map(|s| s.mirroring.clone()),
            prg_kb: summary.as_ref().map_or(0, |s| s.prg_kb),
            chr_kb: summary.as_ref().map_or(0, |s| s.chr_kb),
            has_battery: summary.as_ref().is_some_and(|s| s.has_battery),
        });
    };

    // Always include built-in test cartridge
    push_candidate(TEST_GAME_VIRTUAL_PATH.to_string(), false);

    // Prioritize central ROM vault (~/.nes-emulator/roms), including broken links so users can clean/heal them
    let mut visited_dirs = HashSet::new();
    let mut vault_files = Vec::new();
    collect_nes_files_recursive(&default_lib, 0, &mut visited_dirs, &mut vault_files);
    for path in vault_files {
        push_candidate(path.to_string_lossy().to_string(), true);
    }

    for fav in &config.favorite_games {
        push_candidate(fav.clone(), false);
    }
    for rec in &config.recent_games {
        if library_index.is_source_dismissed(Path::new(rec), None) {
            continue;
        }
        push_candidate(rec.clone(), false);
    }

    let mut found_external = Vec::new();
    if let Some(ref rom_dir) = config.rom_directory {
        collect_nes_files_recursive(
            Path::new(rom_dir),
            0,
            &mut visited_dirs,
            &mut found_external,
        );
    }
    for watch_dir in &config.watch_directories {
        collect_nes_files_recursive(
            Path::new(watch_dir),
            0,
            &mut visited_dirs,
            &mut found_external,
        );
    }

    for path in found_external {
        if library_index.is_source_dismissed(&path, None) {
            continue;
        }
        push_candidate(path.to_string_lossy().to_string(), false);
    }

    entries.sort_by(|a, b| {
        (
            !a.is_favorite,
            !a.is_builtin,
            !a.is_recent,
            &a.display_title,
            &a.file_name,
        )
            .cmp(&(
                !b.is_favorite,
                !b.is_builtin,
                !b.is_recent,
                &b.display_title,
                &b.file_name,
            ))
    });

    entries
}

pub fn filter_shelf_entries(entries: &[ShelfEntry], query: &str) -> Vec<usize> {
    let terms: Vec<String> = query
        .split_whitespace()
        .map(|t| t.to_ascii_uppercase())
        .filter(|t| !t.is_empty())
        .collect();
    if terms.is_empty() {
        return (0..entries.len()).collect();
    }
    entries
        .iter()
        .enumerate()
        .filter_map(|(idx, entry)| {
            let mapper_tag = entry
                .mapper
                .map(|m| format!("MAPPER {m} M{m}"))
                .unwrap_or_default();
            let builtin_tag = if entry.is_builtin { "BUILTIN" } else { "" };
            let save_tag = if entry.existing_slots.is_empty() {
                ""
            } else {
                "SAVE"
            };
            let link_tag = match &entry.provenance {
                RomProvenance::Symlink { broken: true, .. } => "LINK SYMLINK BROKEN MISSING",
                RomProvenance::Symlink { broken: false, .. } => "LINK SYMLINK",
                RomProvenance::VaultCopy => "VAULT COPY",
                _ => "",
            };
            let haystack = format!(
                "{} {} {} {} {} {}",
                entry.display_title.to_ascii_uppercase(),
                entry.file_name.to_ascii_uppercase(),
                mapper_tag,
                builtin_tag,
                save_tag,
                link_tag
            );
            terms
                .iter()
                .all(|term| haystack.contains(term))
                .then_some(idx)
        })
        .collect()
}

impl CartridgeInspectorInfo {
    pub fn inspect(
        rom_path: &str,
        config: &EmulatorConfig,
        romdb: &RomDatabase,
        saves_dir: &Path,
    ) -> Result<Self, String> {
        let is_builtin = is_builtin_test_game_path(rom_path);
        let default_lib = default_rom_library_dir();
        let provenance = classify_rom_provenance(rom_path, &default_lib);
        let is_broken_link = matches!(provenance, RomProvenance::Symlink { broken: true, .. });

        let file_name = if is_builtin {
            "OXIDE_RUNNER [BUILT-IN]".to_string()
        } else {
            Path::new(rom_path)
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| rom_path.to_string())
        };
        let key = canonical_dedup_key(rom_path);
        let is_favorite = config.favorite_games.iter().any(|p| {
            p == rom_path
                || (is_builtin && is_builtin_test_game_path(p))
                || canonical_dedup_key(p) == key
        });
        let existing_slots = discover_save_slots(saves_dir, rom_path);

        if is_broken_link {
            return Ok(Self {
                path: rom_path.to_string(),
                display_title: rom_display_label(rom_path),
                file_name,
                is_builtin: false,
                is_favorite,
                provenance,
                is_broken_link: true,
                mapper: None,
                mirroring: "MISSING".to_string(),
                prg_kb: 0,
                chr_kb: 0,
                has_battery: false,
                region: None,
                existing_slots,
            });
        }

        let bytes = if is_builtin {
            build_test_game_rom()
        } else {
            read_rom_bytes(Path::new(rom_path))
                .map_err(|e| format!("failed to read ROM '{rom_path}': {e}"))?
        };
        let header = parse_ines_header(&bytes);
        let payload = if bytes.len() > 16 && &bytes[0..4] == b"NES\x1A" {
            &bytes[16..]
        } else {
            &bytes[..]
        };
        let db_entry = (!is_builtin)
            .then(|| romdb.lookup(crc32fast::hash(payload)))
            .flatten();

        let display_title = if is_builtin {
            TEST_GAME_TITLE.to_string()
        } else if let Some(entry) = db_entry {
            entry.title.to_uppercase()
        } else {
            rom_display_label(rom_path)
        };

        let mapper = db_entry
            .map(|e| e.mapper)
            .or_else(|| header.as_ref().map(|h| h.mapper));
        let mirroring = db_entry
            .map(|e| e.mirroring.to_uppercase())
            .or_else(|| header.as_ref().map(|h| h.mirroring.clone()))
            .unwrap_or_else(|| "UNKNOWN".to_string());
        let prg_kb = db_entry
            .map(|e| e.prg_size / 1024)
            .or_else(|| header.as_ref().map(|h| h.prg_kb))
            .unwrap_or(0);
        let chr_kb = db_entry
            .map(|e| e.chr_size / 1024)
            .or_else(|| header.as_ref().map(|h| h.chr_kb))
            .unwrap_or(0);
        let has_battery = db_entry
            .map(|e| e.battery)
            .or_else(|| header.as_ref().map(|h| h.has_battery))
            .unwrap_or(false);
        let region = if is_builtin {
            Some("NTSC".to_string())
        } else {
            db_entry.map(|e| e.region.to_uppercase())
        };

        Ok(Self {
            path: if is_builtin {
                TEST_GAME_VIRTUAL_PATH.to_string()
            } else {
                rom_path.to_string()
            },
            display_title,
            file_name,
            is_builtin,
            is_favorite,
            provenance,
            is_broken_link: false,
            mapper,
            mirroring,
            prg_kb,
            chr_kb,
            has_battery,
            region,
            existing_slots,
        })
    }
}

pub fn discover_folder_bookmarks(config: &EmulatorConfig) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    let mut try_push = |label: &str, dir: PathBuf| {
        if !dir.exists() || !dir.is_dir() {
            return;
        }
        let canon = fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone());
        if seen.insert(canon) {
            out.push((label.to_string(), dir));
        }
    };

    try_push("LIBRARY", default_rom_library_dir());
    if let Some(ref configured) = config.rom_directory {
        try_push("ROM DIR", PathBuf::from(configured));
    }
    for watched in &config.watch_directories {
        try_push("WATCHED", PathBuf::from(watched));
    }
    let home = home_dir();
    try_push("DOWNLOADS", home.join("Downloads"));
    try_push("DESKTOP", home.join("Desktop"));
    try_push("DOCUMENTS", home.join("Documents"));
    try_push("HOME", home);

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "oxidenes_metaos_{name}_{}_{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn scan_rom_shelf_finds_nested_roms_respects_depth_and_filters() {
        let tmp = make_temp_dir("shelf");
        let saves = tmp.join("saves");
        let roms = tmp.join("roms");
        let deep = roms.join("a").join("b").join("c");
        let too_deep = deep.join("d").join("e");
        fs::create_dir_all(&saves).unwrap();
        fs::create_dir_all(&too_deep).unwrap();

        let test_rom = build_test_game_rom();
        let shallow_path = roms.join("Alpha_Quest.nes");
        let nested_path = deep.join("Beta_Mapper0.nes");
        let skipped_path = too_deep.join("Too_Deep.nes");
        fs::write(&shallow_path, &test_rom).unwrap();
        fs::write(&nested_path, &test_rom).unwrap();
        fs::write(&skipped_path, &test_rom).unwrap();

        let cfg = EmulatorConfig {
            rom_directory: Some(roms.to_string_lossy().to_string()),
            ..EmulatorConfig::default()
        };
        let db = RomDatabase::new();
        let entries = scan_rom_shelf(&cfg, &db, &saves);
        assert!(entries.iter().any(|e| e.is_builtin));
        assert!(entries.iter().any(|e| e.file_name == "Alpha_Quest.nes"));
        assert!(entries.iter().any(|e| e.file_name == "Beta_Mapper0.nes"));
        assert!(!entries.iter().any(|e| e.file_name == "Too_Deep.nes"));

        let filtered = filter_shelf_entries(&entries, "alpha");
        assert_eq!(filtered.len(), 1);
        assert_eq!(entries[filtered[0]].file_name, "Alpha_Quest.nes");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn cartridge_inspector_discovers_builtin_save_slots_and_thumbnail() {
        let tmp = make_temp_dir("inspector");
        let saves = tmp.join("saves");
        fs::create_dir_all(&saves).unwrap();

        let sav_path = save_state_slot_path(&saves, TEST_GAME_VIRTUAL_PATH, 2).unwrap();
        let thumb_path = save_state_thumb_path(&saves, TEST_GAME_VIRTUAL_PATH, 2).unwrap();
        fs::write(&sav_path, b"NESSAV02").unwrap();
        fs::write(&thumb_path, vec![0x7Fu8; 64 * 60 * 3]).unwrap();

        let cfg = EmulatorConfig::default();
        let db = RomDatabase::new();
        let info = CartridgeInspectorInfo::inspect(TEST_GAME_VIRTUAL_PATH, &cfg, &db, &saves)
            .expect("inspect builtin test game");
        assert!(info.is_builtin);
        assert_eq!(info.mapper, Some(0));
        assert_eq!(info.prg_kb, 32);
        assert_eq!(info.chr_kb, 8);
        assert!(info.has_battery);
        assert_eq!(info.existing_slots, vec![2]);
        assert!(load_rom_slot_thumbnail(&saves, TEST_GAME_VIRTUAL_PATH, 2).is_some());

        let _ = fs::remove_dir_all(&tmp);
    }
}
