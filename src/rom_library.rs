use crate::config::{config_dir, EmulatorConfig};
use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RomImportMode {
    Copy,
    Symlink,
}

impl RomImportMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "copy" => Some(Self::Copy),
            "symlink" | "link" => Some(Self::Symlink),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Copy => "copy",
            Self::Symlink => "symlink",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RomImportSummary {
    pub source_dir: PathBuf,
    pub target_dir: PathBuf,
    pub mode: RomImportMode,
    pub imported: usize,
    pub skipped_existing: usize,
    pub skipped_entries: usize,
}

#[derive(Debug)]
pub enum RomImportError {
    SourceNotDirectory(PathBuf),
    SourceIsTarget(PathBuf),
    Io { path: PathBuf, source: io::Error },
}

impl fmt::Display for RomImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SourceNotDirectory(path) => {
                write!(f, "source is not a directory: {}", path.display())
            }
            Self::SourceIsTarget(path) => {
                write!(f, "source is already the import target: {}", path.display())
            }
            Self::Io { path, source } => write!(f, "{}: {}", path.display(), source),
        }
    }
}

impl Error for RomImportError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

pub fn default_rom_library_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("OXIDENES_LIBRARY_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(dir);
    }
    config_dir().join("roms")
}

pub fn point_config_at_default_library(config: &mut EmulatorConfig) -> PathBuf {
    let dir = default_rom_library_dir();
    config.rom_directory = Some(dir.to_string_lossy().to_string());
    dir
}

pub fn import_rom_folder(
    source_dir: impl AsRef<Path>,
    mode: RomImportMode,
) -> Result<RomImportSummary, RomImportError> {
    import_rom_folder_to(source_dir, default_rom_library_dir(), mode)
}

pub fn import_rom_folder_and_configure_library(
    config: &mut EmulatorConfig,
    source_dir: impl AsRef<Path>,
    mode: RomImportMode,
) -> Result<RomImportSummary, RomImportError> {
    let summary = import_rom_folder(source_dir, mode)?;
    point_config_at_default_library(config);
    Ok(summary)
}

pub const IMPORT_MAX_DEPTH: usize = 6;
pub const IMPORT_MAX_FILES: usize = 4000;

pub fn should_skip_discovery_dir_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    name.starts_with('.')
        || name.eq_ignore_ascii_case("Library")
        || name.eq_ignore_ascii_case("AppData")
        || name.eq_ignore_ascii_case("node_modules")
        || name.eq_ignore_ascii_case("target")
        || name.eq_ignore_ascii_case("$RECYCLE.BIN")
        || name.eq_ignore_ascii_case("System Volume Information")
        || name.eq_ignore_ascii_case("Trash")
        || name.eq_ignore_ascii_case("__pycache__")
        || name.eq_ignore_ascii_case("venv")
        || name.eq_ignore_ascii_case("build")
        || name.eq_ignore_ascii_case("dist")
        || name.eq_ignore_ascii_case("Caches")
        || name.eq_ignore_ascii_case("Music")
        || name.eq_ignore_ascii_case("Movies")
        || name.eq_ignore_ascii_case("Pictures")
        || name.eq_ignore_ascii_case("Photos Library.photoslibrary")
        || name.eq_ignore_ascii_case("Pods")
        || name.eq_ignore_ascii_case("DerivedData")
        || name.eq_ignore_ascii_case("Carthage")
        || name.eq_ignore_ascii_case("bower_components")
        || name.eq_ignore_ascii_case("site-packages")
        || name.eq_ignore_ascii_case("anaconda3")
        || name.eq_ignore_ascii_case("miniconda3")
        || name.eq_ignore_ascii_case("miniforge3")
        || name.eq_ignore_ascii_case("mambaforge")
        || name.eq_ignore_ascii_case("VirtualBox VMs")
        || name.eq_ignore_ascii_case("steamapps")
        || name.eq_ignore_ascii_case("Backups.backupdb")
        || name.eq_ignore_ascii_case("cmake-build-debug")
        || name.eq_ignore_ascii_case("cmake-build-release")
        || lower.ends_with(".app")
        || lower.ends_with(".framework")
        || lower.ends_with(".bundle")
        || lower.ends_with(".xcodeproj")
        || lower.ends_with(".xcworkspace")
        || lower.ends_with(".playground")
        || lower.ends_with(".photoslibrary")
        || lower.ends_with(".musiclibrary")
        || lower.ends_with(".tvlibrary")
        || lower.ends_with(".imovielibrary")
        || lower.ends_with(".sparsebundle")
        || lower.ends_with(".sparseimage")
        || lower.ends_with(".vmwarevm")
        || lower.ends_with(".pvm")
        || lower.ends_with(".timemachine")
}

