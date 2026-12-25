mod common;

use common::synthetic_rom::{build_test_zip, make_ines_rom};
use oxidenes::config::EmulatorConfig;
use oxidenes::headless::HeadlessRunReport;
use oxidenes::metaos::{filter_shelf_entries, scan_rom_shelf, CartridgeInspectorInfo};
use oxidenes::png::decode_png_rgb;
use oxidenes::rom_discovery::link_rom_or_pack_to_library;
use oxidenes::rom_library::resolve_rom_link_spec;
use oxidenes::romdb::RomDatabase;
use oxidenes::test_game::TEST_GAME_VIRTUAL_PATH;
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
        "oxidenes-metaos-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn make_zero_page_marker_rom(prg_banks: u8, mapper: u16, marker: u8) -> Vec<u8> {
    let mut rom = make_ines_rom(prg_banks, 1, mapper, 0x00);
    let prg_start = 16;
    // Reset in last 16KB bank ($C000):
    //   LDA #marker    ; A9 <marker>
    //   STA $0010      ; 85 10
    // loop:
    //   JMP loop       ; 4C 04 C0
    let last_bank_offset = prg_start + (prg_banks as usize - 1) * 16384;
    rom[last_bank_offset] = 0xA9;
    rom[last_bank_offset + 1] = marker;
    rom[last_bank_offset + 2] = 0x85;
    rom[last_bank_offset + 3] = 0x10;
    rom[last_bank_offset + 4] = 0x4C;
    rom[last_bank_offset + 5] = 0x04;
    rom[last_bank_offset + 6] = 0xC0;

    // Reset vector ($FFFC/$FFFD) -> $C000
    rom[last_bank_offset + 0x3FFC] = 0x00;
    rom[last_bank_offset + 0x3FFD] = 0xC0;
    rom
}

fn write_test_config(config_path: &PathBuf, rom_directory: Option<&PathBuf>) {
    let cfg = serde_json::json!({
        "recent_games": [],
        "crt_enabled": true,
        "barrel_distortion": false,
        "audio_volume": 100,
        "region": "ntsc",
        "glass_intensity": 60,
        "config_version": 3,
        "check_for_updates": false,
        "favorite_games": [],
        "rom_directory": rom_directory.map(|p| p.to_string_lossy().to_string())
    });
    fs::write(config_path, serde_json::to_string_pretty(&cfg).unwrap()).unwrap();
}

#[test]
fn metaos_zero_setup_boots_to_home_and_launches_oxide_runner() {
    let root = temp_dir("zero-setup");
    let saves_dir = root.join("saves");
    fs::create_dir_all(&saves_dir).unwrap();
    let config_path = root.join("config.json");
    write_test_config(&config_path, None);

    let home_png = root.join("home_cabinet.png");
    let home_report_path = root.join("home_report.json");

    let home_out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&config_path)
        .args(["--frames", "10", "--render-mode", "cabinet", "--screenshot"])
        .arg(&home_png)
        .arg("--report-json")
        .arg(&home_report_path)
        .output()
        .expect("run zero-setup home menu");
    assert!(
        home_out.status.success(),
        "zero-setup home failed: stderr={}",
        String::from_utf8_lossy(&home_out.stderr)
    );

    let home_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&home_report_path).unwrap()).unwrap();
    assert_eq!(home_report.mode, "metaos");
    assert_eq!(home_report.final_ui_state, "menu:home");
    let (cw, ch, home_pixels) =
        decode_png_rgb(&fs::read(&home_png).unwrap()).expect("decode home cabinet png");
    assert_eq!((cw, ch), (1092, 880));
    assert!(home_pixels.iter().any(|&p| (p & 0x00FF_FFFF) != 0));

    let launch_png = root.join("launch_raw.png");
    let launch_report_path = root.join("launch_report.json");
    let launch_out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "15",
            "--input-script",
            "wait:2; tap:menu:enter; wait:8",
            "--watch-ram",
            "0x0010",
            "--render-mode",
            "raw",
            "--screenshot",
        ])
        .arg(&launch_png)
        .arg("--report-json")
        .arg(&launch_report_path)
        .output()
        .expect("launch OXIDE RUNNER from Home");
    assert!(
        launch_out.status.success(),
        "launch OXIDE RUNNER failed: stderr={}",
        String::from_utf8_lossy(&launch_out.stderr)
    );

    let launch_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&launch_report_path).unwrap()).unwrap();
    assert_eq!(launch_report.final_ui_state, "game");
    assert_eq!(launch_report.rom_label, "OXIDE RUNNER");

    let _ = fs::remove_dir_all(root);
}

#[test]
fn metaos_rom_shelf_recursive_scan_type_filter_and_cartridge_inspector() {
    let root = temp_dir("shelf-filter");
    let roms_dir = root.join("roms");
    let action_dir = roms_dir.join("action");
    let puzzle_dir = roms_dir.join("puzzle");
    let saves_dir = root.join("saves");
    fs::create_dir_all(&action_dir).unwrap();
    fs::create_dir_all(&puzzle_dir).unwrap();
    fs::create_dir_all(&saves_dir).unwrap();

    let alpha_path = action_dir.join("alpha_quest.nes");
    let beta_path = puzzle_dir.join("beta_blocks.nes");
    fs::write(&alpha_path, make_zero_page_marker_rom(2, 2, 0x11)).unwrap();
    fs::write(&beta_path, make_zero_page_marker_rom(1, 0, 0x42)).unwrap();

    // Verify library API scan, filter, and cartridge inspection
    let mut cfg = EmulatorConfig {
        rom_directory: Some(roms_dir.to_string_lossy().to_string()),
        ..Default::default()
    };
    cfg.favorite_games
        .push(alpha_path.to_string_lossy().to_string());
    let romdb = RomDatabase::new();
    let entries = scan_rom_shelf(&cfg, &romdb, &saves_dir);
    assert!(
        entries.iter().any(|e| e.path == TEST_GAME_VIRTUAL_PATH),
        "built-in OXIDE RUNNER should be on the shelf"
    );
    assert!(
        entries
            .iter()
            .any(|e| e.file_name.eq_ignore_ascii_case("alpha_quest.nes")),
        "nested alpha_quest.nes should be discovered recursively"
    );
    assert!(
        entries
            .iter()
            .any(|e| e.file_name.eq_ignore_ascii_case("beta_blocks.nes")),
        "nested beta_blocks.nes should be discovered recursively"
    );

    let filtered = filter_shelf_entries(&entries, "beta");
    assert_eq!(filtered.len(), 1);
    assert_eq!(entries[filtered[0]].file_name, "beta_blocks.nes");
    let by_folder = filter_shelf_entries(&entries, "puzzle");
    assert_eq!(by_folder.len(), 1);
    assert_eq!(entries[by_folder[0]].file_name, "beta_blocks.nes");
    let by_mapper = filter_shelf_entries(&entries, "mapper:2 is:fav");
    assert_eq!(by_mapper.len(), 1);
    assert_eq!(entries[by_mapper[0]].file_name, "alpha_quest.nes");

    let inspector =
        CartridgeInspectorInfo::inspect(&beta_path.to_string_lossy(), &cfg, &romdb, &saves_dir)
            .expect("inspect beta_blocks.nes");
    assert_eq!(inspector.mapper, Some(0));
    assert_eq!(inspector.prg_kb, 16);
    assert_eq!(inspector.chr_kb, 8);

    // End-to-end CLI navigation: Home -> Down (RomShelf) -> Enter -> type:beta -> Right -> Inspector
    let config_path = root.join("config.json");
    write_test_config(&config_path, Some(&roms_dir));
    let inspector_png = root.join("inspector_raw.png");
    let inspector_report_path = root.join("inspector_report.json");

    let inspector_out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "22",
            "--input-script",
            "wait:2; tap:menu:down; tap:menu:down; tap:menu:enter; wait:2; tap:menu:type:beta; wait:2; tap:menu:right; wait:3",
            "--render-mode",
            "raw",
            "--screenshot",
        ])
        .arg(&inspector_png)
        .arg("--report-json")
        .arg(&inspector_report_path)
        .output()
        .expect("run RomShelf -> filter -> Inspector");
    assert!(
        inspector_out.status.success(),
        "RomShelf/Inspector run failed: stderr={}",
        String::from_utf8_lossy(&inspector_out.stderr)
    );

    let inspector_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&inspector_report_path).unwrap()).unwrap();
    assert_eq!(inspector_report.final_ui_state, "menu:cartridge_inspector");
    let (rw, rh, raw_pixels) =
        decode_png_rgb(&fs::read(&inspector_png).unwrap()).expect("decode inspector png");
    assert_eq!((rw, rh), (256, 240));
    assert!(raw_pixels.iter().any(|&p| (p & 0x00FF_FFFF) != 0));

    // Confirm directly from RomShelf launches beta_blocks.nes in 1 press
    let launch_report_path = root.join("launch_beta.json");
    let launch_out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "26",
            "--input-script",
            "wait:2; tap:menu:down; tap:menu:down; tap:menu:enter; wait:2; tap:menu:type:beta; wait:2; tap:menu:enter; wait:4",
            "--watch-ram",
            "0x0010",
            "--report-json",
        ])
        .arg(&launch_report_path)
        .output()
        .expect("launch filtered ROM from CartridgeInspector");
    assert!(
        launch_out.status.success(),
        "launch from CartridgeInspector failed: stderr={}",
        String::from_utf8_lossy(&launch_out.stderr)
    );

    let launch_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&launch_report_path).unwrap()).unwrap();
    assert_eq!(launch_report.final_ui_state, "game");
    assert_eq!(launch_report.watched_memory.get("0x0010"), Some(&0x42));
    assert!(
        launch_report.rom_label.contains("beta_blocks"),
        "expected beta_blocks rom_label, got {}",
        launch_report.rom_label
    );

    let _ = fs::remove_dir_all(root);
}

