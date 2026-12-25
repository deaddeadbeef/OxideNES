use std::collections::VecDeque;
use std::ffi::c_void;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum DesktopMenuAction {
    OpenRomFile = 1,
    OpenRomFolder = 2,
    PlayOxideRunner = 3,
    OpenRomShelf = 4,
    CloseRomToMetaOs = 5,
    TogglePause = 6,
    ResetCartridge = 7,
    SaveScreenshot = 8,
    OpenSettings = 9,
    ToggleFullscreen = 10,
    QuitApp = 11,
    ToggleHelp = 12,
    ScanRomLibrary = 13,
    RevealRomLibrary = 14,
    QuickSaveState = 15,
    QuickLoadLastState = 16,
    PlayOxide3d = 17,
    ToggleTvPower = 18,
    AppDeactivated = 19,
}

impl DesktopMenuAction {
    pub fn from_tag(tag: i32) -> Option<Self> {
        match tag {
            1 => Some(Self::OpenRomFile),
            2 => Some(Self::OpenRomFolder),
            3 => Some(Self::PlayOxideRunner),
            4 => Some(Self::OpenRomShelf),
            5 => Some(Self::CloseRomToMetaOs),
            6 => Some(Self::TogglePause),
            7 => Some(Self::ResetCartridge),
            8 => Some(Self::SaveScreenshot),
            9 => Some(Self::OpenSettings),
            10 => Some(Self::ToggleFullscreen),
            11 => Some(Self::QuitApp),
            12 => Some(Self::ToggleHelp),
            13 => Some(Self::ScanRomLibrary),
            14 => Some(Self::RevealRomLibrary),
            15 => Some(Self::QuickSaveState),
            16 => Some(Self::QuickLoadLastState),
            17 => Some(Self::PlayOxide3d),
            18 => Some(Self::ToggleTvPower),
            19 => Some(Self::AppDeactivated),
            _ => None,
        }
    }
}

static ACTION_QUEUE_LEN: AtomicUsize = AtomicUsize::new(0);

fn action_queue() -> &'static Mutex<VecDeque<DesktopMenuAction>> {
    static QUEUE: OnceLock<Mutex<VecDeque<DesktopMenuAction>>> = OnceLock::new();
    QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

pub fn enqueue_desktop_action(action: DesktopMenuAction) {
    if let Ok(mut guard) = action_queue().lock() {
        guard.push_back(action);
        ACTION_QUEUE_LEN.fetch_add(1, Ordering::Release);
    }
}

pub fn clear_desktop_actions() {
    if let Ok(mut guard) = action_queue().lock() {
        guard.clear();
        ACTION_QUEUE_LEN.store(0, Ordering::Release);
    }
}

pub fn is_valid_external_url(url: &str) -> bool {
    (url.starts_with("https://github.com/") || url.starts_with("https://api.github.com/"))
        && !url.chars().any(char::is_control)
}

#[cfg(target_os = "macos")]
mod imp {
    use super::DesktopMenuAction;
    use std::ffi::{c_char, c_void, CStr, CString};
    use std::path::{Path, PathBuf};

    extern "C" {
        fn oxidenes_macos_init_after_window(version_utf8: *const c_char);
        fn oxidenes_macos_attach_window_drop(ns_window_ptr: *mut c_void);
        fn oxidenes_macos_pop_menu_action() -> i32;
        fn oxidenes_macos_pop_open_path(buf: *mut c_char, cap: usize) -> bool;
        fn oxidenes_macos_has_pending_events() -> bool;
        fn oxidenes_macos_pick_rom_file(
            initial_dir_utf8: *const c_char,
            out_buf: *mut c_char,
            cap: usize,
        ) -> bool;
        fn oxidenes_macos_pick_rom_folder(
            initial_dir_utf8: *const c_char,
            out_buf: *mut c_char,
            cap: usize,
        ) -> bool;
        fn oxidenes_macos_primary_screen_size(out_w: *mut u32, out_h: *mut u32) -> bool;
        fn oxidenes_macos_open_url(url_utf8: *const c_char) -> bool;
        fn oxidenes_macos_reveal_folder(path_utf8: *const c_char) -> bool;
        fn oxidenes_macos_configure_window_presenter(ns_window_ptr: *mut c_void);
        fn oxidenes_macos_present_window_frame(ns_window_ptr: *mut c_void);
        fn oxidenes_macos_set_background_thread_qos();
        fn oxidenes_macos_is_controller_home_down() -> bool;
    }

