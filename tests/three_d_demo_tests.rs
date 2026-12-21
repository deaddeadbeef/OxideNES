use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use oxidenes::bus::Bus;
use oxidenes::cartridge::Cartridge;
use oxidenes::config::EmulatorConfig;
use oxidenes::cpu::Cpu;
use oxidenes::joypad::JoypadButton;
use oxidenes::mapper::MapperEnum;
use oxidenes::metaos::{scan_rom_shelf, CartridgeInspectorInfo};
use oxidenes::romdb::RomDatabase;
use oxidenes::three_d_demo::{
    build_3d_demo_rom, BTN_A, BTN_B, BTN_DOWN, BTN_LEFT, BTN_RIGHT, BTN_SELECT, BTN_START, BTN_UP,
    MODE_POLYHEDRON_LAB, MODE_RAYCAST_CORRIDOR, MODE_TITLE, MODE_VECTOR_FLIGHT,
    THREE_D_DEMO_PRG_SIZE, THREE_D_DEMO_TITLE, THREE_D_DEMO_VIRTUAL_PATH, ZP_3D_ANGLE_X,
    ZP_3D_ANGLE_Y, ZP_3D_AUTO_TUMBLE, ZP_3D_CAM_X, ZP_3D_CAM_Y, ZP_3D_CURSOR, ZP_3D_ENEMY_Z,
    ZP_3D_FRONT_BUF, ZP_3D_HIGH_SCORE_LO, ZP_3D_HIT_COUNT, ZP_3D_MESH_INDEX, ZP_3D_MODE,
    ZP_3D_RENDER_FRAMES, ZP_3D_SCORE_HI, ZP_3D_SCORE_LO, ZP_3D_SFX_COUNT,
};

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn unique_temp_path(prefix: &str, ext: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "oxidenes_3d_{prefix}_{}_{nanos}.{ext}",
        std::process::id()
    ))
}

fn make_ines_rom(prg_16k_banks: u8, chr_8k_banks: u8, mapper: u8, flags6: u8) -> Vec<u8> {
    let prg_len = prg_16k_banks as usize * 16384;
    let chr_len = chr_8k_banks as usize * 8192;
    let mut rom = vec![0u8; 16 + prg_len + chr_len];
    rom[0..4].copy_from_slice(b"NES\x1A");
    rom[4] = prg_16k_banks;
    rom[5] = chr_8k_banks;
    rom[6] = ((mapper & 0x0F) << 4) | (flags6 & 0x0F);
    rom[7] = mapper & 0xF0;
    for i in 0..chr_len {
        rom[16 + prg_len + i] = ((i / 16) ^ (i & 0xFF)) as u8;
    }
    rom
}

fn mmc1_write(cart: &mut Cartridge, addr: u16, value: u8) {
    for bit in 0..5 {
        cart.mapper.write_prg(addr, (value >> bit) & 1);
    }
}

fn set_buttons(bus: &mut Bus, mask: u8) {
    let pad = &mut bus.joypad1;
    pad.set_button_pressed(JoypadButton::A, mask & BTN_A != 0);
    pad.set_button_pressed(JoypadButton::B, mask & BTN_B != 0);
    pad.set_button_pressed(JoypadButton::Select, mask & BTN_SELECT != 0);
    pad.set_button_pressed(JoypadButton::Start, mask & BTN_START != 0);
    pad.set_button_pressed(JoypadButton::Up, mask & BTN_UP != 0);
    pad.set_button_pressed(JoypadButton::Down, mask & BTN_DOWN != 0);
    pad.set_button_pressed(JoypadButton::Left, mask & BTN_LEFT != 0);
    pad.set_button_pressed(JoypadButton::Right, mask & BTN_RIGHT != 0);
}

fn step_frame(cpu: &mut Cpu, bus: &mut Bus) {
    loop {
        cpu.clock(bus);
        bus.tick(1);
        bus.tick_apu();
        let _ = bus.service_dmc_dma(cpu.is_odd_cycle());
        if bus.ppu.frame_complete() {
            bus.apu.end_frame();
            let _ = bus.apu.drain_samples();
            break;
        }
    }
}

fn step_frames(cpu: &mut Cpu, bus: &mut Bus, count: usize) {
    for _ in 0..count {
        step_frame(cpu, bus);
    }
}

fn wait_next_render_flip(cpu: &mut Cpu, bus: &mut Bus, max_frames: usize) -> u8 {
    let start = bus.cpu_read(ZP_3D_RENDER_FRAMES as u16);
    for _ in 0..max_frames {
        step_frame(cpu, bus);
        let now = bus.cpu_read(ZP_3D_RENDER_FRAMES as u16);
        if now != start {
            step_frame(cpu, bus);
            return now;
        }
    }
    panic!("render frame did not flip within {max_frames} frames (stuck at {start})");
}

fn tap_button_until_frames(cpu: &mut Cpu, bus: &mut Bus, mask: u8, hold_frames: usize) {
    set_buttons(bus, mask);
    step_frames(cpu, bus, hold_frames);
    set_buttons(bus, 0);
    step_frames(cpu, bus, 2);
}

fn boot_oxide_3d() -> (Cpu, Bus) {
    let rom = build_3d_demo_rom();
    let cart = Cartridge::new(&rom).expect("valid OXIDE 3D ROM");
    let mut bus = Bus::new(cart);
    let mut cpu = Cpu::new();
    cpu.reset(&mut bus);
    (cpu, bus)
}

