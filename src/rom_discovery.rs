use crate::config::{promote_rom_reference, EmulatorConfig};
use crate::file_browser::home_dir;
use crate::metaos::parse_ines_header;
use crate::rom_library::{
    create_managed_rom_link, default_rom_library_dir, is_nes_link_file, is_nes_or_link_file,
    read_pointer_link_target, read_rom_bytes, resolve_rom_target, should_skip_discovery_dir_name,
    strip_nes_suffix, VaultLinkKind, NES_LINK_SUFFIX,
};
use crate::romdb::RomDatabase;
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
const MAX_DISCOVERY_DEPTH: usize = 6;
const MAX_DISCOVERY_FILES: usize = 4000;
const MAX_CACHE_ENTRIES: usize = 4096;
const MAX_WATCH_DIRS_PER_POLL: usize = 256;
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
                return idx;
            }
        }
        Self::default()
    }

    pub fn save(&self, library_dir: &Path) -> std::io::Result<()> {
        fs::create_dir_all(library_dir)?;
        let path = Self::index_path(library_dir);
        let tmp = library_dir.join(".library_index.json.tmp");
        let data = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(&tmp, data)?;
        fs::rename(tmp, path)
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
    fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .to_string()
}

pub fn effective_discovery_roots(config: &EmulatorConfig) -> Vec<PathBuf> {
    let library_dir = default_rom_library_dir();
    let library_canon = fs::canonicalize(&library_dir).unwrap_or_else(|_| library_dir.clone());
    let mut candidates = Vec::new();

    for dir in &config.watch_directories {
        let trimmed = dir.trim();
        if !trimmed.is_empty() {
            candidates.push(PathBuf::from(trimmed));
        }
    }
    if let Some(ref rom_dir) = config.rom_directory {
        let trimmed = rom_dir.trim();
        if !trimmed.is_empty() {
            candidates.push(PathBuf::from(trimmed));
        }
    }

    if let Some(env_roots) = std::env::var_os("OXIDENES_DISCOVERY_ROOTS").filter(|v| !v.is_empty())
    {
        for p in std::env::split_paths(&env_roots) {
            if !p.as_os_str().is_empty() {
                candidates.push(p);
            }
        }
    } else if config.auto_discover_roms {
        let home = home_dir();
        candidates.push(home.join("Downloads"));
        candidates.push(home.join("Desktop"));
        candidates.push(home.join("Documents"));
        candidates.push(home.join("ROMs"));
        candidates.push(home.join("roms"));
        candidates.push(home.join("NES"));
        candidates.push(home.join("nes"));
        candidates.push(home.join("Documents").join("ROMs"));
        candidates.push(home.join("Documents").join("NES"));
        candidates.push(home.join("Games"));
        candidates.push(home.join("Games").join("NES"));
        candidates.push(home.join("Emulation").join("roms").join("nes"));
        candidates.push(home.join("RetroArch").join("downloads"));
    }

    let mut out = Vec::new();
    let mut seen = HashSet::new();
    seen.insert(library_canon);
    for dir in candidates {
        if !dir.is_dir() {
            continue;
        }
        let canon = fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone());
        if seen.insert(canon) {
            out.push(dir);
        }
    }
    out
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
    // FILE_ATTRIBUTE_OFFLINE (0x1000) | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS (0x0040_000)
    (meta.file_attributes() & (0x0040_0000 | 0x0000_1000)) != 0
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

pub fn inspect_rom_cached(
    path: &Path,
    cache: &mut BTreeMap<String, CachedRomMetadata>,
    cache_dirty: &mut bool,
) -> Option<(String, CachedInesHeader)> {
    let mut hits = 0usize;
    let mut misses = 0usize;
    inspect_rom_cached_with_stats(path, cache, cache_dirty, 16, &mut hits, &mut misses)
}

