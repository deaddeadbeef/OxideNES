use crate::config::{promote_rom_reference, EmulatorConfig};
use crate::file_browser::{home_dir, one_drive_roots, windows_local_drives};
use crate::metaos::parse_ines_header;
use crate::rom_library::{
    create_managed_rom_link, default_rom_library_dir, is_nes_link_file, is_nes_or_link_file,
    normalize_canonical_path, pointer_path_for_nes_target, read_pointer_link_spec, read_rom_bytes,
    resolve_rom_link_spec, resolve_rom_target, should_skip_discovery_dir_name, strip_nes_suffix,
    write_pointer_link_spec, VaultLinkKind, NES_LINK_SUFFIX,
};
use crate::romdb::RomDatabase;
use crate::test_game::is_builtin_test_game_path;
use crate::three_d_demo::is_builtin_3d_demo_path;
use crate::zip_rom::{
    extract_all_valid_zip_nes_roms, has_zip_magic, is_zip_path, list_zip_nes_members,
    read_zip_nes_rom, MAX_ZIP_ARCHIVE_BYTES,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::UNIX_EPOCH;

const INDEX_FILE_NAME: &str = ".library_index.json";
const LIBRARY_INDEX_VERSION: u32 = 2;
const MAX_DISCOVERY_DEPTH: usize = 8;
const MAX_DISCOVERY_DIRS: usize = 12_000;
const MAX_DISCOVERY_DIRS_PER_VOLUME: usize = 8_000;
const MAX_TOTAL_DISCOVERY_DIRS: usize = 32_000;
const MAX_DISCOVERY_NES_FILES: usize = 8_000;
const MAX_DISCOVERY_ZIP_FILES: usize = 4_000;
const MAX_CACHE_ENTRIES: usize = 16_384;
const MAX_WATCH_DIRS_PER_POLL: usize = 512;
const MIN_INES_BYTES: u64 = 32;
const MAX_INES_BYTES: u64 = 4 * 1024 * 1024;
const WATCH_POLL_INTERVAL_FRAMES: u32 = 180;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ManagedRomRecord {
    pub crc32_hex: String,
    pub link_file_name: String,
    pub primary_source: String,
    #[serde(default)]
    pub alternate_sources: Vec<String>,
    #[serde(default)]
    pub dismissed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CachedRomMetadata {
    pub size_bytes: u64,
    pub modified_secs: u64,
    pub modified_nanos: u32,
    pub valid_ines: bool,
    #[serde(default)]
    pub crc32_hex: Option<String>,
    #[serde(default)]
    pub mapper: Option<u16>,
    #[serde(default)]
    pub mirroring: String,
    #[serde(default)]
    pub has_battery: bool,
    #[serde(default)]
    pub prg_kb: usize,
    #[serde(default)]
    pub chr_kb: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zip_members: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedInesHeader {
    pub mapper: Option<u16>,
    pub mirroring: String,
    pub has_battery: bool,
    pub prg_kb: usize,
    pub chr_kb: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryIndex {
    pub version: u32,
    #[serde(default)]
    pub records: BTreeMap<String, ManagedRomRecord>,
    #[serde(default)]
    pub dismissed_paths: BTreeSet<String>,
    #[serde(default)]
    pub file_cache: BTreeMap<String, CachedRomMetadata>,
}

impl Default for LibraryIndex {
    fn default() -> Self {
        Self {
            version: LIBRARY_INDEX_VERSION,
            records: BTreeMap::new(),
            dismissed_paths: BTreeSet::new(),
            file_cache: BTreeMap::new(),
        }
    }
}

impl LibraryIndex {
    pub fn index_path(library_dir: &Path) -> PathBuf {
        library_dir.join(INDEX_FILE_NAME)
    }

    pub fn load(library_dir: &Path) -> Self {
        let path = Self::index_path(library_dir);
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(mut idx) = serde_json::from_str::<LibraryIndex>(&raw) {
                if idx.version < LIBRARY_INDEX_VERSION {
                    idx.version = LIBRARY_INDEX_VERSION;
                }
                idx.normalize_legacy_paths();
                return idx;
            }
        }
        Self::default()
    }

    fn normalize_legacy_paths(&mut self) {
        if !self.dismissed_paths.is_empty() {
            let old = std::mem::take(&mut self.dismissed_paths);
            self.dismissed_paths = old.into_iter().map(|s| normalize_source_spec(&s)).collect();
        }
        for rec in self.records.values_mut() {
            if !rec.primary_source.is_empty() {
                rec.primary_source = normalize_source_spec(&rec.primary_source);
            }
            for alt in &mut rec.alternate_sources {
                *alt = normalize_source_spec(alt);
            }
        }
        if !self.file_cache.is_empty() {
            let old = std::mem::take(&mut self.file_cache);
            for (k, v) in old {
                let norm_k = normalize_source_spec(&k);
                self.file_cache.entry(norm_k).or_insert(v);
            }
        }
    }

    pub fn save(&self, library_dir: &Path) -> std::io::Result<()> {
        fs::create_dir_all(library_dir)?;
        let path = Self::index_path(library_dir);
        let tmp = library_dir.join(".library_index.json.tmp");
        let data = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(&tmp, data)?;
        let mut last_err = match fs::rename(&tmp, &path) {
            Ok(()) => return Ok(()),
            Err(err) => err,
        };
        if cfg!(windows)
            && (last_err.kind() == std::io::ErrorKind::PermissionDenied
                || matches!(last_err.raw_os_error(), Some(5 | 32 | 33)))
        {
            for delay_ms in [5u64, 10, 20, 40, 60, 80] {
                std::thread::sleep(std::time::Duration::from_millis(delay_ms));
                match fs::rename(&tmp, &path) {
                    Ok(()) => return Ok(()),
                    Err(err) => last_err = err,
                }
            }
        }
        let _ = fs::remove_file(&tmp);
        Err(last_err)
    }

    pub fn is_source_dismissed(&self, path: &Path, crc_hex: Option<&str>) -> bool {
        if let Some(crc) = crc_hex {
            if self.records.get(crc).is_some_and(|r| r.dismissed) {
                return true;
            }
        }
        let raw = path.to_string_lossy();
        if self.dismissed_paths.contains(raw.as_ref()) {
            return true;
        }
        let canon = canonical_lossy(path);
        self.dismissed_paths.contains(&canon)
    }

    pub fn clear_dismissal(&mut self, path: &Path, crc_hex: Option<&str>) {
        if let Some(crc) = crc_hex {
            if let Some(rec) = self.records.get_mut(crc) {
                rec.dismissed = false;
                self.dismissed_paths.remove(&rec.primary_source);
                for alt in &rec.alternate_sources {
                    self.dismissed_paths.remove(alt);
                }
            }
        }
        self.dismissed_paths.remove(path.to_string_lossy().as_ref());
        self.dismissed_paths.remove(&canonical_lossy(path));
    }

    pub fn mark_dismissed(&mut self, path: &Path, crc_hex: Option<&str>) {
        let raw = path.to_string_lossy().to_string();
        if !raw.is_empty() {
            let canon = canonical_lossy(path);
            self.dismissed_paths.insert(canon);
            self.dismissed_paths.insert(raw);
        }
        if let Some(crc) = crc_hex {
            if let Some(rec) = self.records.get_mut(crc) {
                rec.dismissed = true;
                self.dismissed_paths.insert(rec.primary_source.clone());
                for alt in &rec.alternate_sources {
                    self.dismissed_paths.insert(alt.clone());
                }
            } else {
                self.records.insert(
                    crc.to_string(),
                    ManagedRomRecord {
                        crc32_hex: crc.to_string(),
                        link_file_name: String::new(),
                        primary_source: path.to_string_lossy().to_string(),
                        alternate_sources: Vec::new(),
                        dismissed: true,
                    },
                );
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiscoverySummary {
    pub scanned_files: usize,
    pub newly_linked: usize,
    pub healed_links: usize,
    pub already_present: usize,
    pub skipped_dismissed: usize,
    pub broken_links: usize,
    pub cache_hits: usize,
    pub cache_misses: usize,
}

fn canonical_lossy(path: &Path) -> String {
    normalize_canonical_path(fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()))
        .to_string_lossy()
        .to_string()
}

fn canonical_path_normalized(path: &Path) -> PathBuf {
    normalize_canonical_path(fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()))
}

#[cfg(windows)]
type DirVisitKey = String;

#[cfg(not(windows))]
type DirVisitKey = PathBuf;

#[cfg(windows)]
fn dir_visit_key(canon: &Path) -> DirVisitKey {
    let raw = canon.to_string_lossy();
    let norm = crate::rom_library::strip_windows_verbatim_prefix_str(&raw);
    norm.trim_end_matches(['\\', '/']).to_ascii_lowercase()
}

#[cfg(not(windows))]
fn dir_visit_key(canon: &Path) -> DirVisitKey {
    canon.to_path_buf()
}

fn windows_drive_prefix_lower_opt(path: &Path) -> Option<String> {
    let s = path.to_string_lossy();
    let s = crate::rom_library::strip_windows_verbatim_prefix_str(&s);
    let b = s.as_bytes();
    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        Some(format!("{}:", (b[0] as char).to_ascii_lowercase()))
    } else {
        None
    }
}

fn should_skip_volume_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    name.starts_with('.')
        || name.eq_ignore_ascii_case("Macintosh HD")
        || name.eq_ignore_ascii_case("Macintosh HD - Data")
        || name.eq_ignore_ascii_case("Data")
        || name.eq_ignore_ascii_case("Preboot")
        || name.eq_ignore_ascii_case("Recovery")
        || name.eq_ignore_ascii_case("VM")
        || name.eq_ignore_ascii_case("Update")
        || name.eq_ignore_ascii_case("System")
        || lower.starts_with("com.apple.timemachine")
        || lower.ends_with(".timemachine")
}

fn collect_unix_volume_mounts() -> Vec<PathBuf> {
    let mut mount_bases = Vec::new();
    if let Some(override_root) = std::env::var_os("OXIDENES_VOLUMES_ROOT") {
        if override_root.is_empty() {
            return Vec::new();
        }
        mount_bases.push(PathBuf::from(override_root));
    } else {
        mount_bases.push(PathBuf::from("/Volumes"));
        if let Some(user) = std::env::var_os("USER")
            .or_else(|| std::env::var_os("LOGNAME"))
            .filter(|v| !v.is_empty())
        {
            mount_bases.push(PathBuf::from("/media").join(&user));
            mount_bases.push(PathBuf::from("/run/media").join(&user));
        }
    }

    let mut volumes = Vec::new();
    for base in mount_bases {
        let Ok(rd) = fs::read_dir(&base) else {
            continue;
        };
        let mut base_vols = Vec::new();
        for entry in rd.flatten() {
            let vol = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if should_skip_volume_name(&name) || !vol.is_dir() {
                continue;
            }
            let Ok(canon) = fs::canonicalize(&vol) else {
                continue;
            };
            let canon = normalize_canonical_path(canon);
            if canon == Path::new("/") || vol.join("Backups.backupdb").exists() {
                continue;
            }
            base_vols.push(vol);
        }
        base_vols.sort();
        volumes.extend(base_vols);
    }
    volumes
}

fn collect_raw_external_volume_mounts(has_volumes_override: bool) -> Vec<PathBuf> {
    if cfg!(target_os = "windows") && !has_volumes_override {
        windows_local_drives()
    } else {
        collect_unix_volume_mounts()
    }
}

#[cfg(target_os = "windows")]
fn is_dir_entry_symlink_or_reparse(entry: &fs::DirEntry, ft: &fs::FileType) -> bool {
    use std::os::windows::fs::MetadataExt;
    // FILE_ATTRIBUTE_REPARSE_POINT (0x0400) catches NTFS junctions as well as symlinks.
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    ft.is_symlink()
        || entry
            .metadata()
            .is_ok_and(|m| (m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0)
}

#[cfg(not(target_os = "windows"))]
fn is_dir_entry_symlink_or_reparse(_entry: &fs::DirEntry, ft: &fs::FileType) -> bool {
    ft.is_symlink()
}

fn collect_external_volume_roots() -> Vec<PathBuf> {
    let has_volumes_override = std::env::var_os("OXIDENES_VOLUMES_ROOT").is_some();
    if cfg!(target_os = "windows") && !has_volumes_override {
        let home_drive = windows_drive_prefix_lower_opt(&home_dir());
        let mut roots = Vec::new();
        for drive in windows_local_drives() {
            let is_home_drive =
                home_drive.is_some() && windows_drive_prefix_lower_opt(&drive) == home_drive;
            if !is_home_drive {
                roots.push(drive);
                continue;
            }
            let Ok(rd) = fs::read_dir(&drive) else {
                continue;
            };
            let mut top_dirs = Vec::new();
            for entry in rd.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('.')
                    || name.eq_ignore_ascii_case("Users")
                    || should_skip_discovery_dir_name(&name)
                {
                    continue;
                }
                let Ok(ft) = entry.file_type() else {
                    continue;
                };
                if ft.is_dir()
                    || (is_dir_entry_symlink_or_reparse(&entry, &ft) && entry.path().is_dir())
                {
                    top_dirs.push(entry.path());
                }
            }
            top_dirs.sort();
            roots.extend(top_dirs);
        }
        return roots;
    }
    collect_unix_volume_mounts()
}

fn push_drive_priority_dirs(out: &mut Vec<PathBuf>, base: &Path) {
    for rel in [
        "ROMs",
        "roms",
        "NES",
        "nes",
        "Famicom",
        "Games",
        "Games/NES",
        "Games/ROMs",
        "Emulation",
        "Emulation/roms",
        "Emulation/roms/nes",
        "Emulators",
        "RetroArch",
        "RetroArch/downloads",
        "RetroArch/roms",
        "Mesen",
        "Mesen2",
        "FCEUX",
        "Downloads",
    ] {
        let mut p = base.to_path_buf();
        for part in rel.split('/') {
            p.push(part);
        }
        out.push(p);
    }
}

fn push_onedrive_priority_dirs(out: &mut Vec<PathBuf>, od: &Path) {
    for rel in [
        "ROMs",
        "roms",
        "NES",
        "Games",
        "Emulation",
        "Downloads",
        "Desktop",
        "Documents",
        "Documents/ROMs",
        "Documents/NES",
    ] {
        let mut p = od.to_path_buf();
        for part in rel.split('/') {
            p.push(part);
        }
        out.push(p);
    }
    out.push(od.to_path_buf());
}

fn push_windows_emulator_dirs(out: &mut Vec<PathBuf>, base: &Path) {
    for rel in [
        "RetroArch/downloads",
        "RetroArch/roms",
        "Mesen",
        "Mesen2",
        "FCEUX",
        "Nestopia",
        "BizHawk",
    ] {
        let mut p = base.to_path_buf();
        for part in rel.split('/') {
            p.push(part);
        }
        out.push(p);
    }
}

fn dedup_existing_roots(
    candidates: Vec<PathBuf>,
    library_key: &DirVisitKey,
    seen: &mut HashSet<DirVisitKey>,
) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for dir in candidates {
        if !dir.is_dir() {
            continue;
        }
        let canon = canonical_path_normalized(&dir);
        let key = dir_visit_key(&canon);
        if &key == library_key {
            continue;
        }
        if seen.insert(key) {
            out.push(dir);
        }
    }
    out
}

/// Returns `(fast_roots, deep_roots)` for two-stage progressive ROM discovery.
/// Stage 1 (`fast_roots`) covers explicit/configured folders, priority `$HOME`, OneDrive,
/// sibling emulators, and top-level ROM/Game folders across mounted drives.
/// Stage 2 (`deep_roots`) covers the full `$HOME` sweep and mounted external/secondary volumes.
pub fn effective_staged_discovery_roots(
    config: &EmulatorConfig,
    manual: bool,
) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let library_dir = default_rom_library_dir();
    let library_key = dir_visit_key(&canonical_path_normalized(&library_dir));
    let mut fast_candidates = Vec::new();
    let mut deep_candidates = Vec::new();

    for dir in &config.watch_directories {
        let trimmed = dir.trim();
        if !trimmed.is_empty() {
            fast_candidates.push(PathBuf::from(trimmed));
        }
    }
    if let Some(ref rom_dir) = config.rom_directory {
        let trimmed = rom_dir.trim();
        if !trimmed.is_empty() {
            fast_candidates.push(PathBuf::from(trimmed));
        }
    }

    for entry in config
        .favorite_games
        .iter()
        .chain(config.recent_games.iter())
    {
        let trimmed = entry.trim();
        if trimmed.is_empty()
            || is_builtin_test_game_path(trimmed)
            || is_builtin_3d_demo_path(trimmed)
        {
            continue;
        }
        let p = Path::new(trimmed);
        if !is_path_inside_library(p, &library_dir) && p.is_file() {
            if let Some(parent) = p.parent().filter(|d| d.is_dir()) {
                fast_candidates.push(parent.to_path_buf());
            }
        }
    }

    let include_user_dirs = manual || config.auto_discover_roms;
    if let Some(env_roots) = std::env::var_os("OXIDENES_DISCOVERY_ROOTS").filter(|v| !v.is_empty())
    {
        for p in std::env::split_paths(&env_roots) {
            if !p.as_os_str().is_empty() {
                fast_candidates.push(p);
            }
        }
        let mut seen = HashSet::new();
        let fast = dedup_existing_roots(fast_candidates, &library_key, &mut seen);
        return (fast, Vec::new());
    }

    if include_user_dirs {
        let has_volumes_override = std::env::var_os("OXIDENES_VOLUMES_ROOT").is_some();
        let home = home_dir();

        // Priority Group A: high-probability ROM, download, cloud, & sibling emulator folders
        for rel in [
            "ROMs",
            "roms",
            "NES",
            "nes",
            "Famicom",
            "famicom",
            "Games",
            "Games/NES",
            "Games/ROMs",
            "Emulation",
            "Emulation/roms",
            "Emulation/roms/nes",
            "Emulators",
            "RetroArch",
            "RetroArch/downloads",
            "RetroArch/roms",
            "Downloads",
            "Desktop",
            "Documents",
            "Documents/ROMs",
            "Documents/NES",
            "Saved Games",
            "Dropbox",
            "Google Drive",
        ] {
            let mut p = home.clone();
            for part in rel.split('/') {
                p.push(part);
            }
            fast_candidates.push(p);
        }

        for od in one_drive_roots(!has_volumes_override) {
            push_onedrive_priority_dirs(&mut fast_candidates, &od);
        }

        // macOS and Linux sibling emulators and cloud storage
        fast_candidates.push(home.join("Library").join("CloudStorage"));
        fast_candidates.push(
            home.join("Library")
                .join("Mobile Documents")
                .join("com~apple~CloudDocs"),
        );
        fast_candidates.push(
            home.join("Library")
                .join("Application Support")
                .join("OpenEmu")
                .join("Game Library")
                .join("roms"),
        );
        fast_candidates.push(
            home.join("Library")
                .join("Application Support")
                .join("RetroArch")
                .join("downloads"),
        );
        fast_candidates.push(
            home.join("Library")
                .join("Application Support")
                .join("RetroArch")
                .join("roms"),
        );
        fast_candidates.push(
            home.join(".local")
                .join("share")
                .join("RetroArch")
                .join("downloads"),
        );
        fast_candidates.push(
            home.join(".var")
                .join("app")
                .join("org.libretro.RetroArch")
                .join("config")
                .join("retroarch")
                .join("downloads"),
        );

        // Windows Scoop and AppData sibling emulator locations under $HOME
        for rel in [
            "scoop/persist/retroarch/downloads",
            "scoop/persist/retroarch/roms",
            "scoop/persist/retroarch",
            "scoop/persist/mesen",
            "scoop/persist/mesen2",
            "scoop/persist/fceux",
            "scoop/persist/nestopia",
            "scoop/persist/bizhawk",
        ] {
            let mut p = home.clone();
            for part in rel.split('/') {
                p.push(part);
            }
            fast_candidates.push(p);
        }
        push_windows_emulator_dirs(&mut fast_candidates, &home.join("AppData").join("Roaming"));
        push_windows_emulator_dirs(&mut fast_candidates, &home.join("AppData").join("Local"));
        if !has_volumes_override {
            if let Some(appdata) = std::env::var_os("APPDATA").filter(|v| !v.is_empty()) {
                push_windows_emulator_dirs(&mut fast_candidates, Path::new(&appdata));
            }
            if let Some(local_appdata) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty())
            {
                push_windows_emulator_dirs(&mut fast_candidates, Path::new(&local_appdata));
            }
        }

        // Top-level ROM/Game directories on every mounted volume / Windows local drive
        for mount in collect_raw_external_volume_mounts(has_volumes_override) {
            push_drive_priority_dirs(&mut fast_candidates, &mount);
        }
        if cfg!(target_os = "windows") && !has_volumes_override {
            let public_dir = PathBuf::from(r"C:\Users\Public");
            for sub in ["Downloads", "Games", "Documents"] {
                fast_candidates.push(public_dir.join(sub));
            }
        }

        // Stage 2: full $HOME sweep and secondary/external drives
        deep_candidates.push(home);
        deep_candidates.extend(collect_external_volume_roots());
    }

    let mut seen = HashSet::new();
    let fast_roots = dedup_existing_roots(fast_candidates, &library_key, &mut seen);
    let deep_roots = dedup_existing_roots(deep_candidates, &library_key, &mut seen);
    (fast_roots, deep_roots)
}