fn viewport_distinct_colors(bus: &Bus) -> usize {
    let mut seen = Vec::new();
    // Viewport sits at cols 8..=23 (x=64..191), rows 7..=18 (y=56..151)
    for y in 56..152usize {
        for x in 64..192usize {
            let px = bus.ppu.frame_data[y * 256 + x];
            if !seen.contains(&px) {
                seen.push(px);
            }
        }
    }
    seen.len()
}

fn enter_mode_from_title(cpu: &mut Cpu, bus: &mut Bus, target_cursor: u8, expected_mode: u8) {
    // Move cursor from current position to target_cursor
    while bus.cpu_read(ZP_3D_CURSOR as u16) != target_cursor {
        tap_button_until_frames(cpu, bus, BTN_DOWN, 2);
        wait_next_render_flip(cpu, bus, 40);
    }
    tap_button_until_frames(cpu, bus, BTN_START, 2);
    for _ in 0..40 {
        step_frame(cpu, bus);
        if bus.cpu_read(ZP_3D_MODE as u16) == expected_mode {
            break;
        }
    }
    assert_eq!(bus.cpu_read(ZP_3D_MODE as u16), expected_mode);
    wait_next_render_flip(cpu, bus, 60);
}

fn return_to_title(cpu: &mut Cpu, bus: &mut Bus) {
    tap_button_until_frames(cpu, bus, BTN_SELECT, 2);
    for _ in 0..40 {
        step_frame(cpu, bus);
        if bus.cpu_read(ZP_3D_MODE as u16) == MODE_TITLE {
            break;
        }
    }
    assert_eq!(bus.cpu_read(ZP_3D_MODE as u16), MODE_TITLE);
    wait_next_render_flip(cpu, bus, 60);
}

#[test]
fn mappers_0_1_2_4_guard_chr_rom_translate_banks_and_roundtrip_chr_ram_states() {
    // 1. CHR-ROM immutability on Mappers 0, 1, 2, 4 (even with 8 KB CHR-ROM)
    for mapper_id in [0u8, 1, 2, 4] {
        let rom = make_ines_rom(2, 1, mapper_id, 0);
        let mut cart = Cartridge::new(&rom).unwrap();
        let before = cart.mapper.read_chr(0x0123);
        cart.mapper.write_chr(0x0123, before ^ 0xFF);
        assert_eq!(
            cart.mapper.read_chr(0x0123),
            before,
            "mapper {mapper_id} must not mutate 8 KB CHR-ROM"
        );
    }

    // 2. Mapper 1 banked write_chr translation with 4 KB CHR-RAM mode
    let rom1 = make_ines_rom(2, 0, 1, 0);
    let mut cart1 = Cartridge::new(&rom1).unwrap();
    mmc1_write(&mut cart1, 0x8000, 0x1C); // 4 KB CHR mode
    mmc1_write(&mut cart1, 0xA000, 1); // slot 0 -> physical bank 1 ($1000)
    mmc1_write(&mut cart1, 0xC000, 0); // slot 1 -> physical bank 0 ($0000)
    cart1.mapper.write_chr(0x0010, 0x5A);
    cart1.mapper.write_chr(0x1020, 0xC3);
    assert_eq!(cart1.mapper.read_chr(0x0010), 0x5A);
    assert_eq!(cart1.mapper.read_chr(0x1020), 0xC3);
    // Swap banks back to linear and confirm bytes landed in the translated physical offsets
    mmc1_write(&mut cart1, 0xA000, 0);
    mmc1_write(&mut cart1, 0xC000, 1);
    assert_eq!(cart1.mapper.read_chr(0x1010), 0x5A);
    assert_eq!(cart1.mapper.read_chr(0x0020), 0xC3);

    // 3. Mapper 4 banked write_chr translation with chr_inversion=1
    let rom4 = make_ines_rom(4, 0, 4, 0x42);
    let mut cart4 = Cartridge::new(&rom4).unwrap();
    cart4.mapper.write_prg(0x8000, 0x83); // chr_inversion=1, R3 ($0400..$07FF)
    cart4.mapper.write_prg(0x8001, 5); // physical 1 KB bank 5 ($1400)
    cart4.mapper.write_chr(0x0455, 0xE7);
    assert_eq!(cart4.mapper.read_chr(0x0455), 0xE7);
    // Map R2 ($0000..$03FF) to bank 5 and verify physical address matches
    cart4.mapper.write_prg(0x8000, 0x82);
    cart4.mapper.write_prg(0x8001, 5);
    assert_eq!(cart4.mapper.read_chr(0x0055), 0xE7);
    // Map R3 to bank 2 and verify old bank 2 byte is still 0
    cart4.mapper.write_prg(0x8000, 0x83);
    cart4.mapper.write_prg(0x8001, 2);
    assert_eq!(cart4.mapper.read_chr(0x0455), 0x00);

    // 4. Full CHR-RAM save-state round-trip + legacy save-state backward compatibility
    for (mapper_id, legacy_len) in [(0u8, 0usize), (1, 6), (2, 1), (4, 17 + 0x2000)] {
        let flags6 = if mapper_id == 4 { 0x02 } else { 0 };
        let rom = make_ines_rom(2, 0, mapper_id, flags6);
        let mut cart = Cartridge::new(&rom).unwrap();
        cart.mapper.write_chr(0x0042, 0x9D);
        cart.mapper.write_chr(0x1337, 0x4E);

        let full_state = cart.mapper.save_state();
        assert!(
            full_state.len() >= legacy_len + 0x2000,
            "mapper {mapper_id} state must include trailing 8 KB CHR-RAM"
        );

        cart.mapper.write_chr(0x0042, 0x11);
        cart.mapper.write_chr(0x1337, 0x22);
        cart.mapper.load_state(&full_state);
        assert_eq!(cart.mapper.read_chr(0x0042), 0x9D);
        assert_eq!(cart.mapper.read_chr(0x1337), 0x4E);

        // Legacy state lacking trailing CHR-RAM leaves existing CHR-RAM intact
        if legacy_len > 0 {
            let legacy_state = &full_state[..legacy_len];
            cart.mapper.write_chr(0x0042, 0x77);
            cart.mapper.load_state(legacy_state);
            assert_eq!(cart.mapper.read_chr(0x0042), 0x77);
        }
    }
}