    pub fn init_platform_app(version: &str) {
        if let Ok(c_ver) = CString::new(version) {
            unsafe { oxidenes_macos_init_after_window(c_ver.as_ptr()) };
        }
    }

    pub fn attach_window_file_drop(window_handle: *mut c_void) {
        if !window_handle.is_null() {
            unsafe { oxidenes_macos_attach_window_drop(window_handle) };
        }
    }

    pub fn configure_window_presenter(window_handle: *mut c_void) {
        if !window_handle.is_null() {
            unsafe { oxidenes_macos_configure_window_presenter(window_handle) };
        }
    }

    #[inline]
    pub fn present_platform_frame(window_handle: *mut c_void) {
        if !window_handle.is_null() {
            unsafe { oxidenes_macos_present_window_frame(window_handle) };
        }
    }

    pub fn set_background_worker_qos() {
        unsafe { oxidenes_macos_set_background_thread_qos() };
    }

    #[inline]
    pub fn is_controller_home_down() -> bool {
        unsafe { oxidenes_macos_is_controller_home_down() }
    }

    pub fn drain_native_events(out: &mut Vec<DesktopMenuAction>) {
        if !unsafe { oxidenes_macos_has_pending_events() } {
            return;
        }
        let mut path_buf = [0u8; 4096];
        loop {
            let ok = unsafe {
                oxidenes_macos_pop_open_path(path_buf.as_mut_ptr() as *mut c_char, path_buf.len())
            };
            if !ok {
                break;
            }
            if let Ok(cstr) = unsafe { CStr::from_ptr(path_buf.as_ptr() as *const c_char) }.to_str()
            {
                if !cstr.is_empty() {
                    crate::platform_dialog::enqueue_open_path(PathBuf::from(cstr));
                }
            }
        }

        loop {
            let tag = unsafe { oxidenes_macos_pop_menu_action() };
            if tag <= 0 {
                break;
            }
            if let Some(act) = DesktopMenuAction::from_tag(tag) {
                out.push(act);
            }
        }
    }

    pub fn primary_screen_size() -> Option<(usize, usize)> {
        let mut w = 0u32;
        let mut h = 0u32;
        let ok = unsafe { oxidenes_macos_primary_screen_size(&mut w, &mut h) };
        if ok && w > 0 && h > 0 {
            Some((w as usize, h as usize))
        } else {
            None
        }
    }

    pub fn open_external_url_platform(url: &str) -> bool {
        if let Ok(c_url) = CString::new(url) {
            unsafe { oxidenes_macos_open_url(c_url.as_ptr()) }
        } else {
            false
        }
    }

    pub fn reveal_folder_platform(path: &Path) -> bool {
        if let Ok(c_path) = CString::new(path.to_string_lossy().as_ref()) {
            unsafe { oxidenes_macos_reveal_folder(c_path.as_ptr()) }
        } else {
            false
        }
    }

    pub fn macos_pick_rom_file(initial_dir: Option<&Path>) -> Option<PathBuf> {
        let dir_cstr = initial_dir.and_then(|d| CString::new(d.to_string_lossy().as_ref()).ok());
        let dir_ptr = dir_cstr.as_ref().map_or(std::ptr::null(), |s| s.as_ptr());
        let mut out_buf = vec![0u8; 4096];
        let ok = unsafe {
            oxidenes_macos_pick_rom_file(
                dir_ptr,
                out_buf.as_mut_ptr() as *mut c_char,
                out_buf.len(),
            )
        };
        if !ok {
            return None;
        }
        let s = unsafe { CStr::from_ptr(out_buf.as_ptr() as *const c_char) }
            .to_str()
            .ok()?;
        if s.is_empty() {
            None
        } else {
            Some(PathBuf::from(s))
        }
    }

