use crate::rom_library::default_rom_library_dir;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub struct FileBrowserEntry {
    pub name: String,
    pub is_dir: bool,
    pub full_path: PathBuf,
    pub size_kb: u32,
}

pub struct FileBrowser {
    pub current_dir: PathBuf,
    pub entries: Vec<FileBrowserEntry>,
    pub selected: usize,
    pub scroll_offset: usize,
    pub error_message: Option<String>,
    pub error_timer: u32,
}

impl FileBrowser {
    pub fn new(start_dir: Option<&str>) -> Self {
        let dir = if let Some(d) = start_dir {
            let p = PathBuf::from(d);
            if p.is_dir() {
                p
            } else {
                Self::default_dir()
            }
        } else {
            Self::default_dir()
        };
        let entries = scan_directory(&dir);
        FileBrowser {
            current_dir: dir,
            entries,
            selected: 0,
            scroll_offset: 0,
            error_message: None,
            error_timer: 0,
        }
    }

    pub fn default_dir() -> PathBuf {
        let roms_dir = default_rom_library_dir();
        let home = home_dir();
        let downloads = home.join("Downloads");
        if roms_dir.is_dir() && !scan_directory(&roms_dir).is_empty() {
            roms_dir
        } else if downloads.is_dir() {
            downloads
        } else if let Some(od_downloads) = one_drive_roots(true)
            .into_iter()
            .map(|r| r.join("Downloads"))
            .find(|p| p.is_dir())
        {
            od_downloads
        } else if home.is_dir() {
            home
        } else {
            PathBuf::from(".")
        }
    }

    pub fn new_import_source(start_dir: Option<&str>) -> Self {
        let default_library = default_rom_library_dir();
        let configured_start = start_dir
            .map(PathBuf::from)
            .filter(|path| path.is_dir())
            .filter(|path| !paths_match(path, &default_library));
        let dir = configured_start.unwrap_or_else(|| {
            let home = home_dir();
            let downloads = home.join("Downloads");
            if downloads.is_dir() {
                downloads
            } else if let Some(od_downloads) = one_drive_roots(true)
                .into_iter()
                .map(|r| r.join("Downloads"))
                .find(|p| p.is_dir())
            {
                od_downloads
            } else if home.is_dir() {
                home
            } else {
                PathBuf::from(".")
            }
        });

        FileBrowser {
            entries: scan_directory(&dir),
            current_dir: dir,
            selected: 0,
            scroll_offset: 0,
            error_message: None,
            error_timer: 0,
        }
    }

    pub fn navigate_to(&mut self, dir: &Path) {
        match scan_directory_result(dir) {
            Ok(entries) => {
                self.current_dir = dir.to_path_buf();
                self.entries = entries;
                self.selected = 0;
                self.scroll_offset = 0;
                self.error_message = None;
                self.error_timer = 0;
            }
            Err(_) => {
                self.error_message = Some("ACCESS DENIED".to_string());
                self.error_timer = 180;
            }
        }
    }
}

pub fn home_dir() -> PathBuf {
    env::var("USERPROFILE")
        .or_else(|_| env::var("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

#[cfg(target_os = "windows")]
pub fn windows_local_drives() -> Vec<PathBuf> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_FIXED: u32 = 3;
    const SEM_FAILCRITICALERRORS: u32 = 0x0001;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetLogicalDrives() -> u32;
        fn GetDriveTypeW(lpRootPathName: *const u16) -> u32;
        fn SetThreadErrorMode(dwNewMode: u32, lpOldMode: *mut u32) -> i32;
    }

    let mut drives = Vec::new();
    unsafe {
        let mut old_mode = 0u32;
        let changed = SetThreadErrorMode(SEM_FAILCRITICALERRORS, &mut old_mode) != 0;
        let mask = GetLogicalDrives();
        for idx in 0..26u8 {
            if (mask & (1u32 << idx)) == 0 {
                continue;
            }
            let letter = b'A' + idx;
            let root_str = format!("{}:\\", letter as char);
            let wide: Vec<u16> = OsStr::new(&root_str)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let dtype = GetDriveTypeW(wide.as_ptr());
            let include = dtype == DRIVE_FIXED || (dtype == DRIVE_REMOVABLE && letter >= b'C');
            if include {
                let root = PathBuf::from(root_str);
                if root.is_dir() {
                    drives.push(root);
                }
            }
        }
        if changed {
            let _ = SetThreadErrorMode(old_mode, std::ptr::null_mut());
        }
    }
    drives
}

#[cfg(not(target_os = "windows"))]
pub fn windows_local_drives() -> Vec<PathBuf> {
    Vec::new()
}

pub fn one_drive_roots(include_host_env: bool) -> Vec<PathBuf> {
    let mut raw = vec![home_dir().join("OneDrive")];
    if include_host_env {
        for var in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
            if let Some(val) = env::var_os(var).filter(|v| !v.is_empty()) {
                raw.push(PathBuf::from(val));
            }
        }
    }
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for dir in raw {
        if !dir.is_dir() {
            continue;
        }
        let canon = crate::rom_library::normalize_canonical_path(
            fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone()),
        );
        let key = canon.to_string_lossy().to_ascii_lowercase();
        if seen.insert(key) {
            out.push(dir);
        }
    }
    out
}