#[test]
fn metaos_save_state_thumbnail_and_cartridge_inspector_resume() {
    let root = temp_dir("inspector-resume");
    let saves_dir = root.join("saves");
    fs::create_dir_all(&saves_dir).unwrap();
    let config_path = root.join("config.json");
    write_test_config(&config_path, None);

    let save_path = saves_dir.join("oxide_runner.sav");
    let thumb_path = saves_dir.join("oxide_runner.sav.thumb");
    let save_report_path = root.join("save_report.json");

    // 1. Run OXIDE RUNNER into active Gameplay (mode == 1 at $0010) and write slot 1 .sav + .thumb
    let save_out = Command::new(oxidenes_binary())
        .args([
            "--headless",
            "--test-game",
            "--frames",
            "32",
            "--input-script",
            "wait:5; tap:start; wait:10; hold:10:right",
            "--watch-ram",
            "0x0010,0x0011",
            "--save-state-out",
        ])
        .arg(&save_path)
        .arg("--report-json")
        .arg(&save_report_path)
        .output()
        .expect("create OXIDE RUNNER save-state with thumbnail");
    assert!(
        save_out.status.success(),
        "save-state generation failed: stderr={}",
        String::from_utf8_lossy(&save_out.stderr)
    );

    let save_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&save_report_path).unwrap()).unwrap();
    assert_eq!(
        save_report.watched_memory.get("0x0010"),
        Some(&1),
        "OXIDE RUNNER should be in Gameplay mode (1) when saved"
    );
    assert!(
        save_path.is_file(),
        "expected .sav at {}",
        save_path.display()
    );
    assert!(
        thumb_path.is_file(),
        "expected companion .thumb at {}",
        thumb_path.display()
    );
    let thumb_bytes = fs::read(&thumb_path).unwrap();
    assert_eq!(thumb_bytes.len(), 64 * 60 * 3);
    assert!(thumb_bytes.iter().any(|&b| b != 0));

    // 2. Selecting OXIDE RUNNER with OXIDENES_SAVES_DIR opens CartridgeInspector with slot thumbnail
    let inspector_png = root.join("inspector_thumb.png");
    let inspector_report_path = root.join("inspector_report.json");
    let inspector_out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "10",
            "--input-script",
            "wait:2; tap:menu:enter; wait:5",
            "--render-mode",
            "cabinet",
            "--screenshot",
        ])
        .arg(&inspector_png)
        .arg("--report-json")
        .arg(&inspector_report_path)
        .output()
        .expect("open CartridgeInspector for saved OXIDE RUNNER");
    assert!(
        inspector_out.status.success(),
        "CartridgeInspector failed: stderr={}",
        String::from_utf8_lossy(&inspector_out.stderr)
    );
    let inspector_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&inspector_report_path).unwrap()).unwrap();
    assert_eq!(inspector_report.final_ui_state, "menu:cartridge_inspector");

    // 3. Pressing Enter resumes RESUME SAVE [SLOT 1] directly in Gameplay mode ($0010 == 1)
    let resume_report_path = root.join("resume_report.json");
    let resume_out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "18",
            "--input-script",
            "wait:2; tap:menu:enter; wait:2; tap:menu:enter; wait:4",
            "--watch-ram",
            "0x0010,0x0011",
            "--report-json",
        ])
        .arg(&resume_report_path)
        .output()
        .expect("resume OXIDE RUNNER slot 1 from CartridgeInspector");
    assert!(
        resume_out.status.success(),
        "resume from CartridgeInspector failed: stderr={}",
        String::from_utf8_lossy(&resume_out.stderr)
    );
    let resume_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&resume_report_path).unwrap()).unwrap();
    assert_eq!(resume_report.final_ui_state, "game");
    assert_eq!(
        resume_report.watched_memory.get("0x0010"),
        Some(&1),
        "resuming slot 1 should restore Gameplay mode (1), not Title mode (0)"
    );

    let _ = fs::remove_dir_all(root);
}

#[test]
fn metaos_mock_native_open_dialog_loads_rom_via_menu_open_and_home_item() {
    let root = temp_dir("mock-open");
    let saves_dir = root.join("saves");
    fs::create_dir_all(&saves_dir).unwrap();
    let config_path = root.join("config.json");
    write_test_config(&config_path, None);

    let picked_rom = root.join("picked_hero.nes");
    fs::write(&picked_rom, make_zero_page_marker_rom(1, 0, 0x7E)).unwrap();

    // 1. Trigger via tap:menu:open (Ctrl+O / File -> Open parity event)
    let open_report_path = root.join("open_report.json");
    let open_out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_MOCK_DIALOG_PATH", &picked_rom)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "14",
            "--input-script",
            "wait:2; tap:menu:open; wait:5",
            "--watch-ram",
            "0x0010",
            "--report-json",
        ])
        .arg(&open_report_path)
        .output()
        .expect("open ROM via tap:menu:open");
    assert!(
        open_out.status.success(),
        "tap:menu:open failed: stderr={}",
        String::from_utf8_lossy(&open_out.stderr)
    );
    let open_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&open_report_path).unwrap()).unwrap();
    assert_eq!(open_report.final_ui_state, "game");
    assert_eq!(open_report.watched_memory.get("0x0010"), Some(&0x7E));

    // 2. Trigger via Home action item "ADD EXTRA ROM..." (3 downs + Enter on fresh config)
    let fresh_config = root.join("config2.json");
    write_test_config(&fresh_config, None);
    let item_report_path = root.join("item_report.json");
    let item_out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_MOCK_DIALOG_PATH", &picked_rom)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&fresh_config)
        .args([
            "--frames",
            "18",
            "--input-script",
            "wait:2; tap:menu:down; tap:menu:down; tap:menu:down; tap:menu:down; tap:menu:enter; wait:5",
            "--watch-ram",
            "0x0010",
            "--report-json",
        ])
        .arg(&item_report_path)
        .output()
        .expect("open ROM via Home ADD EXTRA ROM item");
    assert!(
        item_out.status.success(),
        "Home OPEN ROM FILE failed: stderr={}",
        String::from_utf8_lossy(&item_out.stderr)
    );
    let item_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&item_report_path).unwrap()).unwrap();
    assert_eq!(item_report.final_ui_state, "game");
    assert_eq!(item_report.watched_memory.get("0x0010"), Some(&0x7E));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn headless_pause_menu_eject_returns_to_metaos_home() {
    let root = temp_dir("pause-eject");
    let saves_dir = root.join("saves");
    fs::create_dir_all(&saves_dir).unwrap();
    let config_path = root.join("config.json");
    write_test_config(&config_path, None);
    let expected_auto_sram = saves_dir.join("oxide-runner.sram");
    let report_path = root.join("pause_eject_report.json");

    let out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "24",
            "--input-script",
            "wait:2; tap:menu:enter; wait:6; tap:menu:pause; wait:2; tap:menu:up; tap:menu:enter; wait:4",
            "--report-json",
        ])
        .arg(&report_path)
        .output()
        .expect("run headless pause-menu eject test");

    assert!(
        out.status.success(),
        "pause eject failed: stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&report_path).unwrap()).unwrap();
    assert_eq!(report.final_ui_state, "menu:home");
    assert_eq!(report.rom_label, "metaos");
    assert!(
        expected_auto_sram.is_file(),
        "battery SRAM should be auto-saved in OXIDENES_SAVES_DIR when ejecting cartridge"
    );

    let _ = fs::remove_dir_all(root);
}

