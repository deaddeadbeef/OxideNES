use std::cmp::Reverse;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::config::EmulatorConfig;
use crate::file_browser::{home_dir, one_drive_roots, windows_local_drives};
use crate::rom_discovery::{
    inspect_rom_cached, is_path_inside_library, link_rom_or_pack_to_library,
    should_auto_ingest_roms, LibraryIndex,
};
use crate::rom_library::{
    default_rom_library_dir, is_nes_link_file, is_nes_or_link_file, normalize_canonical_path,
    read_rom_bytes, resolve_rom_link_spec, resolve_rom_target, shorten_home_path, strip_nes_suffix,
};
use crate::romdb::RomDatabase;
use crate::test_game::{
    build_test_game_rom, is_builtin_test_game_path, TEST_GAME_FILE_STEM, TEST_GAME_TITLE,
    TEST_GAME_VIRTUAL_PATH,
};
use crate::three_d_demo::{
    build_3d_demo_rom, is_builtin_3d_demo_path, THREE_D_DEMO_FILE_STEM, THREE_D_DEMO_TITLE,
    THREE_D_DEMO_VIRTUAL_PATH,
};
use crate::zip_rom::is_zip_path;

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
    pub source_folder: String,
    pub origin_path: String,
    pub is_builtin: bool,
    pub is_favorite: bool,
    pub is_recent: bool,
    pub provenance: RomProvenance,
    pub is_broken_link: bool,
    pub is_zip: bool,
    pub existing_slots: Vec<u8>,
    pub mapper: Option<u16>,
    pub mirroring: Option<String>,
    pub prg_kb: usize,
    pub chr_kb: usize,
    pub has_battery: bool,
}

fn tail_truncate_chars(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return text.to_string();
    }
    if max_chars <= 3 {
        return chars[chars.len() - max_chars..].iter().collect();
    }
    let keep = max_chars - 3;
    let tail: String = chars[chars.len() - keep..].iter().collect();
    format!("...{tail}")
}

fn format_prefixed_origin(prefix: &str, path: &str, max_chars: usize) -> String {
    let prefix_len = prefix.chars().count();
    if max_chars <= prefix_len {
        return prefix.chars().take(max_chars).collect();
    }
    let avail = max_chars - prefix_len;
    let upper = path.to_ascii_uppercase();
    format!("{prefix}{}", tail_truncate_chars(&upper, avail))
}

pub fn format_shelf_origin_banner(entry: &ShelfEntry, max_chars: usize) -> String {
    match &entry.provenance {
        RomProvenance::Builtin => "BUILT-IN TEST CARTRIDGE".chars().take(max_chars).collect(),
        RomProvenance::VaultCopy => "VAULT: LOCAL ROM COPY".chars().take(max_chars).collect(),
        RomProvenance::Symlink { broken: true, .. } => {
            if entry.origin_path.is_empty() {
                format_prefixed_origin("BROKEN: ", "MISSING TARGET", max_chars)
            } else {
                format_prefixed_origin("BROKEN: ", &entry.origin_path, max_chars)
            }
        }
        RomProvenance::Symlink { broken: false, .. } => {
            let prefix = if entry.is_zip { "ZIP: " } else { "FROM: " };
            let raw = if entry.origin_path.is_empty() {
                "LINKED ROM"
            } else {
                entry.origin_path.as_str()
            };
            format_prefixed_origin(prefix, raw, max_chars)
        }
        RomProvenance::ExternalFile => {
            let raw = if entry.origin_path.is_empty() {
                "EXTERNAL ROM"
            } else {
                entry.origin_path.as_str()
            };
            format_prefixed_origin("EXT: ", raw, max_chars)
        }
    }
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
    pub is_zip: bool,
    pub mapper: Option<u16>,
    pub mirroring: String,
    pub prg_kb: usize,
    pub chr_kb: usize,
    pub has_battery: bool,
    pub region: Option<String>,
    pub existing_slots: Vec<u8>,
}

fn is_zip_rom_reference(path: &Path) -> bool {
    if is_zip_path(path) {
        return true;
    }
    if let Some((target, zip_entry, _)) = resolve_rom_link_spec(path) {
        return zip_entry.is_some() || is_zip_path(&target);
    }
    false
}