pub fn effective_discovery_roots(config: &EmulatorConfig) -> Vec<PathBuf> {
    let (mut fast, deep) = effective_staged_discovery_roots(config, false);
    fast.extend(deep);
    fast
}

pub fn effective_manual_discovery_roots(config: &EmulatorConfig) -> Vec<PathBuf> {
    let (mut fast, deep) = effective_staged_discovery_roots(config, true);
    fast.extend(deep);
    fast
}

pub fn effective_watch_roots(config: &EmulatorConfig) -> Vec<PathBuf> {
    let (fast, _) = effective_staged_discovery_roots(config, false);
    fast
}

pub fn count_user_library_roms(config: &EmulatorConfig) -> usize {
    let mut seen_names: HashSet<String> = HashSet::new();
    let library_dir = default_rom_library_dir();
    let library_canon = canonical_path_normalized(&library_dir);
    if let Ok(rd) = fs::read_dir(&library_dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || !is_nes_or_link_file(&path) || is_entry_broken_link(&path) {
                continue;
            }
            seen_names.insert(strip_nes_suffix(&name).to_ascii_lowercase());
        }
    }
    if let Some(ref rom_dir) = config.rom_directory {
        let p = Path::new(rom_dir);
        let p_canon = canonical_path_normalized(p);
        if p.is_dir() && p_canon != library_canon {
            if let Ok(rd) = fs::read_dir(p) {
                for entry in rd.flatten() {
                    let path = entry.path();
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with('.')
                        || !is_nes_or_link_file(&path)
                        || is_entry_broken_link(&path)
                    {
                        continue;
                    }
                    if is_zip_path(&path)
                        && !list_zip_nes_members(&path).is_ok_and(|m| !m.is_empty())
                    {
                        continue;
                    }
                    seen_names.insert(strip_nes_suffix(&name).to_ascii_lowercase());
                }
            }
        }
    }
    seen_names.len()
}

/// Windows file attribute flags identifying unhydrated cloud placeholders (OneDrive Files On-Demand).
/// Intentionally excludes `FILE_ATTRIBUTE_UNPINNED` (0x0010_0000) so locally hydrated files remain searchable.
pub const WINDOWS_UNHYDRATED_CLOUD_ATTR_MASK: u32 = 0x0000_1000 | 0x0004_0000 | 0x0040_0000;

pub fn windows_attributes_indicate_unhydrated_cloud_file(attrs: u32) -> bool {
    (attrs & WINDOWS_UNHYDRATED_CLOUD_ATTR_MASK) != 0
}

#[cfg(target_os = "macos")]
fn is_unhydrated_cloud_file(meta: &fs::Metadata) -> bool {
    use std::os::macos::fs::MetadataExt;
    // SF_DATALESS (0x4000_0000): iCloud/FileProvider evicted placeholder
    (meta.st_flags() & 0x4000_0000) != 0
}