pub fn shorten_home_path(path: &Path) -> String {
    let home = crate::file_browser::home_dir();
    if let Ok(rel) = path.strip_prefix(&home) {
        if rel.as_os_str().is_empty() {
            "~".to_string()
        } else {
            format!("~/{}", rel.to_string_lossy().replace('\\', "/"))
        }
    } else {
        path.to_string_lossy().to_string()
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_import_roms_recursive(
    dir: &Path,
    depth: usize,
    target_canonical: Option<&Path>,
    visited_dirs: &mut std::collections::HashSet<PathBuf>,
    roms: &mut Vec<PathBuf>,
    skipped_entries: &mut usize,
) -> Result<(), RomImportError> {
    if depth > IMPORT_MAX_DEPTH || roms.len() >= IMPORT_MAX_FILES || !dir.is_dir() {
        return Ok(());
    }
    let canon = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    if target_canonical.is_some_and(|t| t == canon) || !visited_dirs.insert(canon) {
        return Ok(());
    }

    let entries = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(source) => {
            if depth == 0 {
                return Err(RomImportError::Io {
                    path: dir.to_path_buf(),
                    source,
                });
            }
            return Ok(());
        }
    };

    let mut subdirs = Vec::new();
    let mut files = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(source) => {
                if depth == 0 {
                    return Err(RomImportError::Io {
                        path: dir.to_path_buf(),
                        source,
                    });
                }
                *skipped_entries += 1;
                continue;
            }
        };
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if !should_skip_discovery_dir_name(&name) {
                subdirs.push(path);
            }
        } else if !name.starts_with('.') && is_nes_or_zip_rom(&path) {
            files.push(path);
        } else if !name.starts_with('.') {
            *skipped_entries += 1;
        }
    }

    files.sort();
    subdirs.sort();
    for file in files {
        if roms.len() >= IMPORT_MAX_FILES {
            break;
        }
        roms.push(file);
    }

    if depth < IMPORT_MAX_DEPTH {
        for sub in subdirs {
            if roms.len() >= IMPORT_MAX_FILES {
                break;
            }
            collect_import_roms_recursive(
                &sub,
                depth + 1,
                target_canonical,
                visited_dirs,
                roms,
                skipped_entries,
            )?;
        }
    }
    Ok(())
}