fn paths_match(left: &Path, right: &Path) -> bool {
    match (left.canonicalize(), right.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => left == right,
    }
}

pub fn scan_directory(dir: &Path) -> Vec<FileBrowserEntry> {
    scan_directory_result(dir).unwrap_or_default()
}

#[cfg(target_os = "windows")]
fn windows_drive_prefix_lower(path: &Path) -> Option<String> {
    let s = path.to_string_lossy();
    let s = crate::rom_library::strip_windows_verbatim_prefix_str(&s);
    let b = s.as_bytes();
    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        Some(format!("{}:", (b[0] as char).to_ascii_lowercase()))
    } else {
        None
    }
}

pub fn scan_directory_result(dir: &Path) -> Result<Vec<FileBrowserEntry>, std::io::Error> {
    let mut dirs = Vec::new();
    let mut files = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let file_type = entry.file_type().ok();
        let is_symlink = file_type.as_ref().is_some_and(|ft| ft.is_symlink());
        let (is_dir, is_file) = match file_type {
            Some(ft) if !is_symlink => (ft.is_dir(), ft.is_file()),
            _ => (path.is_dir(), path.is_file()),
        };

        if is_dir {
            dirs.push(FileBrowserEntry {
                name,
                is_dir: true,
                full_path: path,
                size_kb: 0,
            });
        } else {
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".nes") || lower.ends_with(".zip") || lower.ends_with(".nes.link") {
                let size_kb = if is_file {
                    let meta = if is_symlink {
                        fs::metadata(&path).ok()
                    } else {
                        entry.metadata().ok()
                    };
                    (meta.map(|m| m.len()).unwrap_or(0) / 1024) as u32
                } else {
                    0
                };
                files.push(FileBrowserEntry {
                    name,
                    is_dir: false,
                    full_path: path,
                    size_kb,
                });
            }
        }
    }

    files.sort_by_key(|entry| entry.name.to_lowercase());
    dirs.sort_by_key(|entry| entry.name.to_lowercase());

    #[cfg(target_os = "windows")]
    if dir.parent().is_none() {
        let cur_prefix = windows_drive_prefix_lower(dir);
        let mut sibling_drives = Vec::new();
        for drive in windows_local_drives() {
            if cur_prefix.is_some() && windows_drive_prefix_lower(&drive) == cur_prefix {
                continue;
            }
            sibling_drives.push(FileBrowserEntry {
                name: format!("[DRIVE {}]", drive.display()),
                is_dir: true,
                full_path: drive,
                size_kb: 0,
            });
        }
        sibling_drives.extend(dirs);
        dirs = sibling_drives;
    }

    files.extend(dirs);
    Ok(files)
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
        let dir = env::temp_dir().join(format!("oxidenes_browser_{name}_{nonce}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn scan_directory_lists_nes_files_then_dirs_case_insensitively() {
        let dir = temp_dir("scan");
        fs::write(dir.join("zeta.NES"), vec![0u8; 2048]).unwrap();
        fs::write(dir.join("alpha.nes"), vec![0u8; 1024]).unwrap();
        fs::write(dir.join("pack.zip"), vec![0u8; 4096]).unwrap();
        fs::write(dir.join("notes.txt"), b"not a rom").unwrap();
        fs::create_dir_all(dir.join("beta_dir")).unwrap();
        fs::create_dir_all(dir.join("AlphaDir")).unwrap();

        let entries = scan_directory_result(&dir).unwrap();
        let names: Vec<_> = entries.iter().map(|entry| entry.name.as_str()).collect();

        assert_eq!(
            names,
            vec!["alpha.nes", "pack.zip", "zeta.NES", "AlphaDir", "beta_dir"]
        );
        assert!(!entries[0].is_dir);
        assert_eq!(entries[0].size_kb, 1);
        assert!(entries[3].is_dir);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn navigate_to_resets_selection_and_clears_prior_error() {
        let dir = temp_dir("navigate");
        fs::write(dir.join("game.nes"), [0u8; 16]).unwrap();
        let mut browser = FileBrowser {
            current_dir: PathBuf::from("."),
            entries: Vec::new(),
            selected: 9,
            scroll_offset: 4,
            error_message: Some("ACCESS DENIED".to_string()),
            error_timer: 30,
        };

        browser.navigate_to(&dir);

        assert_eq!(browser.current_dir, dir);
        assert_eq!(browser.entries.len(), 1);
        assert_eq!(browser.selected, 0);
        assert_eq!(browser.scroll_offset, 0);
        assert!(browser.error_message.is_none());
        assert_eq!(browser.error_timer, 0);
        let _ = fs::remove_dir_all(&browser.current_dir);
    }

    #[test]
    fn import_source_browser_honors_non_library_start_directory() {
        let dir = temp_dir("import_source");
        fs::write(dir.join("game.nes"), [0u8; 16]).unwrap();

        let browser = FileBrowser::new_import_source(Some(dir.to_string_lossy().as_ref()));

        assert_eq!(browser.current_dir, dir);
        assert_eq!(browser.entries.len(), 1);
        let _ = fs::remove_dir_all(&browser.current_dir);
    }
}
