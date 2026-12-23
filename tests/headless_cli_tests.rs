mod common;

use common::synthetic_rom::make_ines_rom;
use oxidenes::headless::HeadlessRunReport;
use oxidenes::png::decode_png_rgb;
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
        "oxidenes-headless-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn make_ram_increment_rom() -> Vec<u8> {
    let mut rom = make_ines_rom(1, 1, 0, 0x00);
    let prg_start = 16;
    // Reset at $C000:
    //   INC $0010      ; E6 10
    //   JMP $C000      ; 4C 00 C0
    rom[prg_start] = 0xE6;
    rom[prg_start + 1] = 0x10;
    rom[prg_start + 2] = 0x4C;
    rom[prg_start + 3] = 0x00;
    rom[prg_start + 4] = 0xC0;

    // Reset vector at $FFFC/$FFFD ($C000 -> offset 0x3FFC within 16KB bank 0)
    rom[prg_start + 0x3FFC] = 0x00;
    rom[prg_start + 0x3FFD] = 0xC0;
    rom
}

#[test]
fn headless_diagnostic_rom_renders_both_raw_and_cabinet_pngs_and_report() {
    let root = temp_dir("diag-both");
    let final_png = root.join("final.png");
    let report_json = root.join("report.json");

    let output = Command::new(oxidenes_binary())
        .args([
            "--headless",
            "--diagnostic-rom",
            "--frames",
            "19",
            "--render-mode",
            "both",
            "--screenshot",
        ])
        .arg(&final_png)
        .arg("--report-json")
        .arg(&report_json)
        .output()
        .expect("run oxidenes headless diagnostic");

    assert!(
        output.status.success(),
        "headless diagnostic failed: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );

    let raw_png = root.join("final_raw.png");
    let cabinet_png = root.join("final_cabinet.png");
    assert!(
        raw_png.is_file(),
        "expected raw PNG at {}",
        raw_png.display()
    );
    assert!(
        cabinet_png.is_file(),
        "expected cabinet PNG at {}",
        cabinet_png.display()
    );

    let (rw, rh, raw_pixels) =
        decode_png_rgb(&fs::read(&raw_png).unwrap()).expect("decode raw PNG");
    assert_eq!((rw, rh), (256, 240));
    assert!(raw_pixels.iter().any(|&p| (p & 0x00FF_FFFF) != 0));

    let (cw, ch, cabinet_pixels) =
        decode_png_rgb(&fs::read(&cabinet_png).unwrap()).expect("decode cabinet PNG");
    assert_eq!((cw, ch), (1092, 880));
    assert!(cabinet_pixels.iter().any(|&p| (p & 0x00FF_FFFF) != 0));

    let report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&report_json).unwrap()).expect("parse report");
    assert_eq!(report.mode, "game");
    assert_eq!(report.frames_executed, 19);
    assert_eq!(report.final_ui_state, "game");
    assert_eq!(report.screenshots.len(), 2);
    assert!(report
        .screenshots
        .iter()
        .all(|s| s.stats.non_black_pixels > 0));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn headless_menu_scripts_navigation_and_captures_distinct_cabinet_frames() {
    let root = temp_dir("menu-nav");
    let roms_dir = root.join("roms");
    let shots_dir = root.join("shots");
    let config_path = root.join("config.json");
    let report_json = root.join("menu_report.json");
    fs::create_dir_all(&roms_dir).unwrap();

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
        "rom_directory": roms_dir.to_string_lossy()
    });
    fs::write(&config_path, serde_json::to_string_pretty(&cfg).unwrap()).unwrap();

    let output = Command::new(oxidenes_binary())
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&config_path)
        .args([
            "--frames",
            "25",
            "--input-script",
            "wait:1; tap:menu:down; tap:menu:down; tap:menu:down; tap:menu:down; tap:menu:down; tap:menu:enter; wait:5",
            "--screenshot-frames",
            "1,10,25",
            "--screenshot-dir",
        ])
        .arg(&shots_dir)
        .args(["--render-mode", "cabinet", "--report-json"])
        .arg(&report_json)
        .output()
        .expect("run oxidenes headless menu");

    assert!(
        output.status.success(),
        "headless menu failed: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );

    let report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&report_json).unwrap()).expect("parse report");
    assert_eq!(report.mode, "metaos");
    assert_eq!(report.final_ui_state, "menu:settings");
    assert_eq!(report.screenshots.len(), 3);

    for frame in [1, 10, 25] {
        let shot = shots_dir.join(format!("frame_{frame:05}.png"));
        assert!(shot.is_file(), "missing shot {}", shot.display());
        let (w, h, _) = decode_png_rgb(&fs::read(&shot).unwrap()).expect("decode cabinet PNG");
        assert_eq!((w, h), (1092, 880));
    }

    assert_ne!(
        report.screenshots[0].stats.frame_sha256, report.screenshots[1].stats.frame_sha256,
        "navigating from Home to Settings should change the rendered cabinet frame"
    );

    let _ = fs::remove_dir_all(root);
}