#[cfg(target_os = "windows")]
fn is_unhydrated_cloud_file(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    windows_attributes_indicate_unhydrated_cloud_file(meta.file_attributes())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn is_unhydrated_cloud_file(_meta: &fs::Metadata) -> bool {
    false
}

fn modified_timestamp_parts(meta: &fs::Metadata) -> (u64, u32) {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| (d.as_secs(), d.subsec_nanos()))
        .unwrap_or((0, 0))
}

fn format_source_spec(disk_path: &Path, zip_entry: Option<&str>) -> String {
    match zip_entry {
        Some(entry) if !entry.is_empty() => format!("{}::{entry}", disk_path.to_string_lossy()),
        _ => disk_path.to_string_lossy().to_string(),
    }
}

fn split_source_spec(spec: &str) -> (&str, Option<&str>) {
    match spec.rsplit_once("::") {
        Some((path, entry)) if !entry.is_empty() && path.to_ascii_lowercase().ends_with(".zip") => {
            (path, Some(entry))
        }
        _ => (spec, None),
    }
}

fn normalize_source_spec(spec: &str) -> String {
    let (disk, entry) = split_source_spec(spec);
    let norm = normalize_canonical_path(PathBuf::from(disk));
    format_source_spec(&norm, entry)
}

pub fn inspect_rom_cached(
    path: &Path,
    cache: &mut BTreeMap<String, CachedRomMetadata>,
    cache_dirty: &mut bool,
) -> Option<(String, CachedInesHeader)> {
    let mut hits = 0usize;
    let mut misses = 0usize;
    inspect_rom_cached_with_stats(path, cache, cache_dirty, 16, false, &mut hits, &mut misses)
}

fn inspect_rom_cached_with_stats(
    path: &Path,
    cache: &mut BTreeMap<String, CachedRomMetadata>,
    cache_dirty: &mut bool,
    min_bytes: u64,
    already_canonical: bool,
    cache_hits: &mut usize,
    cache_misses: &mut usize,
) -> Option<(String, CachedInesHeader)> {
    let (actual, zip_member, is_pointer) = if is_nes_link_file(path) {
        let spec = read_pointer_link_spec(path).ok()?;
        (spec.target, spec.zip_entry, true)
    } else {
        (path.to_path_buf(), None, false)
    };
    let meta = fs::metadata(&actual).ok()?;
    let is_zip_container = zip_member.is_some() || is_zip_path(&actual);
    let max_bytes = if is_zip_container {
        MAX_ZIP_ARCHIVE_BYTES
    } else {
        MAX_INES_BYTES
    };
    if !meta.is_file() || meta.len() > max_bytes || is_unhydrated_cloud_file(&meta) {
        return None;
    }

    let size_bytes = meta.len();
    let (modified_secs, modified_nanos) = modified_timestamp_parts(&meta);
    let canon_actual = if already_canonical && !is_pointer {
        normalize_canonical_path(actual.clone())
            .to_string_lossy()
            .to_string()
    } else {
        canonical_lossy(&actual)
    };
    let key = match zip_member {
        Some(ref member) => format!("{canon_actual}::{member}"),
        None => canon_actual.clone(),
    };

    if let Some(cached) = cache.get(&key) {
        if cached.size_bytes == size_bytes
            && cached.modified_secs == modified_secs
            && cached.modified_nanos == modified_nanos
        {
            *cache_hits += 1;
            let below_min = if is_zip_container {
                min_bytes > 16 && cached.prg_kb == 0 && cached.chr_kb == 0
            } else {
                size_bytes < min_bytes
            };
            if !cached.valid_ines || below_min {
                return None;
            }
            if let Some(ref crc) = cached.crc32_hex {
                return Some((
                    crc.clone(),
                    CachedInesHeader {
                        mapper: cached.mapper,
                        mirroring: cached.mirroring.clone(),
                        has_battery: cached.has_battery,
                        prg_kb: cached.prg_kb,
                        chr_kb: cached.chr_kb,
                    },
                ));
            }
        }
    }

    *cache_misses += 1;
    let rom_bytes = if is_zip_container {
        match read_zip_nes_rom(&actual, zip_member.as_deref()) {
            Ok(extracted) => extracted.bytes,
            Err(_) => {
                cache.insert(
                    key,
                    CachedRomMetadata {
                        size_bytes,
                        modified_secs,
                        modified_nanos,
                        valid_ines: false,
                        crc32_hex: None,
                        mapper: None,
                        mirroring: String::new(),
                        has_battery: false,
                        prg_kb: 0,
                        chr_kb: 0,
                        zip_members: Vec::new(),
                    },
                );
                *cache_dirty = true;
                return None;
            }
        }
    } else {
        if size_bytes < 16 {
            cache.insert(
                key,
                CachedRomMetadata {
                    size_bytes,
                    modified_secs,
                    modified_nanos,
                    valid_ines: false,
                    crc32_hex: None,
                    mapper: None,
                    mirroring: String::new(),
                    has_battery: false,
                    prg_kb: 0,
                    chr_kb: 0,
                    zip_members: Vec::new(),
                },
            );
            *cache_dirty = true;
            return None;
        }
        let mut file = File::open(&actual).ok()?;
        let mut hdr = [0u8; 16];
        if file.read_exact(&mut hdr).is_err() {
            return None;
        }
        if has_zip_magic(&hdr) {
            match read_zip_nes_rom(&actual, None) {
                Ok(extracted) => extracted.bytes,
                Err(_) => return None,
            }
        } else if parse_ines_header(&hdr).is_none() {
            cache.insert(
                key,
                CachedRomMetadata {
                    size_bytes,
                    modified_secs,
                    modified_nanos,
                    valid_ines: false,
                    crc32_hex: None,
                    mapper: None,
                    mirroring: String::new(),
                    has_battery: false,
                    prg_kb: 0,
                    chr_kb: 0,
                    zip_members: Vec::new(),
                },
            );
            *cache_dirty = true;
            return None;
        } else {
            let mut bytes = Vec::with_capacity(size_bytes as usize);
            bytes.extend_from_slice(&hdr);
            file.read_to_end(&mut bytes).ok()?;
            bytes
        }
    };

    if rom_bytes.len() < 16 {
        return None;
    }
    let Some(summary) = parse_ines_header(&rom_bytes[0..16]) else {
        cache.insert(
            key,
            CachedRomMetadata {
                size_bytes,
                modified_secs,
                modified_nanos,
                valid_ines: false,
                crc32_hex: None,
                mapper: None,
                mirroring: String::new(),
                has_battery: false,
                prg_kb: 0,
                chr_kb: 0,
                zip_members: Vec::new(),
            },
        );
        *cache_dirty = true;
        return None;
    };

    let crc_hex = format!("{:08X}", crc32fast::hash(&rom_bytes[16..]));
    let cached_hdr = CachedInesHeader {
        mapper: Some(summary.mapper),
        mirroring: summary.mirroring.clone(),
        has_battery: summary.has_battery,
        prg_kb: summary.prg_kb,
        chr_kb: summary.chr_kb,
    };
    cache.insert(
        key,
        CachedRomMetadata {
            size_bytes,
            modified_secs,
            modified_nanos,
            valid_ines: true,
            crc32_hex: Some(crc_hex.clone()),
            mapper: Some(summary.mapper),
            mirroring: summary.mirroring,
            has_battery: summary.has_battery,
            prg_kb: summary.prg_kb,
            chr_kb: summary.chr_kb,
            zip_members: Vec::new(),
        },
    );
    *cache_dirty = true;

    if (rom_bytes.len() as u64) < min_bytes {
        return None;
    }
    Some((crc_hex, cached_hdr))
}

fn read_vault_entry_crc(path: &Path) -> Option<String> {
    let bytes = read_rom_bytes(path).ok()?;
    if bytes.len() < 16 || parse_ines_header(&bytes).is_none() {
        return None;
    }
    let crc = crc32fast::hash(&bytes[16..]);
    Some(format!("{crc:08X}"))
}