#[test]
fn headless_direct_menu_eject_and_start_select_hold_return_to_metaos() {
    let root = temp_dir("direct-and-hold-eject");
    let saves_dir = root.join("saves");
    fs::create_dir_all(&saves_dir).unwrap();
    let config_path = root.join("config.json");
    write_test_config(&config_path, None);

    // Sub-case A: direct menu:eject returns to MetaOS Home, and Home item 0 relaunches game
    let eject_only_report_path = root.join("eject_only.json");
    let eject_out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .args(["--headless", "--test-game", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "12",
            "--input-script",
            "wait:4; tap:menu:eject; wait:3",
            "--report-json",
        ])
        .arg(&eject_only_report_path)
        .output()
        .expect("run direct menu:eject test");
    assert!(
        eject_out.status.success(),
        "direct eject failed: stderr={}",
        String::from_utf8_lossy(&eject_out.stderr)
    );
    let eject_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&eject_only_report_path).unwrap()).unwrap();
    assert_eq!(eject_report.final_ui_state, "menu:home");
    assert_eq!(eject_report.rom_label, "metaos");

    let relaunch_report_path = root.join("eject_relaunch.json");
    let relaunch_out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .args(["--headless", "--test-game", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "16",
            "--input-script",
            "wait:4; tap:menu:eject; wait:2; tap:menu:enter; wait:3",
            "--report-json",
        ])
        .arg(&relaunch_report_path)
        .output()
        .expect("run direct menu:eject + relaunch test");
    assert!(
        relaunch_out.status.success(),
        "direct eject relaunch failed: stderr={}",
        String::from_utf8_lossy(&relaunch_out.stderr)
    );
    let relaunch_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&relaunch_report_path).unwrap()).unwrap();
    assert_eq!(relaunch_report.final_ui_state, "game");

    // Sub-case B: holding Start+Select for 61 frames ejects back to MetaOS Home
    let hold_report_path = root.join("hold_eject.json");
    let hold_out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .args(["--headless", "--test-game", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "70",
            "--input-script",
            "wait:2; hold:61:start+select; wait:3",
            "--report-json",
        ])
        .arg(&hold_report_path)
        .output()
        .expect("run Start+Select hold eject test");
    assert!(
        hold_out.status.success(),
        "Start+Select hold eject failed: stderr={}",
        String::from_utf8_lossy(&hold_out.stderr)
    );
    let hold_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&hold_report_path).unwrap()).unwrap();
    assert_eq!(hold_report.final_ui_state, "menu:home");

    let _ = fs::remove_dir_all(root);
}

#[test]
fn shelf_and_inspector_handle_multi_member_zip_packs_and_zip_filter() {
    let root = temp_dir("zip-shelf-inspector");
    let src = root.join("src");
    let vault = root.join("vault");
    let saves = root.join("saves");
    fs::create_dir_all(&src).unwrap();
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&saves).unwrap();

    let rom_a = make_zero_page_marker_rom(2, 0, 0x3A);
    let rom_b = make_zero_page_marker_rom(4, 4, 0x4B);
    let pack_zip = src.join("arcade_pack.zip");
    fs::write(
        &pack_zip,
        build_test_zip(&[
            ("arcade_alpha.nes", &rom_a, true),
            ("arcade_beta.nes", &rom_b, true),
        ]),
    )
    .unwrap();

    let linked = link_rom_or_pack_to_library(&pack_zip, &vault).expect("link multi-member zip");
    assert_eq!(linked.len(), 2);

    let cfg = EmulatorConfig {
        rom_directory: Some(vault.to_string_lossy().to_string()),
        ..Default::default()
    };
    let db = RomDatabase::new();
    let entries = scan_rom_shelf(&cfg, &db, &saves);

    let zip_indices = filter_shelf_entries(&entries, "is:zip");
    assert_eq!(
        zip_indices.len(),
        2,
        "expected both .zip pack members indexed on Shelf: {entries:?}"
    );
    assert!(zip_indices.iter().all(|&i| entries[i].is_zip));
    assert!(entries
        .iter()
        .any(|e| e.is_zip && e.mapper == Some(0) && e.display_title == "ARCADE_ALPHA"));
    assert!(entries
        .iter()
        .any(|e| e.is_zip && e.mapper == Some(4) && e.display_title == "ARCADE_BETA"));

    let link_b = linked
        .iter()
        .find(|p| p.to_string_lossy().contains("arcade_beta"))
        .expect("beta link");
    assert!(matches!(
        resolve_rom_link_spec(link_b),
        Some((_, Some(ref m), false)) if m == "arcade_beta.nes"
    ));

    let info = CartridgeInspectorInfo::inspect(&link_b.to_string_lossy(), &cfg, &db, &saves)
        .expect("inspect beta pack member");
    assert!(info.is_zip);
    assert_eq!(info.mapper, Some(4));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn headless_launches_zip_rom_and_home_scan_links_zip_into_shelf() {
    let root = temp_dir("zip-headless-scan");
    let roms_dir = root.join("roms");
    let empty_roots = root.join("empty_roots");
    let vault = root.join("vault");
    let saves_dir = root.join("saves");
    fs::create_dir_all(&roms_dir).unwrap();
    fs::create_dir_all(&empty_roots).unwrap();
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&saves_dir).unwrap();

    let single_rom = make_zero_page_marker_rom(2, 0, 0x5A);
    let zip_path = roms_dir.join("zip_quest.zip");
    fs::write(
        &zip_path,
        build_test_zip(&[
            ("docs.txt", b"info", false),
            ("zip_quest.nes", &single_rom, true),
        ]),
    )
    .unwrap();

    // Part A: Direct `--headless <archive.zip>` boots the compressed cartridge
    let direct_report_path = root.join("direct_zip.json");
    let direct_out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .arg("--headless")
        .arg(&zip_path)
        .args(["--frames", "5", "--watch-ram", "0x0010", "--report-json"])
        .arg(&direct_report_path)
        .output()
        .expect("run headless directly on .zip ROM");
    assert!(
        direct_out.status.success(),
        "headless direct .zip launch failed: stderr={}",
        String::from_utf8_lossy(&direct_out.stderr)
    );
    let direct_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&direct_report_path).unwrap()).unwrap();
    assert_eq!(direct_report.final_ui_state, "game");
    assert_eq!(direct_report.watched_memory.get("0x0010"), Some(&0x5A));

    // Part B: On fresh config with auto-discovery off and empty vault, selecting the 4th Home action
    // (`FIND MY GAMES`, 3x Down + Enter) discovers `.zip` files and opens `ALL GAMES`.
    let scan_vault = root.join("scan_vault");
    fs::create_dir_all(&scan_vault).unwrap();
    let cfg_path = root.join("scan_cfg.json");
    let cfg = EmulatorConfig {
        rom_directory: Some(roms_dir.to_string_lossy().to_string()),
        auto_discover_roms: false,
        ..Default::default()
    };
    fs::write(&cfg_path, serde_json::to_string_pretty(&cfg).unwrap()).unwrap();

    let scan_report_path = root.join("home_scan_zip.json");
    let scan_out = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &scan_vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "18",
            "--input-script",
            "wait:2; tap:menu:down; tap:menu:down; tap:menu:down; tap:menu:enter; wait:2",
            "--report-json",
        ])
        .arg(&scan_report_path)
        .output()
        .expect("run Home SCAN ALL ROMS action");
    assert!(
        scan_out.status.success(),
        "Home SCAN ALL ROMS failed: stderr={}",
        String::from_utf8_lossy(&scan_out.stderr)
    );
    let scan_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&scan_report_path).unwrap()).unwrap();
    assert_eq!(scan_report.final_ui_state, "menu:rom_shelf");
    let linked_entry = ["zip_quest.zip", "zip_quest.nes", "zip_quest.nes.link"]
        .into_iter()
        .map(|name| scan_vault.join(name))
        .find(|p| fs::symlink_metadata(p).is_ok())
        .unwrap_or_else(|| {
            panic!(
                "Home SCAN ALL ROMS should link zip_quest.zip into vault {}",
                scan_vault.display()
            )
        });
    assert_eq!(
        oxidenes::rom_library::read_rom_bytes(&linked_entry).unwrap(),
        single_rom
    );

    let _ = fs::remove_dir_all(root);
}

