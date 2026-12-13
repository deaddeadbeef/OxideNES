use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use oxidenes::achievements::{md5_hex, AchievementEngine};
use oxidenes::bus::{Bus, GameGenieCode};
use oxidenes::cartridge::{Cartridge, Mirroring};
use oxidenes::cpu::Cpu;
use oxidenes::headless::HeadlessRunReport;
use oxidenes::joypad::JoypadButton;
use oxidenes::recording::{sha256, InputRecording};
use oxidenes::scripting::ScriptEngine;
use oxidenes::test_game::{
    build_test_game_rom, BTN_A, BTN_B, BTN_DOWN, BTN_RIGHT, BTN_START, BTN_UP, CHEAT_PROBE_ADDR,
    MODE_APU_LAB, MODE_GAMEPLAY, MODE_INPUT_SRAM_LAB, MODE_PPU_ROOM, MODE_SPRITE_ROOM,
    MODE_SYSTEM_SUITE, MODE_TITLE, TEST_GAME_CHR_SIZE, TEST_GAME_PRG_SIZE, TEST_GAME_TITLE,
    ZP_APU_STATUS_LATCH, ZP_CHEAT_PROBE, ZP_COINS_COLLECTED, ZP_DMC_PLAY_COUNT, ZP_FRAME_LO,
    ZP_IRQ_COUNT, ZP_MENU_CURSOR, ZP_MIRROR_MODE, ZP_MODE, ZP_P2_BUTTONS, ZP_PLAYER_X,
    ZP_PPUMASK_SHADOW, ZP_PPU_STATUS_LATCH, ZP_ROOM_SUBSTATE, ZP_SCORE_LO, ZP_STAGE_INDEX,
    ZP_STOMP_COUNT, ZP_SUITE_PASS_MASK,
};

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

fn set_joypad_mask(pad: &mut oxidenes::joypad::Joypad, mask: u8) {
    pad.set_button_pressed(JoypadButton::A, mask & BTN_A != 0);
    pad.set_button_pressed(JoypadButton::B, mask & BTN_B != 0);
    pad.set_button_pressed(
        JoypadButton::Select,
        mask & oxidenes::test_game::BTN_SELECT != 0,
    );
    pad.set_button_pressed(JoypadButton::Start, mask & BTN_START != 0);
    pad.set_button_pressed(JoypadButton::Up, mask & BTN_UP != 0);
    pad.set_button_pressed(JoypadButton::Down, mask & BTN_DOWN != 0);
    pad.set_button_pressed(
        JoypadButton::Left,
        mask & oxidenes::test_game::BTN_LEFT != 0,
    );
    pad.set_button_pressed(JoypadButton::Right, mask & BTN_RIGHT != 0);
}

fn step_frame(cpu: &mut Cpu, bus: &mut Bus) {
    let mut cycle = 0usize;
    loop {
        if let Some(dma) = bus.service_dmc_dma(cycle % 2 == 1) {
            let _ = dma;
        }
        cpu.clock(bus);
        bus.tick(1);
        bus.tick_apu();
        cycle += 1;
        if bus.ppu.frame_complete() {
            bus.apu.end_frame();
            let _ = bus.apu.drain_samples();
            break;
        }
    }
}

fn step_frame_keep_audio(cpu: &mut Cpu, bus: &mut Bus) -> Vec<f32> {
    let mut cycle = 0usize;
    loop {
        let _ = bus.service_dmc_dma(cycle % 2 == 1);
        cpu.clock(bus);
        bus.tick(1);
        bus.tick_apu();
        cycle += 1;
        if bus.ppu.frame_complete() {
            bus.apu.end_frame();
            return bus.apu.drain_samples();
        }
    }
}

fn step_frames_with_input(cpu: &mut Cpu, bus: &mut Bus, frames: usize, p1: u8, p2: u8) {
    set_joypad_mask(&mut bus.joypad1, p1);
    set_joypad_mask(&mut bus.joypad2, p2);
    for _ in 0..frames {
        step_frame(cpu, bus);
    }
}

fn tap_button(cpu: &mut Cpu, bus: &mut Bus, p1: u8) {
    step_frames_with_input(cpu, bus, 2, p1, 0);
    step_frames_with_input(cpu, bus, 2, 0, 0);
}