#[test]
fn oxide_3d_header_title_and_mode_navigation_work() {
    let rom = build_3d_demo_rom();
    assert_eq!(rom.len(), 16 + THREE_D_DEMO_PRG_SIZE);
    assert_eq!(&rom[0..4], b"NES\x1A");
    assert_eq!(rom[4], 4); // 64 KB PRG
    assert_eq!(rom[5], 0); // 8 KB CHR-RAM
    assert_eq!(rom[6], 0x42); // Mapper 4, Horizontal, Battery PRG-RAM

    let cart = Cartridge::new(&rom).unwrap();
    assert!(matches!(cart.mapper, MapperEnum::Mapper004(_)));
    assert!(cart.has_battery);

    let (mut cpu, mut bus) = boot_oxide_3d();
    let flip1 = wait_next_render_flip(&mut cpu, &mut bus, 80);
    step_frame(&mut cpu, &mut bus);
    let buf1 = bus.cpu_read(ZP_3D_FRONT_BUF as u16);
    assert_eq!(bus.cpu_read(ZP_3D_MODE as u16), MODE_TITLE);
    let colors = viewport_distinct_colors(&bus);
    assert!(
        colors >= 3,
        "Title screen 3D COBRA MK viewport should display depth-cued shades (got {colors})"
    );

    let flip2 = wait_next_render_flip(&mut cpu, &mut bus, 80);
    let buf2 = bus.cpu_read(ZP_3D_FRONT_BUF as u16);
    assert_ne!(flip1, flip2);
    assert_ne!(buf1, buf2, "double-buffer front page must toggle on flip");

    // Cycle cursor Down/Up
    tap_button_until_frames(&mut cpu, &mut bus, BTN_DOWN, 2);
    wait_next_render_flip(&mut cpu, &mut bus, 60);
    assert_eq!(bus.cpu_read(ZP_3D_CURSOR as u16), 1);
    tap_button_until_frames(&mut cpu, &mut bus, BTN_UP, 2);
    wait_next_render_flip(&mut cpu, &mut bus, 60);
    assert_eq!(bus.cpu_read(ZP_3D_CURSOR as u16), 0);

    // Enter and exit every mode cleanly via Select
    enter_mode_from_title(&mut cpu, &mut bus, 0, MODE_VECTOR_FLIGHT);
    return_to_title(&mut cpu, &mut bus);
    enter_mode_from_title(&mut cpu, &mut bus, 1, MODE_RAYCAST_CORRIDOR);
    return_to_title(&mut cpu, &mut bus);
    enter_mode_from_title(&mut cpu, &mut bus, 2, MODE_POLYHEDRON_LAB);
    return_to_title(&mut cpu, &mut bus);
}

#[test]
fn oxide_3d_vector_flight_scores_hits_triggers_sfx_and_persists_sram() {
    let (mut cpu, mut bus) = boot_oxide_3d();
    wait_next_render_flip(&mut cpu, &mut bus, 80);
    enter_mode_from_title(&mut cpu, &mut bus, 0, MODE_VECTOR_FLIGHT);

    let z_before = bus.cpu_read(ZP_3D_ENEMY_Z as u16);
    let front_before = bus.cpu_read(ZP_3D_FRONT_BUF as u16);
    let sfx_before = bus.cpu_read(ZP_3D_SFX_COUNT as u16);

    // First enemy starts centered right in the reticle at (64, 48): fire twin lasers!
    tap_button_until_frames(&mut cpu, &mut bus, BTN_A, 3);
    wait_next_render_flip(&mut cpu, &mut bus, 60);

    let score = (bus.cpu_read(ZP_3D_SCORE_LO as u16) as u16)
        | ((bus.cpu_read(ZP_3D_SCORE_HI as u16) as u16) << 8);
    assert_eq!(score, 25, "laser hit must increment score by +25");
    assert_eq!(bus.cpu_read(ZP_3D_HIT_COUNT as u16), 1);
    assert!(bus.cpu_read(ZP_3D_SFX_COUNT as u16) > sfx_before);
    assert_ne!(bus.cpu_read(ZP_3D_ENEMY_Z as u16), z_before);
    assert_ne!(bus.cpu_read(ZP_3D_FRONT_BUF as u16), front_before);
    assert_eq!(bus.cpu_read(ZP_3D_HIGH_SCORE_LO as u16), 25);

    // Steer reticle right/down cleanly across two render flips
    let ret_x0 = bus.cpu_read(0x30);
    set_buttons(&mut bus, BTN_RIGHT);
    wait_next_render_flip(&mut cpu, &mut bus, 60);
    wait_next_render_flip(&mut cpu, &mut bus, 60);
    set_buttons(&mut bus, 0);
    assert!(bus.cpu_read(0x30) > ret_x0, "reticle must steer right");

    // Verify SRAM signature "OX3D" + checksum
    let sram = bus.get_sram();
    assert_eq!(&sram[0..4], b"OX3D");
    assert_eq!(sram[4], 25);
    assert_eq!(sram[5], 0);
    assert_eq!(sram[7], sram[4] ^ sram[5] ^ 0x3D);

    // Cold reset with persisted SRAM retains high score
    let (mut cpu2, mut bus2) = boot_oxide_3d();
    bus2.set_sram(&sram);
    cpu2.reset(&mut bus2);
    wait_next_render_flip(&mut cpu2, &mut bus2, 80);
    assert_eq!(bus2.cpu_read(ZP_3D_HIGH_SCORE_LO as u16), 25);
}

