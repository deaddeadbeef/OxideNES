mod common;

use common::synthetic_rom::{build_test_zip, make_ines_rom};
use oxidenes::config::EmulatorConfig;
use oxidenes::headless::HeadlessRunReport;
use oxidenes::metaos::rom_save_stem;
use oxidenes::rom_discovery::{
    auto_ingest_rom_for_open, auto_ingest_rom_or_pack_for_open, compute_directory_tree_fingerprint,
    consolidate_link_in_library, effective_manual_discovery_roots, link_single_rom_to_library,
    prune_broken_links, restore_dismissed_roms, run_discovery_scan, try_heal_broken_rom_link,
    unlink_rom_from_library, LibraryIndex,
};
use oxidenes::rom_library::{
    is_nes_link_file, normalize_canonical_path, read_rom_bytes, resolve_rom_link_spec,
    resolve_rom_target,
};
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
    for ext in ["nes", "zip", "nes.link"] {
        let candidate = vault.join(format!("{stem}.{ext}"));
        if fs::symlink_metadata(&candidate).is_ok() {
            return candidate;
        }
    }
    vault.join(format!("{stem}.nes.link"))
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
    // navigate down three times (0=OXIDE 3D, 1=OXIDE RUNNER, 2=alpha_brew, 3=zeta_brew), press DEL to unlink zeta_brew.
    let out1 = Command::new(oxidenes_binary())
        .args([
            "--headless",
            "--headless-menu",
            "--config",
        ])
        .arg(&cfg_path)
        .args([
            "--frames",
            "16",
            "--input-script",
            "wait:1; tap:menu:down; tap:menu:down; tap:menu:enter; tap:menu:down; tap:menu:down; tap:menu:down; tap:menu:del; wait:2",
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

    // Step 2: Re-open ROM Shelf, open CartridgeInspector on alpha_brew (row 2),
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
            "18",
            "--input-script",
            "wait:1; tap:menu:down; tap:menu:down; tap:menu:enter; tap:menu:down; tap:menu:down; tap:menu:right; tap:menu:down; tap:menu:down; tap:menu:enter; wait:2",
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

#[test]
fn incremental_cache_skips_redundant_disk_reads_and_detects_modifications() {
    let root = temp_dir("inc-cache");
    let source = root.join("source");
    let vault = root.join("vault");
    fs::create_dir_all(&source).unwrap();

    fs::write(source.join("quest_a.nes"), make_tagged_rom(0x12)).unwrap();
    fs::write(source.join("quest_b.nes"), make_tagged_rom(0x34)).unwrap();
    fs::write(source.join("junk.nes"), vec![0xFFu8; 256]).unwrap();

    let romdb = RomDatabase::new();
    let first = run_discovery_scan(std::slice::from_ref(&source), &vault, &romdb);
    assert_eq!(first.newly_linked, 2);
    assert_eq!(first.cache_misses, 3);
    assert_eq!(first.cache_hits, 0);

    let idx = LibraryIndex::load(&vault);
    assert_eq!(idx.version, 2);
    assert_eq!(idx.file_cache.len(), 3);

    // Second scan hits cache for all unchanged vault links and source files (zero full reads)
    let second = run_discovery_scan(std::slice::from_ref(&source), &vault, &romdb);
    assert_eq!(second.newly_linked, 0);
    assert_eq!(second.already_present, 2);
    assert_eq!(second.cache_misses, 0);
    assert!(second.cache_hits >= 5);

    // Modify quest_a.nes in-place with a different size/mapper/payload -> only the modified file
    // misses the cache, the existing vault symlink stays valid without duplicating, and the v2
    // cache updates its stored header & size.
    let mut updated_rom = make_ines_rom(2, 1, 2, 0x00);
    updated_rom[16] = 0xEA;
    updated_rom[17] = 0x77;
    let quest_a_path = source.join("quest_a.nes");
    fs::write(&quest_a_path, &updated_rom).unwrap();

    let third = run_discovery_scan(&[source], &vault, &romdb);
    assert_eq!(third.newly_linked, 0);
    assert_eq!(third.already_present, 2);
    assert_eq!(third.cache_misses, 1);
    assert!(third.cache_hits >= 4);

    let updated_idx = LibraryIndex::load(&vault);
    let canonical_a = normalize_canonical_path(fs::canonicalize(&quest_a_path).unwrap())
        .to_string_lossy()
        .to_string();
    let cached_a = updated_idx
        .file_cache
        .get(&canonical_a)
        .expect("modified ROM should update v2 cache entry");
    assert!(cached_a.valid_ines);
    assert_eq!(cached_a.size_bytes, updated_rom.len() as u64);
    assert_eq!(cached_a.mapper, Some(2));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn auto_ingest_on_open_links_dedups_by_crc_and_promotes_favorites_recents() {
    let root = temp_dir("auto-ingest");
    let ext_dir = root.join("downloads");
    let dup_dir = root.join("backups");
    let vault = root.join("vault");
    fs::create_dir_all(&ext_dir).unwrap();
    fs::create_dir_all(&dup_dir).unwrap();

    let hero_bytes = make_tagged_rom(0x88);
    let ext_path = ext_dir.join("hero_ext.nes");
    let dup_path = dup_dir.join("hero_copy.nes");
    fs::write(&ext_path, &hero_bytes).unwrap();
    fs::write(&dup_path, &hero_bytes).unwrap();

    // When auto_discover_roms is false, auto_ingest_rom_for_open is a no-op
    let mut disabled_cfg = EmulatorConfig::default();
    assert!(auto_ingest_rom_for_open(&ext_path, &mut disabled_cfg, &vault).is_none());
    assert!(!vault.exists());

    // When enabled, auto_ingest_rom_for_open links into vault and upgrades favorite/recent paths
    let mut cfg = EmulatorConfig {
        auto_discover_roms: true,
        favorite_games: vec![ext_path.to_string_lossy().to_string()],
        recent_games: vec![ext_path.to_string_lossy().to_string()],
        ..Default::default()
    };
    let linked = auto_ingest_rom_for_open(&ext_path, &mut cfg, &vault)
        .expect("external ROM should auto-link into vault");
    assert_eq!(
        linked.parent().map(|p| fs::canonicalize(p).unwrap()),
        Some(fs::canonicalize(&vault).unwrap())
    );
    assert_eq!(
        cfg.favorite_games,
        vec![linked.to_string_lossy().to_string()]
    );
    assert_eq!(cfg.recent_games, vec![linked.to_string_lossy().to_string()]);
    assert_eq!(read_rom_bytes(&linked).unwrap(), hero_bytes);

    // Opening a duplicate copy elsewhere with identical CRC reuses existing vault link
    let dup_linked = auto_ingest_rom_for_open(&dup_path, &mut cfg, &vault)
        .expect("duplicate ROM reuses existing vault link");
    assert_eq!(dup_linked, linked);
    let index = LibraryIndex::load(&vault);
    assert_eq!(index.records.len(), 1);
    let rec = index.records.values().next().unwrap();
    assert!(rec
        .alternate_sources
        .iter()
        .any(|p| PathBuf::from(p).file_name() == dup_path.file_name()));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn instant_self_heal_recovers_moved_rom_from_alternate_source_and_roots() {
    let root = temp_dir("instant-heal");
    let dir_a = root.join("dir_a");
    let dir_b = root.join("dir_b");
    let dir_c = root.join("dir_c").join("nested");
    let vault = root.join("vault");
    fs::create_dir_all(&dir_a).unwrap();
    fs::create_dir_all(&dir_b).unwrap();
    fs::create_dir_all(&dir_c).unwrap();

    let payload = make_tagged_rom(0x91);
    let path_a = dir_a.join("comet_run.nes");
    let path_b = dir_b.join("comet_backup.nes");
    let path_c = dir_c.join("comet_relocated.nes");
    fs::write(&path_a, &payload).unwrap();
    fs::write(&path_b, &payload).unwrap();

    let romdb = RomDatabase::new();
    let init = run_discovery_scan(&[dir_a.clone(), dir_b.clone()], &vault, &romdb);
    assert_eq!(init.newly_linked, 1);

    let vault_link = find_vault_entry(&vault, "comet_run");
    assert_eq!(
        rom_save_stem(&vault_link.to_string_lossy()),
        Some("comet_run".to_string())
    );

    // Break primary source -> fast path heals immediately from recorded alternate_source
    fs::remove_file(&path_a).unwrap();
    let cfg_no_roots = EmulatorConfig::default();
    let healed_fast = try_heal_broken_rom_link(&vault_link, &cfg_no_roots, &vault, &romdb)
        .expect("fast path should heal from alternate_sources");
    assert_eq!(
        rom_save_stem(&healed_fast.to_string_lossy()),
        Some("comet_run".to_string())
    );
    assert_eq!(read_rom_bytes(&healed_fast).unwrap(), payload);

    // Move remaining source into watched dir_c/nested -> fallback scan heals in place
    fs::rename(&path_b, &path_c).unwrap();
    let cfg_watch_c = EmulatorConfig {
        watch_directories: vec![root.join("dir_c").to_string_lossy().to_string()],
        ..Default::default()
    };
    let healed_scan = try_heal_broken_rom_link(&healed_fast, &cfg_watch_c, &vault, &romdb)
        .expect("discovery fallback should heal moved file");
    assert_eq!(
        rom_save_stem(&healed_scan.to_string_lossy()),
        Some("comet_run".to_string())
    );
    assert_eq!(read_rom_bytes(&healed_scan).unwrap(), payload);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn directory_tree_fingerprint_detects_nested_subdirectory_changes() {
    let root = temp_dir("tree-fp");
    let watch_root = root.join("watched");
    let nested = watch_root.join("tier1").join("tier2");
    fs::create_dir_all(&nested).unwrap();
    fs::write(nested.join("initial.nes"), make_tagged_rom(0x10)).unwrap();

    let fp1 = compute_directory_tree_fingerprint(std::slice::from_ref(&watch_root));
    let fp2 = compute_directory_tree_fingerprint(std::slice::from_ref(&watch_root));
    assert_eq!(fp1, fp2);

    // Adding a nested subdirectory/ROM changes fingerprint without touching top-level mtime
    let new_pack = nested.join("new_pack");
    fs::create_dir_all(&new_pack).unwrap();
    fs::write(new_pack.join("added.nes"), make_tagged_rom(0x20)).unwrap();

    let fp3 = compute_directory_tree_fingerprint(&[watch_root]);
    assert_ne!(fp1, fp3);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn headless_file_browser_link_key_and_mock_open_auto_ingest_end_to_end() {
    let root = temp_dir("headless-auto-ingest");
    let empty_roots = root.join("empty_roots");
    let picked_dir = root.join("picked_dir");
    let browse_dir = root.join("browse_dir");
    let vault = root.join("vault");
    let saves = root.join("saves");
    fs::create_dir_all(&empty_roots).unwrap();
    fs::create_dir_all(&picked_dir).unwrap();
    fs::create_dir_all(&browse_dir).unwrap();
    fs::create_dir_all(&saves).unwrap();

    let picked_rom = picked_dir.join("picked_hero.nes");
    let picked_bytes = make_tagged_rom(0xA5);
    fs::write(&picked_rom, &picked_bytes).unwrap();

    let manual_rom = browse_dir.join("manual_cart.nes");
    let manual_bytes = make_tagged_rom(0xB6);
    fs::write(&manual_rom, &manual_bytes).unwrap();

    // Part A: Opening an external ROM via mock open dialog with auto_discover_roms = true
    // auto-links the cartridge into the central vault and records the vault path in recent_games.
    let cfg1_path = root.join("cfg1.json");
    let report1_path = root.join("r1.json");
    let cfg1 = EmulatorConfig {
        auto_discover_roms: true,
        ..Default::default()
    };
    fs::write(&cfg1_path, serde_json::to_string_pretty(&cfg1).unwrap()).unwrap();

    let out1 = Command::new(oxidenes_binary())
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg1_path)
        .args([
            "--frames",
            "12",
            "--input-script",
            "wait:2; tap:menu:open; wait:4",
            "--report-json",
        ])
        .arg(&report1_path)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .env("OXIDENES_MOCK_DIALOG_PATH", &picked_rom)
        .env("OXIDENES_SAVES_DIR", &saves)
        .output()
        .expect("run headless mock open with auto-ingest");
    assert!(
        out1.status.success(),
        "headless mock open auto-ingest failed: {}",
        String::from_utf8_lossy(&out1.stderr)
    );
    let r1: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&report1_path).unwrap()).unwrap();
    assert_eq!(r1.final_ui_state, "game");
    let picked_vault_entry = find_vault_entry(&vault, "picked_hero");
    assert_eq!(read_rom_bytes(&picked_vault_entry).unwrap(), picked_bytes);
    let saved_cfg1: EmulatorConfig =
        serde_json::from_str(&fs::read_to_string(&cfg1_path).unwrap()).unwrap();
    assert_eq!(
        saved_cfg1.recent_games.first().map(PathBuf::from),
        Some(picked_vault_entry)
    );

    // Part B: In Browse Folders (Home -> 3x Down -> Enter), pressing `L` (`menu:link`)
    // links the selected file directly into the vault.
    let cfg2_path = root.join("cfg2.json");
    let report2_path = root.join("r2.json");
    let cfg2 = EmulatorConfig {
        auto_discover_roms: false,
        rom_directory: Some(browse_dir.to_string_lossy().to_string()),
        ..Default::default()
    };
    fs::write(&cfg2_path, serde_json::to_string_pretty(&cfg2).unwrap()).unwrap();

    let out2 = Command::new(oxidenes_binary())
        .args(["--headless", "--headless-menu", "--config"])
        .arg(&cfg2_path)
        .args([
            "--frames",
            "18",
            "--input-script",
            "wait:2; tap:menu:down; tap:menu:down; tap:menu:down; tap:menu:down; tap:menu:enter; wait:2; tap:menu:link; wait:2",
            "--report-json",
        ])
        .arg(&report2_path)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env("OXIDENES_DISCOVERY_ROOTS", &empty_roots)
        .env("OXIDENES_SAVES_DIR", &saves)
        .output()
        .expect("run headless Browse Folders link key");
    assert!(
        out2.status.success(),
        "headless FileBrowser menu:link failed: {}",
        String::from_utf8_lossy(&out2.stderr)
    );
    let r2: HeadlessRunReport =
        serde_json::from_str(&fs::read_to_string(&report2_path).unwrap()).unwrap();
    assert_eq!(r2.final_ui_state, "menu:file_browser");
    let manual_vault_entry = find_vault_entry(&vault, "manual_cart");
    assert_eq!(read_rom_bytes(&manual_vault_entry).unwrap(), manual_bytes);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn discovery_supports_single_and_multi_member_zip_cache_consolidate_unlink_and_self_heal() {
    let root = temp_dir("zip_pack_full");
    let sources = root.join("sources");
    let moved_dir = root.join("relocated");
    let vault = root.join("vault");
    fs::create_dir_all(&sources).unwrap();
    fs::create_dir_all(&moved_dir).unwrap();
    fs::create_dir_all(&vault).unwrap();

    let single_bytes = make_tagged_rom(0x11);
    let pack_a_bytes = make_tagged_rom(0x22);
    let pack_b_bytes = make_tagged_rom(0x33);

    let single_zip = sources.join("hero_one.zip");
    fs::write(
        &single_zip,
        build_test_zip(&[
            ("readme.txt", b"manual", false),
            ("hero_one.nes", &single_bytes, true),
        ]),
    )
    .unwrap();

    let pack_zip = sources.join("retro_pack.zip");
    fs::write(
        &pack_zip,
        build_test_zip(&[
            ("pack/orb_a.nes", &pack_a_bytes, true),
            ("pack/orb_b.nes", &pack_b_bytes, true),
        ]),
    )
    .unwrap();

    let docs_zip = sources.join("docs_only.zip");
    fs::write(&docs_zip, build_test_zip(&[("notes.txt", b"hello", false)])).unwrap();

    let db = RomDatabase::new();
    let summary1 = run_discovery_scan(std::slice::from_ref(&sources), &vault, &db);
    assert_eq!(
        summary1.newly_linked, 3,
        "expected 1 single .zip link + 2 pack .nes.link entries, got {summary1:?}"
    );

    let hero_entry = find_vault_entry(&vault, "hero_one");
    let orb_a_entry = find_vault_entry(&vault, "orb_a");
    let orb_b_entry = find_vault_entry(&vault, "orb_b");

    assert_eq!(read_rom_bytes(&hero_entry).unwrap(), single_bytes);
    assert_eq!(read_rom_bytes(&orb_a_entry).unwrap(), pack_a_bytes);
    assert_eq!(read_rom_bytes(&orb_b_entry).unwrap(), pack_b_bytes);

    let (target_a, zip_entry_a, broken_a) = resolve_rom_link_spec(&orb_a_entry).unwrap();
    assert!(!broken_a);
    assert_eq!(zip_entry_a.as_deref(), Some("pack/orb_a.nes"));
    assert_eq!(
        fs::canonicalize(&target_a).unwrap(),
        fs::canonicalize(&pack_zip).unwrap()
    );

    // Second scan hits v2 .library_index.json cache without re-reading ROM bytes
    let summary2 = run_discovery_scan(std::slice::from_ref(&sources), &vault, &db);
    assert_eq!(summary2.newly_linked, 0);
    assert_eq!(summary2.cache_misses, 0);
    assert!(
        summary2.cache_hits >= 2,
        "expected cached zip inspect hits, got {summary2:?}"
    );

    // Consolidate a zip_entry pack member into a standalone .nes vault copy
    let consolidated_a = consolidate_link_in_library(&orb_a_entry, &vault).unwrap();
    assert_eq!(consolidated_a, vault.join("orb_a.nes"));
    assert!(!is_nes_link_file(&consolidated_a));
    assert!(resolve_rom_link_spec(&consolidated_a).is_none());
    assert_eq!(fs::read(&consolidated_a).unwrap(), pack_a_bytes);

    // Unlinking orb_b keeps its pack sibling orb_a and does not re-link orb_b on scan
    unlink_rom_from_library(&orb_b_entry, &vault).unwrap();
    assert!(fs::symlink_metadata(&orb_b_entry).is_err());
    let summary_after_unlink = run_discovery_scan(std::slice::from_ref(&sources), &vault, &db);
    assert_eq!(summary_after_unlink.newly_linked, 0);
    assert!(consolidated_a.is_file());
    assert!(fs::symlink_metadata(&hero_entry).is_ok());

    // Moving single-ROM .zip breaks the link and next scan heals it
    let moved_zip = moved_dir.join("hero_one.zip");
    fs::rename(&single_zip, &moved_zip).unwrap();
    assert!(matches!(
        resolve_rom_link_spec(&hero_entry),
        Some((_, _, true))
    ));
    let summary_heal = run_discovery_scan(&[sources.clone(), moved_dir.clone()], &vault, &db);
    assert!(
        summary_heal.healed_links >= 1,
        "expected healed zip link, got {summary_heal:?}"
    );
    assert_eq!(read_rom_bytes(&hero_entry).unwrap(), single_bytes);
    let (healed_target, _, healed_broken) = resolve_rom_link_spec(&hero_entry).unwrap();
    assert!(!healed_broken);
    assert_eq!(
        fs::canonicalize(healed_target).unwrap(),
        fs::canonicalize(&moved_zip).unwrap()
    );

    let _ = fs::remove_dir_all(root);
}

#[test]
fn auto_ingest_rom_or_pack_expands_zip_and_manual_roots_respect_config_when_auto_off() {
    let root = temp_dir("zip_auto_ingest_and_manual_roots");
    let src = root.join("src");
    let vault = root.join("vault");
    fs::create_dir_all(&src).unwrap();
    fs::create_dir_all(&vault).unwrap();

    let rom1 = make_tagged_rom(0x61);
    let rom2 = make_tagged_rom(0x62);
    let pack = src.join("combo_pack.zip");
    fs::write(
        &pack,
        build_test_zip(&[
            ("combo_one.nes", &rom1, true),
            ("combo_two.nes", &rom2, true),
        ]),
    )
    .unwrap();

    let mut cfg = EmulatorConfig {
        auto_discover_roms: true,
        rom_directory: Some(src.to_string_lossy().to_string()),
        ..Default::default()
    };
    let linked = auto_ingest_rom_or_pack_for_open(&pack, &mut cfg, &vault).unwrap();
    assert_eq!(linked.len(), 2);
    assert_eq!(read_rom_bytes(&linked[0]).unwrap(), rom1);
    assert_eq!(read_rom_bytes(&linked[1]).unwrap(), rom2);

    let manual_only_cfg = EmulatorConfig {
        auto_discover_roms: false,
        rom_directory: Some(src.to_string_lossy().to_string()),
        ..Default::default()
    };
    let manual_roots = effective_manual_discovery_roots(&manual_only_cfg);
    assert!(
        manual_roots.iter().any(|p| p == &src),
        "manual scan roots should include configured rom_directory even when auto_discover_roms is false"
    );

    let _ = fs::remove_dir_all(root);
}

#[test]
fn one_scan_covers_entire_home_tree_sibling_emulators_external_volumes_and_skips_non_rom_zips() {
    let root = temp_dir("one-scan-covers-all");
    let fake_home = root.join("home");
    let fake_volumes = root.join("volumes");
    let vault = root.join("vault");
    let cfg_path = root.join("config.json");
    fs::create_dir_all(&vault).unwrap();

    // 1. Scattered valid ROMs across $HOME, Downloads (with 50 non-ROM zips), OpenEmu, CloudStorage, & external USB
    let custom_dir = fake_home.join("my_retro_stash").join("deep").join("tier2");
    let downloads_dir = fake_home.join("Downloads");
    let openemu_dir = fake_home
        .join("Library")
        .join("Application Support")
        .join("OpenEmu")
        .join("Game Library")
        .join("roms")
        .join("Retro 8-Bit");
    let cloud_dir = fake_home
        .join("Library")
        .join("CloudStorage")
        .join("Box-Drive")
        .join("Games");
    let usb_dir = fake_volumes.join("USB_STICK").join("classic_roms");

    for d in [
        &custom_dir,
        &downloads_dir,
        &openemu_dir,
        &cloud_dir,
        &usb_dir,
    ] {
        fs::create_dir_all(d).unwrap();
    }

    let rom_a = make_tagged_rom(0x11);
    let pack_1 = make_tagged_rom(0x22);
    let pack_2 = make_tagged_rom(0x33);
    let rom_c = make_tagged_rom(0x44);
    let rom_d = make_tagged_rom(0x55);
    let rom_e = make_tagged_rom(0x66);

    fs::write(custom_dir.join("cart_a.nes"), &rom_a).unwrap();
    fs::write(
        downloads_dir.join("pack_b.zip"),
        build_test_zip(&[
            ("pack_one.nes", &pack_1, true),
            ("pack_two.nes", &pack_2, true),
        ]),
    )
    .unwrap();
    for i in 1..=50 {
        fs::write(
            downloads_dir.join(format!("docs_{i:02}.zip")),
            build_test_zip(&[("readme.txt", b"documentation archive", false)]),
        )
        .unwrap();
    }
    fs::write(openemu_dir.join("cart_c.nes"), &rom_c).unwrap();
    fs::write(cloud_dir.join("cart_d.nes"), &rom_d).unwrap();
    fs::write(usb_dir.join("cart_e.nes"), &rom_e).unwrap();

    // 2. Decoy ROMs inside skipped dirs / Time Machine drive that must NEVER be linked
    let decoy_dirs = [
        fake_home.join("Library").join("Caches"),
        fake_home.join("node_modules").join("pkg"),
        fake_home.join("MyApp.xcodeproj"),
        fake_volumes.join("Backups_Drive").join("old"),
    ];
    for d in &decoy_dirs {
        fs::create_dir_all(d).unwrap();
    }
    fs::create_dir_all(fake_volumes.join("Backups_Drive").join("Backups.backupdb")).unwrap();
    fs::write(decoy_dirs[0].join("decoy_cache.nes"), make_tagged_rom(0xA1)).unwrap();
    fs::write(decoy_dirs[1].join("decoy_node.nes"), make_tagged_rom(0xA2)).unwrap();
    fs::write(decoy_dirs[2].join("decoy_xcode.nes"), make_tagged_rom(0xA3)).unwrap();
    fs::write(
        decoy_dirs[3].join("decoy_backup.nes"),
        make_tagged_rom(0xA4),
    )
    .unwrap();

    let cfg = EmulatorConfig::default();
    fs::write(&cfg_path, serde_json::to_string_pretty(&cfg).unwrap()).unwrap();

    let out = Command::new(oxidenes_binary())
        .args(["--config"])
        .arg(&cfg_path)
        .arg("--discover-roms")
        .env("HOME", &fake_home)
        .env("USERPROFILE", &fake_home)
        .env("OXIDENES_VOLUMES_ROOT", &fake_volumes)
        .env("OXIDENES_LIBRARY_DIR", &vault)
        .env_remove("OXIDENES_DISCOVERY_ROOTS")
        .output()
        .expect("run one-scan --discover-roms across whole $HOME + external volume");
    assert!(
        out.status.success(),
        "one-scan --discover-roms failed: stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );

    let mut vault_entries: Vec<PathBuf> = fs::read_dir(&vault)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| !n.starts_with('.'))
        })
        .collect();
    vault_entries.sort();
    assert_eq!(
        vault_entries.len(),
        6,
        "expected exactly 6 valid scattered ROMs symlinked in central vault, got {vault_entries:?}"
    );

    for (stem, expected) in [
        ("cart_a", &rom_a),
        ("pack_one", &pack_1),
        ("pack_two", &pack_2),
        ("cart_c", &rom_c),
        ("cart_d", &rom_d),
        ("cart_e", &rom_e),
    ] {
        let entry = find_vault_entry(&vault, stem);
        assert_eq!(
            &read_rom_bytes(&entry).expect("read linked ROM via central vault"),
            expected,
            "mismatch for vault entry {stem}"
        );
    }

    for decoy in ["decoy_cache", "decoy_node", "decoy_xcode", "decoy_backup"] {
        assert!(
            !vault.join(format!("{decoy}.nes")).exists()
                && !vault.join(format!("{decoy}.nes.link")).exists(),
            "decoy {decoy} inside skipped directory must not be linked"
        );
    }

    let _ = fs::remove_dir_all(root);
}

#[test]
fn interruptible_discovery_scan_pauses_while_gameplay_active_and_resumes_when_cleared() {
    use oxidenes::rom_discovery::run_discovery_scan_interruptible;
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    };
    use std::thread;
    use std::time::Duration;

    let root = temp_dir("interruptible-pause");
    let src_dir = root.join("sources");
    let vault = root.join("vault");
    fs::create_dir_all(&src_dir).unwrap();
    fs::create_dir_all(&vault).unwrap();

    // Populate >32 subdirectories so the BFS loop reaches its cooperative pause checkpoint.
    for i in 0..40 {
        fs::create_dir_all(src_dir.join(format!("dir_{i:02}"))).unwrap();
    }
    let rom_a = make_ines_rom(1, 1, 0, 0);
    let mut rom_b = make_ines_rom(1, 1, 0, 0);
    rom_b[16] ^= 0x5A;
    fs::write(src_dir.join("dir_05/cart_alpha.nes"), &rom_a).unwrap();
    fs::write(src_dir.join("dir_39/cart_beta.nes"), &rom_b).unwrap();

    let pause_flag = Arc::new(AtomicBool::new(true));
    let completed = Arc::new(AtomicBool::new(false));
    let pause_worker = Arc::clone(&pause_flag);
    let completed_worker = Arc::clone(&completed);
    let src_worker = src_dir.clone();
    let vault_worker = vault.clone();

    let handle = thread::spawn(move || {
        let romdb = RomDatabase::new();
        let summary = run_discovery_scan_interruptible(
            &[src_worker],
            &vault_worker,
            &romdb,
            Some(&pause_worker),
        );
        completed_worker.store(true, Ordering::Release);
        summary
    });

    thread::sleep(Duration::from_millis(120));
    assert!(
        !completed.load(Ordering::Acquire),
        "interruptible discovery scan must remain paused while gameplay flag is true"
    );

    pause_flag.store(false, Ordering::Release);
    let summary = handle.join().expect("join discovery scan thread");
    assert!(completed.load(Ordering::Acquire));
    assert_eq!(summary.newly_linked, 2);
    assert!(read_rom_bytes(&find_vault_entry(&vault, "cart_alpha")).is_ok());
    assert!(read_rom_bytes(&find_vault_entry(&vault, "cart_beta")).is_ok());

    let _ = fs::remove_dir_all(root);
}

#[test]
fn staged_discovery_links_fast_roots_first_preserves_primary_and_skips_scoop_apps() {
    use oxidenes::rom_discovery::run_staged_discovery_scan_interruptible;

    let root = temp_dir("staged-fast-deep");
    let fake_home = root.join("home");
    let fake_vol = root.join("vol_d");
    let vault = root.join("vault");
    fs::create_dir_all(&vault).unwrap();

    let downloads = fake_home.join("Downloads");
    let onedrive_desk = fake_home.join("OneDrive").join("Desktop");
    let scoop_retro = fake_home
        .join("scoop")
        .join("persist")
        .join("retroarch")
        .join("downloads");
    let scoop_git_decoy = fake_home.join("scoop").join("apps").join("git").join("usr");
    let vol_games_nes = fake_vol.join("Games").join("NES");
    let deep_home_stash = fake_home.join("random_stash").join("nes");
    let deep_vol_stash = fake_vol.join("archive").join("roms");

    for d in [
        &downloads,
        &onedrive_desk,
        &scoop_retro,
        &scoop_git_decoy,
        &vol_games_nes,
        &deep_home_stash,
        &deep_vol_stash,
    ] {
        fs::create_dir_all(d).unwrap();
    }

    let rom_dl = make_tagged_rom(0x11);
    let rom_od = make_tagged_rom(0x22);
    let rom_scoop = make_tagged_rom(0x33);
    let rom_vol_fast = make_tagged_rom(0x44);
    let rom_deep_home = make_tagged_rom(0x55);
    let rom_deep_vol = make_tagged_rom(0x66);
    let rom_decoy = make_tagged_rom(0x77);

    let dl_path = downloads.join("fast_dl.nes");
    let dup_in_deep = deep_vol_stash.join("fast_dl_backup.nes");
    fs::write(&dl_path, &rom_dl).unwrap();
    fs::write(&dup_in_deep, &rom_dl).unwrap();
    fs::write(onedrive_desk.join("fast_od.nes"), &rom_od).unwrap();
    fs::write(scoop_retro.join("fast_scoop_ra.nes"), &rom_scoop).unwrap();
    fs::write(vol_games_nes.join("fast_vol.nes"), &rom_vol_fast).unwrap();
    fs::write(deep_home_stash.join("deep_home.nes"), &rom_deep_home).unwrap();
    fs::write(deep_vol_stash.join("deep_vol.nes"), &rom_deep_vol).unwrap();
    fs::write(scoop_git_decoy.join("decoy_git.nes"), &rom_decoy).unwrap();

    let fast_roots = vec![downloads, onedrive_desk, scoop_retro, vol_games_nes];
    let deep_roots = vec![fake_home, fake_vol];
    let romdb = RomDatabase::new();

    let mut progress_snapshots = Vec::new();
    let summary = run_staged_discovery_scan_interruptible(
        &fast_roots,
        &deep_roots,
        &vault,
        &romdb,
        None,
        |partial| {
            // At Stage 1 callback time, fast ROMs must already be linked in the vault,
            // while Stage 2 deep ROMs must not have been crawled yet.
            let dl_present = fs::symlink_metadata(find_vault_entry(&vault, "fast_dl")).is_ok();
            let deep_present = fs::symlink_metadata(find_vault_entry(&vault, "deep_home")).is_ok();
            progress_snapshots.push((partial.newly_linked, dl_present, deep_present));
        },
    );

    assert_eq!(progress_snapshots, vec![(4, true, false)]);
    assert_eq!(summary.newly_linked, 6);
    assert_eq!(summary.already_present, 0);

    for (stem, expected) in [
        ("fast_dl", &rom_dl),
        ("fast_od", &rom_od),
        ("fast_scoop_ra", &rom_scoop),
        ("fast_vol", &rom_vol_fast),
        ("deep_home", &rom_deep_home),
        ("deep_vol", &rom_deep_vol),
    ] {
        assert_eq!(
            &read_rom_bytes(&find_vault_entry(&vault, stem)).unwrap(),
            expected,
            "expected linked ROM {stem}"
        );
    }
    assert!(
        !vault.join("decoy_git.nes").exists() && !vault.join("decoy_git.nes.link").exists(),
        "scoop/apps/git decoy must be skipped by Stage 2"
    );

    // Stage 2 duplicate must be merged into alternate_sources without clobbering Stage 1 primary
    let idx = LibraryIndex::load(&vault);
    let dl_crc = format!("{:08X}", crc32fast::hash(&rom_dl[16..]));
    let dl_rec = idx.records.get(&dl_crc).expect("fast_dl index record");
    assert_eq!(
        fs::canonicalize(&dl_rec.primary_source).unwrap(),
        fs::canonicalize(&dl_path).unwrap()
    );
    assert!(dl_rec
        .alternate_sources
        .iter()
        .any(|p| PathBuf::from(p).file_name() == dup_in_deep.file_name()));

    // Unlinking fast_dl must count skipped_dismissed once even though a duplicate exists in Stage 2
    unlink_rom_from_library(&find_vault_entry(&vault, "fast_dl"), &vault).unwrap();
    let rescan = run_staged_discovery_scan_interruptible(
        &fast_roots,
        &deep_roots,
        &vault,
        &romdb,
        None,
        |_| {},
    );
    assert_eq!(rescan.newly_linked, 0);
    assert_eq!(rescan.skipped_dismissed, 1);

    let _ = fs::remove_dir_all(root);
}
