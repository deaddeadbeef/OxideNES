mod common;

use common::synthetic_rom::make_ines_rom;
use oxidenes::config::EmulatorConfig;
use oxidenes::headless::HeadlessRunReport;
use oxidenes::metaos::rom_save_stem;
use oxidenes::rom_discovery::{
    consolidate_link_in_library, link_single_rom_to_library, prune_broken_links,
    restore_dismissed_roms, run_discovery_scan, unlink_rom_from_library, LibraryIndex,
};
use oxidenes::rom_library::{is_nes_link_file, read_rom_bytes, resolve_rom_target};
use oxidenes::romdb::RomDatabase;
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
        "oxidenes-discovery-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn find_vault_entry(vault: &std::path::Path, stem: &str) -> PathBuf {
    let direct = vault.join(format!("{stem}.nes"));
    if fs::symlink_metadata(&direct).is_ok() {
        direct
    } else {
        vault.join(format!("{stem}.nes.link"))
    }
}

fn make_tagged_rom(tag_byte: u8) -> Vec<u8> {
    let mut rom = make_ines_rom(1, 1, 0, 0x00);
    rom[16] = 0xEA; // NOP
    rom[17] = tag_byte;
    rom[18] = 0x4C;
    rom[19] = 0x00;
    rom[20] = 0xC0;
    rom[16 + 0x3FFC] = 0x00;
    rom[16 + 0x3FFD] = 0xC0;
    rom
}

fn make_ram_increment_rom() -> Vec<u8> {
    let mut rom = make_ines_rom(1, 1, 0, 0x00);
    let prg_start = 16;
    // INC $0010 ; JMP $C000
    rom[prg_start] = 0xE6;
    rom[prg_start + 1] = 0x10;
    rom[prg_start + 2] = 0x4C;
    rom[prg_start + 3] = 0x00;
    rom[prg_start + 4] = 0xC0;
    rom[prg_start + 0x3FFC] = 0x00;
    rom[prg_start + 0x3FFD] = 0xC0;
    rom
}

