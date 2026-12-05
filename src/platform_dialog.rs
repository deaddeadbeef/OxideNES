use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

fn open_queue() -> &'static Mutex<VecDeque<PathBuf>> {
    static QUEUE: OnceLock<Mutex<VecDeque<PathBuf>>> = OnceLock::new();
    QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

pub fn enqueue_open_path(path: impl Into<PathBuf>) {
    let path = path.into();
    if path.as_os_str().is_empty() {
        return;
    }
    if let Ok(mut guard) = open_queue().lock() {
        guard.push_back(path);
    }
}

pub fn drain_open_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(mut guard) = open_queue().lock() {
        while let Some(path) = guard.pop_front() {
            out.push(path);
        }
    }
    out
}

pub fn clear_pending_open_paths() {
    if let Ok(mut guard) = open_queue().lock() {
        guard.clear();
    }
}

fn mock_dialog_path(var_name: &str) -> Option<PathBuf> {
    let val = std::env::var_os(var_name)?;
    if val.is_empty() {
        return None;
    }
    Some(PathBuf::from(val))
}

/// Opens an OS-native file picker restricted to `.nes` ROM files when available.
/// Returns `None` if cancelled or no GUI dialog backend is available (caller falls
/// back to the in-cabinet MetaOS file browser).
pub fn pick_rom_file(initial_dir: Option<&Path>) -> Option<PathBuf> {
    if let Some(mock) = mock_dialog_path("OXIDENES_MOCK_DIALOG_PATH") {
        return Some(mock);
    }
    pick_rom_file_platform(initial_dir)
}

/// Opens an OS-native folder picker for choosing a ROM folder when available.
pub fn pick_rom_folder(initial_dir: Option<&Path>) -> Option<PathBuf> {
    if let Some(mock) = mock_dialog_path("OXIDENES_MOCK_FOLDER_DIALOG_PATH")
        .or_else(|| mock_dialog_path("OXIDENES_MOCK_DIALOG_PATH"))
    {
        return Some(mock);
    }
    pick_rom_folder_platform(initial_dir)
}

#[cfg(target_os = "macos")]
fn pick_rom_file_platform(initial_dir: Option<&Path>) -> Option<PathBuf> {
    let mut script = String::from(
        "try\nPOSIX path of (choose file with prompt \"Select NES ROM\" of type {\"nes\"}",
    );
    if let Some(dir) = initial_dir.filter(|d| d.exists()) {
        let escaped = dir
            .to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        script.push_str(&format!(" default location (POSIX file \"{escaped}\")"));
    }
    script.push_str(")\non error number -128\nreturn \"\"\nend try");
    let out = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let path_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path_str.is_empty() {
        None
    } else {
        Some(PathBuf::from(path_str))
    }
}

#[cfg(target_os = "macos")]
fn pick_rom_folder_platform(initial_dir: Option<&Path>) -> Option<PathBuf> {
    let mut script =
        String::from("try\nPOSIX path of (choose folder with prompt \"Select NES ROM Folder\"");
    if let Some(dir) = initial_dir.filter(|d| d.exists()) {
        let escaped = dir
            .to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        script.push_str(&format!(" default location (POSIX file \"{escaped}\")"));
    }
    script.push_str(")\non error number -128\nreturn \"\"\nend try");
    let out = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let path_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path_str.is_empty() {
        None
    } else {
        Some(PathBuf::from(path_str))
    }
}

#[cfg(target_os = "windows")]
fn pick_rom_file_platform(initial_dir: Option<&Path>) -> Option<PathBuf> {
    let init = initial_dir
        .filter(|d| d.exists())
        .map(|d| d.to_string_lossy().replace('\'', "''"))
        .unwrap_or_default();
    let ps_script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Filter = 'NES ROMs (*.nes)|*.nes|All Files (*.*)|*.*'; \
         $d.Title = 'Open NES ROM'; \
         if ('{init}' -ne '') {{ $d.InitialDirectory = '{init}'; }} \
         if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ Write-Output $d.FileName }}"
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", &ps_script])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let path_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path_str.is_empty() {
        None
    } else {
        Some(PathBuf::from(path_str))
    }
}

#[cfg(target_os = "windows")]
fn pick_rom_folder_platform(initial_dir: Option<&Path>) -> Option<PathBuf> {
    let init = initial_dir
        .filter(|d| d.exists())
        .map(|d| d.to_string_lossy().replace('\'', "''"))
        .unwrap_or_default();
    let ps_script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
         $d.Description = 'Select NES ROM Folder'; \
         if ('{init}' -ne '') {{ $d.SelectedPath = '{init}'; }} \
         if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ Write-Output $d.SelectedPath }}"
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", &ps_script])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let path_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path_str.is_empty() {
        None
    } else {
        Some(PathBuf::from(path_str))
    }
}

#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
fn has_linux_gui_session() -> bool {
    std::env::var_os("DISPLAY").is_some_and(|v| !v.is_empty())
        || std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
}

#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
fn pick_rom_file_platform(initial_dir: Option<&Path>) -> Option<PathBuf> {
    if !has_linux_gui_session() {
        return None;
    }
    let mut zenity_args = vec![
        "--file-selection".to_string(),
        "--title=Select NES ROM".to_string(),
        "--file-filter=NES ROMs | *.nes *.NES".to_string(),
    ];
    if let Some(dir) = initial_dir.filter(|d| d.exists()) {
        let mut s = dir.to_string_lossy().to_string();
        if !s.ends_with('/') {
            s.push('/');
        }
        zenity_args.push(format!("--filename={s}"));
    }
    if let Ok(out) = Command::new("zenity").args(&zenity_args).output() {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
        return None;
    }
    let start_arg = initial_dir
        .filter(|d| d.exists())
        .map(|d| d.to_string_lossy().to_string())
        .unwrap_or_else(|| ".".to_string());
    if let Ok(out) = Command::new("kdialog")
        .args(["--getopenfilename", &start_arg, "*.nes|NES ROMs"])
        .output()
    {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
    }
    None
}

#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
fn pick_rom_folder_platform(initial_dir: Option<&Path>) -> Option<PathBuf> {
    if !has_linux_gui_session() {
        return None;
    }
    let mut zenity_args = vec![
        "--file-selection".to_string(),
        "--directory".to_string(),
        "--title=Select NES ROM Folder".to_string(),
    ];
    if let Some(dir) = initial_dir.filter(|d| d.exists()) {
        let mut s = dir.to_string_lossy().to_string();
        if !s.ends_with('/') {
            s.push('/');
        }
        zenity_args.push(format!("--filename={s}"));
    }
    if let Ok(out) = Command::new("zenity").args(&zenity_args).output() {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
        return None;
    }
    let start_arg = initial_dir
        .filter(|d| d.exists())
        .map(|d| d.to_string_lossy().to_string())
        .unwrap_or_else(|| ".".to_string());
    if let Ok(out) = Command::new("kdialog")
        .args(["--getexistingdirectory", &start_arg])
        .output()
    {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_open_queue_preserves_fifo_order() {
        clear_pending_open_paths();
        enqueue_open_path("/tmp/alpha.nes");
        enqueue_open_path("/tmp/beta.nes");
        enqueue_open_path("");
        let drained = drain_open_paths();
        assert_eq!(
            drained,
            vec![
                PathBuf::from("/tmp/alpha.nes"),
                PathBuf::from("/tmp/beta.nes")
            ]
        );
        assert!(drain_open_paths().is_empty());
    }
}