#[inline]
fn wait_if_paused(pause_while: Option<&AtomicBool>) {
    while pause_while.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_source_candidates_bfs_with_visited(
    roots: &[PathBuf],
    visited_dirs: &mut HashSet<DirVisitKey>,
    pause_while: Option<&AtomicBool>,
    per_root_caps: Option<&[usize]>,
    total_dir_cap: usize,
    total_dirs_scanned: &mut usize,
    nes_count: &mut usize,
    zip_count: &mut usize,
) -> Vec<PathBuf> {
    let mut nes_files: Vec<PathBuf> = Vec::new();
    let mut zip_files: Vec<PathBuf> = Vec::new();

    if let Some(caps) = per_root_caps {
        for (root_idx, root) in roots.iter().enumerate() {
            if *total_dirs_scanned >= total_dir_cap
                || (*nes_count >= MAX_DISCOVERY_NES_FILES && *zip_count >= MAX_DISCOVERY_ZIP_FILES)
            {
                break;
            }
            if !root.is_dir() {
                continue;
            }
            let canon_root = canonical_path_normalized(root);
            if !visited_dirs.insert(dir_visit_key(&canon_root)) {
                continue;
            }
            let root_cap = caps
                .get(root_idx)
                .copied()
                .unwrap_or(MAX_DISCOVERY_DIRS_PER_VOLUME);
            let mut queue: VecDeque<(PathBuf, usize)> = VecDeque::new();
            queue.push_back((canon_root, 0));
            drain_bfs_queue(
                &mut queue,
                visited_dirs,
                pause_while,
                root_cap,
                total_dir_cap,
                total_dirs_scanned,
                nes_count,
                zip_count,
                &mut nes_files,
                &mut zip_files,
            );
        }
    } else {
        let mut queue: VecDeque<(PathBuf, usize)> = VecDeque::new();
        for root in roots {
            if !root.is_dir() {
                continue;
            }
            let canon_root = canonical_path_normalized(root);
            if visited_dirs.insert(dir_visit_key(&canon_root)) {
                queue.push_back((canon_root, 0));
            }
        }
        drain_bfs_queue(
            &mut queue,
            visited_dirs,
            pause_while,
            MAX_DISCOVERY_DIRS,
            total_dir_cap,
            total_dirs_scanned,
            nes_count,
            zip_count,
            &mut nes_files,
            &mut zip_files,
        );
    }

    nes_files.extend(zip_files);
    nes_files
}

#[allow(clippy::too_many_arguments)]
fn drain_bfs_queue(
    queue: &mut VecDeque<(PathBuf, usize)>,
    visited_dirs: &mut HashSet<DirVisitKey>,
    pause_while: Option<&AtomicBool>,
    root_dir_cap: usize,
    total_dir_cap: usize,
    total_dirs_scanned: &mut usize,
    nes_count: &mut usize,
    zip_count: &mut usize,
    nes_files: &mut Vec<PathBuf>,
    zip_files: &mut Vec<PathBuf>,
) {
    let mut dirs_for_root = 0usize;

    while let Some((canon_dir, depth)) = queue.pop_front() {
        if (*total_dirs_scanned).is_multiple_of(32) {
            wait_if_paused(pause_while);
        }
        if dirs_for_root >= root_dir_cap
            || *total_dirs_scanned >= total_dir_cap
            || (*nes_count >= MAX_DISCOVERY_NES_FILES && *zip_count >= MAX_DISCOVERY_ZIP_FILES)
        {
            break;
        }
        if depth > MAX_DISCOVERY_DEPTH {
            continue;
        }
        dirs_for_root += 1;
        *total_dirs_scanned += 1;

        let Ok(rd) = fs::read_dir(&canon_dir) else {
            continue;
        };

        let mut subdirs: Vec<(PathBuf, bool)> = Vec::new();
        let mut dir_nes: Vec<PathBuf> = Vec::new();
        let mut dir_zips: Vec<PathBuf> = Vec::new();

        for entry in rd.flatten() {
            let file_name = entry.file_name();
            let name_lossy = file_name.to_string_lossy();
            if name_lossy.starts_with('.') {
                continue;
            }
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            let is_symlink = ft.is_symlink();
            let is_dir_reparse = is_dir_entry_symlink_or_reparse(&entry, &ft);
            let is_dir = if is_dir_reparse {
                canon_dir.join(&file_name).is_dir()
            } else {
                ft.is_dir()
            };
            if is_dir {
                if depth < MAX_DISCOVERY_DEPTH && !should_skip_discovery_dir_name(&name_lossy) {
                    subdirs.push((canon_dir.join(&file_name), is_dir_reparse));
                }
                continue;
            }

            let ext_opt = Path::new(&file_name).extension();
            let is_nes = ext_opt.is_some_and(|ext| ext.eq_ignore_ascii_case("nes"));
            let is_zip = !is_nes && ext_opt.is_some_and(|ext| ext.eq_ignore_ascii_case("zip"));
            if !is_nes && !is_zip {
                continue;
            }

            let is_file = if is_symlink {
                canon_dir.join(&file_name).is_file()
            } else {
                ft.is_file()
            };
            if !is_file {
                continue;
            }

            let joined = canon_dir.join(&file_name);
            let meta = if is_symlink {
                fs::metadata(&joined).ok()
            } else {
                entry.metadata().ok()
            };
            let Some(meta) = meta else {
                continue;
            };
            let max_bytes = if is_zip {
                MAX_ZIP_ARCHIVE_BYTES
            } else {
                MAX_INES_BYTES
            };
            if !meta.is_file()
                || meta.len() < 16
                || meta.len() > max_bytes
                || is_unhydrated_cloud_file(&meta)
            {
                continue;
            }

            let canon_file = if is_symlink {
                canonical_path_normalized(&joined)
            } else {
                joined
            };
            if is_nes {
                dir_nes.push(canon_file);
            } else {
                dir_zips.push(canon_file);
            }
        }

        dir_nes.sort();
        dir_zips.sort();
        subdirs.sort_by(|a, b| a.0.cmp(&b.0));

        for file in dir_nes {
            if *nes_count >= MAX_DISCOVERY_NES_FILES {
                break;
            }
            *nes_count += 1;
            nes_files.push(file);
        }
        for file in dir_zips {
            if *zip_count >= MAX_DISCOVERY_ZIP_FILES {
                break;
            }
            *zip_count += 1;
            zip_files.push(file);
        }

        if depth < MAX_DISCOVERY_DEPTH {
            for (sub, is_symlink) in subdirs {
                let sub_canon = if is_symlink {
                    canonical_path_normalized(&sub)
                } else {
                    sub
                };
                if visited_dirs.insert(dir_visit_key(&sub_canon)) {
                    queue.push_back((sub_canon, depth + 1));
                }
            }
        }
    }
}

fn target_slot_occupied(library_dir: &Path, entry_name: &str) -> bool {
    let stem = strip_nes_suffix(entry_name);
    let clean = if stem.is_empty() { entry_name } else { stem };
    let nes_path = library_dir.join(format!("{clean}.nes"));
    let zip_path = library_dir.join(format!("{clean}.zip"));
    let link_path = library_dir.join(format!("{clean}{NES_LINK_SUFFIX}"));
    fs::symlink_metadata(&nes_path).is_ok()
        || fs::symlink_metadata(&zip_path).is_ok()
        || fs::symlink_metadata(&link_path).is_ok()
}

fn choose_vault_entry_name(
    library_dir: &Path,
    stem_hint: Option<&str>,
    source: &Path,
    crc_hex: &str,
    ext: &str,
) -> String {
    let raw_name = stem_hint
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| {
            source
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| format!("rom_{crc_hex}.{ext}"))
        });
    let stem = strip_nes_suffix(&raw_name);
    let clean_stem = if stem.is_empty() { crc_hex } else { stem };
    let primary = format!("{clean_stem}.{ext}");
    if !target_slot_occupied(library_dir, &primary) {
        return primary;
    }
    let tagged = format!("{clean_stem} [{crc_hex}].{ext}");
    if !target_slot_occupied(library_dir, &tagged) {
        return tagged;
    }
    for n in 2..1000u32 {
        let fallback = format!("{clean_stem} [{crc_hex}-{n}].{ext}");
        if !target_slot_occupied(library_dir, &fallback) {
            return fallback;
        }
    }
    tagged
}

fn is_entry_broken_link(path: &Path) -> bool {
    resolve_rom_target(path).is_some_and(|(_, broken)| broken)
}

