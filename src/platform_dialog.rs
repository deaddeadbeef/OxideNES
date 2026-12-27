use std::collections::VecDeque;
use std::path::{Path, PathBuf};
#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

static HEADLESS_DIALOG_GUARD: AtomicBool = AtomicBool::new(false);

pub fn set_headless_dialog_guard(enabled: bool) {
    HEADLESS_DIALOG_GUARD.store(enabled, Ordering::Relaxed);
}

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
    if HEADLESS_DIALOG_GUARD.load(Ordering::Relaxed) {
        return None;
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
    if HEADLESS_DIALOG_GUARD.load(Ordering::Relaxed) {
        return None;
    }
    pick_rom_folder_platform(initial_dir)
}

#[cfg(target_os = "macos")]
fn pick_rom_file_platform(initial_dir: Option<&Path>) -> Option<PathBuf> {
    crate::macos_app::macos_pick_rom_file(initial_dir)
}

#[cfg(target_os = "macos")]
fn pick_rom_folder_platform(initial_dir: Option<&Path>) -> Option<PathBuf> {
    crate::macos_app::macos_pick_rom_folder(initial_dir)
}

#[cfg(any(target_os = "windows", test))]
fn encode_utf16_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(any(target_os = "windows", test))]
fn normalize_windows_dialog_dir(dir: &Path) -> String {
    let normalized = crate::rom_library::normalize_canonical_path(dir.to_path_buf());
    normalized.to_string_lossy().replace('/', "\\")
}

#[cfg(any(target_os = "windows", test))]
fn decode_utf16_until_nul(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

#[cfg(target_os = "windows")]
mod win32_dialog {
    use super::{decode_utf16_until_nul, encode_utf16_null, normalize_windows_dialog_dir};
    use std::ffi::c_void;
    use std::path::{Path, PathBuf};

    const COINIT_APARTMENTTHREADED: u32 = 0x2;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
    const OFN_EXPLORER: u32 = 0x0008_0000;
    const BIF_RETURNONLYFSDIRS: u32 = 0x0000_0001;
    const BIF_EDITBOX: u32 = 0x0000_0010;
    const BIF_NEWDIALOGSTYLE: u32 = 0x0000_0040;
    const BFFM_INITIALIZED: u32 = 1;
    const BFFM_SETSELECTIONW: u32 = 0x0467;
    const MAX_DIALOG_PATH_CHARS: usize = 4096;

    #[repr(C)]
    pub struct OpenFileNameW {
        pub l_struct_size: u32,
        pub hwnd_owner: *mut c_void,
        pub h_instance: *mut c_void,
        pub lpstr_filter: *const u16,
        pub lpstr_custom_filter: *mut u16,
        pub n_max_cust_filter: u32,
        pub n_filter_index: u32,
        pub lpstr_file: *mut u16,
        pub n_max_file: u32,
        pub lpstr_file_title: *mut u16,
        pub n_max_file_title: u32,
        pub lpstr_initial_dir: *const u16,
        pub lpstr_title: *const u16,
        pub flags: u32,
        pub n_file_offset: u16,
        pub n_file_extension: u16,
        pub lpstr_def_ext: *const u16,
        pub l_cust_data: isize,
        pub lpfn_hook: *const c_void,
        pub lp_template_name: *const u16,
        pub pv_reserved: *mut c_void,
        pub dw_reserved: u32,
        pub flags_ex: u32,
    }

    #[repr(C)]
    pub struct BrowseInfoW {
        pub hwnd_owner: *mut c_void,
        pub pidl_root: *const c_void,
        pub psz_display_name: *mut u16,
        pub lpsz_title: *const u16,
        pub ul_flags: u32,
        pub lpfn: Option<unsafe extern "system" fn(*mut c_void, u32, isize, isize) -> i32>,
        pub l_param: isize,
        pub i_image: i32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn SendMessageW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
    }

    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(pv_reserved: *mut c_void, dw_co_init: u32) -> i32;
        fn CoUninitialize();
        fn CoTaskMemFree(pv: *mut c_void);
    }

    #[link(name = "comdlg32")]
    extern "system" {
        fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
    }

    #[link(name = "shell32")]
    extern "system" {
        fn SHBrowseForFolderW(lpbi: *mut BrowseInfoW) -> *mut c_void;
        fn SHGetPathFromIDListEx(
            pidl: *const c_void,
            psz_path: *mut u16,
            cch_path: u32,
            u_opts: u32,
        ) -> i32;
    }

    unsafe extern "system" fn browse_callback(
        hwnd: *mut c_void,
        u_msg: u32,
        _l_param: isize,
        lp_data: isize,
    ) -> i32 {
        if u_msg == BFFM_INITIALIZED && lp_data != 0 {
            SendMessageW(hwnd, BFFM_SETSELECTIONW, 1, lp_data);
        }
        0
    }

    // Use null hwndOwner on the dedicated STA thread to avoid cross-thread
    // SendMessage deadlocks while the calling UI thread waits in join().
    fn run_on_sta_thread<F>(job: F) -> Option<PathBuf>
    where
        F: FnOnce() -> Option<PathBuf> + Send + 'static,
    {
        std::thread::spawn(move || {
            let hr = unsafe { CoInitializeEx(std::ptr::null_mut(), COINIT_APARTMENTTHREADED) };
            let should_uninit = hr == 0 || hr == 1;
            let result = job();
            if should_uninit {
                unsafe { CoUninitialize() };
            }
            result
        })
        .join()
        .ok()
        .flatten()
    }

    pub fn pick_rom_file(initial_dir: Option<&Path>) -> Option<PathBuf> {
        let init_dir = initial_dir
            .filter(|d| d.exists())
            .map(normalize_windows_dialog_dir);
        run_on_sta_thread(move || {
            let filter = encode_utf16_null(
                "NES ROMs & Zips (*.nes;*.zip)\0*.nes;*.zip\0All Files (*.*)\0*.*\0",
            );
            let title = encode_utf16_null("Open NES ROM (.nes / .zip)");
            let init_wide = init_dir.as_deref().map(encode_utf16_null);
            let mut file_buf = vec![0u16; MAX_DIALOG_PATH_CHARS];

            let mut ofn = OpenFileNameW {
                l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
                hwnd_owner: std::ptr::null_mut(),
                h_instance: std::ptr::null_mut(),
                lpstr_filter: filter.as_ptr(),
                lpstr_custom_filter: std::ptr::null_mut(),
                n_max_cust_filter: 0,
                n_filter_index: 1,
                lpstr_file: file_buf.as_mut_ptr(),
                n_max_file: file_buf.len() as u32,
                lpstr_file_title: std::ptr::null_mut(),
                n_max_file_title: 0,
                lpstr_initial_dir: init_wide.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()),
                lpstr_title: title.as_ptr(),
                flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
                n_file_offset: 0,
                n_file_extension: 0,
                lpstr_def_ext: std::ptr::null(),
                l_cust_data: 0,
                lpfn_hook: std::ptr::null(),
                lp_template_name: std::ptr::null(),
                pv_reserved: std::ptr::null_mut(),
                dw_reserved: 0,
                flags_ex: 0,
            };

            let ok = unsafe { GetOpenFileNameW(&mut ofn) };
            if ok == 0 {
                return None;
            }
            let selected = decode_utf16_until_nul(&file_buf);
            if selected.is_empty() {
                None
            } else {
                Some(PathBuf::from(selected))
            }
        })
    }

    pub fn pick_rom_folder(initial_dir: Option<&Path>) -> Option<PathBuf> {
        let init_dir = initial_dir
            .filter(|d| d.exists())
            .map(normalize_windows_dialog_dir);
        run_on_sta_thread(move || {
            let title = encode_utf16_null("Select NES ROM Folder");
            let mut display_buf = vec![0u16; MAX_DIALOG_PATH_CHARS];
            let init_wide = init_dir.as_deref().map(encode_utf16_null);

            let mut bi = BrowseInfoW {
                hwnd_owner: std::ptr::null_mut(),
                pidl_root: std::ptr::null(),
                psz_display_name: display_buf.as_mut_ptr(),
                lpsz_title: title.as_ptr(),
                ul_flags: BIF_RETURNONLYFSDIRS | BIF_EDITBOX | BIF_NEWDIALOGSTYLE,
                lpfn: init_wide.as_ref().map(|_| {
                    browse_callback
                        as unsafe extern "system" fn(*mut c_void, u32, isize, isize) -> i32
                }),
                l_param: init_wide.as_ref().map_or(0, |v| v.as_ptr() as isize),
                i_image: 0,
            };

            let pidl = unsafe { SHBrowseForFolderW(&mut bi) };
            if pidl.is_null() {
                return None;
            }
            let mut path_buf = vec![0u16; MAX_DIALOG_PATH_CHARS];
            let ok = unsafe {
                SHGetPathFromIDListEx(pidl, path_buf.as_mut_ptr(), path_buf.len() as u32, 0)
            };
            unsafe { CoTaskMemFree(pidl) };
            if ok == 0 {
                return None;
            }
            let selected = decode_utf16_until_nul(&path_buf);
            if selected.is_empty() {
                None
            } else {
                Some(PathBuf::from(selected))
            }
        })
    }
}