#[test]
fn centralized_rom_library_auto_links_stragglers_shows_origins_filters_by_origin_and_rescans_via_f5(
) {
    use oxidenes::metaos::{format_shelf_origin_banner, RomProvenance, ShelfEntry};

    // Part A: Unit validation of origin provenance formatting & origin-path search filtering
    let linked_nes = ShelfEntry {
        path: "/vault/alpha.nes".to_string(),
        display_title: "ALPHA HERO".to_string(),
        file_name: "alpha.nes".to_string(),
        source_folder: "NES".to_string(),
        origin_path: "~/Dropbox/Classic Collection/NES".to_string(),
        is_builtin: false,
        is_favorite: false,
        is_recent: false,
        provenance: RomProvenance::Symlink {
            target: PathBuf::from("/home/user/Dropbox/Classic Collection/NES/alpha.nes"),
            broken: false,
        },
        is_broken_link: false,
        is_zip: false,
        existing_slots: Vec::new(),
        mapper: Some(0),
        mirroring: Some("HORIZONTAL".to_string()),
        prg_kb: 32,
        chr_kb: 8,
        has_battery: false,
    };
    let linked_zip = ShelfEntry {
        path: "/vault/beta.nes.link".to_string(),
        display_title: "BETA ORB".to_string(),
        file_name: "beta.nes.link".to_string(),
        source_folder: "Downloads".to_string(),
        origin_path: "~/Downloads/retro_bundle_pack.zip".to_string(),
        is_builtin: false,
        is_favorite: false,
        is_recent: false,
        provenance: RomProvenance::Symlink {
            target: PathBuf::from("/home/user/Downloads/retro_bundle_pack.zip"),
            broken: false,
        },
        is_broken_link: false,
        is_zip: true,
        existing_slots: Vec::new(),
        mapper: Some(4),
        mirroring: Some("VERTICAL".to_string()),
        prg_kb: 128,
        chr_kb: 128,
        has_battery: true,
    };
    let broken_entry = ShelfEntry {
        provenance: RomProvenance::Symlink {
            target: PathBuf::from("/Volumes/USB/alpha.nes"),
            broken: true,
        },
        is_broken_link: true,
        origin_path: "/Volumes/USB".to_string(),
        ..linked_nes.clone()
    };

    let nes_banner = format_shelf_origin_banner(&linked_nes, 26);
    assert!(nes_banner.starts_with("FROM: "));
    assert!(nes_banner.chars().count() <= 26);
    assert!(nes_banner.contains("NES"));

    let zip_banner = format_shelf_origin_banner(&linked_zip, 26);
    assert!(zip_banner.starts_with("ZIP: "));
    assert!(zip_banner.chars().count() <= 26);
    assert!(zip_banner.ends_with(".ZIP"));

    let broken_banner = format_shelf_origin_banner(&broken_entry, 26);
    assert!(broken_banner.starts_with("BROKEN: "));
    assert!(broken_banner.chars().count() <= 26);

    let shelf = vec![linked_nes, linked_zip];
    assert_eq!(filter_shelf_entries(&shelf, "dropbox"), vec![0]);
    assert_eq!(filter_shelf_entries(&shelf, "retro_bundle"), vec![1]);

    // Part B: Headless E2E — non-ROM zips excluded, origin-path filtering selects vault symlink,
    // and pressing F5 (`menu:scan`) inside ROM LIBRARY links newly discovered $HOME ROMs and plays them.
    let root = temp_dir("central-library-f5");
    let fake_home = root.join("home");
    let dir_a = root.join("dir_alpha");
    let dir_b = root.join("dir_bravo");
    let empty_roots = root.join("empty_roots");
    let vault = root.join("vault");
    let saves = root.join("saves");
    fs::create_dir_all(fake_home.join("custom_stash")).unwrap();
    fs::create_dir_all(&dir_a).unwrap();
    fs::create_dir_all(&dir_b).unwrap();
    fs::create_dir_all(&empty_roots).unwrap();
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&saves).unwrap();

    let alpha_bytes = make_zero_page_marker_rom(1, 0, 0x21);
    let orb_bytes = make_zero_page_marker_rom(2, 4, 0x32);
    let delta_bytes = make_zero_page_marker_rom(1, 0, 0x67);
    fs::write(dir_a.join("alpha_cart.nes"), &alpha_bytes).unwrap();
    fs::write(
        dir_b.join("notes_only.zip"),
        build_test_zip(&[("readme.txt", b"notes", false)]),
    )
    .unwrap();
    fs::write(
        dir_b.join("bravo_pack.zip"),
        build_test_zip(&[("orb_bravo.nes", &orb_bytes, true)]),
    )
    .unwrap();

    let cfg_path = root.join("cfg.json");
    let cfg = EmulatorConfig {
        auto_discover_roms: true,
        watch_directories: vec![
            dir_a.to_string_lossy().to_string(),
            dir_b.to_string_lossy().to_string(),
        ],
        ..Default::default()
    };
    fs::write(&cfg_path, serde_json::to_string_pretty(&cfg).unwrap()).unwrap();

    // Open ROM Library, type "bravo" (origin folder name), quick-play with Right arrow -> boots orb_bravo.nes
    let r1_path = root.join("origin_filter_play.json");
    let out1 = Command::new(oxidenes_binary())
        .env("HOME", &fake_home)
        .env("USERPROFILE", &fake_home)
        .env("OXIDENES_VOLUMES_ROOT", "")
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_SAVES_DIR", &saves)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "22",
            "--input-script",
            "wait:1; tap:menu:down; tap:menu:down; tap:menu:enter; wait:2; tap:menu:type:bravo; wait:2; tap:menu:enter; wait:4",
            "--watch-ram",
            "0x0010",
            "--report-json",
        ])
        .arg(&r1_path)
        .output()
        .expect("run origin-filter quick-play in ROM Library");
    assert!(
        out1.status.success(),
        "origin-filter quick-play failed: {}",
        String::from_utf8_lossy(&out1.stderr)
    );
    let r1: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r1_path).unwrap()).unwrap();
    assert_eq!(r1.final_ui_state, "game");
    assert_eq!(r1.watched_memory.get("0x0010"), Some(&0x32));
    assert!(
        !vault.join("notes_only.zip").exists() && !vault.join("notes_only.nes.link").exists(),
        "non-ROM archive notes_only.zip must never be linked into vault"
    );

    // Now add delta_found.nes in an unconfigured custom folder under $HOME, open ROM Library,
    // press F5 (`menu:scan`), filter for "delta", and quick-play it!
    fs::write(fake_home.join("custom_stash/delta_found.nes"), &delta_bytes).unwrap();
    let cfg_manual_path = root.join("cfg_manual.json");
    let cfg_manual = EmulatorConfig {
        auto_discover_roms: false,
        ..Default::default()
    };
    fs::write(
        &cfg_manual_path,
        serde_json::to_string_pretty(&cfg_manual).unwrap(),
    )
    .unwrap();

    let r2_path = root.join("f5_scan_play.json");
    let out2 = Command::new(oxidenes_binary())
        .env("HOME", &fake_home)
        .env("USERPROFILE", &fake_home)
        .env("OXIDENES_VOLUMES_ROOT", "")
        .env_remove("OXIDENES_DISCOVERY_ROOTS")
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_SAVES_DIR", &saves)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_manual_path)
        .args([
            "--frames",
            "24",
            "--input-script",
            "wait:1; tap:menu:down; tap:menu:down; tap:menu:enter; wait:1; tap:menu:scan; wait:2; tap:menu:type:delta; wait:2; tap:menu:enter; wait:4",
            "--watch-ram",
            "0x0010",
            "--report-json",
        ])
        .arg(&r2_path)
        .output()
        .expect("run F5 scan inside ROM Library");
    assert!(
        out2.status.success(),
        "F5 scan inside ROM Library failed: {}",
        String::from_utf8_lossy(&out2.stderr)
    );
    let r2: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r2_path).unwrap()).unwrap();
    assert_eq!(r2.final_ui_state, "game");
    assert_eq!(r2.watched_memory.get("0x0010"), Some(&0x67));
    let delta_vault = ["delta_found.nes", "delta_found.nes.link"]
        .into_iter()
        .map(|n| vault.join(n))
        .find(|p| fs::symlink_metadata(p).is_ok())
        .expect("F5 scan inside ROM Library should symlink delta_found.nes into central vault");
    assert_eq!(
        oxidenes::rom_library::read_rom_bytes(&delta_vault).unwrap(),
        delta_bytes
    );

    let _ = fs::remove_dir_all(root);
}

