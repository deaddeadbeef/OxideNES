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
    if target_dir.exists() {
        let target_canonical = canonicalize_path(target_dir)?;
        if source_canonical == target_canonical {
            return Err(RomImportError::SourceIsTarget(source_dir.to_path_buf()));
        }
    }

    fs::create_dir_all(target_dir).map_err(|source| RomImportError::Io {
        path: target_dir.to_path_buf(),
        source,
    })?;

    let mut roms = Vec::new();
    let mut skipped_entries = 0;
    for entry in fs::read_dir(&source_canonical).map_err(|source| RomImportError::Io {
        path: source_dir.to_path_buf(),
        source,
    })? {
        let entry = entry.map_err(|source| RomImportError::Io {
            path: source_dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if is_nes_rom(&path) {
            roms.push(path);
        } else {
            skipped_entries += 1;
        }
    }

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
        let target_path = target_dir.join(file_name);
        if fs::symlink_metadata(&target_path).is_ok() {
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
                create_file_symlink(&source_path, &target_path).map_err(|source| {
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

fn is_nes_rom(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("nes"))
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

#[derive(serde::Serialize, serde::Deserialize)]
struct PointerLinkPayload {
    target: String,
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
            .is_some_and(|ext| ext.eq_ignore_ascii_case("nes"))
}

pub fn strip_nes_suffix(name: &str) -> &str {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(NES_LINK_SUFFIX) && name.len() > NES_LINK_SUFFIX.len() {
        &name[..name.len() - NES_LINK_SUFFIX.len()]
    } else if lower.ends_with(".nes") && name.len() > 4 {
        &name[..name.len() - 4]
    } else {
        name
    }
}

pub fn pointer_path_for_nes_target(target_nes_path: &Path) -> PathBuf {
    if is_nes_link_file(target_nes_path) {
        return target_nes_path.to_path_buf();
    }
    PathBuf::from(format!("{}.link", target_nes_path.display()))
}

pub fn write_pointer_link_file(pointer_path: &Path, target: &Path) -> io::Result<()> {
    if let Some(parent) = pointer_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let payload = PointerLinkPayload {
        target: target.to_string_lossy().to_string(),
    };
    let json = serde_json::to_string_pretty(&payload)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(pointer_path, json)
}

pub fn read_pointer_link_target(pointer_path: &Path) -> io::Result<PathBuf> {
    let raw = fs::read_to_string(pointer_path)?;
    let target_str = if let Ok(payload) = serde_json::from_str::<PointerLinkPayload>(&raw) {
        payload.target
    } else {
        raw.lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("empty .nes.link target in {}", pointer_path.display()),
                )
            })?
            .to_string()
    };
    if target_str.trim().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("empty .nes.link target in {}", pointer_path.display()),
        ));
    }
    let candidate = PathBuf::from(target_str);
    if candidate.is_relative() {
        if let Some(parent) = pointer_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            return Ok(parent.join(candidate));
        }
    }
    Ok(candidate)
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
            ) =>
        {
            if fs::hard_link(source, target_nes_path).is_ok() {
                Ok((target_nes_path.to_path_buf(), VaultLinkKind::HardLink))
            } else {
                let pointer_path = pointer_path_for_nes_target(target_nes_path);
                write_pointer_link_file(&pointer_path, source)?;
                Ok((pointer_path, VaultLinkKind::PointerFile))
            }
        }
        Err(err) => Err(err),
    }
}

pub fn resolve_rom_target(path: &Path) -> Option<(PathBuf, bool)> {
    if is_nes_link_file(path) {
        if let Ok(target) = read_pointer_link_target(path) {
            let broken = !target.is_file();
            return Some((target, broken));
        }
        return Some((PathBuf::new(), true));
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
        return Some((resolved, broken));
    }
    None
}

pub fn read_rom_bytes(path: &Path) -> io::Result<Vec<u8>> {
    if is_nes_link_file(path) {
        let target = read_pointer_link_target(path)?;
        fs::read(target)
    } else {
        fs::read(path)
    }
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
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("zeta.NES"), b"zeta").unwrap();
        fs::write(source.join("alpha.nes"), b"alpha").unwrap();
        fs::write(source.join("notes.txt"), b"not a rom").unwrap();
        fs::create_dir_all(source.join("subdir")).unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("alpha.nes"), b"existing").unwrap();

        let summary = import_rom_folder_to(&source, &target, RomImportMode::Copy).unwrap();

        assert_eq!(summary.mode, RomImportMode::Copy);
        assert_eq!(summary.imported, 1);
        assert_eq!(summary.skipped_existing, 1);
        assert_eq!(summary.skipped_entries, 2);
        assert_eq!(fs::read(target.join("alpha.nes")).unwrap(), b"existing");
        assert_eq!(fs::read(target.join("zeta.NES")).unwrap(), b"zeta");
        assert!(!target.join("notes.txt").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn import_symlink_links_nes_files_when_platform_allows_it() {
        let root = temp_dir("symlink");
        let source = root.join("source");
        let target = root.join("target");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("game.nes"), b"linked").unwrap();

        match import_rom_folder_to(&source, &target, RomImportMode::Symlink) {
            Ok(summary) => {
                assert_eq!(summary.imported, 1);
                assert_eq!(fs::read(target.join("game.nes")).unwrap(), b"linked");
            }
            Err(RomImportError::Io { source, .. })
                if matches!(
                    source.kind(),
                    io::ErrorKind::PermissionDenied | io::ErrorKind::Unsupported
                ) =>
            {
                let _ = fs::remove_dir_all(root);
                return;
            }
            Err(error) => panic!("unexpected symlink import error: {error}"),
        }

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
}