#[test]
fn discovery_crawls_dedups_by_crc_and_disambiguates_name_collisions() {
    let root = temp_dir("crawl-dedup");
    let source_a = root.join("source_a");
    let source_b = root.join("source_b");
    let vault = root.join("vault");

    fs::create_dir_all(source_a.join("nested")).unwrap();
    fs::create_dir_all(source_a.join(".hidden")).unwrap();
    fs::create_dir_all(&source_b).unwrap();

    let rom_one = make_tagged_rom(0x11);
    let rom_two = make_tagged_rom(0x22);

    fs::write(source_a.join("nested/quest.nes"), &rom_one).unwrap();
    // Exact CRC32 duplicate under another name/folder should be recorded as alternate source only
    fs::write(source_b.join("quest_duplicate.nes"), &rom_one).unwrap();
    // Different CRC32 sharing the same filename must be disambiguated with [CRC32]
    fs::write(source_b.join("quest.nes"), &rom_two).unwrap();
    // Hidden folders and non-iNES files must be skipped
    fs::write(source_a.join(".hidden/secret.nes"), make_tagged_rom(0x33)).unwrap();
    fs::write(
        source_a.join("not_a_rom.nes"),
        b"NOT_INES_PAYLOAD_1234567890",
    )
    .unwrap();

    let romdb = RomDatabase::new();
    let first = run_discovery_scan(&[source_a.clone(), source_b.clone()], &vault, &romdb);
    assert_eq!(first.newly_linked, 2);
    assert_eq!(first.broken_links, 0);

    let vault_entries: Vec<PathBuf> = fs::read_dir(&vault)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| !n.starts_with('.'))
        })
        .collect();
    assert_eq!(
        vault_entries.len(),
        2,
        "expected 2 unique CRC links in vault"
    );

    let mut payloads: Vec<Vec<u8>> = vault_entries
        .iter()
        .map(|p| read_rom_bytes(p).expect("read linked ROM"))
        .collect();
    payloads.sort();
    let mut expected = vec![rom_one, rom_two];
    expected.sort();
    assert_eq!(payloads, expected);

    let index = LibraryIndex::load(&vault);
    assert_eq!(index.records.len(), 2);

    // Rescan must be idempotent
    let second = run_discovery_scan(&[source_a, source_b], &vault, &romdb);
    assert_eq!(second.newly_linked, 0);
    assert_eq!(second.already_present, 2);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn unlink_and_external_symlink_delete_respect_dismissed_and_restore() {
    let root = temp_dir("dismiss-restore");
    let source = root.join("source");
    let vault = root.join("vault");
    fs::create_dir_all(&source).unwrap();

    let alpha_src = source.join("alpha.nes");
    let beta_src = source.join("beta.nes");
    fs::write(&alpha_src, make_tagged_rom(0x41)).unwrap();
    fs::write(&beta_src, make_tagged_rom(0x42)).unwrap();

    let romdb = RomDatabase::new();
    let initial = run_discovery_scan(std::slice::from_ref(&source), &vault, &romdb);
    assert_eq!(initial.newly_linked, 2);

    // 1. Explicit unlink via MetaOS API keeps source file intact and marks dismissed
    let alpha_link = find_vault_entry(&vault, "alpha");
    unlink_rom_from_library(&alpha_link, &vault).expect("unlink alpha");
    assert!(
        alpha_src.is_file(),
        "source alpha.nes must remain untouched"
    );
    assert!(
        fs::symlink_metadata(&alpha_link).is_err(),
        "vault symlink must be removed"
    );

    // 2. External symlink removal in Finder/Explorer is detected on next scan without zombie relink
    let beta_link = find_vault_entry(&vault, "beta");
    fs::remove_file(&beta_link).expect("simulate Finder/Explorer symlink deletion");

    let rescan = run_discovery_scan(std::slice::from_ref(&source), &vault, &romdb);
    assert_eq!(rescan.newly_linked, 0);
    assert_eq!(rescan.skipped_dismissed, 2);
    assert!(alpha_src.is_file());
    assert!(beta_src.is_file());
    assert!(fs::symlink_metadata(&alpha_link).is_err());
    assert!(fs::symlink_metadata(&beta_link).is_err());

    // 3. Single-file explicit link clears dismissal for alpha only
    link_single_rom_to_library(&alpha_src, &vault).expect("re-link alpha explicitly");
    let alpha_link = find_vault_entry(&vault, "alpha");
    assert!(read_rom_bytes(&alpha_link).is_ok());

    let rescan_after_alpha = run_discovery_scan(std::slice::from_ref(&source), &vault, &romdb);
    assert_eq!(rescan_after_alpha.skipped_dismissed, 1);
    assert!(fs::symlink_metadata(&beta_link).is_err());

    // 4. Restore dismissed clears remaining dismissal for beta so next scan relinks it
    let restored = restore_dismissed_roms(&vault);
    assert_eq!(restored, 1);
    let rescan_after_restore = run_discovery_scan(&[source], &vault, &romdb);
    assert_eq!(rescan_after_restore.newly_linked, 1);
    let beta_link = find_vault_entry(&vault, "beta");
    assert!(read_rom_bytes(&beta_link).is_ok());

    let _ = fs::remove_dir_all(root);
}

#[test]
fn moved_rom_self_heals_broken_link_preserving_save_stem_and_prune_removes_dead_links() {
    let root = temp_dir("heal-prune");
    let root_a = root.join("root_a");
    let root_b = root.join("root_b");
    let vault = root.join("vault");
    fs::create_dir_all(&root_a).unwrap();
    fs::create_dir_all(&root_b).unwrap();

    let payload = make_tagged_rom(0x55);
    let old_path = root_a.join("portable_hero.nes");
    let new_path = root_b.join("portable_hero_moved.nes");
    fs::write(&old_path, &payload).unwrap();

    let romdb = RomDatabase::new();
    let init = run_discovery_scan(&[root_a.clone(), root_b.clone()], &vault, &romdb);
    assert_eq!(init.newly_linked, 1);

    let vault_link = find_vault_entry(&vault, "portable_hero");
    assert_eq!(
        rom_save_stem(&vault_link.to_string_lossy()),
        Some("portable_hero".to_string())
    );

    // Move the underlying ROM to another watched directory under a new filename
    fs::rename(&old_path, &new_path).unwrap();
    let (_, broken_before) = resolve_rom_target(&vault_link).expect("link entry exists");
    assert!(
        broken_before,
        "moved target should temporarily make link broken"
    );

    // Discovery self-heals the existing vault filename to point at new_path, keeping save stem!
    let heal = run_discovery_scan(&[root_a, root_b], &vault, &romdb);
    assert_eq!(heal.healed_links, 1);
    assert_eq!(heal.broken_links, 0);
    let (resolved, broken_after) = resolve_rom_target(&vault_link).expect("healed link");
    assert!(!broken_after);
    assert_eq!(
        fs::canonicalize(&resolved).unwrap(),
        fs::canonicalize(&new_path).unwrap()
    );
    assert_eq!(
        rom_save_stem(&vault_link.to_string_lossy()),
        Some("portable_hero".to_string())
    );
    assert_eq!(read_rom_bytes(&vault_link).unwrap(), payload);

    // Permanently remove target and clean broken links
    fs::remove_file(&new_path).unwrap();
    let pruned = prune_broken_links(&vault);
    assert_eq!(pruned, 1);
    assert!(fs::symlink_metadata(&vault_link).is_err());

    let _ = fs::remove_dir_all(root);
}