#[test]
fn headless_save_state_round_trip_and_watch_ram() {
    let root = temp_dir("savestate");
    let rom_path = root.join("ram_inc.nes");
    let state_path = root.join("mid.sav");
    let report1_path = root.join("r1.json");
    let report2_path = root.join("r2.json");
    fs::write(&rom_path, make_ram_increment_rom()).unwrap();

    let out1 = Command::new(oxidenes_binary())
        .arg("--headless")
        .arg(&rom_path)
        .args(["--frames", "5", "--watch-ram", "0x0010", "--save-state-out"])
        .arg(&state_path)
        .arg("--report-json")
        .arg(&report1_path)
        .output()
        .expect("run initial headless session");
    assert!(
        out1.status.success(),
        "save-state export run failed: stderr={}",
        String::from_utf8_lossy(&out1.stderr)
    );
    assert!(state_path.is_file());

    // Run 3 more frames from the saved state, and verify the state advances cleanly
    let out2 = Command::new(oxidenes_binary())
        .arg("--headless")
        .arg(&rom_path)
        .args(["--frames", "3", "--watch-ram", "0x0010", "--load-state-in"])
        .arg(&state_path)
        .arg("--report-json")
        .arg(&report2_path)
        .output()
        .expect("run resumed headless session");
    assert!(
        out2.status.success(),
        "load-state resume run failed: stderr={}",
        String::from_utf8_lossy(&out2.stderr)
    );

    let r1: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&report1_path).unwrap()).unwrap();
    let r2: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&report2_path).unwrap()).unwrap();
    assert!(r1.watched_memory.contains_key("0x0010"));
    assert!(r2.watched_memory.contains_key("0x0010"));
    assert_ne!(r1.watched_memory["0x0010"], r2.watched_memory["0x0010"]);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn headless_rejects_invalid_cli_flags_with_exit_code_2() {
    let bad_flag = Command::new(oxidenes_binary())
        .arg("--definitely-unknown-flag")
        .output()
        .expect("run with unknown flag");
    assert_eq!(bad_flag.status.code(), Some(2));

    let zero_frames = Command::new(oxidenes_binary())
        .args(["--headless", "--diagnostic-rom", "--frames", "0"])
        .output()
        .expect("run with --frames 0");
    assert_eq!(zero_frames.status.code(), Some(2));
}