fn replace_managed_rom_link(
    existing_link: &Path,
    new_target: &Path,
    new_zip_entry: Option<&str>,
    library_dir: &Path,
) -> std::io::Result<(PathBuf, VaultLinkKind)> {
    let existing_name = existing_link
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let keep_stem = strip_nes_suffix(&existing_name);
    if fs::symlink_metadata(existing_link).is_ok() {
        let _ = fs::remove_file(existing_link);
    }
    if let Some(entry_name) = new_zip_entry {
        let ptr_path = if keep_stem.is_empty() {
            pointer_path_for_nes_target(existing_link)
        } else {
            library_dir.join(format!("{keep_stem}{NES_LINK_SUFFIX}"))
        };
        write_pointer_link_spec(&ptr_path, new_target, Some(entry_name))?;
        return Ok((ptr_path, VaultLinkKind::PointerFile));
    }
    let target_ext = if is_zip_path(new_target) {
        "zip"
    } else {
        "nes"
    };
    let target_file = if keep_stem.is_empty() {
        existing_link.to_path_buf()
    } else {
        library_dir.join(format!("{keep_stem}.{target_ext}"))
    };
    create_managed_rom_link(new_target, &target_file)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RomSourceCandidate {
    disk_path: PathBuf,
    zip_entry: Option<String>,
    member_stem: Option<String>,
}

fn inspect_zip_candidates_cached(
    canon_zip: &Path,
    cache: &mut BTreeMap<String, CachedRomMetadata>,
    cache_dirty: &mut bool,
    cache_hits: &mut usize,
    cache_misses: &mut usize,
) -> Vec<(String, RomSourceCandidate)> {
    inspect_zip_candidates_cached_impl(
        canon_zip,
        cache,
        cache_dirty,
        false,
        cache_hits,
        cache_misses,
    )
}

fn inspect_zip_candidates_cached_impl(
    canon_zip: &Path,
    cache: &mut BTreeMap<String, CachedRomMetadata>,
    cache_dirty: &mut bool,
    already_canonical: bool,
    cache_hits: &mut usize,
    cache_misses: &mut usize,
) -> Vec<(String, RomSourceCandidate)> {
    let Ok(meta) = fs::metadata(canon_zip) else {
        return Vec::new();
    };
    if !meta.is_file() || meta.len() > MAX_ZIP_ARCHIVE_BYTES || is_unhydrated_cloud_file(&meta) {
        return Vec::new();
    }
    let size_bytes = meta.len();
    let (modified_secs, modified_nanos) = modified_timestamp_parts(&meta);
    let canon_str = if already_canonical {
        normalize_canonical_path(canon_zip.to_path_buf())
            .to_string_lossy()
            .to_string()
    } else {
        canonical_lossy(canon_zip)
    };

    if let Some(cached) = cache.get(&canon_str).cloned() {
        if cached.size_bytes == size_bytes
            && cached.modified_secs == modified_secs
            && cached.modified_nanos == modified_nanos
        {
            *cache_hits += 1;
            if cached.zip_members.is_empty() {
                if cached.valid_ines && (cached.prg_kb > 0 || cached.chr_kb > 0) {
                    if let Some(crc) = cached.crc32_hex {
                        return vec![(
                            crc,
                            RomSourceCandidate {
                                disk_path: canon_zip.to_path_buf(),
                                zip_entry: None,
                                member_stem: None,
                            },
                        )];
                    }
                }
                return Vec::new();
            }
            if cached.zip_members.len() == 1 {
                if cached.valid_ines && (cached.prg_kb > 0 || cached.chr_kb > 0) {
                    if let Some(crc) = cached.crc32_hex {
                        return vec![(
                            crc,
                            RomSourceCandidate {
                                disk_path: canon_zip.to_path_buf(),
                                zip_entry: None,
                                member_stem: None,
                            },
                        )];
                    }
                }
                return Vec::new();
            }

            let mut out = Vec::with_capacity(cached.zip_members.len());
            for entry_name in &cached.zip_members {
                let mkey = format!("{canon_str}::{entry_name}");
                let crc = if let Some(mc) = cache.get(&mkey).filter(|m| {
                    m.size_bytes == size_bytes
                        && m.modified_secs == modified_secs
                        && m.modified_nanos == modified_nanos
                        && m.valid_ines
                        && (m.prg_kb > 0 || m.chr_kb > 0)
                }) {
                    *cache_hits += 1;
                    mc.crc32_hex.clone()
                } else if let Ok(ext) = read_zip_nes_rom(canon_zip, Some(entry_name)) {
                    *cache_misses += 1;
                    if (ext.bytes.len() as u64) >= MIN_INES_BYTES {
                        if let Some(summary) = parse_ines_header(&ext.bytes[0..16]) {
                            let crc_hex = format!("{:08X}", crc32fast::hash(&ext.bytes[16..]));
                            cache.insert(
                                mkey,
                                CachedRomMetadata {
                                    size_bytes,
                                    modified_secs,
                                    modified_nanos,
                                    valid_ines: true,
                                    crc32_hex: Some(crc_hex.clone()),
                                    mapper: Some(summary.mapper),
                                    mirroring: summary.mirroring,
                                    has_battery: summary.has_battery,
                                    prg_kb: summary.prg_kb,
                                    chr_kb: summary.chr_kb,
                                    zip_members: Vec::new(),
                                },
                            );
                            *cache_dirty = true;
                            Some(crc_hex)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    *cache_misses += 1;
                    None
                };
                if let Some(crc_hex) = crc {
                    let stem = Path::new(entry_name)
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .filter(|s| !s.is_empty());
                    out.push((
                        crc_hex,
                        RomSourceCandidate {
                            disk_path: canon_zip.to_path_buf(),
                            zip_entry: Some(entry_name.clone()),
                            member_stem: stem,
                        },
                    ));
                }
            }
            return out;
        }
    }

    *cache_misses += 1;
    let Ok(members) = list_zip_nes_members(canon_zip) else {
        cache.insert(
            canon_str,
            CachedRomMetadata {
                size_bytes,
                modified_secs,
                modified_nanos,
                valid_ines: false,
                crc32_hex: None,
                mapper: None,
                mirroring: String::new(),
                has_battery: false,
                prg_kb: 0,
                chr_kb: 0,
                zip_members: Vec::new(),
            },
        );
        *cache_dirty = true;
        return Vec::new();
    };
    if members.is_empty() {
        cache.insert(
            canon_str,
            CachedRomMetadata {
                size_bytes,
                modified_secs,
                modified_nanos,
                valid_ines: false,
                crc32_hex: None,
                mapper: None,
                mirroring: String::new(),
                has_battery: false,
                prg_kb: 0,
                chr_kb: 0,
                zip_members: Vec::new(),
            },
        );
        *cache_dirty = true;
        return Vec::new();
    }

    if members.len() == 1 {
        if let Ok(ext) = read_zip_nes_rom(canon_zip, None) {
            if (ext.bytes.len() as u64) >= MIN_INES_BYTES {
                if let Some(summary) = parse_ines_header(&ext.bytes[0..16]) {
                    let crc_hex = format!("{:08X}", crc32fast::hash(&ext.bytes[16..]));
                    cache.insert(
                        canon_str,
                        CachedRomMetadata {
                            size_bytes,
                            modified_secs,
                            modified_nanos,
                            valid_ines: true,
                            crc32_hex: Some(crc_hex.clone()),
                            mapper: Some(summary.mapper),
                            mirroring: summary.mirroring,
                            has_battery: summary.has_battery,
                            prg_kb: summary.prg_kb,
                            chr_kb: summary.chr_kb,
                            zip_members: vec![ext.entry_name],
                        },
                    );
                    *cache_dirty = true;
                    return vec![(
                        crc_hex,
                        RomSourceCandidate {
                            disk_path: canon_zip.to_path_buf(),
                            zip_entry: None,
                            member_stem: None,
                        },
                    )];
                }
            }
        }
        cache.insert(
            canon_str,
            CachedRomMetadata {
                size_bytes,
                modified_secs,
                modified_nanos,
                valid_ines: false,
                crc32_hex: None,
                mapper: None,
                mirroring: String::new(),
                has_battery: false,
                prg_kb: 0,
                chr_kb: 0,
                zip_members: Vec::new(),
            },
        );
        *cache_dirty = true;
        return Vec::new();
    }

    let Ok(extracted) = extract_all_valid_zip_nes_roms(canon_zip) else {
        return Vec::new();
    };
    let mut valid_entries = Vec::new();
    for ext in extracted {
        if (ext.bytes.len() as u64) < MIN_INES_BYTES {
            continue;
        }
        let Some(summary) = parse_ines_header(&ext.bytes[0..16]) else {
            continue;
        };
        let crc_hex = format!("{:08X}", crc32fast::hash(&ext.bytes[16..]));
        valid_entries.push((ext, summary, crc_hex));
    }

    if valid_entries.is_empty() {
        cache.insert(
            canon_str,
            CachedRomMetadata {
                size_bytes,
                modified_secs,
                modified_nanos,
                valid_ines: false,
                crc32_hex: None,
                mapper: None,
                mirroring: String::new(),
                has_battery: false,
                prg_kb: 0,
                chr_kb: 0,
                zip_members: Vec::new(),
            },
        );
        *cache_dirty = true;
        return Vec::new();
    }

    if valid_entries.len() == 1 {
        let (ext, summary, crc_hex) = valid_entries.remove(0);
        cache.insert(
            canon_str,
            CachedRomMetadata {
                size_bytes,
                modified_secs,
                modified_nanos,
                valid_ines: true,
                crc32_hex: Some(crc_hex.clone()),
                mapper: Some(summary.mapper),
                mirroring: summary.mirroring,
                has_battery: summary.has_battery,
                prg_kb: summary.prg_kb,
                chr_kb: summary.chr_kb,
                zip_members: vec![ext.entry_name],
            },
        );
        *cache_dirty = true;
        return vec![(
            crc_hex,
            RomSourceCandidate {
                disk_path: canon_zip.to_path_buf(),
                zip_entry: None,
                member_stem: None,
            },
        )];
    }

    let mut member_names = Vec::with_capacity(valid_entries.len());
    let mut out = Vec::with_capacity(valid_entries.len());
    for (ext, summary, crc_hex) in valid_entries {
        let mkey = format!("{canon_str}::{}", ext.entry_name);
        cache.insert(
            mkey,
            CachedRomMetadata {
                size_bytes,
                modified_secs,
                modified_nanos,
                valid_ines: true,
                crc32_hex: Some(crc_hex.clone()),
                mapper: Some(summary.mapper),
                mirroring: summary.mirroring,
                has_battery: summary.has_battery,
                prg_kb: summary.prg_kb,
                chr_kb: summary.chr_kb,
                zip_members: Vec::new(),
            },
        );
        member_names.push(ext.entry_name.clone());
        out.push((
            crc_hex,
            RomSourceCandidate {
                disk_path: canon_zip.to_path_buf(),
                zip_entry: Some(ext.entry_name),
                member_stem: Some(ext.file_stem),
            },
        ));
    }
    cache.insert(
        canon_str,
        CachedRomMetadata {
            size_bytes,
            modified_secs,
            modified_nanos,
            valid_ines: false,
            crc32_hex: None,
            mapper: None,
            mirroring: String::new(),
            has_battery: false,
            prg_kb: 0,
            chr_kb: 0,
            zip_members: member_names,
        },
    );
    *cache_dirty = true;
    out
}

pub fn run_discovery_scan(
    roots: &[PathBuf],
    library_dir: &Path,
    romdb: &RomDatabase,
) -> DiscoverySummary {
    run_discovery_scan_interruptible(roots, library_dir, romdb, None)
}

pub fn run_discovery_scan_interruptible(
    roots: &[PathBuf],
    library_dir: &Path,
    romdb: &RomDatabase,
    pause_while: Option<&AtomicBool>,
) -> DiscoverySummary {
    run_staged_discovery_scan_interruptible(roots, &[], library_dir, romdb, pause_while, |_| {})
}

fn merge_alternate_sources(
    rec: &mut ManagedRomRecord,
    candidate_specs: impl Iterator<Item = String>,
) {
    for spec in candidate_specs {
        if !spec.is_empty()
            && spec != rec.primary_source
            && !rec
                .alternate_sources
                .iter()
                .any(|existing| existing == &spec)
        {
            rec.alternate_sources.push(spec);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn inspect_and_link_stage(
    candidates: Vec<PathBuf>,
    library_dir: &Path,
    index: &mut LibraryIndex,
    cache_dirty: &mut bool,
    vault_crc_map: &mut HashMap<String, String>,
    vault_broken_names: &mut HashSet<String>,
    seen_canon_sources: &mut HashSet<DirVisitKey>,
    stage1_seen_crcs: &mut HashSet<String>,
    is_stage2: bool,
    summary: &mut DiscoverySummary,
    pause_while: Option<&AtomicBool>,
) -> bool {
    let mut by_crc: BTreeMap<String, Vec<RomSourceCandidate>> = BTreeMap::new();
    for (idx, canon) in candidates.into_iter().enumerate() {
        if idx.is_multiple_of(8) {
            wait_if_paused(pause_while);
        }
        if !seen_canon_sources.insert(dir_visit_key(&canon)) {
            continue;
        }
        if is_zip_path(&canon) {
            for (crc, member_cand) in inspect_zip_candidates_cached_impl(
                &canon,
                &mut index.file_cache,
                cache_dirty,
                true,
                &mut summary.cache_hits,
                &mut summary.cache_misses,
            ) {
                by_crc.entry(crc).or_default().push(member_cand);
            }
        } else if let Some((crc, _)) = inspect_rom_cached_with_stats(
            &canon,
            &mut index.file_cache,
            cache_dirty,
            MIN_INES_BYTES,
            true,
            &mut summary.cache_hits,
            &mut summary.cache_misses,
        ) {
            by_crc.entry(crc).or_default().push(RomSourceCandidate {
                disk_path: canon,
                zip_entry: None,
                member_stem: None,
            });
        }
    }

    let mut stage_changed = false;
    for (crc_hex, mut sources) in by_crc {
        sources.sort_by(|a, b| {
            a.zip_entry
                .is_some()
                .cmp(&b.zip_entry.is_some())
                .then_with(|| a.disk_path.cmp(&b.disk_path))
                .then_with(|| a.zip_entry.cmp(&b.zip_entry))
        });
        let primary = &sources[0];
        let primary_spec = format_source_spec(&primary.disk_path, primary.zip_entry.as_deref());
        let alt_strings: Vec<String> = sources
            .iter()
            .skip(1)
            .map(|c| format_source_spec(&c.disk_path, c.zip_entry.as_deref()))
            .collect();

        if let Some(existing_name) = vault_crc_map.get(&crc_hex) {
            if is_stage2 && stage1_seen_crcs.contains(&crc_hex) {
                if let Some(rec) = index.records.get_mut(&crc_hex) {
                    merge_alternate_sources(rec, std::iter::once(primary_spec).chain(alt_strings));
                }
                continue;
            }
            if !is_stage2 {
                stage1_seen_crcs.insert(crc_hex.clone());
            }
            summary.already_present += 1;
            index.records.insert(
                crc_hex.clone(),
                ManagedRomRecord {
                    crc32_hex: crc_hex,
                    link_file_name: existing_name.clone(),
                    primary_source: primary_spec,
                    alternate_sources: alt_strings,
                    dismissed: false,
                },
            );
            continue;
        }

        if sources.iter().any(|s| {
            let spec = format_source_spec(&s.disk_path, s.zip_entry.as_deref());
            index.is_source_dismissed(Path::new(&spec), Some(&crc_hex))
        }) {
            if is_stage2 && stage1_seen_crcs.contains(&crc_hex) {
                continue;
            }
            if !is_stage2 {
                stage1_seen_crcs.insert(crc_hex);
            }
            summary.skipped_dismissed += 1;
            continue;
        }

        if let Some(existing_rec) = index.records.get(&crc_hex).cloned() {
            if !existing_rec.link_file_name.is_empty()
                && vault_broken_names.contains(&existing_rec.link_file_name)
            {
                let old_path = library_dir.join(&existing_rec.link_file_name);
                vault_broken_names.remove(&existing_rec.link_file_name);
                if let Ok((actual_path, _kind)) = replace_managed_rom_link(
                    &old_path,
                    &primary.disk_path,
                    primary.zip_entry.as_deref(),
                    library_dir,
                ) {
                    let actual_name = actual_path
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| existing_rec.link_file_name.clone());
                    vault_crc_map.insert(crc_hex.clone(), actual_name.clone());
                    if !is_stage2 {
                        stage1_seen_crcs.insert(crc_hex.clone());
                    }
                    index.records.insert(
                        crc_hex.clone(),
                        ManagedRomRecord {
                            crc32_hex: crc_hex,
                            link_file_name: actual_name,
                            primary_source: primary_spec,
                            alternate_sources: alt_strings,
                            dismissed: false,
                        },
                    );
                    summary.healed_links += 1;
                    stage_changed = true;
                    continue;
                }
            }
        }

        let created = if let Some(ref zip_entry) = primary.zip_entry {
            let ptr_name = choose_vault_entry_name(
                library_dir,
                primary.member_stem.as_deref(),
                &primary.disk_path,
                &crc_hex,
                "nes.link",
            );
            let ptr_path = library_dir.join(&ptr_name);
            write_pointer_link_spec(&ptr_path, &primary.disk_path, Some(zip_entry))
                .ok()
                .map(|()| (ptr_path, ptr_name))
        } else {
            let ext = if is_zip_path(&primary.disk_path) {
                "zip"
            } else {
                "nes"
            };
            let link_name =
                choose_vault_entry_name(library_dir, None, &primary.disk_path, &crc_hex, ext);
            let link_target = library_dir.join(&link_name);
            create_managed_rom_link(&primary.disk_path, &link_target)
                .ok()
                .map(|(actual_path, _kind)| {
                    let actual_name = actual_path
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or(link_name);
                    (actual_path, actual_name)
                })
        };

        if let Some((_actual_path, actual_name)) = created {
            vault_crc_map.insert(crc_hex.clone(), actual_name.clone());
            if !is_stage2 {
                stage1_seen_crcs.insert(crc_hex.clone());
            }
            index.records.insert(
                crc_hex.clone(),
                ManagedRomRecord {
                    crc32_hex: crc_hex,
                    link_file_name: actual_name,
                    primary_source: primary_spec,
                    alternate_sources: alt_strings,
                    dismissed: false,
                },
            );
            summary.newly_linked += 1;
            stage_changed = true;
        }
    }
    stage_changed
}

/// Runs a two-stage progressive ROM discovery scan.
/// Stage 1 scans and links `fast_roots` first, persists `.library_index.json`, and invokes
/// `on_stage_progress` before Stage 2 begins crawling `deep_roots` with fair per-root caps.
pub fn run_staged_discovery_scan_interruptible<F>(
    fast_roots: &[PathBuf],
    deep_roots: &[PathBuf],
    library_dir: &Path,
    _romdb: &RomDatabase,
    pause_while: Option<&AtomicBool>,
    mut on_stage_progress: F,
) -> DiscoverySummary
where
    F: FnMut(&DiscoverySummary),
{
    let mut summary = DiscoverySummary::default();
    if fs::create_dir_all(library_dir).is_err() {
        return summary;
    }

    let library_canon = canonical_path_normalized(library_dir);
    let mut index = LibraryIndex::load(library_dir);
    let mut cache_dirty = false;

    // Phase 1: Inspect existing vault files/links, clear manual re-adds, and respect user deletions
    let mut vault_crc_map: HashMap<String, String> = HashMap::new();
    let mut vault_broken_names: HashSet<String> = HashSet::new();
    let mut vault_names: HashSet<String> = HashSet::new();

    if let Ok(rd) = fs::read_dir(library_dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || !is_nes_or_link_file(&path) {
                continue;
            }
            vault_names.insert(name.clone());
            if is_entry_broken_link(&path) {
                vault_broken_names.insert(name.clone());
                continue;
            }
            if let Some((resolved_target, zip_entry, false)) = resolve_rom_link_spec(&path) {
                if zip_entry.is_none() {
                    index.clear_dismissal(&resolved_target, None);
                } else {
                    let spec = format_source_spec(&resolved_target, zip_entry.as_deref());
                    index.clear_dismissal(Path::new(&spec), None);
                }
            }
            if let Some((crc, _)) = inspect_rom_cached_with_stats(
                &path,
                &mut index.file_cache,
                &mut cache_dirty,
                16,
                false,
                &mut summary.cache_hits,
                &mut summary.cache_misses,
            ) {
                index.clear_dismissal(&path, Some(&crc));
                vault_crc_map.entry(crc).or_insert(name);
            }
        }
    }

    let record_keys: Vec<String> = index.records.keys().cloned().collect();
    let mut stale_keys = Vec::new();
    for key in record_keys {
        let Some(rec) = index.records.get(&key).cloned() else {
            continue;
        };
        if !rec.dismissed
            && !rec.link_file_name.is_empty()
            && !vault_names.contains(&rec.link_file_name)
        {
            if vault_crc_map.contains_key(&rec.crc32_hex) {
                continue;
            }
            let source_still_exists = Path::new(split_source_spec(&rec.primary_source).0).is_file()
                || rec
                    .alternate_sources
                    .iter()
                    .any(|alt| Path::new(split_source_spec(alt).0).is_file());
            if source_still_exists {
                index.mark_dismissed(Path::new(&rec.primary_source), Some(&key));
            } else {
                stale_keys.push(key);
            }
        }
    }
    for key in stale_keys {
        index.records.remove(&key);
    }

    let mut visited_dirs: HashSet<DirVisitKey> = HashSet::new();
    visited_dirs.insert(dir_visit_key(&library_canon));
    let mut seen_canon_sources: HashSet<DirVisitKey> = HashSet::new();
    let mut stage1_seen_crcs: HashSet<String> = HashSet::new();
    let mut total_dirs_scanned = 0usize;
    let mut nes_count = 0usize;
    let mut zip_count = 0usize;

    // Stage 1: Fast priority roots (linked and committed immediately)
    let stage1_candidates = collect_source_candidates_bfs_with_visited(
        fast_roots,
        &mut visited_dirs,
        pause_while,
        None,
        MAX_DISCOVERY_DIRS,
        &mut total_dirs_scanned,
        &mut nes_count,
        &mut zip_count,
    );
    summary.scanned_files += stage1_candidates.len();
    let stage1_changed = inspect_and_link_stage(
        stage1_candidates,
        library_dir,
        &mut index,
        &mut cache_dirty,
        &mut vault_crc_map,
        &mut vault_broken_names,
        &mut seen_canon_sources,
        &mut stage1_seen_crcs,
        false,
        &mut summary,
        pause_while,
    );
    if stage1_changed && !deep_roots.is_empty() {
        let _ = index.save(library_dir);
        on_stage_progress(&summary);
    }

    // Stage 2: Deep $HOME and external/secondary drive sweep with per-root directory budgets
    if !deep_roots.is_empty() {
        let caps: Vec<usize> = deep_roots
            .iter()
            .enumerate()
            .map(|(idx, _)| {
                if idx == 0 {
                    MAX_DISCOVERY_DIRS
                } else {
                    MAX_DISCOVERY_DIRS_PER_VOLUME
                }
            })
            .collect();
        let stage2_candidates = collect_source_candidates_bfs_with_visited(
            deep_roots,
            &mut visited_dirs,
            pause_while,
            Some(&caps),
            MAX_TOTAL_DISCOVERY_DIRS,
            &mut total_dirs_scanned,
            &mut nes_count,
            &mut zip_count,
        );
        summary.scanned_files += stage2_candidates.len();
        inspect_and_link_stage(
            stage2_candidates,
            library_dir,
            &mut index,
            &mut cache_dirty,
            &mut vault_crc_map,
            &mut vault_broken_names,
            &mut seen_canon_sources,
            &mut stage1_seen_crcs,
            true,
            &mut summary,
            pause_while,
        );
    }

    // Phase 4: Recount remaining broken links, prune oversized cache, & persist index
    if let Ok(rd) = fs::read_dir(library_dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            if is_nes_or_link_file(&path) && is_entry_broken_link(&path) {
                summary.broken_links += 1;
            }
        }
    }

    if index.file_cache.len() > MAX_CACHE_ENTRIES {
        index
            .file_cache
            .retain(|path_str, _| Path::new(split_source_spec(path_str).0).exists());
    }

    let _ = index.save(library_dir);
    summary
}

pub fn should_auto_ingest_roms(config: &EmulatorConfig) -> bool {
    config.auto_discover_roms
        || std::env::var_os("OXIDENES_AUTO_DISCOVER").is_some_and(|v| v == "1" || v == "true")
}

fn link_candidate_with_index(
    cand: &RomSourceCandidate,
    crc_hex: &str,
    index: &mut LibraryIndex,
    cache_dirty: &mut bool,
    library_dir: &Path,
) -> Result<PathBuf, String> {
    let source_spec = format_source_spec(&cand.disk_path, cand.zip_entry.as_deref());
    index.clear_dismissal(&cand.disk_path, Some(crc_hex));
    index.clear_dismissal(Path::new(&source_spec), Some(crc_hex));

    let mut broken_existing: Option<PathBuf> = None;
    let mut live_existing: Option<PathBuf> = None;

    if let Some(rec) = index.records.get(crc_hex) {
        if !rec.link_file_name.is_empty() {
            let candidate = library_dir.join(&rec.link_file_name);
            if fs::symlink_metadata(&candidate).is_ok() {
                if !is_entry_broken_link(&candidate) {
                    live_existing = Some(candidate);
                } else {
                    broken_existing = Some(candidate);
                }
            }
        }
    }

    if live_existing.is_none() {
        if let Ok(rd) = fs::read_dir(library_dir) {
            for entry in rd.flatten() {
                let candidate = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('.')
                    || !is_nes_or_link_file(&candidate)
                    || is_entry_broken_link(&candidate)
                {
                    continue;
                }
                if let Some((cand_crc, _)) =
                    inspect_rom_cached(&candidate, &mut index.file_cache, cache_dirty)
                {
                    if cand_crc == crc_hex {
                        live_existing = Some(candidate);
                        break;
                    }
                }
            }
        }
    }

    if let Some(existing) = live_existing {
        let existing_name = existing
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let rec = index
            .records
            .entry(crc_hex.to_string())
            .or_insert_with(|| ManagedRomRecord {
                crc32_hex: crc_hex.to_string(),
                link_file_name: existing_name.clone(),
                primary_source: source_spec.clone(),
                alternate_sources: Vec::new(),
                dismissed: false,
            });
        rec.link_file_name = existing_name;
        rec.dismissed = false;
        if rec.primary_source != source_spec && !rec.alternate_sources.contains(&source_spec) {
            rec.alternate_sources.push(source_spec);
        }
        return Ok(existing);
    }

    if let Some(broken_path) = broken_existing {
        let (actual_path, _kind) = replace_managed_rom_link(
            &broken_path,
            &cand.disk_path,
            cand.zip_entry.as_deref(),
            library_dir,
        )
        .map_err(|e| format!("failed to heal link '{}': {e}", broken_path.display()))?;
        let actual_name = actual_path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut alt_sources = index
            .records
            .get(crc_hex)
            .map(|r| r.alternate_sources.clone())
            .unwrap_or_default();
        alt_sources.retain(|p| p != &source_spec);
        index.records.insert(
            crc_hex.to_string(),
            ManagedRomRecord {
                crc32_hex: crc_hex.to_string(),
                link_file_name: actual_name,
                primary_source: source_spec,
                alternate_sources: alt_sources,
                dismissed: false,
            },
        );
        return Ok(actual_path);
    }

    let actual_path = if let Some(ref zip_entry) = cand.zip_entry {
        let ptr_name = choose_vault_entry_name(
            library_dir,
            cand.member_stem.as_deref(),
            &cand.disk_path,
            crc_hex,
            "nes.link",
        );
        let ptr_path = library_dir.join(&ptr_name);
        write_pointer_link_spec(&ptr_path, &cand.disk_path, Some(zip_entry))
            .map_err(|e| format!("failed to link ZIP ROM '{}': {e}", cand.disk_path.display()))?;
        ptr_path
    } else {
        let ext = if is_zip_path(&cand.disk_path) {
            "zip"
        } else {
            "nes"
        };
        let entry_name = choose_vault_entry_name(library_dir, None, &cand.disk_path, crc_hex, ext);
        let (path, _kind) =
            create_managed_rom_link(&cand.disk_path, &library_dir.join(&entry_name))
                .map_err(|e| format!("failed to link ROM '{}': {e}", cand.disk_path.display()))?;
        path
    };

    let actual_name = actual_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    index.records.insert(
        crc_hex.to_string(),
        ManagedRomRecord {
            crc32_hex: crc_hex.to_string(),
            link_file_name: actual_name,
            primary_source: source_spec,
            alternate_sources: Vec::new(),
            dismissed: false,
        },
    );
    Ok(actual_path)
}

pub fn link_rom_or_pack_to_library(
    source_path: &Path,
    library_dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    fs::create_dir_all(library_dir).map_err(|e| {
        format!(
            "failed to create library dir {}: {e}",
            library_dir.display()
        )
    })?;
    if is_path_inside_library(source_path, library_dir) {
        return Ok(vec![source_path.to_path_buf()]);
    }

    let (effective_source, explicit_zip_entry) = if is_nes_link_file(source_path) {
        read_pointer_link_spec(source_path)
            .map(|s| (s.target, s.zip_entry))
            .unwrap_or_else(|_| (source_path.to_path_buf(), None))
    } else {
        (source_path.to_path_buf(), None)
    };
    if is_path_inside_library(&effective_source, library_dir) {
        return Ok(vec![effective_source]);
    }

    let canon_source =
        fs::canonicalize(&effective_source).unwrap_or_else(|_| effective_source.clone());

    let mut index = LibraryIndex::load(library_dir);
    let mut cache_dirty = false;
    let mut hits = 0usize;
    let mut misses = 0usize;

    let candidates: Vec<(String, RomSourceCandidate)> = if let Some(entry_name) = explicit_zip_entry
    {
        let (crc_hex, _) = inspect_rom_cached_with_stats(
            source_path,
            &mut index.file_cache,
            &mut cache_dirty,
            MIN_INES_BYTES,
            false,
            &mut hits,
            &mut misses,
        )
        .ok_or_else(|| format!("not a valid iNES ROM file: {}", source_path.display()))?;
        let stem = Path::new(&entry_name)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string());
        vec![(
            crc_hex,
            RomSourceCandidate {
                disk_path: canon_source,
                zip_entry: Some(entry_name),
                member_stem: stem,
            },
        )]
    } else if is_zip_path(&canon_source) {
        let found = inspect_zip_candidates_cached(
            &canon_source,
            &mut index.file_cache,
            &mut cache_dirty,
            &mut hits,
            &mut misses,
        );
        if found.is_empty() {
            return Err(format!(
                "no valid iNES ROM found inside archive: {}",
                source_path.display()
            ));
        }
        found
    } else {
        let (crc_hex, _) = inspect_rom_cached_with_stats(
            &canon_source,
            &mut index.file_cache,
            &mut cache_dirty,
            MIN_INES_BYTES,
            false,
            &mut hits,
            &mut misses,
        )
        .ok_or_else(|| format!("not a valid iNES ROM file: {}", source_path.display()))?;
        vec![(
            crc_hex,
            RomSourceCandidate {
                disk_path: canon_source,
                zip_entry: None,
                member_stem: None,
            },
        )]
    };

    let mut linked = Vec::with_capacity(candidates.len());
    for (crc_hex, cand) in candidates {
        let path =
            link_candidate_with_index(&cand, &crc_hex, &mut index, &mut cache_dirty, library_dir)?;
        linked.push(path);
    }
    let _ = index.save(library_dir);
    Ok(linked)
}

pub fn link_single_rom_to_library(
    source_path: &Path,
    library_dir: &Path,
) -> Result<PathBuf, String> {
    link_rom_or_pack_to_library(source_path, library_dir)?
        .into_iter()
        .next()
        .ok_or_else(|| format!("not a valid iNES ROM file: {}", source_path.display()))
}

pub fn auto_ingest_rom_or_pack_for_open(
    source_path: &Path,
    config: &mut EmulatorConfig,
    library_dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    if is_path_inside_library(source_path, library_dir) {
        return Ok(vec![source_path.to_path_buf()]);
    }
    if is_zip_path(source_path) {
        let valid_members = extract_all_valid_zip_nes_roms(source_path)
            .map_err(|e| format!("failed to open ZIP '{}': {e}", source_path.display()))?;
        if valid_members.is_empty() {
            return Err(format!(
                "no valid NES ROM found inside {}",
                source_path.display()
            ));
        }
        if valid_members.len() >= 2 || should_auto_ingest_roms(config) {
            let linked = link_rom_or_pack_to_library(source_path, library_dir)?;
            if linked.len() == 1 {
                promote_rom_reference(config, source_path, &linked[0]);
            }
            return Ok(linked);
        }
        return Ok(vec![source_path.to_path_buf()]);
    }

    if !should_auto_ingest_roms(config) {
        return Ok(vec![source_path.to_path_buf()]);
    }
    let linked = link_single_rom_to_library(source_path, library_dir)?;
    promote_rom_reference(config, source_path, &linked);
    Ok(vec![linked])
}

pub fn auto_ingest_rom_for_open(
    source_path: &Path,
    config: &mut EmulatorConfig,
    library_dir: &Path,
) -> Option<PathBuf> {
    if !should_auto_ingest_roms(config) || is_path_inside_library(source_path, library_dir) {
        return None;
    }
    let linked = link_single_rom_to_library(source_path, library_dir).ok()?;
    promote_rom_reference(config, source_path, &linked);
    Some(linked)
}

pub fn try_heal_broken_rom_link(
    link_path: &Path,
    config: &EmulatorConfig,
    library_dir: &Path,
    romdb: &RomDatabase,
) -> Option<PathBuf> {
    if !is_path_inside_library(link_path, library_dir) || !is_entry_broken_link(link_path) {
        return None;
    }

    let mut index = LibraryIndex::load(library_dir);
    let mut cache_dirty = false;
    let link_name = link_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let link_stem = strip_nes_suffix(&link_name);

    let matched_crc = index
        .records
        .iter()
        .find(|(_, rec)| {
            rec.link_file_name == link_name
                || (!link_stem.is_empty()
                    && !rec.link_file_name.is_empty()
                    && strip_nes_suffix(&rec.link_file_name) == link_stem)
        })
        .map(|(crc, _)| crc.clone());

    if let Some(crc) = matched_crc {
        if let Some(rec) = index.records.get(&crc).cloned() {
            let mut candidates = Vec::new();
            if !rec.primary_source.is_empty() {
                candidates.push(rec.primary_source.clone());
            }
            for alt in &rec.alternate_sources {
                candidates.push(alt.clone());
            }
            for cand_spec in candidates {
                let (disk_str, zip_entry) = split_source_spec(&cand_spec);
                let disk_path = Path::new(disk_str);
                if !disk_path.is_file() {
                    continue;
                }
                let matched = if let Some(entry_name) = zip_entry {
                    inspect_zip_candidates_cached(
                        disk_path,
                        &mut index.file_cache,
                        &mut cache_dirty,
                        &mut 0usize,
                        &mut 0usize,
                    )
                    .into_iter()
                    .any(|(c, m)| c == crc && m.zip_entry.as_deref() == Some(entry_name))
                } else {
                    inspect_rom_cached(disk_path, &mut index.file_cache, &mut cache_dirty)
                        .is_some_and(|(c, _)| c == crc)
                };
                if matched {
                    if let Ok((actual_path, _)) =
                        replace_managed_rom_link(link_path, disk_path, zip_entry, library_dir)
                    {
                        let actual_name = actual_path
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| link_name.clone());
                        let canon_spec = format_source_spec(
                            &fs::canonicalize(disk_path)
                                .unwrap_or_else(|_| disk_path.to_path_buf()),
                            zip_entry,
                        );
                        if let Some(entry) = index.records.get_mut(&crc) {
                            entry.link_file_name = actual_name;
                            entry.primary_source = canon_spec.clone();
                            entry.alternate_sources.retain(|p| p != &canon_spec);
                            entry.dismissed = false;
                        }
                        let _ = index.save(library_dir);
                        return Some(actual_path);
                    }
                }
            }
        }
    }
    if cache_dirty && library_dir.is_dir() {
        let _ = index.save(library_dir);
    }

    let roots = effective_discovery_roots(config);
    let _ = run_discovery_scan(&roots, library_dir, romdb);
    let nes_sibling = library_dir.join(format!("{link_stem}.nes"));
    let zip_sibling = library_dir.join(format!("{link_stem}.zip"));
    let ptr_sibling = library_dir.join(format!("{link_stem}.nes.link"));
    for candidate in [
        link_path,
        nes_sibling.as_path(),
        zip_sibling.as_path(),
        ptr_sibling.as_path(),
    ] {
        if fs::symlink_metadata(candidate).is_ok() && !is_entry_broken_link(candidate) {
            return Some(candidate.to_path_buf());
        }
    }
    None
}

pub fn unlink_rom_from_library(entry_path: &Path, library_dir: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(entry_path)
        .map_err(|e| format!("ROM link not found '{}': {e}", entry_path.display()))?;
    let is_link = meta.file_type().is_symlink() || is_nes_link_file(entry_path);
    if !is_link {
        return Err(format!(
            "'{}' is not a symlink or .nes.link entry",
            entry_path.display()
        ));
    }

    let resolved_spec = resolve_rom_link_spec(entry_path);
    let crc_hex = read_vault_entry_crc(entry_path);

    let file_name = entry_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();

    let mut index = LibraryIndex::load(library_dir);
    let matched_crc = crc_hex.or_else(|| {
        index
            .records
            .iter()
            .find(|(_, rec)| !file_name.is_empty() && rec.link_file_name == file_name)
            .map(|(k, _)| k.clone())
    });

    if let Some((ref target, ref zip_entry, _)) = resolved_spec {
        if !target.as_os_str().is_empty() {
            let dismiss_str = format_source_spec(target, zip_entry.as_deref());
            index.mark_dismissed(Path::new(&dismiss_str), matched_crc.as_deref());
        } else if let Some(ref crc) = matched_crc {
            index.mark_dismissed(Path::new(""), Some(crc));
        }
    } else if let Some(ref crc) = matched_crc {
        index.mark_dismissed(Path::new(""), Some(crc));
    }

    fs::remove_file(entry_path)
        .map_err(|e| format!("failed to remove link '{}': {e}", entry_path.display()))?;
    let _ = index.save(library_dir);
    Ok(())
}

pub fn delete_vault_copy_from_library(entry_path: &Path, library_dir: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(entry_path)
        .map_err(|e| format!("ROM file not found '{}': {e}", entry_path.display()))?;
    if meta.file_type().is_symlink() || is_nes_link_file(entry_path) {
        return Err("expected a local library copy, not a symlink".to_string());
    }
    let canon_lib = fs::canonicalize(library_dir).unwrap_or_else(|_| library_dir.to_path_buf());
    let canon_entry = fs::canonicalize(entry_path)
        .map_err(|e| format!("failed to resolve '{}': {e}", entry_path.display()))?;
    if !canon_entry.starts_with(&canon_lib) {
        return Err(format!(
            "refusing to delete external file outside ROM vault: {}",
            entry_path.display()
        ));
    }

    let crc_hex = read_vault_entry_crc(entry_path);
    let mut index = LibraryIndex::load(library_dir);
    if let Some(crc) = crc_hex {
        index.mark_dismissed(&canon_entry, Some(&crc));
    }
    fs::remove_file(entry_path)
        .map_err(|e| format!("failed to delete '{}': {e}", entry_path.display()))?;
    let _ = index.save(library_dir);
    Ok(())
}

pub fn consolidate_link_in_library(
    entry_path: &Path,
    library_dir: &Path,
) -> Result<PathBuf, String> {
    fs::create_dir_all(library_dir).map_err(|e| {
        format!(
            "failed to create library dir {}: {e}",
            library_dir.display()
        )
    })?;
    let bytes = read_rom_bytes(entry_path)
        .map_err(|e| format!("failed to read source ROM '{}': {e}", entry_path.display()))?;
    if parse_ines_header(&bytes).is_none() {
        return Err(format!("invalid iNES header in '{}'", entry_path.display()));
    }
    let crc_hex = format!("{:08X}", crc32fast::hash(&bytes[16..]));

    let raw_name = entry_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| format!("rom_{crc_hex}.nes"));
    let stem = strip_nes_suffix(&raw_name);
    let clean_stem = if stem.is_empty() { &crc_hex } else { stem };
    let dest_path = library_dir.join(format!("{clean_stem}.nes"));

    let tmp_path = library_dir.join(format!(".{clean_stem}.{crc_hex}.nes.tmp"));
    fs::write(&tmp_path, &bytes)
        .map_err(|e| format!("failed to stage vault copy '{}': {e}", tmp_path.display()))?;

    let canon_lib = fs::canonicalize(library_dir).unwrap_or_else(|_| library_dir.to_path_buf());
    let entry_in_lib = entry_path
        .parent()
        .and_then(|p| fs::canonicalize(p).ok())
        .is_some_and(|p| p == canon_lib);
    if entry_in_lib && fs::symlink_metadata(entry_path).is_ok() {
        let _ = fs::remove_file(entry_path);
    }

    if let Err(err) = fs::rename(&tmp_path, &dest_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!(
            "failed to finalize vault copy '{}': {err}",
            dest_path.display()
        ));
    }

    let mut index = LibraryIndex::load(library_dir);
    let mut rec = index
        .records
        .get(&crc_hex)
        .cloned()
        .unwrap_or(ManagedRomRecord {
            crc32_hex: crc_hex.clone(),
            link_file_name: String::new(),
            primary_source: dest_path.to_string_lossy().to_string(),
            alternate_sources: Vec::new(),
            dismissed: false,
        });
    rec.link_file_name = format!("{clean_stem}.nes");
    rec.dismissed = false;
    index.records.insert(crc_hex, rec);
    let _ = index.save(library_dir);
    Ok(dest_path)
}