#[cfg(target_os = "windows")]
fn pick_rom_file_platform(initial_dir: Option<&Path>) -> Option<PathBuf> {
    win32_dialog::pick_rom_file(initial_dir)
}

#[cfg(target_os = "windows")]
fn pick_rom_folder_platform(initial_dir: Option<&Path>) -> Option<PathBuf> {
    win32_dialog::pick_rom_folder(initial_dir)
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
        "--title=Select NES ROM (.nes / .zip)".to_string(),
        "--file-filter=NES ROMs & Zips | *.nes *.NES *.zip *.ZIP".to_string(),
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
        .args([
            "--getopenfilename",
            &start_arg,
            "*.nes *.zip|NES ROMs & Zips",
        ])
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

    #[test]
    fn windows_dialog_utf16_helpers_round_trip_and_strip_verbatim() {
        let encoded = encode_utf16_null(r"D:\ROMs\NES\test.nes");
        assert_eq!(encoded.last(), Some(&0));
        let mut padded = encoded;
        padded.extend_from_slice(&[b'X' as u16, 0]);
        assert_eq!(decode_utf16_until_nul(&padded), r"D:\ROMs\NES\test.nes");
        assert_eq!(
            normalize_windows_dialog_dir(Path::new(r"\\?\C:/Users/Alice/ROMs")),
            r"C:\Users\Alice\ROMs"
        );
        assert_eq!(
            normalize_windows_dialog_dir(Path::new(r"\\?\UNC\server\share/ROMs")),
            r"\\server\share\ROMs"
        );
    }

    #[cfg(all(target_os = "windows", target_pointer_width = "64"))]
    #[test]
    fn win32_dialog_struct_layouts_match_x64_abi() {
        assert_eq!(std::mem::size_of::<win32_dialog::OpenFileNameW>(), 152);
        assert_eq!(std::mem::size_of::<win32_dialog::BrowseInfoW>(), 64);
    }
}