#[test]
fn headless_double_capture_ticks_afterglow_once() {
    let root = temp_dir("double-capture-afterglow");
    let dir_target = root.join("shots");
    let final_png = root.join("final.png");

    let output = Command::new(oxidenes_binary())
        .args([
            "--headless",
            "--test-game",
            "--crt-preset",
            "green-p1",
            "--frames",
            "10",
            "--render-mode",
            "crt",
            "--screenshot-frames",
            "10",
            "--screenshot-dir",
        ])
        .arg(&dir_target)
        .arg("--screenshot")
        .arg(&final_png)
        .output()
        .expect("run oxidenes headless double capture");
    assert!(
        output.status.success(),
        "double capture failed: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );

    let frame_png = dir_target.join("frame_00010.png");
    let frame_bytes = fs::read(&frame_png).expect("read frame_00010.png");
    let final_bytes = fs::read(&final_png).expect("read final.png");
    assert_eq!(
        frame_bytes, final_bytes,
        "dir and final PNG on the same frame must be byte-identical"
    );

    let _ = fs::remove_dir_all(root);
}

fn make_nmi_frame_counter_rom() -> Vec<u8> {
    let mut rom = make_ines_rom(1, 1, 0, 0x00);
    let prg_start = 16;
    // Reset at $C000:
    //   LDX #$FF       ; A2 FF
    //   TXS            ; 9A
    //   LDA #$80       ; A9 80 (enable NMI in PPUCTRL)
    //   STA $2000      ; 8D 00 20
    // Loop at $C008:
    //   JMP $C008      ; 4C 08 C0
    let code = [
        0xA2, 0xFF, 0x9A, 0xA9, 0x80, 0x8D, 0x00, 0x20, 0x4C, 0x08, 0xC0,
    ];
    rom[prg_start..prg_start + code.len()].copy_from_slice(&code);
    // NMI handler at $C010:
    //   INC $0010      ; E6 10
    //   RTI            ; 40
    let nmi = [0xE6, 0x10, 0x40];
    rom[prg_start + 0x10..prg_start + 0x10 + nmi.len()].copy_from_slice(&nmi);
    // NMI vector at $FFFA/$FFFB ($C010)
    rom[prg_start + 0x3FFA] = 0x10;
    rom[prg_start + 0x3FFB] = 0xC0;
    // Reset vector at $FFFC/$FFFD ($C000)
    rom[prg_start + 0x3FFC] = 0x00;
    rom[prg_start + 0x3FFD] = 0xC0;
    rom
}

#[test]
fn headless_vcr_rewind_rewinds_before_death_via_rewind_and_pad_lr_combo() {
    let root = temp_dir("vcr-rewind");
    let rom_path = root.join("nmi_counter.nes");
    fs::write(&rom_path, make_nmi_frame_counter_rom()).unwrap();

    // Baseline: 40 frames forward.
    let peak_report_path = root.join("peak.json");
    let peak_out = Command::new(oxidenes_binary())
        .arg("--headless")
        .arg(&rom_path)
        .args(["--frames", "40", "--watch-ram", "0x0010", "--report-json"])
        .arg(&peak_report_path)
        .output()
        .expect("run baseline forward frames");
    assert!(
        peak_out.status.success(),
        "baseline run failed: stderr={}",
        String::from_utf8_lossy(&peak_out.stderr)
    );
    let peak_report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&peak_report_path).unwrap()).unwrap();
    let peak_val = peak_report.watched_memory["0x0010"];
    assert!(
        peak_val >= 30,
        "expected NMI frame counter peak >= 30 after 40 frames, got {peak_val}"
    );

    for (tag, script) in [
        ("rewind_tok", "wait:40; hold:24:rewind"),
        ("pad_lr_combo", "wait:40; hold:24:menu:pad_l+menu:pad_r"),
    ] {
        let rew_report_path = root.join(format!("{tag}_rew.json"));
        let rew_shots_dir = root.join(format!("{tag}_shots"));
        let rew_out = Command::new(oxidenes_binary())
            .arg("--headless")
            .arg(&rom_path)
            .args([
                "--frames",
                "64",
                "--input-script",
                script,
                "--watch-ram",
                "0x0010",
                "--render-mode",
                "cabinet",
                "--screenshot-frames",
                "52",
                "--screenshot-dir",
            ])
            .arg(&rew_shots_dir)
            .arg("--report-json")
            .arg(&rew_report_path)
            .output()
            .expect("run rewind test");
        assert!(
            rew_out.status.success(),
            "{tag} rewind run failed: stderr={}",
            String::from_utf8_lossy(&rew_out.stderr)
        );
        let rew_report: HeadlessRunReport =
            serde_json::from_str(&fs::read_to_string(&rew_report_path).unwrap()).unwrap();
        let rew_val = rew_report.watched_memory["0x0010"];
        assert!(
            rew_val < peak_val / 2,
            "{tag}: expected rewound $0010 ({rew_val}) well below peak ({peak_val})"
        );
        let rew_png = rew_shots_dir.join("frame_00052.png");
        let (rw, rh, rew_px) =
            decode_png_rgb(&fs::read(&rew_png).unwrap()).expect("decode mid-rewind PNG");
        assert_eq!((rw, rh), (1092, 880));

        // Resume forward after release: counter must advance cleanly from rewound value
        // and post-release capture shows > PLAY flash.
        let resume_script = format!("{script}; wait:6");
        let resume_report_path = root.join(format!("{tag}_resume.json"));
        let resume_shots_dir = root.join(format!("{tag}_resume_shots"));
        let resume_out = Command::new(oxidenes_binary())
            .arg("--headless")
            .arg(&rom_path)
            .args([
                "--frames",
                "70",
                "--input-script",
                &resume_script,
                "--watch-ram",
                "0x0010",
                "--render-mode",
                "cabinet",
                "--screenshot-frames",
                "70",
                "--screenshot-dir",
            ])
            .arg(&resume_shots_dir)
            .arg("--report-json")
            .arg(&resume_report_path)
            .output()
            .expect("run post-rewind resume test");
        assert!(
            resume_out.status.success(),
            "{tag} resume run failed: stderr={}",
            String::from_utf8_lossy(&resume_out.stderr)
        );
        let resume_report: HeadlessRunReport =
            serde_json::from_str(&fs::read_to_string(&resume_report_path).unwrap()).unwrap();
        let resume_val = resume_report.watched_memory["0x0010"];
        assert!(
            resume_val > rew_val && resume_val < peak_val,
            "{tag}: expected resumed $0010 ({resume_val}) between rewound ({rew_val}) and peak ({peak_val})"
        );
        let play_png = resume_shots_dir.join("frame_00070.png");
        let (pw, ph, play_px) =
            decode_png_rgb(&fs::read(&play_png).unwrap()).expect("decode > PLAY PNG");
        assert_eq!((pw, ph), (1092, 880));
        assert_ne!(
            rew_px, play_px,
            "{tag}: mid-rewind and > PLAY frames should differ"
        );
    }

    let _ = fs::remove_dir_all(root);
}