#[test]
fn oxide_3d_raycast_corridor_turns_walks_collides_and_renders_3_shades() {
    let (mut cpu, mut bus) = boot_oxide_3d();
    wait_next_render_flip(&mut cpu, &mut bus, 80);
    enter_mode_from_title(&mut cpu, &mut bus, 1, MODE_RAYCAST_CORRIDOR);

    assert!(
        viewport_distinct_colors(&bus) >= 4,
        "Raycast Corridor must render background plus 3 distance-shaded colors"
    );

    let x0 = bus.cpu_read(ZP_3D_CAM_X as u16);
    let y0 = bus.cpu_read(ZP_3D_CAM_Y as u16);
    let ang0 = bus.cpu_read(ZP_3D_ANGLE_Y as u16);

    // Walk forward down the corridor (+X)
    set_buttons(&mut bus, BTN_UP);
    wait_next_render_flip(&mut cpu, &mut bus, 120);
    wait_next_render_flip(&mut cpu, &mut bus, 120);
    set_buttons(&mut bus, 0);
    let x1 = bus.cpu_read(ZP_3D_CAM_X as u16);
    assert!(
        x1 > x0,
        "walking forward must increase cam_x ({x0} -> {x1})"
    );

    // Walk straight into the pillar / eastern wall repeatedly to verify collision blocks entry
    set_buttons(&mut bus, BTN_UP | BTN_B);
    for _ in 0..18 {
        wait_next_render_flip(&mut cpu, &mut bus, 120);
    }
    set_buttons(&mut bus, 0);
    let x_wall = bus.cpu_read(ZP_3D_CAM_X as u16);
    // Pillar sits at cell x=8 (cam_x >= 0x80)
    assert!(
        x_wall < 0x80,
        "collision must stop player before entering solid pillar cell 8 (got {x_wall:#04X})"
    );
    assert_eq!(bus.cpu_read(ZP_3D_CAM_Y as u16), y0);

    // Turn right across 2 flips so the held turn is sampled after any in-flight blit
    let sfx0 = bus.cpu_read(ZP_3D_SFX_COUNT as u16);
    set_buttons(&mut bus, BTN_RIGHT);
    wait_next_render_flip(&mut cpu, &mut bus, 120);
    wait_next_render_flip(&mut cpu, &mut bus, 120);
    set_buttons(&mut bus, 0);
    assert_ne!(bus.cpu_read(ZP_3D_ANGLE_Y as u16), ang0);

    let dither0 = bus.cpu_read(0x3B);
    tap_button_until_frames(&mut cpu, &mut bus, BTN_A, 2);
    wait_next_render_flip(&mut cpu, &mut bus, 120);
    wait_next_render_flip(&mut cpu, &mut bus, 120);
    assert!(bus.cpu_read(ZP_3D_SFX_COUNT as u16) > sfx0);
    assert_eq!(bus.cpu_read(0x3B), dither0 ^ 1);
}