    pub fn macos_pick_rom_folder(initial_dir: Option<&Path>) -> Option<PathBuf> {
        let dir_cstr = initial_dir.and_then(|d| CString::new(d.to_string_lossy().as_ref()).ok());
        let dir_ptr = dir_cstr.as_ref().map_or(std::ptr::null(), |s| s.as_ptr());
        let mut out_buf = vec![0u8; 4096];
        let ok = unsafe {
            oxidenes_macos_pick_rom_folder(
                dir_ptr,
                out_buf.as_mut_ptr() as *mut c_char,
                out_buf.len(),
            )
        };
        if !ok {
            return None;
        }
        let s = unsafe { CStr::from_ptr(out_buf.as_ptr() as *const c_char) }
            .to_str()
            .ok()?;
        if s.is_empty() {
            None
        } else {
            Some(PathBuf::from(s))
        }
    }
}

#[cfg(target_os = "windows")]
mod imp {
    use super::DesktopMenuAction;
    use std::collections::HashMap;
    use std::ffi::{c_void, OsString};
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;
    use std::sync::{Mutex, OnceLock};

    const WM_DROPFILES: u32 = 0x0233;
    const GWLP_WNDPROC: i32 = -4;
    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;

    #[link(name = "shell32")]
    extern "system" {
        fn DragAcceptFiles(hWnd: *mut c_void, fAccept: i32);
        fn DragQueryFileW(hDrop: *mut c_void, iFile: u32, lpszFile: *mut u16, cch: u32) -> u32;
        fn DragFinish(hDrop: *mut c_void);
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(nIndex: i32) -> i32;
        fn SetWindowLongPtrW(hWnd: *mut c_void, nIndex: i32, dwNewLong: isize) -> isize;
        fn CallWindowProcW(
            lpPrevWndFunc: isize,
            hWnd: *mut c_void,
            msg: u32,
            wParam: usize,
            lParam: isize,
        ) -> isize;
    }

    fn orig_wndprocs() -> &'static Mutex<HashMap<isize, isize>> {
        static MAP: OnceLock<Mutex<HashMap<isize, isize>>> = OnceLock::new();
        MAP.get_or_init(|| Mutex::new(HashMap::new()))
    }

    unsafe extern "system" fn drop_subclass_wndproc(
        hwnd: *mut c_void,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize {
        if msg == WM_DROPFILES {
            let hdrop = wparam as *mut c_void;
            if !hdrop.is_null() {
                let count = DragQueryFileW(hdrop, u32::MAX, std::ptr::null_mut(), 0);
                for idx in 0..count {
                    let len = DragQueryFileW(hdrop, idx, std::ptr::null_mut(), 0);
                    if len == 0 {
                        continue;
                    }
                    let mut buf = vec![0u16; len as usize + 1];
                    let written = DragQueryFileW(hdrop, idx, buf.as_mut_ptr(), buf.len() as u32);
                    if written > 0 {
                        buf.truncate(written as usize);
                        let path = PathBuf::from(OsString::from_wide(&buf));
                        if path.is_dir() || crate::rom_library::is_nes_or_link_file(&path) {
                            crate::platform_dialog::enqueue_open_path(path);
                        }
                    }
                }
                DragFinish(hdrop);
                return 0;
            }
        }

        let prev = orig_wndprocs()
            .lock()
            .ok()
            .and_then(|map| map.get(&(hwnd as isize)).copied())
            .unwrap_or(0);
        if prev != 0 {
            CallWindowProcW(prev, hwnd, msg, wparam, lparam)
        } else {
            0
        }
    }

    pub fn init_platform_app(_version: &str) {}

    pub fn attach_window_file_drop(window_handle: *mut c_void) {
        if window_handle.is_null() {
            return;
        }
        unsafe {
            DragAcceptFiles(window_handle, 1);
            let new_proc = drop_subclass_wndproc as *const () as isize;
            let key = window_handle as isize;
            if let Ok(mut map) = orig_wndprocs().lock() {
                if !map.contains_key(&key) {
                    let prev = SetWindowLongPtrW(window_handle, GWLP_WNDPROC, new_proc);
                    if prev != 0 && prev != new_proc {
                        map.insert(key, prev);
                    }
                }
            }
        }
    }

    pub fn configure_window_presenter(_window_handle: *mut c_void) {}

    #[inline]
    pub fn present_platform_frame(_window_handle: *mut c_void) {}

    pub fn set_background_worker_qos() {}

    #[inline]
    pub fn is_controller_home_down() -> bool {
        false
    }

    pub fn drain_native_events(_out: &mut Vec<DesktopMenuAction>) {}

    pub fn primary_screen_size() -> Option<(usize, usize)> {
        let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        if w > 0 && h > 0 {
            Some((w as usize, h as usize))
        } else {
            None
        }
    }

    pub fn open_external_url_platform(url: &str) -> bool {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()
            .is_ok()
    }

    pub fn reveal_folder_platform(path: &super::Path) -> bool {
        std::process::Command::new("explorer.exe")
            .arg(path)
            .spawn()
            .is_ok()
    }
}