#[test]
fn metaos_virtual_keyboard_controller_only_filters_and_launches_rom() {
    let root = temp_dir("vkb-controller-only");
    let roms_dir = root.join("roms");
    let saves_dir = root.join("saves");
    let vault = root.join("vault");
    let empty_roots = root.join("empty_roots");
    fs::create_dir_all(&roms_dir).unwrap();
    fs::create_dir_all(&saves_dir).unwrap();
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&empty_roots).unwrap();

    fs::write(
        roms_dir.join("alpha_quest.nes"),
        make_zero_page_marker_rom(1, 0, 0x11),
    )
    .unwrap();
    fs::write(
        roms_dir.join("zeta_star.nes"),
        make_zero_page_marker_rom(1, 0, 0x77),
    )
    .unwrap();

    let config_path = root.join("config.json");
    write_test_config(&config_path, Some(&roms_dir));

    // 1. Open ALL GAMES, press Up + Enter on SEARCH: to open 1980s VKB, D-Pad to 'Z' (row 2, col 5),
    //    tap Confirm, and capture cabinet PNG with the 1980s virtual keyboard open.
    let vkb_png = root.join("vkb_cabinet.png");
    let out_vkb = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "34",
            "--input-script",
            "wait:2; tap:menu:down; tap:menu:down; tap:menu:enter; wait:1; tap:menu:up; tap:menu:enter; tap:menu:down; tap:menu:down; tap:menu:right; tap:menu:right; tap:menu:right; tap:menu:right; tap:menu:right; tap:menu:enter; wait:2",
            "--render-mode",
            "cabinet",
            "--screenshot",
        ])
        .arg(&vkb_png)
        .output()
        .expect("render 1980s VKB cabinet screenshot");
    assert!(
        out_vkb.status.success(),
        "VKB render failed: stderr={}",
        String::from_utf8_lossy(&out_vkb.stderr)
    );
    let (vw, vh, vpixels) =
        decode_png_rgb(&fs::read(&vkb_png).unwrap()).expect("decode vkb cabinet png");
    assert_eq!((vw, vh), (1092, 880));
    assert!(vpixels.iter().any(|&p| (p & 0x00FF_FFFF) != 0));

    // 2. Continue using D-Pad ONLY to hit END (row 4, col 4) and launch filtered zeta_star.nes
    let launch_report_path = root.join("vkb_launch.json");
    let out_launch = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "52",
            "--input-script",
            "wait:2; tap:menu:down; tap:menu:down; tap:menu:enter; wait:1; tap:menu:up; tap:menu:enter; tap:menu:down; tap:menu:down; tap:menu:right; tap:menu:right; tap:menu:right; tap:menu:right; tap:menu:right; tap:menu:enter; tap:menu:down; tap:menu:down; tap:menu:right; tap:menu:right; tap:menu:enter; wait:1; tap:menu:enter; wait:4",
            "--watch-ram",
            "0x0010",
            "--report-json",
        ])
        .arg(&launch_report_path)
        .output()
        .expect("launch ROM filtered solely via 1980s VKB");
    assert!(
        out_launch.status.success(),
        "VKB controller-only launch failed: stderr={}",
        String::from_utf8_lossy(&out_launch.stderr)
    );

    let report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&launch_report_path).unwrap()).unwrap();
    assert_eq!(report.final_ui_state, "game");
    assert_eq!(report.watched_memory.get("0x0010"), Some(&0x77));
    assert!(
        report.rom_label.contains("zeta_star"),
        "expected zeta_star.nes after VKB 'Z' filter, got {}",
        report.rom_label
    );

    let _ = fs::remove_dir_all(root);
}

#[test]
fn headless_quicksave_quickload_and_pause_eject_work() {
    let root = temp_dir("quicksave-pause-eject");
    let saves_dir = root.join("saves");
    let vault = root.join("vault");
    let empty_roots = root.join("empty_roots");
    fs::create_dir_all(&saves_dir).unwrap();
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&empty_roots).unwrap();
    let config_path = root.join("config.json");
    write_test_config(&config_path, None);

    // 1. Boot OXIDE RUNNER, move right, quick save, keep moving right, quick load back, and verify
    //    both quick-save file creation and successful load + state transition.
    let save_report_path = root.join("quicksave_report.json");
    let out_qs = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--test-game", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "40",
            "--input-script",
            "wait:15; tap:start; wait:4; hold:6:right; tap:menu:quicksave; hold:6:right; tap:menu:quickload; wait:5",
            "--report-json",
        ])
        .arg(&save_report_path)
        .output()
        .expect("run headless quicksave/quickload test");
    assert!(
        out_qs.status.success(),
        "headless quicksave/quickload failed: stderr={}",
        String::from_utf8_lossy(&out_qs.stderr)
    );
    let qs_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&save_report_path).unwrap()).unwrap();
    assert_eq!(qs_report.final_ui_state, "game");
    assert_eq!(
        oxidenes::metaos::discover_save_slots(&saves_dir, TEST_GAME_VIRTUAL_PATH),
        vec![1],
        "expected quick save to create slot 1 for TEST_GAME_VIRTUAL_PATH"
    );
    let slot1 = oxidenes::metaos::save_state_slot_path(&saves_dir, TEST_GAME_VIRTUAL_PATH, 1)
        .expect("slot 1 path");
    assert!(
        slot1.exists(),
        "expected slot 1 .state file at {}",
        slot1.display()
    );

    // 2. Open Pause Menu -> Up wraps to Eject Cartridge (last item) -> Confirm returns to MetaOS Home
    let eject_report_path = root.join("pause_eject_report.json");
    let out_eject = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--test-game", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "20",
            "--input-script",
            "wait:4; tap:menu:pause; wait:1; tap:menu:up; wait:1; tap:menu:enter; wait:2",
            "--report-json",
        ])
        .arg(&eject_report_path)
        .output()
        .expect("run headless pause eject test");
    assert!(
        out_eject.status.success(),
        "headless pause eject failed: stderr={}",
        String::from_utf8_lossy(&out_eject.stderr)
    );
    let eject_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&eject_report_path).unwrap()).unwrap();
    assert_eq!(eject_report.final_ui_state, "menu:home");

    let _ = fs::remove_dir_all(root);
}