#[test]
fn oxide_3d_polyhedron_lab_cycles_meshes_controls_rotation_and_renders_depth_shades() {
    let (mut cpu, mut bus) = boot_oxide_3d();
    wait_next_render_flip(&mut cpu, &mut bus, 80);
    enter_mode_from_title(&mut cpu, &mut bus, 2, MODE_POLYHEDRON_LAB);

    assert_eq!(bus.cpu_read(ZP_3D_MESH_INDEX as u16), 0);
    assert_eq!(bus.cpu_read(ZP_3D_AUTO_TUMBLE as u16), 1);
    assert!(
        viewport_distinct_colors(&bus) >= 4,
        "Polyhedron Lab must render background plus 3 depth-cued shades"
    );

    // Cycle all 4 meshes: 0 -> 1 -> 2 -> 3 -> 0
    for expected in [1u8, 2, 3, 0] {
        tap_button_until_frames(&mut cpu, &mut bus, BTN_A, 2);
        wait_next_render_flip(&mut cpu, &mut bus, 80);
        assert_eq!(bus.cpu_read(ZP_3D_MESH_INDEX as u16), expected);
    }

    // Disable auto-tumble with B, reset angles with Start, verify manual D-Pad rotation
    tap_button_until_frames(&mut cpu, &mut bus, BTN_B, 2);
    wait_next_render_flip(&mut cpu, &mut bus, 80);
    assert_eq!(bus.cpu_read(ZP_3D_AUTO_TUMBLE as u16), 0);

    tap_button_until_frames(&mut cpu, &mut bus, BTN_START, 2);
    wait_next_render_flip(&mut cpu, &mut bus, 80);
    assert_eq!(bus.cpu_read(ZP_3D_ANGLE_Y as u16), 0);
    assert_eq!(bus.cpu_read(ZP_3D_ANGLE_X as u16), 0);

    set_buttons(&mut bus, BTN_RIGHT | BTN_DOWN);
    wait_next_render_flip(&mut cpu, &mut bus, 80);
    wait_next_render_flip(&mut cpu, &mut bus, 80);
    set_buttons(&mut bus, 0);
    assert_ne!(bus.cpu_read(ZP_3D_ANGLE_Y as u16), 0);
    assert_ne!(bus.cpu_read(ZP_3D_ANGLE_X as u16), 0);
}

#[test]
fn oxide_3d_save_state_restores_chr_ram_frame_pixel_for_pixel() {
    let (mut cpu, mut bus) = boot_oxide_3d();
    wait_next_render_flip(&mut cpu, &mut bus, 80);
    // Enter Polyhedron Lab and advance until mid-render/mid-blit
    enter_mode_from_title(&mut cpu, &mut bus, 2, MODE_POLYHEDRON_LAB);
    step_frames(&mut cpu, &mut bus, 5);

    let cpu_state = cpu.save_state();
    let bus_state = bus.save_state();

    // Advance one reference frame from snapshot point and capture rendered pixels
    step_frame(&mut cpu, &mut bus);
    let expected_frame = bus.ppu.frame_data.clone();

    // Mutate state drastically by advancing many more frames + changing mesh
    tap_button_until_frames(&mut cpu, &mut bus, BTN_A, 2);
    step_frames(&mut cpu, &mut bus, 25);
    assert_ne!(bus.ppu.frame_data, expected_frame);

    // Restore snapshot, step the exact same single frame, assert pixel-for-pixel parity!
    assert!(cpu.load_state(&cpu_state));
    assert!(bus.load_state(&bus_state));
    step_frame(&mut cpu, &mut bus);
    assert_eq!(
        bus.ppu.frame_data, expected_frame,
        "CHR-RAM save-state restore must reproduce identical frame pixels"
    );
}

#[test]
fn metaos_and_cli_integrate_oxide_3d_and_reject_invalid_flags() {
    let temp_guard = TempDirGuard(unique_temp_path("metaos", "dir"));
    let temp_dir = &temp_guard.0;
    let saves_dir = temp_dir.join("saves");
    fs::create_dir_all(&saves_dir).unwrap();
    let cfg = EmulatorConfig::default();
    let db = RomDatabase::new();

    let shelf = scan_rom_shelf(&cfg, &db, &saves_dir);
    let entry = shelf
        .iter()
        .find(|e| e.path == THREE_D_DEMO_VIRTUAL_PATH)
        .expect("OXIDE 3D must appear on MetaOS shelf");
    assert_eq!(entry.display_title, THREE_D_DEMO_TITLE);
    assert_eq!(entry.mapper, Some(4));
    assert_eq!(entry.chr_kb, 0);
    assert!(entry.has_battery);
    assert!(entry.is_builtin);

    let inspected =
        CartridgeInspectorInfo::inspect(THREE_D_DEMO_VIRTUAL_PATH, &cfg, &db, &saves_dir)
            .expect("CartridgeInspectorInfo::inspect must succeed");
    assert_eq!(inspected.file_name, "OXIDE 3D [BUILT-IN]");
    assert_eq!(inspected.region.as_deref(), Some("NTSC"));
    assert!(inspected.is_builtin);
    assert_eq!(inspected.mapper, Some(4));
    assert_eq!(inspected.chr_kb, 0);
    assert!(inspected.has_battery);

    // CLI export + headless boot + invalid flag failure
    let bin = env!("CARGO_BIN_EXE_oxidenes");
    let export_path = temp_dir.join("oxide_3d.nes");
    let export_out = Command::new(bin)
        .args(["--export-3d-rom", export_path.to_str().unwrap(), "--quiet"])
        .output()
        .expect("run --export-3d-rom");
    assert!(export_out.status.success());
    let exported = fs::read(&export_path).expect("read exported ROM");
    assert_eq!(exported, build_3d_demo_rom());

    let report_path = temp_dir.join("report.json");
    let run_out = Command::new(bin)
        .args([
            "--headless",
            "--3d-demo",
            "--frames",
            "60",
            "--watch-ram",
            "0x0010..=0x0024",
            "--report-json",
            report_path.to_str().unwrap(),
            "--quiet",
        ])
        .output()
        .expect("run --headless --3d-demo");
    assert!(
        run_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&run_out.stderr)
    );
    assert!(report_path.exists());

    let conflict_out = Command::new(bin)
        .args(["--headless", "--3d-demo", "--test-game", "--quiet"])
        .output()
        .expect("run conflicting flags");
    assert!(!conflict_out.status.success());

    let bad_out = Command::new(bin)
        .args(["--headless", "--not-a-real-flag"])
        .output()
        .expect("run invalid flag");
    assert!(!bad_out.status.success());
}