#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
mod imp {
    use super::DesktopMenuAction;
    use std::ffi::c_void;
    use std::path::Path;

    pub fn init_platform_app(_version: &str) {}

    pub fn attach_window_file_drop(_window_handle: *mut c_void) {}

    pub fn configure_window_presenter(_window_handle: *mut c_void) {}

    #[inline]
    pub fn present_platform_frame(_window_handle: *mut c_void) {}

    pub fn set_background_worker_qos() {}

    #[inline]
    pub fn is_controller_home_down() -> bool {
        false
    }

    pub fn drain_native_events(_out: &mut Vec<DesktopMenuAction>) {}

    pub fn primary_screen_size() -> Option<(usize, usize)> {
        None
    }

    pub fn open_external_url_platform(url: &str) -> bool {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .is_ok()
    }

    pub fn reveal_folder_platform(path: &Path) -> bool {
        let has_gui = std::env::var_os("DISPLAY").is_some_and(|v| !v.is_empty())
            || std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
        if !has_gui {
            return false;
        }
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .is_ok()
    }
}

pub fn init_platform_app(version: &str) {
    imp::init_platform_app(version);
}

pub fn attach_window_file_drop(window_handle: *mut c_void) {
    imp::attach_window_file_drop(window_handle);
}

pub fn configure_window_presenter(window_handle: *mut c_void) {
    imp::configure_window_presenter(window_handle);
}

#[inline]
pub fn present_platform_frame(window_handle: *mut c_void) {
    imp::present_platform_frame(window_handle);
}

pub fn set_background_worker_qos() {
    imp::set_background_worker_qos();
}

#[inline]
pub fn is_controller_home_down() -> bool {
    imp::is_controller_home_down()
}

pub fn poll_platform_events_into(actions: &mut Vec<DesktopMenuAction>) {
    actions.clear();
    if ACTION_QUEUE_LEN.load(Ordering::Acquire) > 0 {
        if let Ok(mut guard) = action_queue().lock() {
            while let Some(action) = guard.pop_front() {
                actions.push(action);
            }
            ACTION_QUEUE_LEN.store(0, Ordering::Release);
        }
    }
    imp::drain_native_events(actions);
}

pub fn poll_platform_events() -> Vec<DesktopMenuAction> {
    let mut actions = Vec::new();
    poll_platform_events_into(&mut actions);
    actions
}

pub fn primary_screen_size() -> Option<(usize, usize)> {
    imp::primary_screen_size()
}