pub fn import_rom_folder_to(
    source_dir: impl AsRef<Path>,
    target_dir: impl AsRef<Path>,
    mode: RomImportMode,
) -> Result<RomImportSummary, RomImportError> {
    let source_dir = source_dir.as_ref();
    let target_dir = target_dir.as_ref();

    if !source_dir.is_dir() {
        return Err(RomImportError::SourceNotDirectory(source_dir.to_path_buf()));
    }

    let source_canonical = canonicalize_path(source_dir)?;
    let target_canonical = if target_dir.exists() {
        let tc = canonicalize_path(target_dir)?;
        if source_canonical == tc {
            return Err(RomImportError::SourceIsTarget(source_dir.to_path_buf()));
        }
        Some(tc)
    } else {
        None
    };

    fs::create_dir_all(target_dir).map_err(|source| RomImportError::Io {
        path: target_dir.to_path_buf(),
        source,
    })?;

    let target_canonical = target_canonical.or_else(|| target_dir.canonicalize().ok());
    let mut visited_dirs = std::collections::HashSet::new();
    let mut roms = Vec::new();
    let mut skipped_entries = 0;
    collect_import_roms_recursive(
        &source_canonical,
        0,
        target_canonical.as_deref(),
        &mut visited_dirs,
        &mut roms,
        &mut skipped_entries,
    )?;

    roms.sort_by_key(|path| {
        path.file_name()
            .map(|name| name.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default()
    });

    let mut imported = 0;
    let mut skipped_existing = 0;
    for source_path in roms {
        let Some(file_name) = source_path.file_name() else {
            skipped_entries += 1;
            continue;
        };
        if crate::zip_rom::is_zip_path(&source_path) {
            let Ok(extracted) = crate::zip_rom::extract_all_valid_zip_nes_roms(&source_path) else {
                skipped_entries += 1;
                continue;
            };
            if extracted.is_empty() {
                skipped_entries += 1;
                continue;
            }
            match mode {
                RomImportMode::Copy => {
                    for member in extracted {
                        let target_path = target_dir.join(format!("{}.nes", member.file_stem));
                        let pointer_path = pointer_path_for_nes_target(&target_path);
                        if fs::symlink_metadata(&target_path).is_ok()
                            || fs::symlink_metadata(&pointer_path).is_ok()
                        {
                            skipped_existing += 1;
                            continue;
                        }
                        fs::write(&target_path, &member.bytes).map_err(|source| {
                            RomImportError::Io {
                                path: target_path.clone(),
                                source,
                            }
                        })?;
                        imported += 1;
                    }
                }
                RomImportMode::Symlink => {
                    if extracted.len() == 1 {
                        let target_path = target_dir.join(file_name);
                        let pointer_path = pointer_path_for_nes_target(&target_path);
                        if fs::symlink_metadata(&target_path).is_ok()
                            || fs::symlink_metadata(&pointer_path).is_ok()
                        {
                            skipped_existing += 1;
                            continue;
                        }
                        create_managed_rom_link(&source_path, &target_path).map_err(|source| {
                            RomImportError::Io {
                                path: target_path.clone(),
                                source,
                            }
                        })?;
                        imported += 1;
                    } else {
                        for member in extracted {
                            let target_nes = target_dir.join(format!("{}.nes", member.file_stem));
                            let target_zip = target_dir.join(format!("{}.zip", member.file_stem));
                            let pointer_path = pointer_path_for_nes_target(&target_nes);
                            if fs::symlink_metadata(&target_nes).is_ok()
                                || fs::symlink_metadata(&target_zip).is_ok()
                                || fs::symlink_metadata(&pointer_path).is_ok()
                            {
                                skipped_existing += 1;
                                continue;
                            }
                            write_pointer_link_spec(
                                &pointer_path,
                                &source_path,
                                Some(&member.entry_name),
                            )
                            .map_err(|source| RomImportError::Io {
                                path: pointer_path.clone(),
                                source,
                            })?;
                            imported += 1;
                        }
                    }
                }
            }
            continue;
        }

        let target_path = target_dir.join(file_name);
        let pointer_path = pointer_path_for_nes_target(&target_path);
        if fs::symlink_metadata(&target_path).is_ok() || fs::symlink_metadata(&pointer_path).is_ok()
        {
            skipped_existing += 1;
            continue;
        }

        match mode {
            RomImportMode::Copy => {
                fs::copy(&source_path, &target_path).map_err(|source| RomImportError::Io {
                    path: target_path.clone(),
                    source,
                })?;
            }
            RomImportMode::Symlink => {
                create_managed_rom_link(&source_path, &target_path).map_err(|source| {
                    RomImportError::Io {
                        path: target_path.clone(),
                        source,
                    }
                })?;
            }
        }
        imported += 1;
    }

    Ok(RomImportSummary {
        source_dir: source_canonical,
        target_dir: target_dir.to_path_buf(),
        mode,
        imported,
        skipped_existing,
        skipped_entries,
    })
}

fn canonicalize_path(path: &Path) -> Result<PathBuf, RomImportError> {
    path.canonicalize().map_err(|source| RomImportError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn is_nes_or_zip_rom(path: &Path) -> bool {
    path.is_file()
        && path.extension().is_some_and(|extension| {
            extension.eq_ignore_ascii_case("nes") || extension.eq_ignore_ascii_case("zip")
        })
}

#[cfg(windows)]
fn create_file_symlink(source: &Path, target: &Path) -> io::Result<()> {
    std::os::windows::fs::symlink_file(source, target)
}

#[cfg(unix)]
fn create_file_symlink(source: &Path, target: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(source, target)
}

#[cfg(not(any(unix, windows)))]
fn create_file_symlink(_source: &Path, _target: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "file symlinks are not supported on this platform",
    ))
}

pub const NES_LINK_SUFFIX: &str = ".nes.link";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultLinkKind {
    Symlink,
    HardLink,
    PointerFile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointerLinkSpec {
    pub target: PathBuf,
    pub zip_entry: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct PointerLinkPayload {
    target: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    zip_entry: Option<String>,
}

pub fn is_nes_link_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|name| {
            name.len() > NES_LINK_SUFFIX.len()
                && name.to_ascii_lowercase().ends_with(NES_LINK_SUFFIX)
        })
}

pub fn is_nes_or_link_file(path: &Path) -> bool {
    is_nes_link_file(path)
        || path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("nes") || ext.eq_ignore_ascii_case("zip"))
}