pub fn prune_broken_links(library_dir: &Path) -> usize {
    if !library_dir.exists() {
        return 0;
    }
    let mut index = LibraryIndex::load(library_dir);
    let mut removed_names = HashSet::new();
    let mut removed = 0usize;

    if let Ok(rd) = fs::read_dir(library_dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || !is_nes_or_link_file(&path) {
                continue;
            }
            if is_entry_broken_link(&path) && fs::remove_file(&path).is_ok() {
                removed += 1;
                removed_names.insert(name);
            }
        }
    }

    if removed > 0 {
        index
            .records
            .retain(|_, rec| rec.dismissed || !removed_names.contains(&rec.link_file_name));
        let _ = index.save(library_dir);
    }
    removed
}

pub fn restore_dismissed_roms(library_dir: &Path) -> usize {
    let mut index = LibraryIndex::load(library_dir);
    let mut count = 0usize;
    for rec in index.records.values_mut() {
        if rec.dismissed {
            rec.dismissed = false;
            rec.link_file_name.clear();
            count += 1;
        }
    }
    if count == 0 && !index.dismissed_paths.is_empty() {
        count = index.dismissed_paths.len();
    }
    index.dismissed_paths.clear();
    // Clean out placeholder / restored unlinked records so next scan won't re-dismiss them
    index
        .records
        .retain(|_, rec| !rec.link_file_name.is_empty());
    let _ = index.save(library_dir);
    count
}