pub fn open_external_url(url: &str) -> bool {
    if !is_valid_external_url(url) {
        eprintln!("Suspicious URL rejected: {url}");
        return false;
    }
    imp::open_external_url_platform(url)
}

pub fn reveal_local_folder(path: &Path) -> bool {
    let _ = std::fs::create_dir_all(path);
    if let Some(log_path) = std::env::var_os("OXIDENES_MOCK_REVEAL_LOG").filter(|v| !v.is_empty()) {
        return std::fs::write(log_path, path.to_string_lossy().as_bytes()).is_ok();
    }
    imp::reveal_folder_platform(path)
}

#[cfg(target_os = "macos")]
pub fn macos_pick_rom_file(initial_dir: Option<&std::path::Path>) -> Option<std::path::PathBuf> {
    imp::macos_pick_rom_file(initial_dir)
}

#[cfg(target_os = "macos")]
pub fn macos_pick_rom_folder(initial_dir: Option<&std::path::Path>) -> Option<std::path::PathBuf> {
    imp::macos_pick_rom_folder(initial_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_menu_action_queue_and_tags_round_trip() {
        clear_desktop_actions();
        assert_eq!(
            DesktopMenuAction::from_tag(1),
            Some(DesktopMenuAction::OpenRomFile)
        );
        assert_eq!(
            DesktopMenuAction::from_tag(10),
            Some(DesktopMenuAction::ToggleFullscreen)
        );
        assert_eq!(
            DesktopMenuAction::from_tag(13),
            Some(DesktopMenuAction::ScanRomLibrary)
        );
        assert_eq!(
            DesktopMenuAction::from_tag(14),
            Some(DesktopMenuAction::RevealRomLibrary)
        );
        assert_eq!(
            DesktopMenuAction::from_tag(15),
            Some(DesktopMenuAction::QuickSaveState)
        );
        assert_eq!(
            DesktopMenuAction::from_tag(16),
            Some(DesktopMenuAction::QuickLoadLastState)
        );
        assert_eq!(
            DesktopMenuAction::from_tag(17),
            Some(DesktopMenuAction::PlayOxide3d)
        );
        assert_eq!(
            DesktopMenuAction::from_tag(18),
            Some(DesktopMenuAction::ToggleTvPower)
        );
        assert_eq!(
            DesktopMenuAction::from_tag(19),
            Some(DesktopMenuAction::AppDeactivated)
        );
        assert_eq!(DesktopMenuAction::from_tag(999), None);
        assert!(!is_controller_home_down());

        enqueue_desktop_action(DesktopMenuAction::PlayOxideRunner);
        enqueue_desktop_action(DesktopMenuAction::PlayOxide3d);
        enqueue_desktop_action(DesktopMenuAction::OpenRomShelf);
        enqueue_desktop_action(DesktopMenuAction::ScanRomLibrary);
        enqueue_desktop_action(DesktopMenuAction::RevealRomLibrary);
        assert_eq!(
            poll_platform_events(),
            vec![
                DesktopMenuAction::PlayOxideRunner,
                DesktopMenuAction::PlayOxide3d,
                DesktopMenuAction::OpenRomShelf,
                DesktopMenuAction::ScanRomLibrary,
                DesktopMenuAction::RevealRomLibrary,
            ]
        );
        assert!(poll_platform_events().is_empty());
    }

    #[test]
    fn external_url_validation_allows_only_github_https_urls() {
        assert!(is_valid_external_url(
            "https://github.com/deaddeadbeef/OxideNES/releases/tag/v0.3.52"
        ));
        assert!(is_valid_external_url(
            "https://api.github.com/repos/deaddeadbeef/OxideNES/releases/latest"
        ));
        assert!(!is_valid_external_url(
            "http://github.com/deaddeadbeef/OxideNES"
        ));
        assert!(!is_valid_external_url("https://example.com/oxidenes"));
        assert!(!is_valid_external_url("https://github.com/a\nb"));
    }
}
