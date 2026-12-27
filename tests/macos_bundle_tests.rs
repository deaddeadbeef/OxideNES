use oxidenes::macos_app::{
    clear_desktop_actions, enqueue_desktop_action, is_valid_external_url, poll_platform_events,
    DesktopMenuAction,
};
use oxidenes::updater::Updater;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn oxidenes_binary() -> &'static str {
    env!("CARGO_BIN_EXE_oxidenes")
}

fn temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "oxidenes-macos-bundle-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn python_command() -> String {
    for candidate in ["python3", "python"] {
        if Command::new(candidate)
            .arg("--version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
        {
            return candidate.to_string();
        }
    }
    panic!("python3 or python should be available for macOS bundle tests");
}

#[test]
fn build_macos_bundle_script_assembles_verifies_and_executes_app_bundle() {
    let root = temp_dir("assemble");
    let out_dir = root.join("bundle-out");

    let status = Command::new(python_command())
        .arg("scripts/build_macos_bundle.py")
        .args(["--binary", oxidenes_binary()])
        .arg("--output-dir")
        .arg(&out_dir)
        .args(["--arch", "arm64", "--verify"])
        .output()
        .expect("run build_macos_bundle.py");

    assert!(
        status.status.success(),
        "build_macos_bundle.py failed: stdout={} stderr={}",
        String::from_utf8_lossy(&status.stdout),
        String::from_utf8_lossy(&status.stderr)
    );

    let app_dir = out_dir.join("OxideNES.app");
    let plist_path = app_dir.join("Contents/Info.plist");
    let pkginfo_path = app_dir.join("Contents/PkgInfo");
    let exe_path = app_dir.join("Contents/MacOS/oxidenes");
    let icns_path = app_dir.join("Contents/Resources/OxideNES.icns");
    let zip_path = out_dir.join("OxideNES-macos-arm64.app.zip");

    assert!(plist_path.is_file());
    assert!(pkginfo_path.is_file());
    assert!(exe_path.is_file());
    assert!(icns_path.is_file());
    assert!(zip_path.is_file());

    let plist_text = fs::read_to_string(&plist_path)
        .unwrap()
        .replace("\r\n", "\n");
    assert!(plist_text.contains("io.github.deaddeadbeef.oxidenes"));
    assert!(plist_text.contains(env!("CARGO_PKG_VERSION")));
    assert!(!plist_text.contains("@VERSION@"));
    assert!(plist_text.contains("<string>nes</string>"));
    assert!(plist_text.contains("<string>zip</string>"));
    assert!(plist_text.contains("public.app-category.entertainment"));
    assert!(plist_text.contains("<key>LSSupportsGameMode</key>\n    <false/>"));
    assert!(plist_text.contains("<key>GCSupportsGameMode</key>\n    <false/>"));
    assert!(!plist_text.contains("GCSupportsControllerUserInteraction"));
    assert!(!plist_text.contains("GCSupportedGameControllers"));
    assert_eq!(fs::read(&pkginfo_path).unwrap(), b"APPL????");

    let icns = fs::read(&icns_path).unwrap();
    assert_eq!(&icns[0..4], b"icns");
    let declared_len = u32::from_be_bytes([icns[4], icns[5], icns[6], icns[7]]) as usize;
    assert_eq!(declared_len, icns.len());
    assert!(icns.windows(4).any(|w| w == b"icp4"));
    assert!(icns.windows(4).any(|w| w == b"ic10"));
    assert!(icns.windows(4).any(|w| w == b"PNG\r"));

    #[cfg(unix)]
    {
        let version_out = Command::new(&exe_path)
            .arg("--version")
            .output()
            .expect("execute bundled oxidenes binary");
        assert!(version_out.status.success());
        let stdout = String::from_utf8_lossy(&version_out.stdout);
        assert!(
            stdout.to_ascii_lowercase().contains("oxidenes"),
            "unexpected --version output: {stdout}"
        );
    }

    let _ = fs::remove_dir_all(root);
}