fn inspect_rom_cached_with_stats(
    path: &Path,
    cache: &mut BTreeMap<String, CachedRomMetadata>,
    cache_dirty: &mut bool,
    min_bytes: u64,
    cache_hits: &mut usize,
    cache_misses: &mut usize,
) -> Option<(String, CachedInesHeader)> {
    let actual = if is_nes_link_file(path) {
        read_pointer_link_target(path).ok()?
    } else {
        path.to_path_buf()
    };
    let meta = fs::metadata(&actual).ok()?;
    if !meta.is_file() || meta.len() > MAX_INES_BYTES || is_unhydrated_cloud_file(&meta) {
        return None;
    }

    let size_bytes = meta.len();
    let (modified_secs, modified_nanos) = modified_timestamp_parts(&meta);
    let key = canonical_lossy(&actual);

    if let Some(cached) = cache.get(&key) {
        if cached.size_bytes == size_bytes
            && cached.modified_secs == modified_secs
            && cached.modified_nanos == modified_nanos
        {
            *cache_hits += 1;
            if !cached.valid_ines || size_bytes < min_bytes {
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
    let Some(summary) = parse_ines_header(&hdr) else {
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
            },
        );
        *cache_dirty = true;
        return None;
    };

    let mut bytes = Vec::with_capacity(size_bytes as usize);
    bytes.extend_from_slice(&hdr);
    file.read_to_end(&mut bytes).ok()?;
    if bytes.len() < 16 {
        return None;
    }
    let crc_hex = format!("{:08X}", crc32fast::hash(&bytes[16..]));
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
        },
    );
    *cache_dirty = true;

    if size_bytes < min_bytes {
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

fn collect_source_nes_recursive(
    dir: &Path,
    depth: usize,
    library_canon: &Path,
    visited_dirs: &mut HashSet<PathBuf>,
    found: &mut Vec<PathBuf>,
) {
    if depth > MAX_DISCOVERY_DEPTH || found.len() >= MAX_DISCOVERY_FILES || !dir.is_dir() {
        return;
    }
    let canon = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    if canon == library_canon || !visited_dirs.insert(canon) {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut subdirs = Vec::new();
    let mut files = Vec::new();
    for entry in rd.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if should_skip_discovery_dir_name(&name) {
            continue;
        }
        if path.is_dir() {
            subdirs.push(path);
        } else if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("nes"))
        {
            files.push(path);
        }
    }
    files.sort();
    subdirs.sort();
    for file in files {
        if found.len() >= MAX_DISCOVERY_FILES {
            break;
        }
        found.push(file);
    }
    if depth < MAX_DISCOVERY_DEPTH {
        for sub in subdirs {
            if found.len() >= MAX_DISCOVERY_FILES {
                break;
            }
            collect_source_nes_recursive(&sub, depth + 1, library_canon, visited_dirs, found);
        }
    }
}

fn target_slot_occupied(library_dir: &Path, nes_name: &str) -> bool {
    let nes_path = library_dir.join(nes_name);
    let link_path = library_dir.join(format!("{nes_name}.link"));
    fs::symlink_metadata(&nes_path).is_ok() || fs::symlink_metadata(&link_path).is_ok()
}

fn choose_vault_nes_name(library_dir: &Path, source: &Path, crc_hex: &str) -> String {
    let raw_name = source
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| format!("rom_{crc_hex}.nes"));
    let stem = strip_nes_suffix(&raw_name);
    let clean_stem = if stem.is_empty() { crc_hex } else { stem };
    let primary = format!("{clean_stem}.nes");
    if !target_slot_occupied(library_dir, &primary) {
        return primary;
    }
    let tagged = format!("{clean_stem} [{crc_hex}].nes");
    if !target_slot_occupied(library_dir, &tagged) {
        return tagged;
    }
    for n in 2..1000u32 {
        let fallback = format!("{clean_stem} [{crc_hex}-{n}].nes");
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
    library_dir: &Path,
) -> std::io::Result<(PathBuf, VaultLinkKind)> {
    let existing_name = existing_link
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let keep_stem = strip_nes_suffix(&existing_name);
    let target_nes = if keep_stem.is_empty() {
        existing_link.to_path_buf()
    } else {
        library_dir.join(format!("{keep_stem}.nes"))
    };
    if fs::symlink_metadata(existing_link).is_ok() {
        let _ = fs::remove_file(existing_link);
    }
    create_managed_rom_link(new_target, &target_nes)
}