#[test]
fn pointer_link_file_cli_discovery_and_headless_execution_work_end_to_end() {
    let root = temp_dir("pointer-cli");
    let source = root.join("source");
    let vault = root.join("vault");
    let saves = root.join("saves");
    let cfg_path = root.join("config.json");
    let report_path = root.join("report.json");
    fs::create_dir_all(&source).unwrap();
    fs::create_dir_all(&saves).unwrap();

    fs::write(source.join("star_counter.nes"), make_ram_increment_rom()).unwrap();
    fs::write(
        &cfg_path,
        serde_json::to_string_pretty(&EmulatorConfig::default()).unwrap(),
    )
    .unwrap();

    // Force Tier-3 .nes.link pointer creation to simulate Windows without Developer Mode
    let discover_out = Command::new(oxidenes_binary())
        .arg("--config")
        .arg(&cfg_path)
        .arg("--discover-roms")
        .arg(&source)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_FORCE_POINTER_LINKS", "1")
        .output()
        .expect("run --discover-roms with forced pointer links");
    assert!(
        discover_out.status.success(),
        "--discover-roms failed: {}",
        String::from_utf8_lossy(&discover_out.stderr)
    );

    let pointer_link = vault.join("star_counter.nes.link");
    assert!(pointer_link.is_file() && is_nes_link_file(&pointer_link));
    assert_eq!(
        rom_save_stem(&pointer_link.to_string_lossy()),
        Some("star_counter".to_string())
    );

    // Execute the .nes.link pointer file directly through --headless
    let run_out = Command::new(oxidenes_binary())
        .arg("--headless")
        .arg(&pointer_link)
        .args(["--frames", "5", "--watch-ram", "0x0010", "--report-json"])
        .arg(&report_path)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_SAVES_DIR", &saves)
        .output()
        .expect("run headless on .nes.link");
    assert!(
        run_out.status.success(),
        "headless execution on .nes.link failed: {}",
        String::from_utf8_lossy(&run_out.stderr)
    );

    let report: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&report_path).unwrap()).expect("parse report");
    assert!(
        report.watched_memory.get("0x0010").copied().unwrap_or(0) > 0,
        "expected RAM increment from executing .nes.link ROM"
    );

    // Delete source file -> pointer link becomes broken -> --clean-broken-links removes it
    fs::remove_file(source.join("star_counter.nes")).unwrap();
    let clean_out = Command::new(oxidenes_binary())
        .arg("--clean-broken-links")
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .output()
        .expect("run --clean-broken-links");
    assert!(clean_out.status.success());
    assert!(!pointer_link.exists());

    // --restore-dismissed-roms exits cleanly with summary
    let restore_out = Command::new(oxidenes_binary())
        .arg("--restore-dismissed-roms")
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .output()
        .expect("run --restore-dismissed-roms");
    assert!(restore_out.status.success());

    let _ = fs::remove_dir_all(root);
}

