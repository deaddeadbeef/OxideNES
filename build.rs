fn main() {
    // Set version info at compile time
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "unknown".into());
    let is_release = std::env::var("OXIDENES_RELEASE").is_ok();

    if is_release {
        println!("cargo:rustc-env=OXIDENES_VERSION={}", version);
        println!("cargo:rustc-env=OXIDENES_BUILD_TYPE=release");
    } else {
        println!("cargo:rustc-env=OXIDENES_VERSION={}-dev", version);
        println!("cargo:rustc-env=OXIDENES_BUILD_TYPE=dev");
    }

    println!("cargo:rerun-if-env-changed=OXIDENES_RELEASE");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "macos" {
        println!("cargo:rerun-if-changed=macos/oxidenes_macos.m");
        let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
        let obj_path = out_dir.join("oxidenes_macos.o");
        let lib_path = out_dir.join("liboxidenes_macos.a");

        let mut clang = std::process::Command::new("clang");
        clang
            .arg("-c")
            .arg("-O2")
            .arg("-Wall")
            .arg("-Wno-deprecated-declarations")
            .arg("-fobjc-exceptions");

        if let Ok(arch) = std::env::var("CARGO_CFG_TARGET_ARCH") {
            let darwin_arch = match arch.as_str() {
                "aarch64" => Some("arm64"),
                "x86_64" => Some("x86_64"),
                _ => None,
            };
            if let Some(a) = darwin_arch {
                clang.args(["-arch", a]);
            }
        }

        clang.arg("macos/oxidenes_macos.m").arg("-o").arg(&obj_path);

        let status = clang
            .status()
            .expect("failed to invoke clang to compile macos/oxidenes_macos.m");
        assert!(status.success(), "clang failed on macos/oxidenes_macos.m");

        let ar_status = std::process::Command::new("ar")
            .arg("rcs")
            .arg(&lib_path)
            .arg(&obj_path)
            .status()
            .expect("failed to invoke ar for liboxidenes_macos.a");
        assert!(ar_status.success(), "ar failed on liboxidenes_macos.a");

        println!("cargo:rustc-link-search=native={}", out_dir.display());
        println!("cargo:rustc-link-lib=static=oxidenes_macos");
        println!("cargo:rustc-link-lib=objc");
        println!("cargo:rustc-link-lib=framework=Cocoa");
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=CoreServices");
    }

    #[cfg(target_os = "windows")]
    {
        let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
        let icon_path = if std::path::Path::new("icon.ico").exists() {
            std::path::PathBuf::from("icon.ico")
        } else {
            let generated = out_dir.join("oxidenes.ico");
            if let Err(e) = std::fs::write(&generated, build_procedural_oxidenes_ico()) {
                eprintln!("Warning: Could not generate procedural icon: {}", e);
            }
            generated
        };
        if icon_path.exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon(&icon_path.to_string_lossy());
            if let Err(e) = res.compile() {
                eprintln!("Warning: Could not set icon: {}", e);
            }
        }
    }
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn render_icon_pixel(x: u32, y: u32, size: u32) -> [u8; 4] {
    // Returns [B, G, R, A] for Windows BMP-in-ICO
    let nx = (x as f32 + 0.5) / size as f32;
    let ny = (y as f32 + 0.5) / size as f32;

    // Rounded CRT cabinet outer casing with drop margin
    let dx = (nx - 0.5).abs();
    let dy = (ny - 0.5).abs();
    if dx > 0.45 || dy > 0.45 || (dx > 0.37 && dy > 0.37 && (dx - 0.37).hypot(dy - 0.37) > 0.08) {
        return [0, 0, 0, 0];
    }

    // Inner phosphor CRT aperture
    let in_screen = (0.14..=0.86).contains(&nx) && (0.14..=0.72).contains(&ny);
    if in_screen {
        // Gold status / cartridge crest stripe inside screen
        if (0.24..=0.76).contains(&nx) && (0.25..=0.35).contains(&ny) {
            return [0x38, 0xC8, 0xF8, 0xFF]; // Oxide Gold (BGRA)
        }
        // Dark cyan phosphor CRT screen with subtle scanline modulation
        let scanline = if y.is_multiple_of(2) {
            1.0_f32
        } else {
            0.78_f32
        };
        let r = (16.0_f32 * scanline) as u8;
        let g = (70.0_f32 * scanline) as u8;
        let b = (90.0_f32 * scanline) as u8;
        return [b, g, r, 0xFF];
    }

    // Power LED bottom-right
    if (nx - 0.78).hypot(ny - 0.80) <= 0.035 {
        return [0x50, 0xE8, 0x48, 0xFF];
    }

    // Charcoal CRT bezel
    [0x24, 0x20, 0x1E, 0xFF]
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn encode_ico_bmp_entry(size: u32) -> Vec<u8> {
    let pixel_bytes = (size * size * 4) as usize;
    let and_row_bytes = (size.div_ceil(32) * 4) as usize;
    let and_bytes = and_row_bytes * size as usize;
    let mut out = Vec::with_capacity(40 + pixel_bytes + and_bytes);

    // BITMAPINFOHEADER (40 bytes)
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(size as i32).to_le_bytes());
    out.extend_from_slice(&((size * 2) as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);

    // Bottom-to-top BGRA pixel rows
    for y in (0..size).rev() {
        for x in 0..size {
            out.extend_from_slice(&render_icon_pixel(x, y, size));
        }
    }
    out.resize(out.len() + and_bytes, 0);
    out
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn build_procedural_oxidenes_ico() -> Vec<u8> {
    let sizes = [16u32, 32u32];
    let images: Vec<Vec<u8>> = sizes.iter().map(|&s| encode_ico_bmp_entry(s)).collect();
    let header_len = 6 + sizes.len() * 16;
    let mut ico = Vec::with_capacity(header_len + images.iter().map(Vec::len).sum::<usize>());

    // ICONDIR
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&(sizes.len() as u16).to_le_bytes());

    let mut offset = header_len as u32;
    for (idx, &size) in sizes.iter().enumerate() {
        let len = images[idx].len() as u32;
        ico.push(size as u8);
        ico.push(size as u8);
        ico.push(0);
        ico.push(0);
        ico.extend_from_slice(&1u16.to_le_bytes());
        ico.extend_from_slice(&32u16.to_le_bytes());
        ico.extend_from_slice(&len.to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += len;
    }
    for img in images {
        ico.extend_from_slice(&img);
    }
    ico
}