pub fn run_discovery_scan(
    roots: &[PathBuf],
    library_dir: &Path,
    _romdb: &RomDatabase,
) -> DiscoverySummary {
    let mut summary = DiscoverySummary::default();
    if fs::create_dir_all(library_dir).is_err() {
        return summary;
    }

    let library_canon = fs::canonicalize(library_dir).unwrap_or_else(|_| library_dir.to_path_buf());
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
            let resolved_target = if let Some((target, false)) = resolve_rom_target(&path) {
                index.clear_dismissal(&target, None);
                target
            } else {
                path.clone()
            };
            if let Some((crc, _)) = inspect_rom_cached_with_stats(
                &resolved_target,
                &mut index.file_cache,
                &mut cache_dirty,
                16,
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
            let source_still_exists = Path::new(&rec.primary_source).is_file()
                || rec
                    .alternate_sources
                    .iter()
                    .any(|alt| Path::new(alt).is_file());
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

    // Phase 2: Crawl configured roots for valid iNES ROM files
    let mut visited_dirs = HashSet::new();
    let mut candidates = Vec::new();
    for root in roots {
        collect_source_nes_recursive(root, 0, &library_canon, &mut visited_dirs, &mut candidates);
    }
    summary.scanned_files = candidates.len();

    let mut by_crc: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    let mut seen_canon_sources = HashSet::new();
    for cand in candidates {
        let canon = fs::canonicalize(&cand).unwrap_or_else(|_| cand.clone());
        if !seen_canon_sources.insert(canon.clone()) {
            continue;
        }
        if let Some((crc, _)) = inspect_rom_cached_with_stats(
            &canon,
            &mut index.file_cache,
            &mut cache_dirty,
            MIN_INES_BYTES,
            &mut summary.cache_hits,
            &mut summary.cache_misses,
        ) {
            by_crc.entry(crc).or_default().push(canon);
        }
    }

    // Phase 3: Link newly discovered ROMs, deduplicate by CRC, heal moved links
    for (crc_hex, mut sources) in by_crc {
        sources.sort();
        let primary = &sources[0];
        let alt_strings: Vec<String> = sources
            .iter()
            .skip(1)
            .map(|p| p.to_string_lossy().to_string())
            .collect();

        if let Some(existing_name) = vault_crc_map.get(&crc_hex) {
            summary.already_present += 1;
            index.records.insert(
                crc_hex.clone(),
                ManagedRomRecord {
                    crc32_hex: crc_hex,
                    link_file_name: existing_name.clone(),
                    primary_source: primary.to_string_lossy().to_string(),
                    alternate_sources: alt_strings,
                    dismissed: false,
                },
            );
            continue;
        }

        if sources
            .iter()
            .any(|s| index.is_source_dismissed(s, Some(&crc_hex)))
        {
            summary.skipped_dismissed += 1;
            continue;
        }

        if let Some(existing_rec) = index.records.get(&crc_hex).cloned() {
            if !existing_rec.link_file_name.is_empty()
                && vault_broken_names.contains(&existing_rec.link_file_name)
            {
                let old_path = library_dir.join(&existing_rec.link_file_name);
                vault_broken_names.remove(&existing_rec.link_file_name);
                if let Ok((actual_path, _kind)) =
                    replace_managed_rom_link(&old_path, primary, library_dir)
                {
                    let actual_name = actual_path
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| existing_rec.link_file_name.clone());
                    vault_crc_map.insert(crc_hex.clone(), actual_name.clone());
                    index.records.insert(
                        crc_hex.clone(),
                        ManagedRomRecord {
                            crc32_hex: crc_hex,
                            link_file_name: actual_name,
                            primary_source: primary.to_string_lossy().to_string(),
                            alternate_sources: alt_strings,
                            dismissed: false,
                        },
                    );
                    summary.healed_links += 1;
                    continue;
                }
            }
        }

        let nes_name = choose_vault_nes_name(library_dir, primary, &crc_hex);
        let nes_target = library_dir.join(&nes_name);
        if let Ok((actual_path, _kind)) = create_managed_rom_link(primary, &nes_target) {
            let actual_name = actual_path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or(nes_name);
            vault_crc_map.insert(crc_hex.clone(), actual_name.clone());
            index.records.insert(
                crc_hex.clone(),
                ManagedRomRecord {
                    crc32_hex: crc_hex,
                    link_file_name: actual_name,
                    primary_source: primary.to_string_lossy().to_string(),
                    alternate_sources: alt_strings,
                    dismissed: false,
                },
            );
            summary.newly_linked += 1;
        }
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
            .retain(|path_str, _| Path::new(path_str).exists());
    }

    let _ = index.save(library_dir);
    summary
}

pub fn should_auto_ingest_roms(config: &EmulatorConfig) -> bool {
    config.auto_discover_roms
        || std::env::var_os("OXIDENES_AUTO_DISCOVER").is_some_and(|v| v == "1" || v == "true")
}

