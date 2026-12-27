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
    ScreenParametersChanged = 20,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowDisplayLimits {
    pub max_client_w: usize,
    pub max_client_h: usize,
    pub backing_scale: f32,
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
            20 => Some(Self::ScreenParametersChanged),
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
    use super::{DesktopMenuAction, WindowDisplayLimits};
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
        fn oxidenes_macos_max_window_client_size(
            ns_window_ptr: *mut c_void,
            out_w: *mut u32,
            out_h: *mut u32,
            out_backing_scale: *mut f32,
        ) -> bool;
        fn oxidenes_macos_open_url(url_utf8: *const c_char) -> bool;
        fn oxidenes_macos_reveal_folder(path_utf8: *const c_char) -> bool;
        fn oxidenes_macos_configure_window_presenter(ns_window_ptr: *mut c_void);
        fn oxidenes_macos_clamp_window_to_visible_frame(ns_window_ptr: *mut c_void);
        fn oxidenes_macos_present_window_frame(ns_window_ptr: *mut c_void);
        fn oxidenes_macos_set_background_thread_qos();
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

    pub fn clamp_window_to_work_area(window_handle: *mut c_void) {
        if !window_handle.is_null() {
            unsafe { oxidenes_macos_clamp_window_to_visible_frame(window_handle) };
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

    pub fn window_display_limits(window_handle: *mut c_void) -> Option<WindowDisplayLimits> {
        let mut w = 0u32;
        let mut h = 0u32;
        let mut scale = 1.0f32;
        let ok = unsafe {
            oxidenes_macos_max_window_client_size(window_handle, &mut w, &mut h, &mut scale)
        };
        if ok && w > 0 && h > 0 {
            Some(WindowDisplayLimits {
                max_client_w: w as usize,
                max_client_h: h as usize,
                backing_scale: if scale.is_finite() && scale > 0.0 {
                    scale
                } else {
                    1.0
                },
            })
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
    use super::{DesktopMenuAction, WindowDisplayLimits};
    use std::collections::HashMap;
    use std::ffi::{c_void, OsString};
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;
    use std::sync::{Mutex, OnceLock};

    const WM_DROPFILES: u32 = 0x0233;
    const WM_DISPLAYCHANGE: u32 = 0x007E;
    const WM_NCDESTROY: u32 = 0x0082;
    const WM_SETTINGCHANGE: u32 = 0x001A;
    const SPI_SETWORKAREA: usize = 0x002F;
    const SPI_GETWORKAREA: u32 = 0x0030;
    const GWLP_WNDPROC: i32 = -4;
    const GWL_STYLE: i32 = -16;
    const WS_CAPTION: u32 = 0x00C0_0000;
    const WS_OVERLAPPED_FIXED: u32 = 0x00CA_0000;
    const MONITOR_DEFAULTTONEAREST: u32 = 2;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const HALFTONE: i32 = 4;
    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct WinRect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct MonitorInfo {
        cb_size: u32,
        rc_monitor: WinRect,
        rc_work: WinRect,
        dw_flags: u32,
    }

    #[link(name = "shell32")]
    extern "system" {
        fn DragAcceptFiles(hWnd: *mut c_void, fAccept: i32);
        fn DragQueryFileW(hDrop: *mut c_void, iFile: u32, lpszFile: *mut u16, cch: u32) -> u32;
        fn DragFinish(hDrop: *mut c_void);
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(nIndex: i32) -> i32;
        fn SystemParametersInfoW(
            uiAction: u32,
            uiParam: u32,
            pvParam: *mut c_void,
            fWinIni: u32,
        ) -> i32;
        fn AdjustWindowRect(lpRect: *mut WinRect, dwStyle: u32, bMenu: i32) -> i32;
        fn MonitorFromWindow(hwnd: *mut c_void, dwFlags: u32) -> *mut c_void;
        fn GetMonitorInfoW(hMonitor: *mut c_void, lpmi: *mut MonitorInfo) -> i32;
        fn GetWindowRect(hWnd: *mut c_void, lpRect: *mut WinRect) -> i32;
        fn GetWindowLongW(hWnd: *mut c_void, nIndex: i32) -> i32;
        fn SetWindowPos(
            hWnd: *mut c_void,
            hWndInsertAfter: *mut c_void,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            uFlags: u32,
        ) -> i32;
        fn GetDC(hWnd: *mut c_void) -> *mut c_void;
        fn ReleaseDC(hWnd: *mut c_void, hDC: *mut c_void) -> i32;
        fn SetWindowLongPtrW(hWnd: *mut c_void, nIndex: i32, dwNewLong: isize) -> isize;
        fn CallWindowProcW(
            lpPrevWndFunc: isize,
            hWnd: *mut c_void,
            msg: u32,
            wParam: usize,
            lParam: isize,
        ) -> isize;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn SetStretchBltMode(hdc: *mut c_void, mode: i32) -> i32;
        fn SetBrushOrgEx(hdc: *mut c_void, x: i32, y: i32, lppt: *mut c_void) -> i32;
    }

    fn orig_wndprocs() -> &'static Mutex<HashMap<isize, isize>> {
        static MAP: OnceLock<Mutex<HashMap<isize, isize>>> = OnceLock::new();
        MAP.get_or_init(|| Mutex::new(HashMap::new()))
    }

    fn work_area_for_window(window_handle: *mut c_void) -> Option<WinRect> {
        unsafe {
            if !window_handle.is_null() {
                let mon = MonitorFromWindow(window_handle, MONITOR_DEFAULTTONEAREST);
                if !mon.is_null() {
                    let mut mi = MonitorInfo {
                        cb_size: std::mem::size_of::<MonitorInfo>() as u32,
                        rc_monitor: WinRect::default(),
                        rc_work: WinRect::default(),
                        dw_flags: 0,
                    };
                    if GetMonitorInfoW(mon, &mut mi) != 0
                        && mi.rc_work.right > mi.rc_work.left
                        && mi.rc_work.bottom > mi.rc_work.top
                    {
                        return Some(mi.rc_work);
                    }
                }
            }
            let mut rect = WinRect::default();
            if SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                (&mut rect as *mut WinRect).cast::<c_void>(),
                0,
            ) != 0
                && rect.right > rect.left
                && rect.bottom > rect.top
            {
                return Some(rect);
            }
            let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
            if w > 0 && h > 0 {
                Some(WinRect {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h,
                })
            } else {
                None
            }
        }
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
        } else if msg == WM_DISPLAYCHANGE || (msg == WM_SETTINGCHANGE && wparam == SPI_SETWORKAREA)
        {
            super::enqueue_desktop_action(DesktopMenuAction::ScreenParametersChanged);
        }

        let is_ncdestroy = msg == WM_NCDESTROY;
        let prev = orig_wndprocs()
            .lock()
            .ok()
            .and_then(|map| map.get(&(hwnd as isize)).copied())
            .unwrap_or(0);
        let res = if prev != 0 {
            CallWindowProcW(prev, hwnd, msg, wparam, lparam)
        } else {
            0
        };
        if is_ncdestroy {
            if let Ok(mut map) = orig_wndprocs().lock() {
                map.remove(&(hwnd as isize));
            }
        }
        res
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

    pub fn configure_window_presenter(window_handle: *mut c_void) {
        if window_handle.is_null() {
            return;
        }
        unsafe {
            let dc = GetDC(window_handle);
            if !dc.is_null() {
                SetStretchBltMode(dc, HALFTONE);
                SetBrushOrgEx(dc, 0, 0, std::ptr::null_mut());
                ReleaseDC(window_handle, dc);
            }
        }
    }

    pub fn clamp_window_to_work_area(window_handle: *mut c_void) {
        if window_handle.is_null() {
            return;
        }
        unsafe {
            if (GetWindowLongW(window_handle, GWL_STYLE) as u32 & WS_CAPTION) == 0 {
                return;
            }
            let mut win_rect = WinRect::default();
            if GetWindowRect(window_handle, &mut win_rect) == 0 {
                return;
            }
            let Some(work) = work_area_for_window(window_handle) else {
                return;
            };
            let win_w = win_rect.right - win_rect.left;
            let win_h = win_rect.bottom - win_rect.top;
            let overflows = win_rect.left < work.left
                || win_rect.right > work.right
                || win_rect.top < work.top
                || win_rect.bottom > work.bottom;
            if overflows && win_w > 0 && win_h > 0 {
                let work_w = work.right - work.left;
                let work_h = work.bottom - work.top;
                let new_x = if win_w >= work_w {
                    work.left + (work_w - win_w) / 2
                } else {
                    win_rect.left.clamp(work.left, work.right - win_w)
                };
                let new_y = if win_h >= work_h {
                    work.top
                } else {
                    win_rect.top.clamp(work.top, work.bottom - win_h)
                };
                SetWindowPos(
                    window_handle,
                    std::ptr::null_mut(),
                    new_x,
                    new_y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
    }

    #[inline]
    pub fn present_platform_frame(_window_handle: *mut c_void) {}

    pub fn set_background_worker_qos() {}

    pub fn drain_native_events(_out: &mut Vec<DesktopMenuAction>) {}

    pub fn primary_screen_size() -> Option<(usize, usize)> {
        let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        if w > 0 && h > 0 {
            Some((w as usize, h as usize))
        } else {
            None
        }
    }

    pub fn window_display_limits(window_handle: *mut c_void) -> Option<WindowDisplayLimits> {
        let work = work_area_for_window(window_handle)?;
        let mut chrome = WinRect::default();
        unsafe {
            AdjustWindowRect(&mut chrome, WS_OVERLAPPED_FIXED, 0);
        }
        let chrome_w = chrome.right - chrome.left;
        let chrome_h = chrome.bottom - chrome.top;
        let max_client_w = ((work.right - work.left) - chrome_w).max(1) as usize;
        let max_client_h = ((work.bottom - work.top) - chrome_h).max(1) as usize;
        Some(WindowDisplayLimits {
            max_client_w,
            max_client_h,
            backing_scale: 1.0,
        })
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
    use super::{DesktopMenuAction, WindowDisplayLimits};
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::os::raw::{c_int, c_long, c_uchar, c_ulong};
    use std::path::Path;
    use std::rc::Rc;

    #[derive(Clone, Copy)]
    struct WaylandOutputState {
        mode: Option<(i32, i32)>,
        scale: i32,
        rotated: bool,
    }

    pub fn init_platform_app(_version: &str) {}

    pub fn attach_window_file_drop(_window_handle: *mut c_void) {}

    pub fn configure_window_presenter(_window_handle: *mut c_void) {}

    pub fn clamp_window_to_work_area(_window_handle: *mut c_void) {}

    #[inline]
    pub fn present_platform_frame(_window_handle: *mut c_void) {}

    pub fn set_background_worker_qos() {}

    pub fn drain_native_events(_out: &mut Vec<DesktopMenuAction>) {}

    fn query_wayland_screen() -> Option<(usize, usize)> {
        if !std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty()) {
            return None;
        }
        use wayland_client::protocol::wl_output::{self, WlOutput};
        use wayland_client::{Display, GlobalManager};

        let display = Display::connect_to_env().ok()?;
        let mut event_queue = display.create_event_queue();
        let attached = (*display).clone().attach(event_queue.token());
        let globals = GlobalManager::new(&attached);
        event_queue.sync_roundtrip(&mut (), |_, _, _| {}).ok()?;

        let output = globals.instantiate_range::<WlOutput>(1, 3).ok()?;
        let state = Rc::new(RefCell::new(WaylandOutputState {
            mode: None,
            scale: 1,
            rotated: false,
        }));
        let state_cb = Rc::clone(&state);
        output.quick_assign(move |_out, event, _| match event {
            wl_output::Event::Geometry { transform, .. } => {
                state_cb.borrow_mut().rotated = matches!(
                    transform,
                    wl_output::Transform::_90
                        | wl_output::Transform::_270
                        | wl_output::Transform::Flipped90
                        | wl_output::Transform::Flipped270
                );
            }
            wl_output::Event::Mode {
                flags,
                width,
                height,
                ..
            } => {
                if flags.contains(wl_output::Mode::Current) && width > 0 && height > 0 {
                    state_cb.borrow_mut().mode = Some((width, height));
                }
            }
            wl_output::Event::Scale { factor } => {
                if factor > 0 {
                    state_cb.borrow_mut().scale = factor;
                }
            }
            _ => {}
        });
        event_queue.sync_roundtrip(&mut (), |_, _, _| {}).ok()?;
        let WaylandOutputState {
            mode,
            scale,
            rotated,
        } = *state.borrow();
        let (w, h) = mode?;
        super::wayland_logical_size(w, h, scale, rotated)
    }

    fn query_x11_screen_and_workarea() -> Option<((usize, usize), (usize, usize))> {
        if !std::env::var_os("DISPLAY").is_some_and(|v| !v.is_empty()) {
            return None;
        }
        use x11_dl::xlib;

        unsafe {
            let xlib = xlib::Xlib::open().ok()?;
            let display = (xlib.XOpenDisplay)(std::ptr::null());
            if display.is_null() {
                return None;
            }
            let screen = (xlib.XDefaultScreen)(display);
            let raw_w = (xlib.XDisplayWidth)(display, screen);
            let raw_h = (xlib.XDisplayHeight)(display, screen);
            let mut result = None;
            if raw_w > 0 && raw_h > 0 {
                let sw = raw_w as usize;
                let sh = raw_h as usize;
                let mut usable_w = sw;
                let mut usable_h = sh.saturating_sub(36).max(1);

                let root = (xlib.XDefaultRootWindow)(display);
                let atom = (xlib.XInternAtom)(display, c"_NET_WORKAREA".as_ptr(), xlib::True);
                if atom != 0 {
                    let mut actual_type: xlib::Atom = 0;
                    let mut actual_format: c_int = 0;
                    let mut nitems: c_ulong = 0;
                    let mut bytes_after: c_ulong = 0;
                    let mut prop_ret: *mut c_uchar = std::ptr::null_mut();
                    let status = (xlib.XGetWindowProperty)(
                        display,
                        root,
                        atom,
                        0 as c_long,
                        4 as c_long,
                        xlib::False,
                        xlib::XA_CARDINAL,
                        &mut actual_type,
                        &mut actual_format,
                        &mut nitems,
                        &mut bytes_after,
                        &mut prop_ret,
                    );
                    if status == 0 && actual_format == 32 && nitems >= 4 && !prop_ret.is_null() {
                        let vals = std::slice::from_raw_parts(prop_ret.cast::<c_ulong>(), 4);
                        let work_w = vals[2] as usize;
                        let work_h = vals[3] as usize;
                        if work_w > 0 && work_h > 0 {
                            usable_w = work_w.min(sw);
                            usable_h = work_h.min(sh).saturating_sub(36).max(1);
                        }
                    }
                    if !prop_ret.is_null() {
                        (xlib.XFree)(prop_ret.cast::<c_void>());
                    }
                }
                result = Some(((sw, sh), (usable_w, usable_h)));
            }
            (xlib.XCloseDisplay)(display);
            result
        }
    }

    pub fn primary_screen_size() -> Option<(usize, usize)> {
        query_wayland_screen().or_else(|| query_x11_screen_and_workarea().map(|(full, _)| full))
    }

    pub fn window_display_limits(_window_handle: *mut c_void) -> Option<WindowDisplayLimits> {
        // Wayland in minifb 0.28 allocates 1x WlShm buffers, so backing_scale stays 1.0.
        if let Some((lw, lh)) = query_wayland_screen() {
            return Some(WindowDisplayLimits {
                max_client_w: lw.saturating_sub(16).max(1),
                max_client_h: lh.saturating_sub(72).max(1),
                backing_scale: 1.0,
            });
        }
        let (_, (uw, uh)) = query_x11_screen_and_workarea()?;
        Some(WindowDisplayLimits {
            max_client_w: uw,
            max_client_h: uh,
            backing_scale: 1.0,
        })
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

pub fn clamp_window_to_work_area(window_handle: *mut c_void) {
    imp::clamp_window_to_work_area(window_handle);
}

#[inline]
pub fn present_platform_frame(window_handle: *mut c_void) {
    imp::present_platform_frame(window_handle);
}

pub fn set_background_worker_qos() {
    imp::set_background_worker_qos();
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

pub fn window_display_limits(window_handle: *mut c_void) -> Option<WindowDisplayLimits> {
    imp::window_display_limits(window_handle)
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

#[cfg(any(all(not(target_os = "macos"), not(target_os = "windows")), test))]
fn wayland_logical_size(
    width: i32,
    height: i32,
    scale: i32,
    rotated_90_or_270: bool,
) -> Option<(usize, usize)> {
    if width <= 0 || height <= 0 {
        return None;
    }
    let s = scale.max(1) as usize;
    let (raw_w, raw_h) = if rotated_90_or_270 {
        (height as usize, width as usize)
    } else {
        (width as usize, height as usize)
    };
    let lw = raw_w / s;
    let lh = raw_h / s;
    if lw > 0 && lh > 0 {
        Some((lw, lh))
    } else {
        None
    }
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
        assert_eq!(
            DesktopMenuAction::from_tag(20),
            Some(DesktopMenuAction::ScreenParametersChanged)
        );
        assert_eq!(DesktopMenuAction::from_tag(999), None);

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

    #[test]
    fn wayland_logical_size_applies_rotation_and_scale() {
        assert_eq!(
            wayland_logical_size(1920, 1080, 1, false),
            Some((1920, 1080))
        );
        assert_eq!(
            wayland_logical_size(2560, 1600, 2, false),
            Some((1280, 800))
        );
        assert_eq!(wayland_logical_size(800, 1280, 1, true), Some((1280, 800)));
        assert_eq!(
            wayland_logical_size(1920, 1080, 1, true),
            Some((1080, 1920))
        );
        assert_eq!(wayland_logical_size(0, 1080, 1, false), None);
        assert_eq!(wayland_logical_size(1920, -1, 1, true), None);
        assert_eq!(wayland_logical_size(1280, 800, 0, false), Some((1280, 800)));
    }
}