pub fn is_path_inside_library(path: &Path, library_dir: &Path) -> bool {
    if is_nes_link_file(path) {
        return path
            .parent()
            .and_then(|p| fs::canonicalize(p).ok())
            .is_some_and(|p| {
                let lib_canon =
                    fs::canonicalize(library_dir).unwrap_or_else(|_| library_dir.to_path_buf());
                p == lib_canon
            });
    }
    let Some(parent) = path.parent() else {
        return false;
    };
    let lib_canon = fs::canonicalize(library_dir).unwrap_or_else(|_| library_dir.to_path_buf());
    let parent_canon = fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
    parent_canon.starts_with(lib_canon)
}

pub fn build_display_name_for_link(path: &Path) -> String {
    let raw = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    if raw.to_ascii_lowercase().ends_with(NES_LINK_SUFFIX) {
        let trimmed = strip_nes_suffix(&raw);
        format!("{trimmed}.nes")
    } else {
        raw
    }
}

pub fn compute_directory_tree_fingerprint(roots: &[PathBuf]) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;

    let mut visited: HashSet<DirVisitKey> = HashSet::new();
    let mut queue: VecDeque<(PathBuf, usize)> = VecDeque::new();
    for root in roots {
        if !root.is_dir() {
            continue;
        }
        let canon_root = canonical_path_normalized(root);
        if visited.insert(dir_visit_key(&canon_root)) {
            queue.push_back((canon_root, 0usize));
        }
    }

    let mut dir_records: Vec<(String, u64, u32)> = Vec::new();
    while let Some((canon_dir, depth)) = queue.pop_front() {
        if depth > MAX_DISCOVERY_DEPTH || dir_records.len() >= MAX_WATCH_DIRS_PER_POLL {
            continue;
        }
        let (secs, nanos) = fs::metadata(&canon_dir)
            .ok()
            .map(|m| modified_timestamp_parts(&m))
            .unwrap_or((0, 0));
        dir_records.push((canon_dir.to_string_lossy().to_string(), secs, nanos));

        if depth < MAX_DISCOVERY_DEPTH {
            if let Ok(rd) = fs::read_dir(&canon_dir) {
                let mut subdirs: Vec<(PathBuf, bool)> = Vec::new();
                for entry in rd.flatten() {
                    let file_name = entry.file_name();
                    let name_lossy = file_name.to_string_lossy();
                    if name_lossy.starts_with('.') {
                        continue;
                    }
                    let Ok(ft) = entry.file_type() else {
                        continue;
                    };
                    let is_dir_reparse = is_dir_entry_symlink_or_reparse(&entry, &ft);
                    let is_dir = if is_dir_reparse {
                        canon_dir.join(&file_name).is_dir()
                    } else {
                        ft.is_dir()
                    };
                    if is_dir && !should_skip_discovery_dir_name(&name_lossy) {
                        subdirs.push((canon_dir.join(&file_name), is_dir_reparse));
                    }
                }
                subdirs.sort_by(|a, b| a.0.cmp(&b.0));
                for (sub, is_dir_reparse) in subdirs {
                    if dir_records.len() + queue.len() >= MAX_WATCH_DIRS_PER_POLL {
                        break;
                    }
                    let sub_canon = if is_dir_reparse {
                        canonical_path_normalized(&sub)
                    } else {
                        sub
                    };
                    if visited.insert(dir_visit_key(&sub_canon)) {
                        queue.push_back((sub_canon, depth + 1));
                    }
                }
            }
        }
    }

    dir_records.sort();
    let mut hash = FNV_OFFSET;
    let feed = |hash: &mut u64, bytes: &[u8]| {
        for &b in bytes {
            *hash ^= b as u64;
            *hash = hash.wrapping_mul(FNV_PRIME);
        }
    };
    for (path_str, secs, nanos) in dir_records {
        feed(&mut hash, path_str.as_bytes());
        feed(&mut hash, b"|");
        feed(&mut hash, &secs.to_le_bytes());
        feed(&mut hash, &nanos.to_le_bytes());
    }
    if hash == 0 {
        1
    } else {
        hash
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscoveryUpdate {
    StageProgress(DiscoverySummary),
    Completed(DiscoverySummary),
}

pub struct DiscoveryWorker {
    rx: Option<Receiver<DiscoveryUpdate>>,
    in_progress: Arc<AtomicBool>,
    gameplay_active: Arc<AtomicBool>,
    last_tree_fingerprint: Arc<AtomicU64>,
    watch_probe_running: Arc<AtomicBool>,
    watch_change_detected: Arc<AtomicBool>,
    poll_counter: u32,
}

impl Default for DiscoveryWorker {
    fn default() -> Self {
        Self::new()
    }
}

impl DiscoveryWorker {
    pub fn new() -> Self {
        Self {
            rx: None,
            in_progress: Arc::new(AtomicBool::new(false)),
            gameplay_active: Arc::new(AtomicBool::new(false)),
            last_tree_fingerprint: Arc::new(AtomicU64::new(0)),
            watch_probe_running: Arc::new(AtomicBool::new(false)),
            watch_change_detected: Arc::new(AtomicBool::new(false)),
            poll_counter: 0,
        }
    }

    pub fn set_gameplay_active(&self, active: bool) {
        self.gameplay_active.store(active, Ordering::Relaxed);
    }

    pub fn is_scanning(&self) -> bool {
        self.in_progress.load(Ordering::Relaxed)
    }

    fn build_watch_targets(config: &EmulatorConfig, library_dir: &Path) -> Vec<PathBuf> {
        let mut targets = if config.auto_discover_roms {
            effective_watch_roots(config)
        } else {
            Vec::new()
        };
        targets.push(library_dir.to_path_buf());
        targets
    }

    pub fn trigger_scan(&mut self, config: &EmulatorConfig) -> bool {
        self.spawn_scan(config, false)
    }

    pub fn trigger_manual_scan(&mut self, config: &EmulatorConfig) -> bool {
        self.spawn_scan(config, true)
    }

    fn spawn_scan(&mut self, config: &EmulatorConfig, manual: bool) -> bool {
        if self.in_progress.load(Ordering::Relaxed) {
            return false;
        }
        let config_owned = config.clone();
        let (tx, rx) = mpsc::channel();
        let flag = Arc::clone(&self.in_progress);
        let pause_flag = if manual {
            None
        } else {
            Some(Arc::clone(&self.gameplay_active))
        };
        let last_fp = Arc::clone(&self.last_tree_fingerprint);
        flag.store(true, Ordering::Relaxed);
        std::thread::spawn(move || {
            crate::macos_app::set_background_worker_qos();
            let library_dir = default_rom_library_dir();
            let (fast_roots, deep_roots) = effective_staged_discovery_roots(&config_owned, manual);
            let watch_targets = Self::build_watch_targets(&config_owned, &library_dir);
            let romdb = RomDatabase::new();
            let progress_tx = tx.clone();
            let summary = run_staged_discovery_scan_interruptible(
                &fast_roots,
                &deep_roots,
                &library_dir,
                &romdb,
                pause_flag.as_deref(),
                |partial| {
                    let _ = progress_tx.send(DiscoveryUpdate::StageProgress(partial.clone()));
                },
            );
            let fp = compute_directory_tree_fingerprint(&watch_targets);
            last_fp.store(fp, Ordering::Release);
            let _ = tx.send(DiscoveryUpdate::Completed(summary));
            flag.store(false, Ordering::Relaxed);
        });
        self.rx = Some(rx);
        true
    }

    pub fn poll_update(&mut self) -> Option<DiscoveryUpdate> {
        let rx = self.rx.as_ref()?;
        match rx.try_recv() {
            Ok(DiscoveryUpdate::StageProgress(summary)) => {
                Some(DiscoveryUpdate::StageProgress(summary))
            }
            Ok(DiscoveryUpdate::Completed(summary)) => {
                self.rx = None;
                Some(DiscoveryUpdate::Completed(summary))
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.rx = None;
                self.in_progress.store(false, Ordering::Relaxed);
                None
            }
        }
    }

    /// Periodically probes watched directories and subdirectories off the 60 Hz UI thread.
    /// Returns `true` when any watched tree or vault directory changed on disk.
    pub fn poll_watched_changes(&mut self, config: &EmulatorConfig) -> bool {
        if self.watch_change_detected.swap(false, Ordering::AcqRel) {
            if config.auto_discover_roms && !self.is_scanning() {
                self.trigger_scan(config);
            }
            return true;
        }

        self.poll_counter = self.poll_counter.wrapping_add(1);
        if (self.poll_counter == 1 || self.poll_counter.is_multiple_of(WATCH_POLL_INTERVAL_FRAMES))
            && !self.is_scanning()
            && !self.watch_probe_running.swap(true, Ordering::AcqRel)
        {
            let config_owned = config.clone();
            let last_fp = Arc::clone(&self.last_tree_fingerprint);
            let change_flag = Arc::clone(&self.watch_change_detected);
            let running_flag = Arc::clone(&self.watch_probe_running);
            std::thread::spawn(move || {
                crate::macos_app::set_background_worker_qos();
                let library_dir = default_rom_library_dir();
                let watch_targets = Self::build_watch_targets(&config_owned, &library_dir);
                let fp = compute_directory_tree_fingerprint(&watch_targets);
                let prev = last_fp.swap(fp, Ordering::AcqRel);
                if prev != 0 && prev != fp {
                    change_flag.store(true, Ordering::Release);
                }
                running_flag.store(false, Ordering::Release);
            });
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_cloud_placeholder_mask_skips_unhydrated_but_allows_hydrated_unpinned() {
        const FILE_ATTRIBUTE_ARCHIVE: u32 = 0x0000_0020;
        const FILE_ATTRIBUTE_OFFLINE: u32 = 0x0000_1000;
        const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x0004_0000;
        const FILE_ATTRIBUTE_UNPINNED: u32 = 0x0010_0000;
        const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;

        assert!(windows_attributes_indicate_unhydrated_cloud_file(
            FILE_ATTRIBUTE_OFFLINE
        ));
        assert!(windows_attributes_indicate_unhydrated_cloud_file(
            FILE_ATTRIBUTE_RECALL_ON_OPEN
        ));
        assert!(windows_attributes_indicate_unhydrated_cloud_file(
            FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS
        ));
        assert!(!windows_attributes_indicate_unhydrated_cloud_file(
            FILE_ATTRIBUTE_ARCHIVE | FILE_ATTRIBUTE_UNPINNED
        ));
    }

    #[test]
    fn normalize_source_spec_strips_verbatim_prefix_for_plain_and_zip_specs() {
        assert_eq!(
            normalize_source_spec(r"\\?\C:\Users\Alice\Games\mario.nes"),
            r"C:\Users\Alice\Games\mario.nes"
        );
        assert_eq!(
            normalize_source_spec(r"\\?\D:\ROMs\pack.zip::inner/game.nes"),
            r"D:\ROMs\pack.zip::inner/game.nes"
        );
    }

    #[test]
    fn per_root_directory_budget_prevents_large_root_from_starving_next_volume() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system time")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "oxidenes_budget_fairness_{}_{nanos}",
            std::process::id()
        ));
        let big_root = root.join("big_home");
        let second_vol = root.join("vol_d");
        fs::create_dir_all(&big_root).unwrap();
        fs::create_dir_all(&second_vol).unwrap();

        for i in 0..8 {
            fs::create_dir_all(big_root.join(format!("dir_{i:02}"))).unwrap();
        }
        let rom_bytes = vec![0x4Eu8; 4096];
        fs::write(big_root.join("dir_07").join("unreachable.nes"), &rom_bytes).unwrap();
        let vol_rom = second_vol.join("found_on_d.nes");
        fs::write(&vol_rom, &rom_bytes).unwrap();

        let mut visited = HashSet::new();
        let mut total_dirs = 0usize;
        let mut nes_count = 0usize;
        let mut zip_count = 0usize;
        let found = collect_source_candidates_bfs_with_visited(
            &[big_root, second_vol],
            &mut visited,
            None,
            Some(&[2, 2]),
            MAX_TOTAL_DISCOVERY_DIRS,
            &mut total_dirs,
            &mut nes_count,
            &mut zip_count,
        );

        assert!(
            found.iter().any(|p| p.file_name() == vol_rom.file_name()),
            "second volume must still be scanned after first root exhausts its cap: {found:?}"
        );
        let _ = fs::remove_dir_all(root);
    }
}