#[derive(Default)]
struct NmiCycleStats {
    max_blit_cycles: usize,
    max_flip_cycles: usize,
    max_other_cycles: usize,
    blit_samples: usize,
    flip_samples: usize,
}

fn step_frame_measuring_nmi(cpu: &mut Cpu, bus: &mut Bus, nmi_vec: u16, stats: &mut NmiCycleStats) {
    let mut in_nmi = false;
    let mut nmi_cycles = 0usize;
    let mut saw_blit = false;
    let mut saw_oam = false;
    loop {
        cpu.clock(bus);
        bus.tick(1);
        bus.tick_apu();
        let _ = bus.service_dmc_dma(cpu.is_odd_cycle());

        if !in_nmi && cpu.pc == nmi_vec.wrapping_add(1) {
            in_nmi = true;
            nmi_cycles = 1; // cycle 1 of 7-cycle HW NMI push + 3-cycle PHA
            saw_blit = false;
            saw_oam = false;
        } else if in_nmi {
            nmi_cycles += 1;
            if cpu.cycles == 0 {
                if (0x8000..=0x9FFF).contains(&cpu.pc) {
                    saw_blit = true;
                }
                if bus.cpu_read(cpu.pc) == 0x8D
                    && bus.cpu_read(cpu.pc + 1) == 0x14
                    && bus.cpu_read(cpu.pc + 2) == 0x40
                {
                    saw_oam = true;
                }
                if bus.cpu_read(cpu.pc) == 0x8D
                    && bus.cpu_read(cpu.pc + 1) == 0x00
                    && bus.cpu_read(cpu.pc + 2) == 0x20
                {
                    // nmi_cycles already includes 7-cycle HW push; add STA $2000 (4) + worst-case latency (6).
                    let total = nmi_cycles + 4 + 6;
                    if saw_blit {
                        stats.max_blit_cycles = stats.max_blit_cycles.max(total);
                        stats.blit_samples += 1;
                    } else if saw_oam {
                        stats.max_flip_cycles = stats.max_flip_cycles.max(total);
                        stats.flip_samples += 1;
                    } else {
                        stats.max_other_cycles = stats.max_other_cycles.max(total);
                    }
                    in_nmi = false;
                }
            }
        }
        if bus.ppu.frame_complete() {
            bus.apu.end_frame();
            let _ = bus.apu.drain_samples();
            break;
        }
    }
}

fn measure_frames(
    cpu: &mut Cpu,
    bus: &mut Bus,
    nmi_vec: u16,
    count: usize,
    stats: &mut NmiCycleStats,
) {
    for _ in 0..count {
        step_frame_measuring_nmi(cpu, bus, nmi_vec, stats);
    }
}