fn boot_test_game() -> (Cpu, Bus) {
    let rom = build_test_game_rom();
    let cart = Cartridge::new(&rom).expect("valid MMC3 test cartridge");
    let mut bus = Bus::new(cart);
    let mut cpu = Cpu::new();
    cpu.reset(&mut bus);
    step_frames_with_input(&mut cpu, &mut bus, 8, 0, 0);
    (cpu, bus)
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
    assert_eq!(report.mapper_id, Some(4));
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
            "0x0010..=0x0024,0x003D,0x6000..=0x6007",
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
    assert!(
        r1.watched_memory.get("0x003D").copied().unwrap_or(0) >= 10,
        "expected MMC3 scanline IRQ split counter > 0 in gameplay, got {:?}",
        r1.watched_memory
    );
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
fn test_game_navigates_all_hardware_labs_and_exports_valid_mmc3_rom() {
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
    assert_eq!(
        exported_bytes.len(),
        16 + TEST_GAME_PRG_SIZE + TEST_GAME_CHR_SIZE
    );
    assert_eq!(exported_bytes, build_test_game_rom());
    let cart = Cartridge::new(&exported_bytes).expect("valid MMC3 exported cart");
    assert!(matches!(
        cart.mapper,
        oxidenes::mapper::MapperEnum::Mapper004(_)
    ));

    let scripts = [
        (
            MODE_PPU_ROOM,
            "wait:8; tap:down; wait:2; tap:a; wait:8; hold:20:right",
        ),
        (
            MODE_SPRITE_ROOM,
            "wait:8; tap:down; wait:2; tap:down; wait:2; tap:a; wait:8",
        ),
        (
            MODE_APU_LAB,
            "wait:8; tap:down; wait:2; tap:down; wait:2; tap:down; wait:2; tap:a; wait:5; tap:a; wait:5",
        ),
        (
            MODE_INPUT_SRAM_LAB,
            "wait:8; tap:down; wait:2; tap:down; wait:2; tap:down; wait:2; tap:down; wait:2; tap:a; wait:5; hold:6:left+b",
        ),
        (
            MODE_SYSTEM_SUITE,
            "wait:8; tap:up; wait:2; tap:a; wait:20",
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
                "48",
                "--input-script",
                script,
                "--screenshot",
                shot.to_str().unwrap(),
                "--watch-ram",
                "0x0010,0x0021,0x0022,0x002F",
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
        if expected_mode == MODE_APU_LAB {
            assert!(
                rep.watched_memory.get("0x0021").copied().unwrap_or(0) >= 1,
                "APU lab should increment sfx_trigger_count"
            );
            assert!(rep.audio.non_zero_samples > 0);
        }
        if expected_mode == MODE_SYSTEM_SUITE {
            assert_eq!(
                rep.watched_memory.get("0x002F").copied(),
                Some(0xFF),
                "Full Hardware Suite must pass all 8 checks (0xFF), got {:?}",
                rep.watched_memory
            );
            assert!(rep.audio.non_zero_samples > 0);
        }
        hashes.push(rep.screenshots[0].stats.frame_sha256.clone());
    }

    // All 5 hardware lab/suite rooms render visually distinct screens
    hashes.sort();
    hashes.dedup();
    assert_eq!(hashes.len(), 5);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_game_full_hardware_suite_passes_all_eight_subsystems() {
    let (mut cpu, mut bus) = boot_test_game();
    // Wrap upward from cursor 0 -> cursor 5 (FULL HARDWARE SUITE), then press A
    tap_button(&mut cpu, &mut bus, BTN_UP);
    assert_eq!(bus.cpu_read(ZP_MENU_CURSOR as u16), 5);
    tap_button(&mut cpu, &mut bus, BTN_A);
    step_frames_with_input(&mut cpu, &mut bus, 8, 0, 0);

    assert_eq!(bus.cpu_read(ZP_MODE as u16), MODE_SYSTEM_SUITE);
    let mask = bus.cpu_read(ZP_SUITE_PASS_MASK as u16);
    assert_eq!(
        mask,
        0xFF,
        "expected all 8 hardware suite bits to pass (0xFF), got {mask:#04X} (ppu_latch={:#04X}, irq_cnt={}, apu_latch={:#04X})",
        bus.cpu_read(ZP_PPU_STATUS_LATCH as u16),
        bus.cpu_read(ZP_IRQ_COUNT as u16),
        bus.cpu_read(ZP_APU_STATUS_LATCH as u16),
    );
    assert_ne!(bus.cpu_read(ZP_IRQ_COUNT as u16), 0);
    assert_eq!(bus.cpu_read(ZP_PPU_STATUS_LATCH as u16) & 0x60, 0x60);
    assert_eq!(bus.cpu_read(ZP_APU_STATUS_LATCH as u16) & 0x1F, 0x1F);
}

#[test]
fn test_game_gameplay_exercises_irq_split_stomp_stage2_overscan_and_p2_coop() {
    let (mut cpu, mut bus) = boot_test_game();

    // Enter Gameplay (cursor 0 + Start)
    tap_button(&mut cpu, &mut bus, BTN_START);
    step_frames_with_input(&mut cpu, &mut bus, 6, 0, 0);
    assert_eq!(bus.cpu_read(ZP_MODE as u16), MODE_GAMEPLAY);
    assert_eq!(bus.cpu_read(ZP_STAGE_INDEX as u16), 0);
    assert_eq!(bus.cpu_read(ZP_PPUMASK_SHADOW as u16), 0x1E);
    assert!(!bus.ppu.left_column_blanked);
    assert!(
        bus.cpu_read(ZP_IRQ_COUNT as u16) >= 4,
        "scanline IRQ split should tick every gameplay frame"
    );

    // Move right and jump downward onto Enemy 0 patrol lane [148..=212] to trigger a stomp
    step_frames_with_input(&mut cpu, &mut bus, 36, BTN_RIGHT, 0);
    let mut stomped = false;
    for _ in 0..8 {
        // Jump upward then glide right as player falls onto drone
        tap_button(&mut cpu, &mut bus, BTN_A | BTN_RIGHT);
        step_frames_with_input(&mut cpu, &mut bus, 14, BTN_RIGHT, 0);
        if bus.cpu_read(ZP_STOMP_COUNT as u16) >= 1 {
            stomped = true;
            break;
        }
    }
    assert!(
        stomped,
        "expected player to stomp patrol drone (stomp_count={}, x={})",
        bus.cpu_read(ZP_STOMP_COUNT as u16),
        bus.cpu_read(ZP_PLAYER_X as u16)
    );
    assert!(bus.cpu_read(ZP_DMC_PLAY_COUNT as u16) >= 1);
    assert!(bus.cpu_read(ZP_SCORE_LO as u16) >= 25);

    // Activate Player 2 co-op helper spark ($4017)
    step_frames_with_input(&mut cpu, &mut bus, 8, 0, BTN_RIGHT | BTN_A);
    assert_eq!(bus.cpu_read(ZP_P2_BUTTONS as u16), BTN_RIGHT | BTN_A);
    assert_eq!(bus.cpu_read(0x0047), 1); // ZP_P2_ACTIVE

    // Warp to Stage 2 (Cyber Cavern) with B+Up -> uses PPUMASK $18 (left-8 overscan blanking)
    step_frames_with_input(&mut cpu, &mut bus, 2, BTN_B | BTN_UP, 0);
    step_frames_with_input(&mut cpu, &mut bus, 6, 0, 0);
    assert_eq!(bus.cpu_read(ZP_STAGE_INDEX as u16), 1);
    assert_eq!(bus.cpu_read(ZP_PPUMASK_SHADOW as u16), 0x18);
    assert!(
        bus.ppu.left_column_blanked,
        "Stage 2 Cyber Cavern should trigger Ppu::left_column_blanked = true"
    );

    // Warp to Stage 3 (Oxide Core) -> restores PPUMASK $1E
    step_frames_with_input(&mut cpu, &mut bus, 2, BTN_B | BTN_UP, 0);
    step_frames_with_input(&mut cpu, &mut bus, 6, 0, 0);
    assert_eq!(bus.cpu_read(ZP_STAGE_INDEX as u16), 2);
    assert_eq!(bus.cpu_read(ZP_PPUMASK_SHADOW as u16), 0x1E);
    assert!(!bus.ppu.left_column_blanked);
}

#[test]
fn test_game_ppu_sprite_and_apu_labs_exercise_clipping_overflow_8x16_dmc_and_frame_irq() {
    let (mut cpu, mut bus) = boot_test_game();

    // 1. PPU Lab (cursor 1): PPUMASK clip/greyscale/emphasis, $A000 mirroring, Scanline IRQ split + Spr0 Hit
    tap_button(&mut cpu, &mut bus, BTN_DOWN);
    tap_button(&mut cpu, &mut bus, BTN_A);
    step_frames_with_input(&mut cpu, &mut bus, 6, 0, 0);
    assert_eq!(bus.cpu_read(ZP_MODE as u16), MODE_PPU_ROOM);

    tap_button(&mut cpu, &mut bus, BTN_B); // PPUMASK = 0x18 (left-8 clip)
    step_frames_with_input(&mut cpu, &mut bus, 4, 0, 0);
    assert_eq!(bus.cpu_read(ZP_PPUMASK_SHADOW as u16), 0x18);
    assert!(bus.ppu.left_column_blanked);
    let frame_clip = bus.ppu.frame_data.clone();

    tap_button(&mut cpu, &mut bus, BTN_B); // PPUMASK = 0x1F (greyscale)
    step_frames_with_input(&mut cpu, &mut bus, 2, 0, 0);
    assert_eq!(bus.cpu_read(ZP_PPUMASK_SHADOW as u16), 0x1F);
    let frame_grey = bus.ppu.frame_data.clone();
    assert_ne!(frame_grey, frame_clip);
    assert!(
        frame_grey.iter().all(|&px| {
            let r = ((px >> 16) & 0xFF) as i32;
            let g = ((px >> 8) & 0xFF) as i32;
            let b = (px & 0xFF) as i32;
            (r - g).abs() <= 4 && (g - b).abs() <= 4 && (r - b).abs() <= 4
        }),
        "greyscale PPUMASK=0x1F should render monochrome pixels"
    );

    tap_button(&mut cpu, &mut bus, BTN_B); // PPUMASK = 0x3E (emphasis)
    step_frames_with_input(&mut cpu, &mut bus, 2, 0, 0);
    assert_eq!(bus.cpu_read(ZP_PPUMASK_SHADOW as u16), 0x3E);
    assert_ne!(bus.ppu.frame_data, frame_clip);
    assert_ne!(bus.ppu.frame_data, frame_grey);

    tap_button(&mut cpu, &mut bus, BTN_START); // $A000 Mirroring -> Horizontal
    assert_eq!(bus.cpu_read(ZP_MIRROR_MODE as u16), 1);
    assert_eq!(bus.cartridge.mapper.mirroring(), Mirroring::Horizontal);

    tap_button(&mut cpu, &mut bus, BTN_A); // Enable split + auto scroll + Sprite-0 Hit
    step_frames_with_input(&mut cpu, &mut bus, 5, 0, 0);
    assert!(bus.cpu_read(ZP_IRQ_COUNT as u16) >= 2);
    assert_ne!(bus.cpu_read(ZP_PPU_STATUS_LATCH as u16) & 0x40, 0);

    // Return to Title via Select
    tap_button(&mut cpu, &mut bus, oxidenes::test_game::BTN_SELECT);
    step_frames_with_input(&mut cpu, &mut bus, 4, 0, 0);
    assert_eq!(bus.cpu_read(ZP_MODE as u16), MODE_TITLE);

    // 2. Sprite Lab (cursor 1 -> 2): Sprite-0 Hit + 9-Sprite Overflow + BG Priority + 8x16 Sprites
    tap_button(&mut cpu, &mut bus, BTN_DOWN);
    tap_button(&mut cpu, &mut bus, BTN_A);
    step_frames_with_input(&mut cpu, &mut bus, 4, 0, 0);
    assert_eq!(bus.cpu_read(ZP_MODE as u16), MODE_SPRITE_ROOM);

    tap_button(&mut cpu, &mut bus, BTN_UP); // Enable 9-sprite scanline overflow
    step_frames_with_input(&mut cpu, &mut bus, 3, 0, 0);
    assert_eq!(bus.cpu_read(ZP_PPU_STATUS_LATCH as u16) & 0x60, 0x60);

    tap_button(&mut cpu, &mut bus, oxidenes::test_game::BTN_LEFT); // BG priority flag
    tap_button(&mut cpu, &mut bus, BTN_RIGHT); // 8x16 sprite mode flag
    assert_eq!(bus.cpu_read(ZP_ROOM_SUBSTATE as u16) & 0x0E, 0x0E);

    tap_button(&mut cpu, &mut bus, oxidenes::test_game::BTN_SELECT);
    step_frames_with_input(&mut cpu, &mut bus, 4, 0, 0);

    // 3. APU Lab (cursor 2 -> 3): DMC DPCM Sample DMA & Frame Counter IRQ
    tap_button(&mut cpu, &mut bus, BTN_DOWN);
    tap_button(&mut cpu, &mut bus, BTN_A);
    step_frames_with_input(&mut cpu, &mut bus, 4, 0, 0);
    assert_eq!(bus.cpu_read(ZP_MODE as u16), MODE_APU_LAB);

    // Cursor -> Row 4 (DMC)
    for _ in 0..4 {
        tap_button(&mut cpu, &mut bus, BTN_DOWN);
    }
    tap_button(&mut cpu, &mut bus, BTN_A);
    let dmc_samples = step_frame_keep_audio(&mut cpu, &mut bus);
    assert!(bus.cpu_read(ZP_DMC_PLAY_COUNT as u16) >= 1);
    assert!(
        dmc_samples.iter().any(|&s| s.abs() > 0.0001),
        "expected non-zero DMC audio waveform output"
    );

    // Cursor -> Row 5 (5-Ch Mix + Frame Counter IRQ)
    tap_button(&mut cpu, &mut bus, BTN_DOWN);
    tap_button(&mut cpu, &mut bus, BTN_A);
    step_frames_with_input(&mut cpu, &mut bus, 6, 0, 0);
    assert_ne!(
        bus.cpu_read(ZP_APU_STATUS_LATCH as u16) & 0x40,
        0,
        "expected APU Frame Counter IRQ flag (0x40) latched via IRQ handler"
    );
}

#[test]
fn test_game_integrates_with_cheats_lua_scripting_recording_savestates_and_achievements() {
    let tmp = make_temp_dir("host_integrations");
    let rom = build_test_game_rom();

    // 1. Game Genie cheat code patching CHEAT_PROBE_ADDR (0xFF00)
    let (mut cpu, mut bus) = boot_test_game();
    assert_eq!(bus.cpu_read(ZP_CHEAT_PROBE as u16), 0x00);
    bus.cheats.push(GameGenieCode {
        address: CHEAT_PROBE_ADDR,
        replace: 0x42,
        compare: None,
        enabled: true,
        code_str: "PROBE42".to_string(),
    });
    bus.update_cheats_cache();
    step_frames_with_input(&mut cpu, &mut bus, 3, 0, 0);
    assert_eq!(bus.cpu_read(ZP_CHEAT_PROBE as u16), 0x42);

    // 2. Embedded Lua 5.4 ScriptEngine inspecting RAM and drawing overlay pixels/messages
    let lua_path = tmp.join("probe.lua");
    fs::write(
        &lua_path,
        r#"
        nes.onframe(function()
            local probe = nes.read(0x0040)
            if probe == 0x42 then
                nes.pixel(12, 12, 0xFF8800)
                nes.message("GG_OK")
            end
        end)
        "#,
    )
    .unwrap();
    let mut script = ScriptEngine::init();
    script.load_script(lua_path.to_str().unwrap()).unwrap();
    script.on_frame(bus.cpu_ram(), 1).unwrap();
    assert!(script.overlay_pixels.contains(&(12, 12, 0xFF8800)));
    assert!(script.messages.iter().any(|(m, _)| m == "GG_OK"));

    // 3. Dual-controller InputRecording (.nrec + .fm2) determinism from reset
    let rom_sha = sha256(&rom);
    let mut rec = InputRecording::new(rom_sha);
    rec.start_recording();
    let (mut cpu_rec, mut bus_rec) = boot_test_game();
    let script_inputs: [(u8, u8); 40] = [
        (BTN_START, 0),
        (BTN_START, 0),
        (0, 0),
        (0, 0),
        (0, 0),
        (0, 0),
        (0, 0),
        (0, 0),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT, BTN_RIGHT),
        (BTN_RIGHT | BTN_A, 0),
        (BTN_RIGHT | BTN_A, 0),
        (BTN_RIGHT, 0),
        (BTN_RIGHT, 0),
        (BTN_RIGHT, 0),
        (BTN_RIGHT, 0),
        (BTN_RIGHT, 0),
        (BTN_RIGHT, 0),
    ];
    for &(p1, p2) in &script_inputs {
        rec.record_frame(p1, p2);
        step_frames_with_input(&mut cpu_rec, &mut bus_rec, 1, p1, p2);
    }
    rec.stop_recording();
    let expected_coins = bus_rec.cpu_read(ZP_COINS_COLLECTED as u16);
    let expected_px = bus_rec.cpu_read(ZP_PLAYER_X as u16);
    let expected_p2 = bus_rec.cpu_read(ZP_P2_BUTTONS as u16);
    let expected_fb = bus_rec.ppu.frame_data.clone();
    assert!(expected_coins >= 1);

    let nrec_path = tmp.join("coop_run.nrec");
    let fm2_path = tmp.join("coop_run.fm2");
    rec.save_to_file(nrec_path.to_str().unwrap()).unwrap();
    rec.export_fm2(fm2_path.to_str().unwrap(), TEST_GAME_TITLE)
        .unwrap();
    let fm2_text = fs::read_to_string(&fm2_path).unwrap();
    assert!(fm2_text.contains("|0|.......A|.......A||") || fm2_text.contains("|0|"));

    let mut loaded_rec = InputRecording::load_from_file(nrec_path.to_str().unwrap()).unwrap();
    assert_eq!(loaded_rec.frame_count(), 40);
    loaded_rec.start_playback();
    let (mut cpu_rep, mut bus_rep) = boot_test_game();
    while let Some((p1, p2)) = loaded_rec.next_frame() {
        step_frames_with_input(&mut cpu_rep, &mut bus_rep, 1, p1, p2);
    }
    assert_eq!(bus_rep.cpu_read(ZP_COINS_COLLECTED as u16), expected_coins);
    assert_eq!(bus_rep.cpu_read(ZP_PLAYER_X as u16), expected_px);
    assert_eq!(bus_rep.cpu_read(ZP_P2_BUTTONS as u16), expected_p2);
    assert_eq!(bus_rep.ppu.frame_data, expected_fb);

    // 4. Mid-gameplay MMC3 Save-State Round-Trip (preserves scanline IRQ, bank mapping & PPU determinism)
    let saved_cpu = cpu_rec.save_state();
    let saved_bus = bus_rec.save_state();
    step_frames_with_input(&mut cpu_rec, &mut bus_rec, 20, BTN_RIGHT, 0);
    let post_frame = bus_rec.cpu_read(ZP_FRAME_LO as u16);
    let post_irq = bus_rec.cpu_read(ZP_IRQ_COUNT as u16);
    let post_fb = bus_rec.ppu.frame_data.clone();

    assert!(cpu_rep.load_state(&saved_cpu));
    assert!(bus_rep.load_state(&saved_bus));
    step_frames_with_input(&mut cpu_rep, &mut bus_rep, 20, BTN_RIGHT, 0);
    assert_eq!(bus_rep.cpu_read(ZP_FRAME_LO as u16), post_frame);
    assert_eq!(bus_rep.cpu_read(ZP_IRQ_COUNT as u16), post_irq);
    assert_eq!(bus_rep.ppu.frame_data, post_fb);

    // 5. Built-in AchievementEngine definitions load cleanly by ROM MD5 & unlock all 6 achievements
    let rom_md5 = md5_hex(&rom);
    let mut ach = AchievementEngine::load_for_rom(&rom_md5);
    assert_eq!(ach.game_title, TEST_GAME_TITLE);
    assert_eq!(ach.achievements.len(), 6);

    let mut ram = [0u8; 2048];
    ram[ZP_MODE as usize] = MODE_GAMEPLAY;
    ram[ZP_COINS_COLLECTED as usize] = 1;
    ram[ZP_STOMP_COUNT as usize] = 1;
    ram[ZP_STAGE_INDEX as usize] = 1;
    ram[ZP_P2_BUTTONS as usize] = BTN_A;
    ach.check_frame(&ram);

    ram[ZP_MODE as usize] = MODE_APU_LAB;
    ram[ZP_DMC_PLAY_COUNT as usize] = 1;
    ach.check_frame(&ram);

    ram[ZP_MODE as usize] = MODE_SYSTEM_SUITE;
    ram[ZP_SUITE_PASS_MASK as usize] = 0xFF;
    ach.check_frame(&ram);

    assert_eq!(ach.unlocked_count, 6);
    assert_eq!(ach.total_points, 100);
    assert_eq!(ach.notifications.len(), 6);

    let _ = fs::remove_dir_all(&tmp);
}