pub fn strip_nes_suffix(name: &str) -> &str {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(NES_LINK_SUFFIX) && name.len() > NES_LINK_SUFFIX.len() {
        &name[..name.len() - NES_LINK_SUFFIX.len()]
    } else if (lower.ends_with(".nes") || lower.ends_with(".zip")) && name.len() > 4 {
        &name[..name.len() - 4]
    } else {
        name
    }
}

pub fn pointer_path_for_nes_target(target_path: &Path) -> PathBuf {
    if is_nes_link_file(target_path) {
        return target_path.to_path_buf();
    }
    let file_name = target_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    if file_name.to_ascii_lowercase().ends_with(".nes") {
        PathBuf::from(format!("{}.link", target_path.display()))
    } else {
        let stem = strip_nes_suffix(&file_name);
        let clean = if stem.is_empty() { &file_name } else { stem };
        match target_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            Some(parent) => parent.join(format!("{clean}{NES_LINK_SUFFIX}")),
            None => PathBuf::from(format!("{clean}{NES_LINK_SUFFIX}")),
        }
    }
}

pub fn write_pointer_link_file(pointer_path: &Path, target: &Path) -> io::Result<()> {
    write_pointer_link_spec(pointer_path, target, None)
}

pub fn write_pointer_link_spec(
    pointer_path: &Path,
    target: &Path,
    zip_entry: Option<&str>,
) -> io::Result<()> {
    if let Some(parent) = pointer_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let payload = PointerLinkPayload {
        target: target.to_string_lossy().to_string(),
        zip_entry: zip_entry
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string),
    };
    let json = serde_json::to_string_pretty(&payload)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(pointer_path, json)
}

pub fn read_pointer_link_target(pointer_path: &Path) -> io::Result<PathBuf> {
    read_pointer_link_spec(pointer_path).map(|spec| spec.target)
}