#[test]
fn oxide_3d_nmi_vblank_cycle_budget_and_hud_cap_stay_under_limit() {
    let (mut cpu, mut bus) = boot_oxide_3d();
    let nmi_vec = (bus.cpu_read(0xFFFA) as u16) | ((bus.cpu_read(0xFFFB) as u16) << 8);
    let mut stats = NmiCycleStats::default();

    // Title
    measure_frames(&mut cpu, &mut bus, nmi_vec, 25, &mut stats);

    // Vector Flight with score & high score at 9975 (0x26F7), firing to hit 9999 cap
    set_buttons(&mut bus, BTN_START);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 2, &mut stats);
    set_buttons(&mut bus, 0);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 20, &mut stats);
    assert_eq!(bus.cpu_read(ZP_3D_MODE as u16), MODE_VECTOR_FLIGHT);

    // Seed score = 9975 (0x26F7) and high score = 9975, then hit approaching enemy twice
    bus.cpu_write(ZP_3D_SCORE_LO as u16, 0xF7);
    bus.cpu_write(ZP_3D_SCORE_HI as u16, 0x26);
    bus.cpu_write(ZP_3D_HIGH_SCORE_LO as u16, 0xF7);
    bus.cpu_write(0x2B, 0x26); // ZP_HIGH_SCORE_HI
    bus.cpu_write(ZP_3D_HIT_COUNT as u16, 99);
    set_buttons(&mut bus, BTN_A);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 3, &mut stats);
    set_buttons(&mut bus, 0);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 25, &mut stats);

    let capped_score = (bus.cpu_read(ZP_3D_SCORE_LO as u16) as u16)
        | ((bus.cpu_read(ZP_3D_SCORE_HI as u16) as u16) << 8);
    assert_eq!(capped_score, 9999, "score must cap at 9999 (0x270F)");
    let sram = bus.get_sram();
    let sram_hi = (sram[4] as u16) | ((sram[5] as u16) << 8);
    assert_eq!(sram_hi, 9999, "SRAM high score must cap at 9999");
    assert_eq!(sram[7], sram[4] ^ sram[5] ^ 0x3D);
    // Verify precomputed HUD digits are strictly valid digit tiles (TILE_0..=TILE_0+9 = 0x1B..=0x24)
    for addr in 0x6050u16..=0x6059 {
        let tile = bus.cpu_read(addr);
        assert!(
            (0x1B..=0x24).contains(&tile),
            "HUD tile at {addr:#06X} must be a digit, got {tile:#04X}"
        );
    }
    assert_eq!(bus.cpu_read(0x6050), 0x24); // '9'
    assert_eq!(bus.cpu_read(0x6053), 0x24); // '9'
    assert_eq!(bus.cpu_read(0x6054), 0x24); // '9'
    assert_eq!(bus.cpu_read(0x6057), 0x24); // '9'
    assert_eq!(bus.cpu_read(0x6058), 0x24); // hit count display capped at '99'
    assert_eq!(bus.cpu_read(0x6059), 0x24);

    // Force chunk-15-only dirty blit scenario (chunks 0..=14 clean, chunk 15 dirty)
    while bus.cpu_read(0x1A) != 0 {
        step_frame_measuring_nmi(&mut cpu, &mut bus, nmi_vec, &mut stats);
    }
    for c in 0..16u16 {
        bus.cpu_write(0x6010 + c, if c == 15 { 1 } else { 0 });
        bus.cpu_write(0x6020 + c, 0);
        bus.cpu_write(0x6030 + c, 0);
    }
    bus.cpu_write(0x2A, 0); // ZP_BLIT_CHUNK
    bus.cpu_write(0x1A, 1); // ZP_3D_BLIT_PENDING
    measure_frames(&mut cpu, &mut bus, nmi_vec, 8, &mut stats);

    // Raycast Corridor
    set_buttons(&mut bus, BTN_SELECT);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 2, &mut stats);
    set_buttons(&mut bus, 0);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 15, &mut stats);
    set_buttons(&mut bus, BTN_DOWN);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 2, &mut stats);
    set_buttons(&mut bus, 0);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 15, &mut stats);
    set_buttons(&mut bus, BTN_START);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 2, &mut stats);
    set_buttons(&mut bus, 0);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 35, &mut stats);
    assert_eq!(bus.cpu_read(ZP_3D_MODE as u16), MODE_RAYCAST_CORRIDOR);

    // Polyhedron Lab
    set_buttons(&mut bus, BTN_SELECT);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 2, &mut stats);
    set_buttons(&mut bus, 0);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 15, &mut stats);
    while bus.cpu_read(ZP_3D_CURSOR as u16) != 2 {
        set_buttons(&mut bus, BTN_DOWN);
        measure_frames(&mut cpu, &mut bus, nmi_vec, 2, &mut stats);
        set_buttons(&mut bus, 0);
        measure_frames(&mut cpu, &mut bus, nmi_vec, 15, &mut stats);
    }
    set_buttons(&mut bus, BTN_START);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 2, &mut stats);
    set_buttons(&mut bus, 0);
    measure_frames(&mut cpu, &mut bus, nmi_vec, 25, &mut stats);
    assert_eq!(bus.cpu_read(ZP_3D_MODE as u16), MODE_POLYHEDRON_LAB);

    eprintln!(
        "NMI_CYCLES max_blit={} ({} samples) max_flip={} ({} samples) max_other={}",
        stats.max_blit_cycles,
        stats.blit_samples,
        stats.max_flip_cycles,
        stats.flip_samples,
        stats.max_other_cycles
    );
    assert!(stats.blit_samples > 0 && stats.flip_samples > 0);
    assert!(
        stats.max_blit_cycles < 2150,
        "worst-case blit NMI exceeded safety margin: {}",
        stats.max_blit_cycles
    );
    assert!(
        stats.max_flip_cycles < 2150,
        "worst-case flip NMI exceeded safety margin: {}",
        stats.max_flip_cycles
    );
    assert!(stats.max_other_cycles < 2150);
}