#[test]
fn dumb_kid_six_year_old_intuitive_navigation_and_tv_buttons_suite() {
    let root = temp_dir("dumb-kid-suite");
    let roms_dir = root.join("roms");
    let saves_dir = root.join("saves");
    let vault = root.join("vault");
    let empty_roots = root.join("empty_roots");
    fs::create_dir_all(&roms_dir).unwrap();
    fs::create_dir_all(&saves_dir).unwrap();
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&empty_roots).unwrap();

    fs::write(
        roms_dir.join("galaxy_kid.nes"),
        make_zero_page_marker_rom(1, 0, 0x5A),
    )
    .unwrap();
    let cfg_path = root.join("config.json");
    write_test_config(&cfg_path, Some(&roms_dir));

    // A. 2-button SELECT + A only flow:
    //    Home(0: OXIDE RUNNER) -> SELECT -> Home(1: OXIDE 3D) -> SELECT -> Home(2: ALL GAMES) -> A ->
    //    Shelf(0: OXIDE 3D) -> SELECT -> Shelf(1: OXIDE RUNNER) -> SELECT -> Shelf(2: galaxy_kid) -> A -> launches straight into game!
    let r_sel_play = root.join("sel_play.json");
    let out_a = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "26",
            "--input-script",
            "wait:2; tap:menu:select; tap:menu:select; tap:menu:a; wait:2; tap:menu:select; tap:menu:select; tap:menu:a; wait:4",
            "--watch-ram",
            "0x0010",
            "--report-json",
        ])
        .arg(&r_sel_play)
        .output()
        .expect("run 2-button SELECT+A flow");
    assert!(
        out_a.status.success(),
        "2-button SELECT+A flow failed: {}",
        String::from_utf8_lossy(&out_a.stderr)
    );
    let rep_a: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r_sel_play).unwrap()).unwrap();
    assert_eq!(rep_a.final_ui_state, "game");
    assert_eq!(rep_a.watched_memory.get("0x0010"), Some(&0x5A));
    assert!(rep_a.rom_label.contains("galaxy_kid"));

    // B. No accidental VKB on D-Pad Left; X (menu:vkb) toggles VKB cleanly open and closed
    write_test_config(&cfg_path, Some(&roms_dir));
    let r_no_left_vkb = root.join("no_left_vkb.json");
    let out_b = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "30",
            "--input-script",
            "wait:2; tap:menu:down; tap:menu:down; tap:menu:a; wait:2; tap:menu:select; tap:menu:select; tap:menu:left; tap:menu:vkb; tap:menu:vkb; tap:menu:a; wait:4",
            "--watch-ram",
            "0x0010",
            "--report-json",
        ])
        .arg(&r_no_left_vkb)
        .output()
        .expect("run no accidental Left VKB test");
    assert!(
        out_b.status.success(),
        "no accidental Left VKB failed: {}",
        String::from_utf8_lossy(&out_b.stderr)
    );
    let rep_b: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r_no_left_vkb).unwrap()).unwrap();
    assert_eq!(rep_b.final_ui_state, "game");
    assert_eq!(rep_b.watched_memory.get("0x0010"), Some(&0x5A));

    // C. Smart Save-Resume: create save state -> PWR eject -> reopen ALL GAMES ->
    //    first A opens Ready-to-Play Resume screen, second A resumes into game
    write_test_config(&cfg_path, Some(&roms_dir));
    let r_create_save = root.join("create_save.json");
    let out_c1 = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "30",
            "--input-script",
            "wait:1; tap:menu:select; tap:menu:select; tap:menu:a; wait:2; tap:menu:select; tap:menu:select; tap:menu:a; wait:4; tap:menu:quicksave; wait:1; tap:menu:eject; wait:2",
            "--report-json",
        ])
        .arg(&r_create_save)
        .output()
        .expect("create save and eject");
    assert!(out_c1.status.success());
    let rep_c1: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r_create_save).unwrap()).unwrap();
    assert_eq!(rep_c1.final_ui_state, "menu:home");

    write_test_config(&cfg_path, Some(&roms_dir));
    let r_resume_prompt = root.join("resume_prompt.json");
    let out_c2 = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "26",
            "--input-script",
            "wait:1; tap:menu:down; tap:menu:down; tap:menu:a; wait:2; tap:menu:down; tap:menu:down; tap:menu:a; wait:2",
            "--report-json",
        ])
        .arg(&r_resume_prompt)
        .output()
        .expect("verify A opens Resume screen when save exists");
    assert!(out_c2.status.success());
    let rep_c2: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r_resume_prompt).unwrap()).unwrap();
    assert_eq!(rep_c2.final_ui_state, "menu:cartridge_inspector");

    write_test_config(&cfg_path, Some(&roms_dir));
    let r_resume_go = root.join("resume_go.json");
    let out_c3 = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "30",
            "--input-script",
            "wait:1; tap:menu:down; tap:menu:down; tap:menu:a; wait:2; tap:menu:down; tap:menu:down; tap:menu:a; wait:2; tap:menu:a; wait:3",
            "--watch-ram",
            "0x0010",
            "--report-json",
        ])
        .arg(&r_resume_go)
        .output()
        .expect("verify second A resumes saved game");
    assert!(out_c3.status.success());
    let rep_c3: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r_resume_go).unwrap()).unwrap();
    assert_eq!(rep_c3.final_ui_state, "game");
    assert_eq!(rep_c3.watched_memory.get("0x0010"), Some(&0x5A));

    // D. Wrap-around Up/Down across Home and Settings
    write_test_config(&cfg_path, Some(&roms_dir));
    let r_wrap = root.join("wrap.json");
    let out_d = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "20",
            "--input-script",
            "wait:1; tap:menu:up; tap:menu:a; wait:1; tap:menu:up; tap:menu:a; wait:1; tap:menu:down; tap:menu:up; tap:menu:a; wait:2",
            "--report-json",
        ])
        .arg(&r_wrap)
        .output()
        .expect("run wrap-around navigation test");
    assert!(out_d.status.success());
    let rep_d: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r_wrap).unwrap()).unwrap();
    assert_eq!(rep_d.final_ui_state, "menu:settings");

    // E. Quick-tap Start+Select opens Pause menu (and Up+A ejects to Home)
    let r_tap_pause = root.join("tap_pause.json");
    let out_e = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--test-game", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "20",
            "--input-script",
            "wait:4; hold:4:start+select; wait:2; tap:menu:up; tap:menu:a; wait:2",
            "--report-json",
        ])
        .arg(&r_tap_pause)
        .output()
        .expect("run quick-tap Start+Select pause test");
    assert!(out_e.status.success());
    let rep_e: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r_tap_pause).unwrap()).unwrap();
    assert_eq!(rep_e.final_ui_state, "menu:home");

    // F1. Physical TV AV button cycles VideoFilterPreset everywhere without pausing game or hijacking Menu
    write_test_config(&cfg_path, Some(&roms_dir));
    let r_av_game = root.join("av_game.json");
    let out_f1_game = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--test-game", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "10",
            "--input-script",
            "wait:4; tap:menu:av; wait:2",
            "--report-json",
        ])
        .arg(&r_av_game)
        .output()
        .expect("run TV AV filter cycle game test");
    assert!(out_f1_game.status.success());
    let rep_f1_game: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r_av_game).unwrap()).unwrap();
    assert_eq!(rep_f1_game.final_ui_state, "game");
    let cfg_after_game: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&cfg_path).unwrap()).unwrap();
    assert_eq!(cfg_after_game["crt_config"]["signal_mode"], "rf_channel3");

    let r_av_menu = root.join("av_menu.json");
    let out_f1_menu = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "8",
            "--input-script",
            "wait:2; tap:menu:av; wait:2",
            "--report-json",
        ])
        .arg(&r_av_menu)
        .output()
        .expect("run TV AV filter cycle menu test");
    assert!(out_f1_menu.status.success());
    let rep_f1_menu: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r_av_menu).unwrap()).unwrap();
    assert_eq!(rep_f1_menu.final_ui_state, "menu:home");
    let cfg_after_menu: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&cfg_path).unwrap()).unwrap();
    assert_eq!(cfg_after_menu["crt_config"]["signal_mode"], "s_video");

    // F1b. --crt-preset CLI override preserves disk config on unrelated save,
    //      and tap:menu:preset cycles LivingRoom89 -> Trinitron90 and persists.
    write_test_config(&cfg_path, Some(&roms_dir));
    let r_preset_cli = root.join("preset_cli.json");
    let out_f1b_cli = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args([
            "--headless",
            "--headless-menu",
            "--crt-preset",
            "trinitron-90",
            "--config",
        ])
        .arg(&cfg_path)
        .args([
            "--frames",
            "8",
            "--input-script",
            "wait:2; tap:menu:vol-; wait:2",
            "--report-json",
        ])
        .arg(&r_preset_cli)
        .output()
        .expect("run --crt-preset CLI override isolation test");
    assert!(out_f1b_cli.status.success());
    let cfg_after_cli: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&cfg_path).unwrap()).unwrap();
    assert_eq!(cfg_after_cli["audio_volume"], 95);
    assert_eq!(cfg_after_cli["last_crt_screen_preset"], "living_room89");
    assert_eq!(cfg_after_cli["crt_config"]["signal_mode"], "ntsc_composite");

    let r_preset_tap = root.join("preset_tap.json");
    let out_f1b_tap = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "8",
            "--input-script",
            "wait:2; tap:menu:preset; wait:2",
            "--report-json",
        ])
        .arg(&r_preset_tap)
        .output()
        .expect("run tap:menu:preset cycle test");
    assert!(out_f1b_tap.status.success());
    let cfg_after_preset: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&cfg_path).unwrap()).unwrap();
    assert_eq!(cfg_after_preset["last_crt_screen_preset"], "trinitron90");
    assert_eq!(cfg_after_preset["crt_config"]["signal_mode"], "s_video");
    assert_eq!(
        cfg_after_preset["crt_config"]["mask_mode"],
        "ApertureGrille"
    );

    // F2. Physical TV PWR on Home enters CRT Standby (smoked glass + 3D upper-left softbox + ruby-red LED),
    //     and non-Power inputs (menu:a / A) do NOT wake the TV.
    write_test_config(&cfg_path, Some(&roms_dir));
    let standby_png = root.join("tv_standby.png");
    let r_standby = root.join("tv_standby.json");
    let out_f2 = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "24",
            "--input-script",
            "wait:2; tap:menu:pwr; wait:17; tap:menu:a; tap:a",
            "--render-mode",
            "cabinet",
            "--screenshot",
        ])
        .arg(&standby_png)
        .arg("--report-json")
        .arg(&r_standby)
        .output()
        .expect("run TV PWR standby screenshot test");
    assert!(out_f2.status.success());
    let (sw, sh, spx) = decode_png_rgb(&fs::read(&standby_png).unwrap()).unwrap();
    assert_eq!((sw, sh), (1092, 880));
    let rgb_sum = |px: u32| ((px >> 16) & 0xFF) + ((px >> 8) & 0xFF) + (px & 0xFF);
    let center_px = spx[440 * 1092 + 546];
    let center_sum = rgb_sum(center_px);
    assert!(
        (45..=125).contains(&center_sum),
        "expected smoked dark-charcoal CRT center after collapse in standby, got 0x{center_px:06X} (sum={center_sum})"
    );
    let ul_crown_px = spx[84 * 1092 + 360];
    let ul_crown_sum = rgb_sum(ul_crown_px);
    let ul_mid_px = spx[175 * 1092 + 280];
    let ul_mid_sum = rgb_sum(ul_mid_px);
    assert!(
        ul_crown_sum > center_sum + 75 && ul_mid_sum > center_sum + 30,
        "expected 3D upper-left softbox reflection in standby (crown=0x{ul_crown_px:06X}/{ul_crown_sum}, mid=0x{ul_mid_px:06X}/{ul_mid_sum}, center=0x{center_px:06X}/{center_sum})"
    );
    let (led_x, led_y) =
        oxidenes::tv_cabinet::tv_cabinet_layout(oxidenes::config::TvCabinetTheme::CharcoalXbr1990)
            .led_center;
    let red_led = spx[led_y * 1092 + led_x];
    let (lr, lg, lb) = (
        (red_led >> 16) & 0xFF,
        (red_led >> 8) & 0xFF,
        red_led & 0xFF,
    );
    assert!(
        lr > lg + 80 && lr > lb + 80,
        "expected ruby-red standby LED at ({led_x},{led_y}) even after pressing A, got 0x{red_led:06X}"
    );

    // F3. Pressing TV PWR a second time wakes back to Home (green LED restored)
    write_test_config(&cfg_path, Some(&roms_dir));
    let wake_png = root.join("tv_wake.png");
    let r_wake = root.join("tv_wake.json");
    let out_f3 = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "30",
            "--input-script",
            "wait:2; tap:menu:pwr; wait:17; tap:menu:pwr; wait:6",
            "--render-mode",
            "cabinet",
            "--screenshot",
        ])
        .arg(&wake_png)
        .arg("--report-json")
        .arg(&r_wake)
        .output()
        .expect("run TV standby wake test");
    assert!(out_f3.status.success());
    let rep_f3: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r_wake).unwrap()).unwrap();
    assert_eq!(
        rep_f3.final_ui_state, "menu:home",
        "second PWR press must wake back to Home"
    );
    let (_, _, wpx) = decode_png_rgb(&fs::read(&wake_png).unwrap()).unwrap();
    let green_led = wpx[led_y * 1092 + led_x];
    let (wr, wg, _wb) = (
        (green_led >> 16) & 0xFF,
        (green_led >> 8) & 0xFF,
        green_led & 0xFF,
    );
    assert!(
        wg > wr + 60,
        "expected green power LED restored on wake at ({led_x},{led_y}), got 0x{green_led:06X}"
    );

    // F4. Physical TV PWR mid-game enters standby without ejecting, and second PWR resumes game
    let game_standby_png = root.join("game_standby.png");
    let r_game_standby = root.join("game_standby.json");
    let out_f4a = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--test-game", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "26",
            "--input-script",
            "wait:4; tap:menu:pwr; wait:17; tap:a",
            "--render-mode",
            "cabinet",
            "--screenshot",
        ])
        .arg(&game_standby_png)
        .arg("--report-json")
        .arg(&r_game_standby)
        .output()
        .expect("run mid-game TV PWR standby test");
    assert!(out_f4a.status.success());
    let rep_f4a: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r_game_standby).unwrap()).unwrap();
    assert_eq!(rep_f4a.final_ui_state, "game");
    let (_, _, gspx) = decode_png_rgb(&fs::read(&game_standby_png).unwrap()).unwrap();
    let g_red = gspx[led_y * 1092 + led_x];
    assert!(
        ((g_red >> 16) & 0xFF) > ((g_red >> 8) & 0xFF) + 80,
        "expected ruby-red standby LED mid-game at ({led_x},{led_y}), got 0x{g_red:06X}"
    );

    let game_resume_png = root.join("game_resume.png");
    let r_game_resume = root.join("game_resume.json");
    let out_f4b = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--test-game", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "32",
            "--input-script",
            "wait:4; tap:menu:pwr; wait:17; tap:menu:pwr; wait:6",
            "--render-mode",
            "cabinet",
            "--screenshot",
        ])
        .arg(&game_resume_png)
        .arg("--report-json")
        .arg(&r_game_resume)
        .output()
        .expect("run mid-game TV PWR resume test");
    assert!(out_f4b.status.success());
    let rep_f4b: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&r_game_resume).unwrap()).unwrap();
    assert_eq!(rep_f4b.final_ui_state, "game");
    let (_, _, grpx) = decode_png_rgb(&fs::read(&game_resume_png).unwrap()).unwrap();
    let g_green = grpx[led_y * 1092 + led_x];
    assert!(
        ((g_green >> 8) & 0xFF) > ((g_green >> 16) & 0xFF) + 60,
        "expected green power LED restored on mid-game wake at ({led_x},{led_y}), got 0x{g_green:06X}"
    );

    let _ = fs::remove_dir_all(root);
}