pub fn read_pointer_link_spec(pointer_path: &Path) -> io::Result<PointerLinkSpec> {
    let raw = fs::read_to_string(pointer_path)?;
    let (target_str, zip_entry) =
        if let Ok(payload) = serde_json::from_str::<PointerLinkPayload>(&raw) {
            (
                payload.target,
                payload
                    .zip_entry
                    .map(|z| z.trim().to_string())
                    .filter(|z| !z.is_empty()),
            )
        } else {
            (
                raw.lines()
                    .map(str::trim)
                    .find(|line| !line.is_empty())
                    .ok_or_else(|| {
                        io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("empty .nes.link target in {}", pointer_path.display()),
                        )
                    })?
                    .to_string(),
                None,
            )
        };
    if target_str.trim().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("empty .nes.link target in {}", pointer_path.display()),
        ));
    }
    let candidate = PathBuf::from(target_str);
    let target = if candidate.is_relative() {
        if let Some(parent) = pointer_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            parent.join(candidate)
        } else {
            candidate
        }
    } else {
        candidate
    };
    Ok(PointerLinkSpec { target, zip_entry })
}

fn force_pointer_links_enabled() -> bool {
    std::env::var_os("OXIDENES_FORCE_POINTER_LINKS")
        .is_some_and(|v| !v.is_empty() && v != "0" && v != "false")
}

pub fn create_managed_rom_link(
    source: &Path,
    target_nes_path: &Path,
) -> io::Result<(PathBuf, VaultLinkKind)> {
    if let Some(parent) = target_nes_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }

    if force_pointer_links_enabled() {
        let pointer_path = pointer_path_for_nes_target(target_nes_path);
        write_pointer_link_file(&pointer_path, source)?;
        return Ok((pointer_path, VaultLinkKind::PointerFile));
    }

    match create_file_symlink(source, target_nes_path) {
        Ok(()) => Ok((target_nes_path.to_path_buf(), VaultLinkKind::Symlink)),
        Err(err)
            if matches!(
                err.kind(),
                io::ErrorKind::PermissionDenied | io::ErrorKind::Unsupported
            ) || err.raw_os_error() == Some(1314) =>
        {
            let pointer_path = pointer_path_for_nes_target(target_nes_path);
            write_pointer_link_file(&pointer_path, source)?;
            Ok((pointer_path, VaultLinkKind::PointerFile))
        }
        Err(err) => Err(err),
    }
}

pub fn resolve_rom_target(path: &Path) -> Option<(PathBuf, bool)> {
    resolve_rom_link_spec(path).map(|(target, _, broken)| (target, broken))
}

pub fn resolve_rom_link_spec(path: &Path) -> Option<(PathBuf, Option<String>, bool)> {
    if is_nes_link_file(path) {
        if let Ok(spec) = read_pointer_link_spec(path) {
            let broken = !spec.target.is_file();
            return Some((spec.target, spec.zip_entry, broken));
        }
        return Some((PathBuf::new(), None, true));
    }
    let meta = fs::symlink_metadata(path).ok()?;
    if meta.file_type().is_symlink() {
        let raw_target = fs::read_link(path).ok()?;
        let resolved = if raw_target.is_relative() {
            path.parent()
                .filter(|p| !p.as_os_str().is_empty())
                .map(|p| p.join(&raw_target))
                .unwrap_or(raw_target)
        } else {
            raw_target
        };
        let broken = !path.is_file();
        return Some((resolved, None, broken));
    }
    None
}