pub fn classify_rom_provenance(rom_path: &str, library_dir: &Path) -> RomProvenance {
    if is_builtin_test_game_path(rom_path) || is_builtin_3d_demo_path(rom_path) {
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
    if is_builtin_test_game_path(path) || is_builtin_3d_demo_path(path) {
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
    } else if is_builtin_3d_demo_path(rom_path) {
        Some(THREE_D_DEMO_FILE_STEM.to_string())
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
    } else if is_builtin_3d_demo_path(rom_path) {
        THREE_D_DEMO_TITLE.to_string()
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
    if is_nes_link_file(path)
        || is_zip_path(path)
        || resolve_rom_link_spec(path).is_some_and(|(t, ze, _)| ze.is_some() || is_zip_path(&t))
    {
        let bytes = read_rom_bytes(path).ok()?;
        return parse_ines_header(&bytes);
    }
    let mut file = File::open(path).ok()?;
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
    if is_builtin_3d_demo_path(path) {
        return THREE_D_DEMO_VIRTUAL_PATH.to_string();
    }
    let p = Path::new(path);
    if let Some((target, zip_entry, broken)) = resolve_rom_link_spec(p) {
        if !broken && !target.as_os_str().is_empty() {
            let base = fs::canonicalize(&target)
                .map(|t| t.to_string_lossy().to_string())
                .unwrap_or_else(|_| target.to_string_lossy().to_string());
            return match zip_entry {
                Some(member) => format!("{base}::{member}"),
                None => base,
            };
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

#[allow(clippy::too_many_arguments)]
fn build_shelf_entry(
    raw_path: String,
    allow_broken: bool,
    config: &EmulatorConfig,
    romdb: &RomDatabase,
    saves_dir: &Path,
    default_lib: &Path,
    fav_keys: &HashSet<String>,
    recent_keys: &HashSet<String>,
    seen_keys: &mut HashSet<String>,
    file_cache: &mut std::collections::BTreeMap<String, crate::rom_discovery::CachedRomMetadata>,
    cache_dirty: &mut bool,
) -> Option<ShelfEntry> {
    let provenance = classify_rom_provenance(&raw_path, default_lib);
    let is_broken_link = matches!(provenance, RomProvenance::Symlink { broken: true, .. });
    if !is_valid_rom_reference(&raw_path) && !(allow_broken && is_broken_link) {
        return None;
    }
    let key = canonical_dedup_key(&raw_path);
    if !seen_keys.insert(key.clone()) {
        return None;
    }
    let is_builtin_test = is_builtin_test_game_path(&raw_path);
    let is_builtin_3d = is_builtin_3d_demo_path(&raw_path);
    let is_builtin = is_builtin_test || is_builtin_3d;
    let is_favorite = fav_keys.contains(&key)
        || config.favorite_games.iter().any(|p| {
            p == &raw_path
                || (is_builtin_test && is_builtin_test_game_path(p))
                || (is_builtin_3d && is_builtin_3d_demo_path(p))
        });
    let is_recent = recent_keys.contains(&key)
        || config.recent_games.iter().any(|p| {
            p == &raw_path
                || (is_builtin_test && is_builtin_test_game_path(p))
                || (is_builtin_3d && is_builtin_3d_demo_path(p))
        });
    let existing_slots = discover_save_slots(saves_dir, &raw_path);

    if is_builtin {
        let (path, display_title, file_name, rom_bytes, default_chr_kb) = if is_builtin_3d {
            (
                THREE_D_DEMO_VIRTUAL_PATH.to_string(),
                THREE_D_DEMO_TITLE.to_string(),
                "OXIDE 3D [BUILT-IN]".to_string(),
                build_3d_demo_rom(),
                0,
            )
        } else {
            (
                TEST_GAME_VIRTUAL_PATH.to_string(),
                TEST_GAME_TITLE.to_string(),
                "OXIDE RUNNER [BUILT-IN]".to_string(),
                build_test_game_rom(),
                32,
            )
        };
        let summary = parse_ines_header(&rom_bytes);
        return Some(ShelfEntry {
            path,
            display_title,
            file_name,
            source_folder: String::new(),
            origin_path: String::new(),
            is_builtin: true,
            is_favorite,
            is_recent,
            provenance: RomProvenance::Builtin,
            is_broken_link: false,
            is_zip: false,
            existing_slots,
            mapper: summary.as_ref().map(|s| s.mapper),
            mirroring: summary.as_ref().map(|s| s.mirroring.clone()),
            prg_kb: summary.as_ref().map_or(64, |s| s.prg_kb),
            chr_kb: summary.as_ref().map_or(default_chr_kb, |s| s.chr_kb),
            has_battery: summary.as_ref().is_none_or(|s| s.has_battery),
        });
    }

    let p = Path::new(&raw_path);
    let file_name = p
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| raw_path.clone());
    let target_path = match &provenance {
        RomProvenance::Symlink { target, .. } if !target.as_os_str().is_empty() => target.clone(),
        _ => p.to_path_buf(),
    };
    let source_folder = target_path
        .parent()
        .and_then(|dir| dir.file_name())
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();

    let is_zip = is_zip_rom_reference(p);
    let origin_path = match &provenance {
        RomProvenance::Builtin => String::new(),
        RomProvenance::Symlink { target, .. } => {
            if !target.as_os_str().is_empty() {
                if is_zip {
                    shorten_home_path(target)
                } else {
                    target
                        .parent()
                        .filter(|d| !d.as_os_str().is_empty())
                        .map(shorten_home_path)
                        .unwrap_or_else(|| shorten_home_path(target))
                }
            } else {
                String::new()
            }
        }
        RomProvenance::VaultCopy => shorten_home_path(default_lib),
        RomProvenance::ExternalFile => {
            if is_zip {
                shorten_home_path(p)
            } else {
                p.parent()
                    .filter(|d| !d.as_os_str().is_empty())
                    .map(shorten_home_path)
                    .unwrap_or_else(|| shorten_home_path(p))
            }
        }
    };

    let inspect_target: &Path = if is_nes_link_file(p) { p } else { &target_path };

    let mut display_title = rom_display_label(&raw_path);
    let mut summary = None;
    let mut db_entry = None;

    if !is_broken_link {
        if let Some((crc_hex, cached_hdr)) =
            inspect_rom_cached(inspect_target, file_cache, cache_dirty)
        {
            if let Ok(crc) = u32::from_str_radix(&crc_hex, 16) {
                db_entry = romdb.lookup(crc);
            }
            if let Some(m) = cached_hdr.mapper {
                summary = Some(InesSummary {
                    mapper: m,
                    mirroring: cached_hdr.mirroring,
                    prg_kb: cached_hdr.prg_kb,
                    chr_kb: cached_hdr.chr_kb,
                    has_battery: cached_hdr.has_battery,
                });
            }
        } else {
            summary = read_ines_header_from_file(inspect_target);
            let max_inspect_bytes = if is_zip {
                crate::zip_rom::MAX_ZIP_ARCHIVE_BYTES
            } else {
                2 * 1024 * 1024
            };
            if let Ok(meta) = fs::metadata(&target_path) {
                if meta.len() > 16 && meta.len() <= max_inspect_bytes {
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
                        db_entry = romdb.lookup(crc);
                    }
                }
            }
        }
        if is_zip && summary.is_none() && db_entry.is_none() {
            return None;
        }
    }

    if let Some(entry) = db_entry {
        display_title = entry.title.to_uppercase();
    }

    let mapper = db_entry
        .map(|e| e.mapper)
        .or_else(|| summary.as_ref().map(|s| s.mapper));
    let mirroring = db_entry
        .map(|e| e.mirroring.to_uppercase())
        .or_else(|| summary.as_ref().map(|s| s.mirroring.clone()));
    let prg_kb = db_entry
        .map(|e| e.prg_size / 1024)
        .or_else(|| summary.as_ref().map(|s| s.prg_kb))
        .unwrap_or(0);
    let chr_kb = db_entry
        .map(|e| e.chr_size / 1024)
        .or_else(|| summary.as_ref().map(|s| s.chr_kb))
        .unwrap_or(0);
    let has_battery = db_entry
        .map(|e| e.battery)
        .or_else(|| summary.as_ref().map(|s| s.has_battery))
        .unwrap_or(false);

    Some(ShelfEntry {
        path: raw_path,
        display_title,
        file_name,
        source_folder,
        origin_path,
        is_builtin: false,
        is_favorite,
        is_recent,
        provenance,
        is_broken_link,
        is_zip,
        existing_slots,
        mapper,
        mirroring,
        prg_kb,
        chr_kb,
        has_battery,
    })
}

pub fn scan_rom_shelf(
    config: &EmulatorConfig,
    romdb: &RomDatabase,
    saves_dir: &Path,
) -> Vec<ShelfEntry> {
    let mut entries = Vec::new();
    let mut seen_keys = HashSet::new();
    let default_lib = default_rom_library_dir();
    let mut library_index = LibraryIndex::load(&default_lib);
    let mut cache_dirty = false;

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

    // Collect vault files and external candidates
    let mut visited_dirs = HashSet::new();
    let mut vault_files = Vec::new();
    collect_nes_files_recursive(&default_lib, 0, &mut visited_dirs, &mut vault_files);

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

    if should_auto_ingest_roms(config) {
        let mut vault_targets_canon = HashSet::new();
        let mut vault_crcs = HashSet::new();
        let mut linked_pack_zips = HashSet::new();
        for path in &vault_files {
            if let Some((target, zip_entry, false)) = resolve_rom_link_spec(path) {
                let canon = normalize_canonical_path(fs::canonicalize(&target).unwrap_or(target));
                if zip_entry.is_some() {
                    linked_pack_zips.insert(canon.clone());
                } else {
                    vault_targets_canon.insert(canon);
                }
            }
            if let Some((crc, _)) =
                inspect_rom_cached(path, &mut library_index.file_cache, &mut cache_dirty)
            {
                vault_crcs.insert(crc);
            }
        }

        let mut stragglers = Vec::new();
        for ext_ref in config
            .favorite_games
            .iter()
            .chain(config.recent_games.iter())
        {
            let trimmed = ext_ref.trim();
            if trimmed.is_empty()
                || is_builtin_test_game_path(trimmed)
                || is_builtin_3d_demo_path(trimmed)
            {
                continue;
            }
            let p = PathBuf::from(trimmed);
            if !is_path_inside_library(&p, &default_lib) && p.is_file() {
                stragglers.push(p);
            }
        }
        stragglers.extend(
            found_external
                .iter()
                .filter(|p| !is_path_inside_library(p, &default_lib))
                .cloned(),
        );

        let mut did_auto_link = false;
        let mut seen_stragglers = HashSet::new();
        for ext_path in stragglers {
            let canon = normalize_canonical_path(
                fs::canonicalize(&ext_path).unwrap_or_else(|_| ext_path.clone()),
            );
            if !seen_stragglers.insert(canon.clone()) {
                continue;
            }
            if library_index.is_source_dismissed(&ext_path, None)
                || vault_targets_canon.contains(&canon)
            {
                continue;
            }
            if is_zip_path(&ext_path) {
                let Ok(members) = crate::zip_rom::list_zip_nes_members(&ext_path) else {
                    continue;
                };
                if members.is_empty() || linked_pack_zips.contains(&canon) {
                    continue;
                }
                let canon_str = canon.to_string_lossy();
                if members.iter().any(|m| {
                    let virtual_src = format!("{canon_str}::{}", m.entry_name);
                    library_index.dismissed_paths.contains(&virtual_src)
                }) {
                    continue;
                }
                if members.len() == 1 {
                    if let Some((crc, _)) =
                        inspect_rom_cached(&canon, &mut library_index.file_cache, &mut cache_dirty)
                    {
                        if library_index.is_source_dismissed(&ext_path, Some(&crc))
                            || vault_crcs.contains(&crc)
                        {
                            continue;
                        }
                    }
                }
            } else {
                let Some((crc, _)) =
                    inspect_rom_cached(&canon, &mut library_index.file_cache, &mut cache_dirty)
                else {
                    continue;
                };
                if library_index.is_source_dismissed(&ext_path, Some(&crc))
                    || vault_crcs.contains(&crc)
                {
                    continue;
                }
            }

            if cache_dirty && default_lib.is_dir() {
                let _ = library_index.save(&default_lib);
                cache_dirty = false;
            }
            if let Ok(linked) = link_rom_or_pack_to_library(&ext_path, &default_lib) {
                if !linked.is_empty() {
                    did_auto_link = true;
                    vault_targets_canon.insert(canon);
                    for link_path in linked {
                        if let Some((crc, _)) = inspect_rom_cached(
                            &link_path,
                            &mut library_index.file_cache,
                            &mut cache_dirty,
                        ) {
                            vault_crcs.insert(crc);
                        }
                    }
                }
            }
        }

        if did_auto_link {
            library_index = LibraryIndex::load(&default_lib);
            cache_dirty = false;
            let mut vault_visited = HashSet::new();
            vault_files.clear();
            collect_nes_files_recursive(&default_lib, 0, &mut vault_visited, &mut vault_files);
        }
    }

    let mut candidates: Vec<(String, bool)> = vec![
        (TEST_GAME_VIRTUAL_PATH.to_string(), false),
        (THREE_D_DEMO_VIRTUAL_PATH.to_string(), false),
    ];

    // Prioritize central ROM vault (~/.nes-emulator/roms), including broken links so users can clean/heal them
    let mut linked_pack_zips = HashSet::new();
    for path in vault_files {
        if let Some((target, Some(_), false)) = resolve_rom_link_spec(&path) {
            let canon = normalize_canonical_path(fs::canonicalize(&target).unwrap_or(target));
            linked_pack_zips.insert(canon);
        }
        candidates.push((path.to_string_lossy().to_string(), true));
    }

    for fav in &config.favorite_games {
        candidates.push((fav.clone(), false));
    }
    for rec in &config.recent_games {
        if library_index.is_source_dismissed(Path::new(rec), None) {
            continue;
        }
        candidates.push((rec.clone(), false));
    }

    for path in found_external {
        if library_index.is_source_dismissed(&path, None) {
            continue;
        }
        if is_zip_path(&path) {
            let canon =
                normalize_canonical_path(fs::canonicalize(&path).unwrap_or_else(|_| path.clone()));
            if linked_pack_zips.contains(&canon) {
                continue;
            }
            let Ok(members) = crate::zip_rom::list_zip_nes_members(&path) else {
                continue;
            };
            if members.is_empty() {
                continue;
            }
            let canon_str = canon.to_string_lossy();
            if members.iter().all(|m| {
                let virtual_src = format!("{canon_str}::{}", m.entry_name);
                library_index.dismissed_paths.contains(&virtual_src)
            }) {
                continue;
            }
        }
        candidates.push((path.to_string_lossy().to_string(), false));
    }

    for (raw_path, allow_broken) in candidates {
        if let Some(entry) = build_shelf_entry(
            raw_path,
            allow_broken,
            config,
            romdb,
            saves_dir,
            &default_lib,
            &fav_keys,
            &recent_keys,
            &mut seen_keys,
            &mut library_index.file_cache,
            &mut cache_dirty,
        ) {
            entries.push(entry);
        }
    }

    if cache_dirty && default_lib.is_dir() {
        let _ = library_index.save(&default_lib);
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

fn normalize_words_and_compact(input: &str) -> (Vec<String>, String, String, String) {
    let mut words = Vec::new();
    let mut current = String::new();
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            current.push(ch.to_ascii_lowercase());
        } else if !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    let norm = words.join(" ");
    let compact = words.concat();
    let acronym: String = words.iter().filter_map(|w| w.chars().next()).collect();
    (words, norm, compact, acronym)
}

fn subsequence_fuzzy_score(
    query_compact: &str,
    target_words: &[String],
    target_compact: &str,
) -> u32 {
    if query_compact.len() < 3 || target_compact.len() < query_compact.len() {
        return 0;
    }
    let q_bytes = query_compact.as_bytes();
    let t_bytes = target_compact.as_bytes();

    // Require first query byte to align with a word-start boundary in target_compact
    let mut word_starts = Vec::with_capacity(target_words.len());
    let mut offset = 0usize;
    for w in target_words {
        word_starts.push(offset);
        offset += w.len();
    }

    let mut best = 0u32;
    for start_pos in word_starts {
        if start_pos >= t_bytes.len() || t_bytes[start_pos] != q_bytes[0] {
            continue;
        }
        let mut qi = 1usize;
        let mut ti = start_pos + 1;
        let mut prev_pos = start_pos;
        let mut adjacent_hits = 0u32;
        let mut gap_penalty = 0u32;

        while qi < q_bytes.len() && ti < t_bytes.len() {
            if t_bytes[ti] == q_bytes[qi] {
                if ti == prev_pos + 1 {
                    adjacent_hits += 1;
                } else {
                    gap_penalty = gap_penalty.saturating_add(((ti - prev_pos - 1) * 3) as u32);
                }
                prev_pos = ti;
                qi += 1;
            }
            ti += 1;
        }
        if qi == q_bytes.len() {
            let bonus = adjacent_hits.saturating_mul(15);
            let score = 220u32
                .saturating_add(bonus)
                .saturating_sub(gap_penalty)
                .clamp(200, 320);
            if score > best {
                best = score;
            }
        }
    }
    best
}

fn score_text_field(
    tok_norm: &str,
    tok_compact: &str,
    words: &[String],
    norm: &str,
    compact: &str,
    acronym: &str,
) -> u32 {
    if tok_compact.is_empty() || compact.is_empty() {
        return 0;
    }
    if norm == tok_norm || compact == tok_compact {
        return 1000;
    }
    if norm.starts_with(tok_norm) {
        return 850;
    }
    if compact.starts_with(tok_compact) {
        return 750;
    }
    if words.iter().any(|w| w.starts_with(tok_compact)) {
        return 650;
    }
    if tok_compact.len() >= 2 && words.len() >= 2 && acronym.starts_with(tok_compact) {
        return 580;
    }
    if norm.contains(tok_norm) || compact.contains(tok_compact) {
        return 480;
    }
    subsequence_fuzzy_score(tok_compact, words, compact)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ParsedQueryToken {
    Mapper(u16),
    Link(bool),
    Copy(bool),
    Broken(bool),
    External(bool),
    Builtin(bool),
    Favorite(bool),
    Recent(bool),
    HasSave(bool),
    HasSram(bool),
    Zip(bool),
    Text(String),
}

fn parse_query_tokens(query: &str) -> Vec<ParsedQueryToken> {
    let raw: Vec<&str> = query.split_whitespace().collect();
    let mut merged = Vec::with_capacity(raw.len());
    let mut i = 0usize;
    while i < raw.len() {
        if raw[i].eq_ignore_ascii_case("mapper")
            && i + 1 < raw.len()
            && raw[i + 1].bytes().all(|b| b.is_ascii_digit())
        {
            merged.push(format!("mapper:{}", raw[i + 1]));
            i += 2;
        } else {
            merged.push(raw[i].to_ascii_lowercase());
            i += 1;
        }
    }

    merged
        .into_iter()
        .filter_map(|tok| {
            if tok.is_empty() {
                return None;
            }
            if let Some(rest) = tok
                .strip_prefix("m:")
                .or_else(|| tok.strip_prefix("mapper:"))
            {
                if let Ok(m) = rest.parse::<u16>() {
                    return Some(ParsedQueryToken::Mapper(m));
                }
            }
            if let Some(rest) = tok.strip_prefix("mapper") {
                if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) {
                    if let Ok(m) = rest.parse::<u16>() {
                        return Some(ParsedQueryToken::Mapper(m));
                    }
                }
            }
            let parsed = match tok.as_str() {
                "is:link" => ParsedQueryToken::Link(true),
                "link" | "symlink" => ParsedQueryToken::Link(false),
                "is:copy" | "is:vault" => ParsedQueryToken::Copy(true),
                "copy" => ParsedQueryToken::Copy(false),
                "is:broken" | "is:missing" => ParsedQueryToken::Broken(true),
                "broken" => ParsedQueryToken::Broken(false),
                "is:ext" | "is:external" => ParsedQueryToken::External(true),
                "ext" | "external" => ParsedQueryToken::External(false),
                "is:builtin" => ParsedQueryToken::Builtin(true),
                "builtin" => ParsedQueryToken::Builtin(false),
                "is:fav" | "is:favorite" => ParsedQueryToken::Favorite(true),
                "fav" | "favorite" => ParsedQueryToken::Favorite(false),
                "is:recent" => ParsedQueryToken::Recent(true),
                "recent" => ParsedQueryToken::Recent(false),
                "has:save" | "has:saves" | "is:saved" => ParsedQueryToken::HasSave(true),
                "save" | "saved" => ParsedQueryToken::HasSave(false),
                "has:sram" | "has:bat" | "has:battery" => ParsedQueryToken::HasSram(true),
                "sram" | "battery" => ParsedQueryToken::HasSram(false),
                "is:zip" | "is:archive" => ParsedQueryToken::Zip(true),
                "zip" | "archive" => ParsedQueryToken::Zip(false),
                _ => ParsedQueryToken::Text(tok),
            };
            Some(parsed)
        })
        .collect()
}

fn score_text_for_entry(token: &str, entry: &ShelfEntry) -> u32 {
    let (_, tok_norm, tok_compact, _) = normalize_words_and_compact(token);
    if tok_compact.is_empty() {
        return 0;
    }

    let (title_words, title_norm, title_compact, title_acronym) =
        normalize_words_and_compact(&entry.display_title);
    let stem = strip_nes_suffix(&entry.file_name);
    let (stem_words, stem_norm, stem_compact, stem_acronym) = normalize_words_and_compact(stem);
    let (folder_words, folder_norm, folder_compact, folder_acronym) =
        normalize_words_and_compact(&entry.source_folder);

    let title_score = score_text_field(
        &tok_norm,
        &tok_compact,
        &title_words,
        &title_norm,
        &title_compact,
        &title_acronym,
    );
    let stem_score = score_text_field(
        &tok_norm,
        &tok_compact,
        &stem_words,
        &stem_norm,
        &stem_compact,
        &stem_acronym,
    );
    let best_primary = title_score.max(stem_score);
    if best_primary > 0 {
        return best_primary;
    }

    if !folder_compact.is_empty() {
        let folder_raw = score_text_field(
            &tok_norm,
            &tok_compact,
            &folder_words,
            &folder_norm,
            &folder_compact,
            &folder_acronym,
        );
        if folder_raw >= 480 {
            return 360;
        }
    }

    let (origin_words, origin_norm, origin_compact, origin_acronym) =
        normalize_words_and_compact(&entry.origin_path);
    if !origin_compact.is_empty() {
        let origin_raw = score_text_field(
            &tok_norm,
            &tok_compact,
            &origin_words,
            &origin_norm,
            &origin_compact,
            &origin_acronym,
        );
        if origin_raw >= 480 {
            return 360;
        }
    }

    if let Some(rest) = token.strip_prefix('m') {
        if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(m) = rest.parse::<u16>() {
                if entry.mapper == Some(m) {
                    return 600;
                }
            }
        }
    }

    0
}

pub fn filter_shelf_entries(entries: &[ShelfEntry], query: &str) -> Vec<usize> {
    let tokens = parse_query_tokens(query);
    if tokens.is_empty() {
        return (0..entries.len()).collect();
    }

    let query_mentions_broken = tokens
        .iter()
        .any(|t| matches!(t, ParsedQueryToken::Broken(_)));

    let mut matched: Vec<(u32, usize)> = entries
        .iter()
        .enumerate()
        .filter_map(|(idx, entry)| {
            let mut total_score = 0u32;
            for tok in &tokens {
                let token_score = match tok {
                    ParsedQueryToken::Mapper(m) => {
                        if entry.mapper == Some(*m) {
                            150
                        } else {
                            0
                        }
                    }
                    ParsedQueryToken::Link(strict) => {
                        let meta_hit = if matches!(entry.provenance, RomProvenance::Symlink { .. })
                        {
                            300
                        } else {
                            0
                        };
                        if *strict {
                            meta_hit
                        } else {
                            meta_hit.max(score_text_for_entry("link", entry))
                        }
                    }
                    ParsedQueryToken::Copy(strict) => {
                        let meta_hit = if matches!(entry.provenance, RomProvenance::VaultCopy) {
                            300
                        } else {
                            0
                        };
                        if *strict {
                            meta_hit
                        } else {
                            meta_hit.max(score_text_for_entry("copy", entry))
                        }
                    }
                    ParsedQueryToken::Broken(strict) => {
                        let meta_hit = if entry.is_broken_link { 300 } else { 0 };
                        if *strict {
                            meta_hit
                        } else {
                            meta_hit.max(score_text_for_entry("broken", entry))
                        }
                    }
                    ParsedQueryToken::External(strict) => {
                        let meta_hit = if matches!(entry.provenance, RomProvenance::ExternalFile) {
                            300
                        } else {
                            0
                        };
                        if *strict {
                            meta_hit
                        } else {
                            meta_hit.max(score_text_for_entry("external", entry))
                        }
                    }
                    ParsedQueryToken::Builtin(strict) => {
                        let meta_hit = if entry.is_builtin { 300 } else { 0 };
                        if *strict {
                            meta_hit
                        } else {
                            meta_hit.max(score_text_for_entry("builtin", entry))
                        }
                    }
                    ParsedQueryToken::Favorite(strict) => {
                        let meta_hit = if entry.is_favorite { 300 } else { 0 };
                        if *strict {
                            meta_hit
                        } else {
                            meta_hit.max(score_text_for_entry("favorite", entry))
                        }
                    }
                    ParsedQueryToken::Recent(strict) => {
                        let meta_hit = if entry.is_recent { 300 } else { 0 };
                        if *strict {
                            meta_hit
                        } else {
                            meta_hit.max(score_text_for_entry("recent", entry))
                        }
                    }
                    ParsedQueryToken::HasSave(strict) => {
                        let meta_hit = if !entry.existing_slots.is_empty() {
                            300
                        } else {
                            0
                        };
                        if *strict {
                            meta_hit
                        } else {
                            meta_hit.max(score_text_for_entry("save", entry))
                        }
                    }
                    ParsedQueryToken::HasSram(strict) => {
                        let meta_hit = if entry.has_battery { 300 } else { 0 };
                        if *strict {
                            meta_hit
                        } else {
                            meta_hit.max(score_text_for_entry("sram", entry))
                        }
                    }
                    ParsedQueryToken::Zip(strict) => {
                        let meta_hit = if entry.is_zip { 300 } else { 0 };
                        if *strict {
                            meta_hit
                        } else {
                            meta_hit.max(score_text_for_entry("zip", entry))
                        }
                    }
                    ParsedQueryToken::Text(raw) => score_text_for_entry(raw, entry),
                };
                if token_score == 0 {
                    return None;
                }
                total_score = total_score.saturating_add(token_score);
            }
            Some((total_score, idx))
        })
        .collect();

    matched.sort_by(|&(score_a, idx_a), &(score_b, idx_b)| {
        let a = &entries[idx_a];
        let b = &entries[idx_b];
        (
            Reverse(score_a),
            a.is_broken_link && !query_mentions_broken,
            !a.is_favorite,
            !a.is_recent,
            a.display_title.to_ascii_lowercase(),
            a.file_name.to_ascii_lowercase(),
            idx_a,
        )
            .cmp(&(
                Reverse(score_b),
                b.is_broken_link && !query_mentions_broken,
                !b.is_favorite,
                !b.is_recent,
                b.display_title.to_ascii_lowercase(),
                b.file_name.to_ascii_lowercase(),
                idx_b,
            ))
    });

    matched.into_iter().map(|(_, idx)| idx).collect()
}

impl CartridgeInspectorInfo {
    pub fn inspect(
        rom_path: &str,
        config: &EmulatorConfig,
        romdb: &RomDatabase,
        saves_dir: &Path,
    ) -> Result<Self, String> {
        let is_builtin_test = is_builtin_test_game_path(rom_path);
        let is_builtin_3d = is_builtin_3d_demo_path(rom_path);
        let is_builtin = is_builtin_test || is_builtin_3d;
        let default_lib = default_rom_library_dir();
        let provenance = classify_rom_provenance(rom_path, &default_lib);
        let is_broken_link = matches!(provenance, RomProvenance::Symlink { broken: true, .. });
        let is_zip = !is_builtin && is_zip_rom_reference(Path::new(rom_path));

        let file_name = if is_builtin_3d {
            "OXIDE 3D [BUILT-IN]".to_string()
        } else if is_builtin_test {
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
                || (is_builtin_test && is_builtin_test_game_path(p))
                || (is_builtin_3d && is_builtin_3d_demo_path(p))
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
                is_zip,
                mapper: None,
                mirroring: "MISSING".to_string(),
                prg_kb: 0,
                chr_kb: 0,
                has_battery: false,
                region: None,
                existing_slots,
            });
        }

        let bytes = if is_builtin_3d {
            build_3d_demo_rom()
        } else if is_builtin_test {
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

        let display_title = if is_builtin_3d {
            THREE_D_DEMO_TITLE.to_string()
        } else if is_builtin_test {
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
            path: if is_builtin_3d {
                THREE_D_DEMO_VIRTUAL_PATH.to_string()
            } else if is_builtin_test {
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
            is_zip,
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

    let mut try_push = |label: String, dir: PathBuf| {
        if !dir.exists() || !dir.is_dir() {
            return;
        }
        let canon =
            normalize_canonical_path(fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone()));
        let key = canon.to_string_lossy().to_ascii_lowercase();
        if seen.insert(key) {
            out.push((label, dir));
        }
    };

    try_push("LIBRARY".to_string(), default_rom_library_dir());
    if let Some(ref configured) = config.rom_directory {
        try_push("ROM DIR".to_string(), PathBuf::from(configured));
    }
    for watched in &config.watch_directories {
        try_push("WATCHED".to_string(), PathBuf::from(watched));
    }
    let home = home_dir();
    try_push("DOWNLOADS".to_string(), home.join("Downloads"));
    try_push("DESKTOP".to_string(), home.join("Desktop"));
    try_push("DOCUMENTS".to_string(), home.join("Documents"));
    try_push("HOME".to_string(), home);

    for od in one_drive_roots(true) {
        try_push("ONEDRIVE DL".to_string(), od.join("Downloads"));
        try_push("ONEDRIVE DESK".to_string(), od.join("Desktop"));
        try_push("ONEDRIVE DOCS".to_string(), od.join("Documents"));
        try_push("ONEDRIVE".to_string(), od);
    }
    for drive in windows_local_drives() {
        let drive_label = drive
            .to_string_lossy()
            .trim_end_matches(['\\', '/'])
            .to_ascii_uppercase();
        try_push(format!("DRIVE {drive_label}"), drive);
    }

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
        assert_eq!(info.mapper, Some(4));
        assert_eq!(info.prg_kb, 64);
        assert_eq!(info.chr_kb, 32);
        assert!(info.has_battery);
        assert_eq!(info.existing_slots, vec![2]);
        assert!(load_rom_slot_thumbnail(&saves, TEST_GAME_VIRTUAL_PATH, 2).is_some());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[allow(clippy::too_many_arguments)]
    fn make_search_entry(
        title: &str,
        file_name: &str,
        folder: &str,
        mapper: Option<u16>,
        fav: bool,
        slots: Vec<u8>,
        has_battery: bool,
        provenance: RomProvenance,
    ) -> ShelfEntry {
        let broken = matches!(provenance, RomProvenance::Symlink { broken: true, .. });
        let is_zip = matches!(
            &provenance,
            RomProvenance::Symlink { target, .. } if is_zip_path(target)
        ) || file_name.to_ascii_lowercase().ends_with(".zip");
        let origin_path = match &provenance {
            RomProvenance::Builtin => String::new(),
            RomProvenance::VaultCopy => "/vault".to_string(),
            RomProvenance::Symlink { target, .. } => {
                if is_zip {
                    target.to_string_lossy().to_string()
                } else {
                    target
                        .parent()
                        .map(|d| d.to_string_lossy().to_string())
                        .unwrap_or_else(|| target.to_string_lossy().to_string())
                }
            }
            RomProvenance::ExternalFile => format!("/external/{folder}"),
        };
        ShelfEntry {
            path: format!("/vault/{file_name}"),
            display_title: title.to_string(),
            file_name: file_name.to_string(),
            source_folder: folder.to_string(),
            origin_path,
            is_builtin: matches!(provenance, RomProvenance::Builtin),
            is_favorite: fav,
            is_recent: false,
            provenance,
            is_broken_link: broken,
            is_zip,
            existing_slots: slots,
            mapper,
            mirroring: Some("HORIZONTAL".to_string()),
            prg_kb: 32,
            chr_kb: 8,
            has_battery,
        }
    }

    #[test]
    fn filter_shelf_entries_supports_fuzzy_ranking_and_structured_tokens() {
        let entries = vec![
            make_search_entry(
                "ALPHA QUEST",
                "alpha_quest.nes",
                "action",
                Some(2),
                true,
                vec![],
                false,
                RomProvenance::Symlink {
                    target: PathBuf::from("/roms/action/alpha_quest.nes"),
                    broken: false,
                },
            ),
            make_search_entry(
                "STAR QUEST",
                "star_quest.nes",
                "shooter",
                Some(4),
                false,
                vec![1],
                true,
                RomProvenance::VaultCopy,
            ),
            make_search_entry(
                "QUEST",
                "quest.nes",
                "rpg",
                Some(1),
                false,
                vec![],
                true,
                RomProvenance::ExternalFile,
            ),
            make_search_entry(
                "QUEST PRO",
                "quest_pro.nes",
                "rpg",
                Some(4),
                false,
                vec![],
                false,
                RomProvenance::Symlink {
                    target: PathBuf::from("/roms/rpg/quest_pro.nes"),
                    broken: true,
                },
            ),
            make_search_entry(
                "OXIDE RUNNER",
                "OXIDE RUNNER [BUILT-IN]",
                "",
                Some(0),
                false,
                vec![1, 2],
                true,
                RomProvenance::Builtin,
            ),
            make_search_entry(
                "BETA BLOCKS",
                "beta_blocks.nes",
                "puzzle",
                Some(0),
                false,
                vec![],
                false,
                RomProvenance::Symlink {
                    target: PathBuf::from("/roms/puzzle/beta_blocks.zip"),
                    broken: false,
                },
            ),
        ];

        // Ranking: exact "quest" beats prefix "quest pro" which beats word-boundary
        // ("alpha_quest" is favorited and still yields to exact "quest" and prefix "quest pro")
        let quest_ranked = filter_shelf_entries(&entries, "quest");
        assert_eq!(
            quest_ranked
                .iter()
                .map(|&i| entries[i].display_title.as_str())
                .collect::<Vec<_>>(),
            vec!["QUEST", "QUEST PRO", "ALPHA QUEST", "STAR QUEST"]
        );

        // Separator-insensitive, acronym, and fuzzy subsequence matching
        assert_eq!(filter_shelf_entries(&entries, "oxiderun"), vec![4]);
        assert_eq!(filter_shelf_entries(&entries, "oxrun"), vec![4]);
        assert_eq!(filter_shelf_entries(&entries, "or"), vec![4]);
        assert_eq!(filter_shelf_entries(&entries, "bblocks"), vec![5]);

        // Source folder search
        assert_eq!(filter_shelf_entries(&entries, "puzzle"), vec![5]);

        // Structured filter tokens
        let m4 = filter_shelf_entries(&entries, "m:4");
        assert_eq!(m4, vec![1, 3]);
        assert_eq!(filter_shelf_entries(&entries, "mapper:4"), vec![1, 3]);
        assert_eq!(filter_shelf_entries(&entries, "mapper 2"), vec![0]);
        assert_eq!(filter_shelf_entries(&entries, "is:fav"), vec![0]);
        assert_eq!(filter_shelf_entries(&entries, "has:save"), vec![4, 1]);
        assert_eq!(filter_shelf_entries(&entries, "has:sram"), vec![4, 2, 1]);
        assert_eq!(filter_shelf_entries(&entries, "link"), vec![0, 5, 3]);
        assert_eq!(filter_shelf_entries(&entries, "copy"), vec![1]);
        assert_eq!(filter_shelf_entries(&entries, "broken"), vec![3]);
        assert_eq!(filter_shelf_entries(&entries, "is:zip"), vec![5]);
        assert_eq!(filter_shelf_entries(&entries, "zip"), vec![5]);
        assert_eq!(filter_shelf_entries(&entries, "m:4 has:save"), vec![1]);
    }
}
