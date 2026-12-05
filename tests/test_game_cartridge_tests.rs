use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use oxidenes::cartridge::Cartridge;
use oxidenes::headless::HeadlessRunReport;

fn make_temp_dir(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "oxidenes_test_game_{prefix}_{}_{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_oxidenes")
}

#[test]
fn test_game_title_boots_and_renders_clean_frame() {
    let tmp = make_temp_dir("title");
    let shot = tmp.join("title_cabinet.png");
    let report_path = tmp.join("title.json");

    let output = Command::new(bin_path())
        .args([
            "--headless",
            "--test-game",
            "--frames",
            "15",
            "--render-mode",
            "cabinet",
            "--screenshot",
            shot.to_str().unwrap(),
            "--watch-ram",
            "0x0010..=0x0024",
            "--report-json",
            report_path.to_str().unwrap(),
            "--quiet",
        ])
        .output()
        .expect("run headless oxidenes --test-game");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let report: HeadlessRunReport =
        serde_json::from_slice(&fs::read(&report_path).unwrap()).unwrap();
    assert_eq!(report.mode, "game");
    assert_eq!(report.mapper_id, Some(0));
    assert!(report.has_battery);
    assert_eq!(report.watched_memory.get("0x0010").copied(), Some(0));
    assert_eq!(report.watched_memory.get("0x0011").copied(), Some(0));
    assert!(shot.exists());
    assert!(report.screenshots[0].stats.non_black_pixels > 10_000);
    assert!(report.screenshots[0].stats.unique_colors_sampled >= 4);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_game_gameplay_collects_coin_jumps_moves_camera_and_persists_sram() {
    let tmp = make_temp_dir("gameplay_sram");
    let sram = tmp.join("oxide_runner.srm");
    let report1_path = tmp.join("run1.json");
    let report2_path = tmp.join("run2.json");

    // Run 1: boot title -> start gameplay -> run right past first coin, jump onto platform, pause toggle
    let out1 = Command::new(bin_path())
        .args([
            "--headless",
            "--test-game",
            "--frames",
            "75",
            "--input-script",
            "wait:8; tap:start; wait:8; hold:28:right; hold:4:a+right; hold:12:right; wait:6; tap:start; wait:4",
            "--sram-path",
            sram.to_str().unwrap(),
            "--watch-ram",
            "0x0010..=0x0024,0x6000..=0x6007",
            "--report-json",
            report1_path.to_str().unwrap(),
            "--quiet",
        ])
        .output()
        .expect("run gameplay test");
    assert!(
        out1.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out1.stderr)
    );

    let r1: HeadlessRunReport = serde_json::from_slice(&fs::read(&report1_path).unwrap()).unwrap();
    assert_eq!(r1.watched_memory.get("0x0010").copied(), Some(1));
    assert!(
        r1.watched_memory.get("0x001E").copied().unwrap_or(0) >= 1,
        "expected >= 1 coin collected, got {:?}",
        r1.watched_memory
    );
    let score1 = r1.watched_memory.get("0x001C").copied().unwrap_or(0);
    assert!(
        score1 >= 10,
        "expected score >= 10, got {:?}",
        r1.watched_memory
    );
    assert_eq!(r1.watched_memory.get("0x0020").copied(), Some(1)); // paused
    assert_eq!(r1.watched_memory.get("0x0024").copied(), Some(score1)); // high score mirror
    assert_eq!(r1.watched_memory.get("0x6000").copied(), Some(b'O'));
    assert_eq!(r1.watched_memory.get("0x6001").copied(), Some(b'X'));
    assert_eq!(r1.watched_memory.get("0x6002").copied(), Some(b'H'));
    assert_eq!(r1.watched_memory.get("0x6003").copied(), Some(b'I'));
    assert_eq!(r1.watched_memory.get("0x6006").copied(), Some(1)); // boot_count = 1
    assert!(r1.audio.non_zero_samples > 0);
    assert!(r1.audio.rms > 0.001);
    assert!(sram.exists(), "expected battery SRAM file to be saved");

    // Run 2: reload same SRAM -> boot_count increments to 2 and high_score persists
    let out2 = Command::new(bin_path())
        .args([
            "--headless",
            "--test-game",
            "--frames",
            "15",
            "--sram-path",
            sram.to_str().unwrap(),
            "--watch-ram",
            "0x0024,0x6004..=0x6007",
            "--report-json",
            report2_path.to_str().unwrap(),
            "--quiet",
        ])
        .output()
        .expect("run second boot with persisted SRAM");
    assert!(out2.status.success());

    let r2: HeadlessRunReport = serde_json::from_slice(&fs::read(&report2_path).unwrap()).unwrap();
    assert_eq!(r2.watched_memory.get("0x0024").copied(), Some(score1));
    assert_eq!(r2.watched_memory.get("0x6004").copied(), Some(score1));
    assert_eq!(r2.watched_memory.get("0x6006").copied(), Some(2));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_game_navigates_all_four_hardware_test_rooms_and_exports_valid_rom() {
    let tmp = make_temp_dir("rooms_and_export");
    let exported_rom = tmp.join("nested").join("oxide_runner.nes");

    let export_out = Command::new(bin_path())
        .args([
            "--export-test-rom",
            exported_rom.to_str().unwrap(),
            "--quiet",
        ])
        .output()
        .expect("export test rom");
    assert!(
        export_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&export_out.stderr)
    );
    let exported_bytes = fs::read(&exported_rom).expect("read exported ROM");
    assert_eq!(exported_bytes.len(), 16 + 32 * 1024 + 8 * 1024);
    assert_eq!(exported_bytes, oxidenes::test_game::build_test_game_rom());
    assert!(Cartridge::new(&exported_bytes).is_ok());

    let scripts = [
        (2u8, "wait:8; tap:down; wait:2; tap:a; wait:8; hold:20:right"),
        (
            3u8,
            "wait:8; tap:down; wait:2; tap:down; wait:2; tap:a; wait:8",
        ),
        (
            4u8,
            "wait:8; tap:down; wait:2; tap:down; wait:2; tap:down; wait:2; tap:a; wait:5; tap:a; wait:5",
        ),
        (
            5u8,
            "wait:8; tap:down; wait:2; tap:down; wait:2; tap:down; wait:2; tap:down; wait:2; tap:a; wait:5; hold:6:left+b",
        ),
    ];

    let mut hashes = Vec::new();
    for (expected_mode, script) in scripts {
        let shot = tmp.join(format!("room_{expected_mode}.png"));
        let report_path = tmp.join(format!("room_{expected_mode}.json"));
        let out = Command::new(bin_path())
            .args([
                "--headless",
                exported_rom.to_str().unwrap(),
                "--frames",
                "42",
                "--input-script",
                script,
                "--screenshot",
                shot.to_str().unwrap(),
                "--watch-ram",
                "0x0010,0x0021,0x0022",
                "--report-json",
                report_path.to_str().unwrap(),
                "--quiet",
            ])
            .output()
            .expect("run exported test rom");
        assert!(
            out.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let rep: HeadlessRunReport =
            serde_json::from_slice(&fs::read(&report_path).unwrap()).unwrap();
        assert_eq!(
            rep.watched_memory.get("0x0010").copied(),
            Some(expected_mode)
        );
        if expected_mode == 4 {
            assert!(
                rep.watched_memory.get("0x0021").copied().unwrap_or(0) >= 1,
                "APU lab should increment sfx_trigger_count"
            );
            assert!(rep.audio.non_zero_samples > 0);
        }
        hashes.push(rep.screenshots[0].stats.frame_sha256.clone());
    }

    // All 4 test rooms render visually distinct screens
    hashes.sort();
    hashes.dedup();
    assert_eq!(hashes.len(), 4);

    let _ = fs::remove_dir_all(&tmp);
}