#[test]
fn oxide_3d_boost_corrupted_sram_mapper4_2kb_chr_and_legacy_bus_state() {
    // 1. Vector Flight B boost approaches faster than normal speed
    let (mut cpu_norm, mut bus_norm) = boot_oxide_3d();
    wait_next_render_flip(&mut cpu_norm, &mut bus_norm, 80);
    enter_mode_from_title(&mut cpu_norm, &mut bus_norm, 0, MODE_VECTOR_FLIGHT);
    let z_norm_start = bus_norm.cpu_read(ZP_3D_ENEMY_Z as u16);
    wait_next_render_flip(&mut cpu_norm, &mut bus_norm, 60);
    wait_next_render_flip(&mut cpu_norm, &mut bus_norm, 60);
    let delta_norm = z_norm_start - bus_norm.cpu_read(ZP_3D_ENEMY_Z as u16);

    let (mut cpu_boost, mut bus_boost) = boot_oxide_3d();
    wait_next_render_flip(&mut cpu_boost, &mut bus_boost, 80);
    enter_mode_from_title(&mut cpu_boost, &mut bus_boost, 0, MODE_VECTOR_FLIGHT);
    let z_boost_start = bus_boost.cpu_read(ZP_3D_ENEMY_Z as u16);
    set_buttons(&mut bus_boost, BTN_B);
    wait_next_render_flip(&mut cpu_boost, &mut bus_boost, 60);
    wait_next_render_flip(&mut cpu_boost, &mut bus_boost, 60);
    set_buttons(&mut bus_boost, 0);
    let delta_boost = z_boost_start - bus_boost.cpu_read(ZP_3D_ENEMY_Z as u16);
    assert!(
        delta_boost > delta_norm,
        "B boost must advance enemy Z faster ({delta_boost} vs {delta_norm})"
    );

    // 2. Corrupted SRAM checksum resets high score to 0 and restores OX3D signature
    let (mut cpu_bad, mut bus_bad) = boot_oxide_3d();
    let mut corrupt = vec![0u8; 0x2000];
    corrupt[0..4].copy_from_slice(b"OX3D");
    corrupt[4] = 50;
    corrupt[5] = 0;
    corrupt[7] = 0xFF; // bad checksum
    bus_bad.set_sram(&corrupt);
    cpu_bad.reset(&mut bus_bad);
    wait_next_render_flip(&mut cpu_bad, &mut bus_bad, 80);
    assert_eq!(bus_bad.cpu_read(ZP_3D_HIGH_SCORE_LO as u16), 0);
    let fixed_sram = bus_bad.get_sram();
    assert_eq!(&fixed_sram[0..4], b"OX3D");
    assert_eq!(fixed_sram[4], 0);
    assert_eq!(fixed_sram[5], 0);
    assert_eq!(fixed_sram[7], 0x3D);

    // 3. Mapper004 R0/R1 2 KB CHR-RAM banking (both chr_inversion=0 and chr_inversion=1)
    let rom4 = make_ines_rom(4, 0, 4, 0x42);
    let mut cart4 = Cartridge::new(&rom4).unwrap();
    // chr_inversion = 0: R0 maps $0000..=$07FF (even/odd pair), R1 maps $0800..=$0FFF
    cart4.mapper.write_prg(0x8000, 0x00);
    cart4.mapper.write_prg(0x8001, 4); // R0 -> physical banks 4, 5 ($1000..$17FF)
    cart4.mapper.write_prg(0x8000, 0x01);
    cart4.mapper.write_prg(0x8001, 6); // R1 -> physical banks 6, 7 ($1800..$1FFF)
    cart4.mapper.write_chr(0x0012, 0xA1); // bank 4 offset 0x12
    cart4.mapper.write_chr(0x0434, 0xB2); // bank 5 offset 0x34
    cart4.mapper.write_chr(0x0856, 0xC3); // bank 6 offset 0x56
    cart4.mapper.write_chr(0x0C78, 0xD4); // bank 7 offset 0x78
                                          // Flip to chr_inversion = 1: R0 is at $1000..=$17FF, R1 is at $1800..=$1FFF
    cart4.mapper.write_prg(0x8000, 0x80);
    assert_eq!(cart4.mapper.read_chr(0x1012), 0xA1);
    assert_eq!(cart4.mapper.read_chr(0x1434), 0xB2);
    assert_eq!(cart4.mapper.read_chr(0x1856), 0xC3);
    assert_eq!(cart4.mapper.read_chr(0x1C78), 0xD4);

    // 4. Bus::load_state legacy save-state backward compatibility (no trailing 8 KB CHR-RAM)
    let mut legacy_cart = Cartridge::new(&rom4).unwrap();
    legacy_cart.mapper.write_prg(0x6010, 0x5E);
    legacy_cart.mapper.write_prg(0x8000, 0x82);
    legacy_cart.mapper.write_prg(0x8001, 3);
    legacy_cart.mapper.write_chr(0x0010, 0x11);
    let legacy_bus_src = Bus::new(legacy_cart);
    let full_bus_state = legacy_bus_src.save_state();

    // Rewrite Bus save-state blob stripping the final 0x2000 bytes from the mapper state chunk
    let mut pos = 2048usize; // cpu_ram
    let ppu_len = u32::from_le_bytes(full_bus_state[pos..pos + 4].try_into().unwrap()) as usize;
    pos += 4 + ppu_len;
    let sram_len = u32::from_le_bytes(full_bus_state[pos..pos + 4].try_into().unwrap()) as usize;
    pos += 4 + sram_len;
    let mapper_len_pos = pos;
    let mapper_len = u32::from_le_bytes(full_bus_state[pos..pos + 4].try_into().unwrap()) as usize;
    assert!(mapper_len > 0x2000);
    let trimmed_mapper_len = mapper_len - 0x2000;
    let mut legacy_bus_state = Vec::with_capacity(full_bus_state.len() - 0x2000);
    legacy_bus_state.extend_from_slice(&full_bus_state[..mapper_len_pos]);
    legacy_bus_state.extend_from_slice(&(trimmed_mapper_len as u32).to_le_bytes());
    legacy_bus_state.extend_from_slice(
        &full_bus_state[mapper_len_pos + 4..mapper_len_pos + 4 + trimmed_mapper_len],
    );
    legacy_bus_state.extend_from_slice(&full_bus_state[mapper_len_pos + 4 + mapper_len..]);

    let mut target_cart = Cartridge::new(&rom4).unwrap();
    target_cart.mapper.write_prg(0x8000, 0x82);
    target_cart.mapper.write_prg(0x8001, 3);
    target_cart.mapper.write_chr(0x0010, 0xFE); // sentinel CHR-RAM byte must survive legacy load
    let mut target_bus = Bus::new(target_cart);
    assert!(target_bus.load_state(&legacy_bus_state));
    assert_eq!(target_bus.cartridge.mapper.read_prg(0x6010), 0x5E);
    assert_eq!(target_bus.cartridge.mapper.read_chr(0x0010), 0xFE);
}