pub fn read_rom_bytes(path: &Path) -> io::Result<Vec<u8>> {
    if is_nes_link_file(path) {
        let spec = read_pointer_link_spec(path)?;
        if spec.zip_entry.is_some() || crate::zip_rom::is_zip_path(&spec.target) {
            return crate::zip_rom::read_zip_nes_rom(&spec.target, spec.zip_entry.as_deref())
                .map(|r| r.bytes);
        }
        let bytes = fs::read(&spec.target)?;
        if crate::zip_rom::has_zip_magic(&bytes) {
            return crate::zip_rom::read_zip_nes_rom(&spec.target, None).map(|r| r.bytes);
        }
        return Ok(bytes);
    }
    if crate::zip_rom::is_zip_path(path) {
        return crate::zip_rom::read_zip_nes_rom(path, None).map(|r| r.bytes);
    }
    let bytes = fs::read(path)?;
    if crate::zip_rom::has_zip_magic(&bytes) {
        return crate::zip_rom::read_zip_nes_rom(path, None).map(|r| r.bytes);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("oxidenes_rom_import_{name}_{nonce}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn mode_parser_accepts_copy_and_symlink_aliases() {
        assert_eq!(RomImportMode::parse("copy"), Some(RomImportMode::Copy));
        assert_eq!(
            RomImportMode::parse("Symlink"),
            Some(RomImportMode::Symlink)
        );
        assert_eq!(RomImportMode::parse("link"), Some(RomImportMode::Symlink));
        assert_eq!(RomImportMode::parse("move"), None);
    }

    #[test]
    fn default_library_uses_config_roms_directory() {
        assert_eq!(default_rom_library_dir(), config_dir().join("roms"));
    }

    #[test]
    fn import_copy_copies_only_nes_files_without_overwriting_existing_targets() {
        let root = temp_dir("copy");
        let source = root.join("source");
        let target = root.join("target");
        fs::create_dir_all(source.join("subdir")).unwrap();
        fs::create_dir_all(source.join(".hidden")).unwrap();
        fs::write(source.join("zeta.NES"), b"zeta").unwrap();
        fs::write(source.join("alpha.nes"), b"alpha").unwrap();
        fs::write(source.join("notes.txt"), b"not a rom").unwrap();
        fs::write(source.join("subdir").join("nested.nes"), b"nested").unwrap();
        fs::write(source.join(".hidden").join("ignored.nes"), b"ignored").unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("alpha.nes"), b"existing").unwrap();

        let summary = import_rom_folder_to(&source, &target, RomImportMode::Copy).unwrap();

        assert_eq!(summary.mode, RomImportMode::Copy);
        assert_eq!(summary.imported, 2);
        assert_eq!(summary.skipped_existing, 1);
        assert_eq!(summary.skipped_entries, 1);
        assert_eq!(fs::read(target.join("alpha.nes")).unwrap(), b"existing");
        assert_eq!(fs::read(target.join("zeta.NES")).unwrap(), b"zeta");
        assert_eq!(fs::read(target.join("nested.nes")).unwrap(), b"nested");
        assert!(!target.join("notes.txt").exists());
        assert!(!target.join("ignored.nes").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn import_symlink_links_nes_files_recursively_with_pointer_skip_check() {
        let root = temp_dir("symlink");
        let source = root.join("source");
        let target = root.join("target");
        fs::create_dir_all(source.join("sub")).unwrap();
        fs::write(source.join("game.nes"), b"linked").unwrap();
        fs::write(source.join("sub").join("nested.nes"), b"nested-link").unwrap();

        let summary = import_rom_folder_to(&source, &target, RomImportMode::Symlink).unwrap();
        assert_eq!(summary.imported, 2);
        let game_entry = if target.join("game.nes").exists() {
            target.join("game.nes")
        } else {
            target.join("game.nes.link")
        };
        let nested_entry = if target.join("nested.nes").exists() {
            target.join("nested.nes")
        } else {
            target.join("nested.nes.link")
        };
        assert_eq!(read_rom_bytes(&game_entry).unwrap(), b"linked");
        assert_eq!(read_rom_bytes(&nested_entry).unwrap(), b"nested-link");

        // Second pass skips existing symlinks and .nes.link pointers
        let rescan = import_rom_folder_to(&source, &target, RomImportMode::Symlink).unwrap();
        assert_eq!(rescan.imported, 0);
        assert_eq!(rescan.skipped_existing, 2);

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn import_rejects_source_equal_to_target() {
        let source = temp_dir("same");
        fs::write(source.join("game.nes"), b"rom").unwrap();

        let error = import_rom_folder_to(&source, &source, RomImportMode::Copy).unwrap_err();

        assert!(matches!(error, RomImportError::SourceIsTarget(_)));
        let _ = fs::remove_dir_all(source);
    }

    #[test]
    fn point_config_at_default_library_sets_rom_directory() {
        let mut config = EmulatorConfig::default();

        let dir = point_config_at_default_library(&mut config);

        assert_eq!(dir, default_rom_library_dir());
        assert_eq!(
            config.rom_directory.as_deref(),
            Some(default_rom_library_dir().to_string_lossy().as_ref())
        );
    }

    #[test]
    fn import_and_configure_preserves_existing_root_on_failure() {
        let missing_source = temp_dir("missing_source").join("does-not-exist");
        let mut config = EmulatorConfig {
            rom_directory: Some("existing-library".to_string()),
            ..EmulatorConfig::default()
        };

        let result = import_rom_folder_and_configure_library(
            &mut config,
            &missing_source,
            RomImportMode::Copy,
        );

        assert!(matches!(result, Err(RomImportError::SourceNotDirectory(_))));
        assert_eq!(config.rom_directory.as_deref(), Some("existing-library"));
        if let Some(root) = missing_source.parent() {
            let _ = fs::remove_dir_all(root);
        }
    }

    #[test]
    fn pointer_link_file_round_trips_and_detects_missing_targets() {
        let root = temp_dir("pointer_roundtrip");
        let source = root.join("source_dir").join("alpha_quest.nes");
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(&source, b"NES\x1Atestpayload").unwrap();

        let pointer = pointer_path_for_nes_target(&root.join("vault").join("alpha_quest.nes"));
        assert!(is_nes_link_file(&pointer));
        assert!(is_nes_or_link_file(&pointer));
        assert_eq!(strip_nes_suffix("alpha_quest.nes.link"), "alpha_quest");
        assert_eq!(strip_nes_suffix("BETA.NES"), "BETA");

        write_pointer_link_file(&pointer, &source).unwrap();
        assert_eq!(resolve_rom_target(&pointer), Some((source.clone(), false)));
        assert_eq!(read_rom_bytes(&pointer).unwrap(), b"NES\x1Atestpayload");

        fs::remove_file(&source).unwrap();
        assert_eq!(resolve_rom_target(&pointer), Some((source, true)));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn skip_discovery_dir_rules_protect_dev_bundles_without_skipping_rom_folders() {
        assert!(should_skip_discovery_dir_name("DerivedData"));
        assert!(should_skip_discovery_dir_name("MyApp.xcodeproj"));
        assert!(should_skip_discovery_dir_name("Backup.sparsebundle"));
        assert!(should_skip_discovery_dir_name("steamapps"));
        assert!(should_skip_discovery_dir_name("Library"));
        assert!(should_skip_discovery_dir_name(".git"));

        assert!(!should_skip_discovery_dir_name(
            "Nintendo Entertainment System"
        ));
        assert!(!should_skip_discovery_dir_name(
            "Family Computer Disk System"
        ));
        assert!(!should_skip_discovery_dir_name("Emulation"));
        assert!(!should_skip_discovery_dir_name("ROMs"));
    }

    #[test]
    fn shorten_home_path_formats_home_relative_and_external_paths() {
        let home = crate::file_browser::home_dir();
        assert_eq!(shorten_home_path(&home), "~");
        assert_eq!(
            shorten_home_path(&home.join("Downloads").join("alpha.nes")),
            "~/Downloads/alpha.nes"
        );
        let outside = PathBuf::from("/opt/external_roms/beta.nes");
        assert_eq!(shorten_home_path(&outside), "/opt/external_roms/beta.nes");
    }
}