#[test]
fn desktop_menu_action_queue_and_updater_platform_parity() {
    clear_desktop_actions();
    enqueue_desktop_action(DesktopMenuAction::OpenRomFile);
    enqueue_desktop_action(DesktopMenuAction::OpenRomFolder);
    enqueue_desktop_action(DesktopMenuAction::ToggleFullscreen);

    assert_eq!(
        poll_platform_events(),
        vec![
            DesktopMenuAction::OpenRomFile,
            DesktopMenuAction::OpenRomFolder,
            DesktopMenuAction::ToggleFullscreen,
        ]
    );
    assert!(poll_platform_events().is_empty());

    assert!(is_valid_external_url(
        "https://github.com/deaddeadbeef/OxideNES/releases/latest"
    ));
    assert!(!is_valid_external_url(
        "http://github.com/deaddeadbeef/OxideNES"
    ));

    let release_json = r#"{
        "tag_name": "v0.9.0",
        "body": "Desktop parity release",
        "assets": [
            {"browser_download_url": "https://github.com/deaddeadbeef/OxideNES/releases/download/v0.9.0/oxidenes-linux-x64"},
            {"browser_download_url": "https://github.com/deaddeadbeef/OxideNES/releases/download/v0.9.0/oxidenes-windows-x64.msi"},
            {"browser_download_url": "https://github.com/deaddeadbeef/OxideNES/releases/download/v0.9.0/OxideNES-macos-arm64.dmg"}
        ]
    }"#;

    let mac = Updater::parse_latest_release_for_platform(release_json, "0.3.52", "macos")
        .expect("mac update");
    assert!(mac.download_url.ends_with(".dmg"));

    let win = Updater::parse_latest_release_for_platform(release_json, "0.3.52", "windows")
        .expect("windows update");
    assert!(win.download_url.ends_with(".msi"));
}

#[test]
fn macos_bundle_defines_quick_save_load_actions_and_shortcuts() {
    assert_eq!(
        DesktopMenuAction::from_tag(15),
        Some(DesktopMenuAction::QuickSaveState)
    );
    assert_eq!(
        DesktopMenuAction::from_tag(16),
        Some(DesktopMenuAction::QuickLoadLastState)
    );

    let objc = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/macos/oxidenes_macos.m"
    ))
    .expect("read oxidenes_macos.m");
    assert!(objc.contains("OXIDE_ACTION_QUICK_SAVE_STATE"));
    assert!(objc.contains("OXIDE_ACTION_QUICK_LOAD_STATE"));
    assert!(objc.contains("Quick Save State"));
    assert!(objc.contains("Load Last Saved State"));
    assert!(objc.contains("Save Screenshot"));
}

#[test]
fn macos_bundle_opts_out_of_gamemode_and_tracks_deactivation_without_gamecontroller() {
    assert_eq!(
        DesktopMenuAction::from_tag(19),
        Some(DesktopMenuAction::AppDeactivated)
    );
    assert_eq!(
        DesktopMenuAction::from_tag(20),
        Some(DesktopMenuAction::ScreenParametersChanged)
    );

    let objc = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/macos/oxidenes_macos.m"
    ))
    .expect("read oxidenes_macos.m");
    assert!(objc.contains("OXIDE_ACTION_APP_DEACTIVATED"));
    assert!(objc.contains("NSApplicationDidResignActiveNotification"));
    assert!(objc.contains("OXIDE_ACTION_SCREEN_PARAMETERS_CHANGED"));
    assert!(objc.contains("NSApplicationDidChangeScreenParametersNotification"));
    assert!(objc.contains("oxidenes_macos_max_window_client_size"));
    assert!(objc.contains("oxidenes_macos_clamp_window_to_visible_frame"));
    assert!(!objc.contains("GameController/GameController.h"));
}
