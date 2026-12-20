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
        "oxidenes-pkg-dist-{name}-{}-{nanos}",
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
    panic!("python3 or python should be available for packaging tests");
}

#[test]
fn linux_packaging_script_assembles_verifies_deb_appdir_and_tarball() {
    let root = temp_dir("linux");
    let out_dir = root.join("out");
    let version = env!("CARGO_PKG_VERSION");

    let out = Command::new(python_command())
        .arg("scripts/build_linux_packages.py")
        .args(["--binary", oxidenes_binary()])
        .arg("--output-dir")
        .arg(&out_dir)
        .args(["--arch", "x86_64", "--verify"])
        .output()
        .expect("run build_linux_packages.py");

    assert!(
        out.status.success(),
        "build_linux_packages.py failed:\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let appdir_bin = out_dir.join("OxideNES.AppDir/usr/bin/oxidenes");
    let desktop = out_dir
        .join("OxideNES.AppDir/usr/share/applications/io.github.deaddeadbeef.OxideNES.desktop");
    let metainfo = out_dir
        .join("OxideNES.AppDir/usr/share/metainfo/io.github.deaddeadbeef.OxideNES.metainfo.xml");
    let deb_path = out_dir.join(format!("oxidenes_{version}_amd64.deb"));
    let tar_path = out_dir.join("OxideNES-linux-x86_64.tar.gz");

    assert!(appdir_bin.is_file());
    assert!(desktop.is_file());
    assert!(metainfo.is_file());
    assert!(deb_path.is_file());
    assert!(tar_path.is_file());

    let metainfo_text = fs::read_to_string(&metainfo).unwrap();
    assert!(metainfo_text.contains(&format!("version=\"{version}\"")));
    assert!(metainfo_text.contains("<project_license>GPL-3.0-or-later</project_license>"));
    assert!(!metainfo_text.contains("@VERSION@"));
    assert!(fs::read(&deb_path).unwrap().starts_with(b"!<arch>\n"));

    #[cfg(unix)]
    {
        let ver = Command::new(&appdir_bin)
            .arg("--version")
            .output()
            .expect("run AppDir oxidenes binary");
        assert!(ver.status.success());
        assert!(String::from_utf8_lossy(&ver.stdout)
            .to_ascii_lowercase()
            .contains("oxidenes"));
    }

    // Validate generated .deb passes check_release_assets.py
    let stage_dir = root.join("stage");
    fs::create_dir_all(&stage_dir).unwrap();
    fs::copy(oxidenes_binary(), stage_dir.join("oxidenes-linux-x64")).unwrap();
    let check_out = Command::new(python_command())
        .arg("scripts/check_release_assets.py")
        .arg("--asset-dir")
        .arg(&stage_dir)
        .args(["--expected-asset-name", "oxidenes-linux-x64"])
        .args(["--installer-glob", &deb_path.to_string_lossy()])
        .output()
        .expect("run check_release_assets.py for linux");
    assert!(
        check_out.status.success(),
        "check_release_assets.py failed: {}",
        String::from_utf8_lossy(&check_out.stderr)
    );

    let _ = fs::remove_dir_all(root);
}

#[test]
fn windows_packaging_script_assembles_verifies_ico_zip_scoop_and_winget() {
    let root = temp_dir("windows");
    let ico_path = root.join("wix-assets/oxidenes.ico");
    let out_dir = root.join("out");
    let version = env!("CARGO_PKG_VERSION");

    let dummy_msi = root.join(format!("oxidenes-{version}-x86_64.msi"));
    fs::write(&dummy_msi, b"dummy-msi-bytes-for-hash-verification").unwrap();

    let out = Command::new(python_command())
        .arg("scripts/build_windows_packages.py")
        .arg("--emit-ico")
        .arg(&ico_path)
        .args(["--binary", oxidenes_binary()])
        .arg("--output-dir")
        .arg(&out_dir)
        .arg("--msi")
        .arg(&dummy_msi)
        .args(["--arch", "x64", "--verify"])
        .output()
        .expect("run build_windows_packages.py");

    assert!(
        out.status.success(),
        "build_windows_packages.py failed:\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let zip_path = out_dir.join("OxideNES-windows-x64.zip");
    let scoop_path = out_dir.join("scoop/oxidenes.json");
    let winget_ver = out_dir.join(format!(
        "winget/manifests/d/deaddeadbeef/OxideNES/{version}/deaddeadbeef.OxideNES.yaml"
    ));
    let winget_inst = out_dir.join(format!(
        "winget/manifests/d/deaddeadbeef/OxideNES/{version}/deaddeadbeef.OxideNES.installer.yaml"
    ));
    let winget_loc = out_dir.join(format!(
        "winget/manifests/d/deaddeadbeef/OxideNES/{version}/deaddeadbeef.OxideNES.locale.en-US.yaml"
    ));

    assert!(ico_path.is_file());
    assert!(zip_path.is_file());
    assert!(scoop_path.is_file());
    assert!(winget_ver.is_file());
    assert!(winget_inst.is_file());
    assert!(winget_loc.is_file());

    let scoop_json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&scoop_path).unwrap()).unwrap();
    assert_eq!(scoop_json["version"], version);
    assert_eq!(scoop_json["license"], "GPL-3.0-or-later");
    assert_eq!(scoop_json["bin"], "oxidenes.exe");

    let loc_text = fs::read_to_string(&winget_loc).unwrap();
    assert!(loc_text.contains("License: GPL-3.0-or-later"));
    assert!(fs::read_to_string("wix/License.rtf")
        .unwrap()
        .contains("GNU GENERAL PUBLIC LICENSE"));

    let inst_text = fs::read_to_string(&winget_inst).unwrap();
    assert!(inst_text.contains(&format!("PackageVersion: {version}")));
    assert!(inst_text.contains(&format!("oxidenes-{version}-x86_64.msi")));

    let wxs_text = fs::read_to_string("wix/main.wxs").unwrap();
    assert!(wxs_text.contains("StartMenuShortcut"));
    assert!(wxs_text.contains("ARPPRODUCTICON"));
    assert!(wxs_text.contains("OxideNES.exe"));

    let stage_dir = root.join("stage");
    fs::create_dir_all(&stage_dir).unwrap();
    fs::copy(
        oxidenes_binary(),
        stage_dir.join("oxidenes-windows-x64.exe"),
    )
    .unwrap();
    let check_out = Command::new(python_command())
        .arg("scripts/check_release_assets.py")
        .arg("--asset-dir")
        .arg(&stage_dir)
        .args(["--expected-asset-name", "oxidenes-windows-x64.exe"])
        .args(["--installer-glob", &zip_path.to_string_lossy()])
        .args(["--wix-source", "wix/main.wxs"])
        .output()
        .expect("run check_release_assets.py for windows");
    assert!(
        check_out.status.success(),
        "check_release_assets.py failed: {}",
        String::from_utf8_lossy(&check_out.stderr)
    );

    let _ = fs::remove_dir_all(root);
}