#[test]
fn headless_metaos_consolidates_and_unlinks_discovered_roms() {
    let root = temp_dir("metaos-manage");
    let source = root.join("source");
    let vault = root.join("vault");
    let saves = root.join("saves");
    let cfg_path = root.join("config.json");
    let report1 = root.join("r1.json");
    let report2 = root.join("r2.json");
    fs::create_dir_all(&source).unwrap();
    fs::create_dir_all(&saves).unwrap();

    let alpha_src = source.join("alpha_brew.nes");
    let zeta_src = source.join("zeta_brew.nes");
    let alpha_bytes = make_tagged_rom(0x61);
    let zeta_bytes = make_tagged_rom(0x7A);
    fs::write(&alpha_src, &alpha_bytes).unwrap();
    fs::write(&zeta_src, &zeta_bytes).unwrap();

    let cfg = EmulatorConfig {
        auto_discover_roms: true,
        watch_directories: vec![source.to_string_lossy().to_string()],
        ..Default::default()
    };
    fs::write(&cfg_path, serde_json::to_string_pretty(&cfg).unwrap()).unwrap();

    // Step 1: Launch MetaOS with auto-discovery enabled, open ROM Shelf,
    // navigate down twice (0=OXIDE RUNNER, 1=alpha_brew, 2=zeta_brew), press DEL to unlink zeta_brew.
    let out1 = Command::new(oxidenes_binary())
        .args([
            "--headless",
            "--headless-menu",
            "--config",
        ])
        .arg(&cfg_path)
        .args([
            "--frames",
            "12",
            "--input-script",
            "wait:1; tap:menu:down; tap:menu:enter; tap:menu:down; tap:menu:down; tap:menu:del; wait:2",
            "--report-json",
        ])
        .arg(&report1)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &source)
        .env("OXIDENES_SAVES_DIR", &saves)
        .output()
        .expect("run headless MetaOS del unlink");
    assert!(
        out1.status.success(),
        "MetaOS del unlink failed: {}",
        String::from_utf8_lossy(&out1.stderr)
    );

    let r1: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&report1).unwrap()).unwrap();
    assert_eq!(r1.final_ui_state, "menu:rom_shelf");
    assert!(zeta_src.is_file(), "source zeta_brew.nes must be preserved");
    assert!(
        fs::symlink_metadata(vault.join("zeta_brew.nes")).is_err()
            && fs::symlink_metadata(vault.join("zeta_brew.nes.link")).is_err(),
        "zeta_brew link must be unlinked from vault"
    );
    assert!(
        fs::symlink_metadata(find_vault_entry(&vault, "alpha_brew")).is_ok(),
        "alpha_brew link should still exist in vault"
    );

    // Step 2: Re-open ROM Shelf, open CartridgeInspector on alpha_brew (row 1),
    // select Consolidate Copy (action index 2: StartFresh, ToggleFavorite, ConsolidateCopy).
    let out2 = Command::new(oxidenes_binary())
        .args([
            "--headless",
            "--headless-menu",
            "--config",
        ])
        .arg(&cfg_path)
        .args([
            "--frames",
            "14",
            "--input-script",
            "wait:1; tap:menu:down; tap:menu:enter; tap:menu:down; tap:menu:enter; tap:menu:down; tap:menu:down; tap:menu:enter; wait:2",
            "--report-json",
        ])
        .arg(&report2)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &source)
        .env("OXIDENES_SAVES_DIR", &saves)
        .output()
        .expect("run headless MetaOS consolidate");
    assert!(
        out2.status.success(),
        "MetaOS consolidate failed: {}",
        String::from_utf8_lossy(&out2.stderr)
    );

    let r2: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&report2).unwrap()).unwrap();
    assert_eq!(r2.final_ui_state, "menu:cartridge_inspector");

    let alpha_vault = vault.join("alpha_brew.nes");
    let meta = fs::symlink_metadata(&alpha_vault).expect("consolidated vault copy exists");
    assert!(
        meta.is_file() && !meta.file_type().is_symlink(),
        "expected consolidated alpha_brew.nes to be a standalone regular file"
    );
    assert_eq!(fs::read(&alpha_vault).unwrap(), alpha_bytes);
    // Rescan keeps zeta_brew dismissed
    assert!(
        fs::symlink_metadata(vault.join("zeta_brew.nes")).is_err()
            && fs::symlink_metadata(vault.join("zeta_brew.nes.link")).is_err(),
        "dismissed zeta_brew must not reappear on rescan"
    );

    // Consolidating an already-copied vault file is idempotent, while missing files error cleanly
    let consolidated_again =
        consolidate_link_in_library(&alpha_vault, &vault).expect("consolidate is idempotent");
    assert_eq!(consolidated_again, alpha_vault);
    assert!(consolidate_link_in_library(&root.join("missing.nes"), &vault).is_err());

    let _ = fs::remove_dir_all(root);
}