pub fn link_single_rom_to_library(
    source_path: &Path,
    library_dir: &Path,
) -> Result<PathBuf, String> {
    fs::create_dir_all(library_dir).map_err(|e| {
        format!(
            "failed to create library dir {}: {e}",
            library_dir.display()
        )
    })?;
    if is_path_inside_library(source_path, library_dir) {
        return Ok(source_path.to_path_buf());
    }

    let effective_source = if is_nes_link_file(source_path) {
        read_pointer_link_target(source_path).unwrap_or_else(|_| source_path.to_path_buf())
    } else {
        source_path.to_path_buf()
    };
    if is_path_inside_library(&effective_source, library_dir) {
        return Ok(effective_source);
    }

    let canon_source =
        fs::canonicalize(&effective_source).unwrap_or_else(|_| effective_source.clone());
    let source_str = canon_source.to_string_lossy().to_string();

    let mut index = LibraryIndex::load(library_dir);
    let mut cache_dirty = false;
    let mut hits = 0usize;
    let mut misses = 0usize;
    let (crc_hex, _) = inspect_rom_cached_with_stats(
        &canon_source,
        &mut index.file_cache,
        &mut cache_dirty,
        MIN_INES_BYTES,
        &mut hits,
        &mut misses,
    )
    .ok_or_else(|| format!("not a valid iNES ROM file: {}", source_path.display()))?;

    index.clear_dismissal(&canon_source, Some(&crc_hex));

    // Check existing record or any live vault file matching this CRC
    let mut broken_existing: Option<PathBuf> = None;
    let mut live_existing: Option<PathBuf> = None;

    if let Some(rec) = index.records.get(&crc_hex) {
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
                let target = if let Some((t, false)) = resolve_rom_target(&candidate) {
                    t
                } else {
                    candidate.clone()
                };
                if let Some((cand_crc, _)) =
                    inspect_rom_cached(&target, &mut index.file_cache, &mut cache_dirty)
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
            .entry(crc_hex.clone())
            .or_insert_with(|| ManagedRomRecord {
                crc32_hex: crc_hex.clone(),
                link_file_name: existing_name.clone(),
                primary_source: source_str.clone(),
                alternate_sources: Vec::new(),
                dismissed: false,
            });
        rec.link_file_name = existing_name;
        rec.dismissed = false;
        if rec.primary_source != source_str && !rec.alternate_sources.contains(&source_str) {
            rec.alternate_sources.push(source_str);
        }
        let _ = index.save(library_dir);
        return Ok(existing);
    }

    if let Some(broken_path) = broken_existing {
        let (actual_path, _kind) =
            replace_managed_rom_link(&broken_path, &canon_source, library_dir)
                .map_err(|e| format!("failed to heal link '{}': {e}", broken_path.display()))?;
        let actual_name = actual_path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut alt_sources = index
            .records
            .get(&crc_hex)
            .map(|r| r.alternate_sources.clone())
            .unwrap_or_default();
        alt_sources.retain(|p| p != &source_str);
        index.records.insert(
            crc_hex.clone(),
            ManagedRomRecord {
                crc32_hex: crc_hex,
                link_file_name: actual_name,
                primary_source: source_str,
                alternate_sources: alt_sources,
                dismissed: false,
            },
        );
        let _ = index.save(library_dir);
        return Ok(actual_path);
    }

    let nes_name = choose_vault_nes_name(library_dir, &canon_source, &crc_hex);
    let (actual_path, _kind) = create_managed_rom_link(&canon_source, &library_dir.join(&nes_name))
        .map_err(|e| format!("failed to link ROM '{}': {e}", source_path.display()))?;
    let actual_name = actual_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or(nes_name);

    index.records.insert(
        crc_hex.clone(),
        ManagedRomRecord {
            crc32_hex: crc_hex,
            link_file_name: actual_name,
            primary_source: source_str,
            alternate_sources: Vec::new(),
            dismissed: false,
        },
    );
    let _ = index.save(library_dir);
    Ok(actual_path)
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
                candidates.push(PathBuf::from(&rec.primary_source));
            }
            for alt in &rec.alternate_sources {
                candidates.push(PathBuf::from(alt));
            }
            for cand in candidates {
                if !cand.is_file() {
                    continue;
                }
                if let Some((cand_crc, _)) =
                    inspect_rom_cached(&cand, &mut index.file_cache, &mut cache_dirty)
                {
                    if cand_crc == crc {
                        if let Ok((actual_path, _)) =
                            replace_managed_rom_link(link_path, &cand, library_dir)
                        {
                            let actual_name = actual_path
                                .file_name()
                                .map(|s| s.to_string_lossy().to_string())
                                .unwrap_or_else(|| link_name.clone());
                            let cand_canon = canonical_lossy(&cand);
                            if let Some(entry) = index.records.get_mut(&crc) {
                                entry.link_file_name = actual_name;
                                entry.primary_source = cand_canon.clone();
                                entry.alternate_sources.retain(|p| p != &cand_canon);
                                entry.dismissed = false;
                            }
                            let _ = index.save(library_dir);
                            return Some(actual_path);
                        }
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
    let ptr_sibling = library_dir.join(format!("{link_stem}.nes.link"));
    for candidate in [link_path, nes_sibling.as_path(), ptr_sibling.as_path()] {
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

    let resolved_target = resolve_rom_target(entry_path).map(|(target, _)| target);
    let crc_hex = if meta.file_type().is_symlink() || is_nes_link_file(entry_path) {
        read_vault_entry_crc(entry_path)
    } else {
        None
    };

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

    if let Some(ref target) = resolved_target {
        if !target.as_os_str().is_empty() {
            index.mark_dismissed(target, matched_crc.as_deref());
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

    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    for root in roots {
        if root.is_dir() {
            queue.push_back((root.clone(), 0usize));
        }
    }

    let mut dir_records: Vec<(String, u64, u32)> = Vec::new();
    while let Some((dir, depth)) = queue.pop_front() {
        if depth > MAX_DISCOVERY_DEPTH || dir_records.len() >= MAX_WATCH_DIRS_PER_POLL {
            continue;
        }
        let canon = fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone());
        if !visited.insert(canon.clone()) {
            continue;
        }
        let (secs, nanos) = fs::metadata(&canon)
            .ok()
            .map(|m| modified_timestamp_parts(&m))
            .unwrap_or((0, 0));
        dir_records.push((canon.to_string_lossy().to_string(), secs, nanos));

        if depth < MAX_DISCOVERY_DEPTH {
            if let Ok(rd) = fs::read_dir(&canon) {
                let mut subdirs = Vec::new();
                for entry in rd.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        let name = entry.file_name().to_string_lossy().to_string();
                        if !should_skip_discovery_dir_name(&name) {
                            subdirs.push(path);
                        }
                    }
                }
                subdirs.sort();
                for sub in subdirs {
                    if dir_records.len() + queue.len() >= MAX_WATCH_DIRS_PER_POLL {
                        break;
                    }
                    queue.push_back((sub, depth + 1));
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

pub struct DiscoveryWorker {
    rx: Option<Receiver<DiscoverySummary>>,
    in_progress: Arc<AtomicBool>,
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
            last_tree_fingerprint: Arc::new(AtomicU64::new(0)),
            watch_probe_running: Arc::new(AtomicBool::new(false)),
            watch_change_detected: Arc::new(AtomicBool::new(false)),
            poll_counter: 0,
        }
    }

    pub fn is_scanning(&self) -> bool {
        self.in_progress.load(Ordering::Relaxed)
    }

    fn build_watch_targets(config: &EmulatorConfig, library_dir: &Path) -> Vec<PathBuf> {
        let mut targets = if config.auto_discover_roms {
            effective_discovery_roots(config)
        } else {
            Vec::new()
        };
        targets.push(library_dir.to_path_buf());
        targets
    }

    pub fn trigger_scan(&mut self, config: &EmulatorConfig) -> bool {
        if self.in_progress.load(Ordering::Relaxed) {
            return false;
        }
        let roots = effective_discovery_roots(config);
        let library_dir = default_rom_library_dir();
        let watch_targets = Self::build_watch_targets(config, &library_dir);
        let (tx, rx) = mpsc::channel();
        let flag = Arc::clone(&self.in_progress);
        let last_fp = Arc::clone(&self.last_tree_fingerprint);
        flag.store(true, Ordering::Relaxed);
        std::thread::spawn(move || {
            let romdb = RomDatabase::new();
            let summary = run_discovery_scan(&roots, &library_dir, &romdb);
            let fp = compute_directory_tree_fingerprint(&watch_targets);
            last_fp.store(fp, Ordering::Release);
            let _ = tx.send(summary);
            flag.store(false, Ordering::Relaxed);
        });
        self.rx = Some(rx);
        true
    }

    pub fn poll_completed(&mut self) -> Option<DiscoverySummary> {
        let rx = self.rx.as_ref()?;
        match rx.try_recv() {
            Ok(summary) => {
                self.rx = None;
                Some(summary)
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
            let library_dir = default_rom_library_dir();
            let watch_targets = Self::build_watch_targets(config, &library_dir);
            let last_fp = Arc::clone(&self.last_tree_fingerprint);
            let change_flag = Arc::clone(&self.watch_change_detected);
            let running_flag = Arc::clone(&self.watch_probe_running);
            std::thread::spawn(move || {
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