#[test]
fn headless_home_launches_oxide_3d_directly_and_lr_saves_loads_anytime() {
    use oxidenes::three_d_demo::THREE_D_DEMO_VIRTUAL_PATH;

    let root = temp_dir("home-oxide3d-and-lr-state");
    let saves_dir = root.join("saves");
    let vault = root.join("vault");
    let empty_roots = root.join("empty_roots");
    fs::create_dir_all(&saves_dir).unwrap();
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&empty_roots).unwrap();

    let cfg_path = root.join("config.json");
    write_test_config(&cfg_path, None);

    // 1. Launch OXIDE 3D directly from MetaOS Home (row 1: Down + Enter) and press R (menu:r)
    //    to save slot 1 while rendering the dark space 3D wireframe cabinet.
    let oxide3d_png = root.join("oxide3d_cabinet.png");
    let oxide3d_report_path = root.join("oxide3d_report.json");
    let out_3d = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg_path)
        .args([
            "--frames",
            "16",
            "--input-script",
            "wait:1; tap:menu:down; tap:menu:enter; wait:6; tap:menu:r; wait:3",
            "--render-mode",
            "cabinet",
            "--screenshot",
        ])
        .arg(&oxide3d_png)
        .arg("--report-json")
        .arg(&oxide3d_report_path)
        .output()
        .expect("launch OXIDE 3D directly from MetaOS Home");
    assert!(
        out_3d.status.success(),
        "Home -> PLAY OXIDE 3D failed: {}",
        String::from_utf8_lossy(&out_3d.stderr)
    );
    let rep_3d: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&oxide3d_report_path).unwrap()).unwrap();
    assert_eq!(rep_3d.final_ui_state, "game");
    assert!(
        rep_3d.rom_label.contains("OXIDE 3D"),
        "expected OXIDE 3D rom_label, got {}",
        rep_3d.rom_label
    );
    assert_eq!(
        oxidenes::metaos::discover_save_slots(&saves_dir, THREE_D_DEMO_VIRTUAL_PATH),
        vec![1],
        "pressing R in OXIDE 3D must create save slot 1"
    );
    let (cw, ch, cpixels) =
        decode_png_rgb(&fs::read(&oxide3d_png).unwrap()).expect("decode OXIDE 3D cabinet png");
    assert_eq!((cw, ch), (1092, 880));
    assert!(cpixels.iter().any(|&p| (p & 0x00FF_FFFF) != 0));

    // 2. Build a tiny NMI frame-counter ROM ($0010 increments once per VBlank), save early with R,
    //    advance 24 frames, open Pause, and press L while paused to restore the early state & unpause.
    let mut counter_rom = make_ines_rom(1, 1, 0, 0x00);
    let prg = 16usize;
    // $C000 Reset: LDA #$00; STA $0010; LDA #$80; STA $2000; loop: JMP $C009
    let code: [u8; 16] = [
        0xA9, 0x00, // LDA #$00
        0x85, 0x10, // STA $0010
        0xA9, 0x80, // LDA #$80
        0x8D, 0x00, 0x20, // STA $2000 (enable NMI)
        0x4C, 0x09, 0xC0, // JMP $C009
        // $C00C NMI: INC $0010; RTI
        0xE6, 0x10, // INC $0010
        0x40, // RTI
        0xEA,
    ];
    counter_rom[prg..prg + code.len()].copy_from_slice(&code);
    // NMI vector ($FFFA/$FFFB) -> $C00C; Reset vector ($FFFC/$FFFD) -> $C000
    counter_rom[prg + 0x3FFA] = 0x0C;
    counter_rom[prg + 0x3FFB] = 0xC0;
    counter_rom[prg + 0x3FFC] = 0x00;
    counter_rom[prg + 0x3FFD] = 0xC0;

    let counter_path = root.join("nmi_counter.nes");
    fs::write(&counter_path, &counter_rom).unwrap();
    let lr_report_path = root.join("lr_anytime_report.json");
    let out_lr = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .arg("--headless")
        .arg(&counter_path)
        .arg("--config")
        .arg(&cfg_path)
        .args([
            "--frames",
            "38",
            "--input-script",
            "wait:4; tap:menu:pad_r; wait:24; tap:menu:pause; wait:2; tap:menu:pad_l; wait:2",
            "--watch-ram",
            "0x0010",
            "--report-json",
        ])
        .arg(&lr_report_path)
        .output()
        .expect("run R save + Pause + L load test");
    assert!(
        out_lr.status.success(),
        "R save + L load while paused failed: {}",
        String::from_utf8_lossy(&out_lr.stderr)
    );
    let rep_lr: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&lr_report_path).unwrap()).unwrap();
    assert_eq!(
        rep_lr.final_ui_state, "game",
        "pressing L while paused must restore state and unpause back to gameplay"
    );
    let counter_val = *rep_lr.watched_memory.get("0x0010").expect("watched 0x0010");
    assert!(
        (3..=12).contains(&counter_val),
        "expected 0x0010 restored to early saved count (~5..8) instead of ~32, got {counter_val}"
    );

    // 3. Verify unpaused `tap:menu:pad_l` and `tap:menu:l` are inert during live gameplay
    //    (pause-only load state), while SubMenu::FileBrowser still links ROMs with `l`.
    let pad_l_unpaused_report = root.join("pad_l_unpaused_report.json");
    let out_pad_l_unpaused = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .arg("--headless")
        .arg(&counter_path)
        .arg("--config")
        .arg(&cfg_path)
        .args([
            "--frames",
            "28",
            "--input-script",
            "wait:24; tap:menu:pad_l; wait:2",
            "--watch-ram",
            "0x0010",
            "--report-json",
        ])
        .arg(&pad_l_unpaused_report)
        .output()
        .expect("run unpaused menu:pad_l safety test");
    assert!(out_pad_l_unpaused.status.success());
    let rep_pad_l_unpaused: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&pad_l_unpaused_report).unwrap()).unwrap();
    assert_eq!(rep_pad_l_unpaused.final_ui_state, "game");
    let pad_l_unpaused_val = *rep_pad_l_unpaused
        .watched_memory
        .get("0x0010")
        .expect("watched 0x0010");
    assert!(
        pad_l_unpaused_val >= 20,
        "expected unpaused menu:pad_l to stay inert and keep counter advancing, got {pad_l_unpaused_val}"
    );

    let menu_l_game_report = root.join("menu_l_game_report.json");
    let out_menu_l_game = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .arg("--headless")
        .arg(&counter_path)
        .arg("--config")
        .arg(&cfg_path)
        .args([
            "--frames",
            "28",
            "--input-script",
            "wait:24; tap:menu:l; wait:2",
            "--watch-ram",
            "0x0010",
            "--report-json",
        ])
        .arg(&menu_l_game_report)
        .output()
        .expect("run unpaused menu:l safety test");
    assert!(out_menu_l_game.status.success());
    let rep_l_game: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&menu_l_game_report).unwrap()).unwrap();
    assert_eq!(rep_l_game.final_ui_state, "game");
    let l_game_val = *rep_l_game
        .watched_memory
        .get("0x0010")
        .expect("watched 0x0010");
    assert!(
        l_game_val >= 20,
        "expected unpaused menu:l to stay inert and keep counter advancing, got {l_game_val}"
    );

    let browse_dir = root.join("browse_roms");
    fs::create_dir_all(&browse_dir).unwrap();
    let browse_rom = browse_dir.join("legacy_link_l.nes");
    fs::write(&browse_rom, make_zero_page_marker_rom(1, 0, 0x3C)).unwrap();
    let browse_cfg_path = root.join("browse_cfg.json");
    write_test_config(&browse_cfg_path, Some(&browse_dir));
    let browse_report_path = root.join("browse_menu_l.json");
    let out_browse_l = Command::new(oxidenes_binary())
        .env("OXIDENES_SAVES_DIR", &saves_dir)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&browse_cfg_path)
        .args([
            "--frames",
            "18",
            "--input-script",
            "wait:2; tap:menu:down; tap:menu:down; tap:menu:down; tap:menu:down; tap:menu:enter; wait:2; tap:menu:l; wait:2",
            "--report-json",
        ])
        .arg(&browse_report_path)
        .output()
        .expect("run menu:l inside SubMenu::FileBrowser");
    assert!(
        out_browse_l.status.success(),
        "menu:l inside FileBrowser failed: {}",
        String::from_utf8_lossy(&out_browse_l.stderr)
    );
    let rep_browse_l: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&browse_report_path).unwrap()).unwrap();
    assert_eq!(rep_browse_l.final_ui_state, "menu:file_browser");
    assert!(
        fs::symlink_metadata(vault.join("legacy_link_l.nes")).is_ok()
            || fs::symlink_metadata(vault.join("legacy_link_l.nes.link")).is_ok(),
        "menu:l inside SubMenu::FileBrowser must link selected ROM into vault"
    );

    let _ = fs::remove_dir_all(root);
}
