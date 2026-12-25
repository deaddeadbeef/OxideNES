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
        println!("cargo:rustc-link-lib=framework=MetalKit");
        println!("cargo:rustc-link-lib=framework=QuartzCore");
        println!("cargo:rustc-link-lib=framework=GameController");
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
fn sample_icon_rgba(px: f32, py: f32, size: u32) -> [f32; 4] {
    let aa = 1.0 / (size.max(1) as f32);
    let aa_edge = 0.75 * aa;

    let adx = (px - 0.5).abs();
    let ady_sh = (py - 0.518).abs();
    if adx > 0.475 || ady_sh > 0.475 {
        return [0.0, 0.0, 0.0, 0.0];
    }

    let qx = adx - 0.230;
    let qy = (py - 0.49).abs() - 0.230;
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    let mx = qx.max(qy).min(0.0);
    let sd_body = (ox * ox + oy * oy).sqrt() + mx - 0.185;

    let sqx = adx - 0.225;
    let sqy = ady_sh - 0.225;
    let sox = sqx.max(0.0);
    let soy = sqy.max(0.0);
    let smx = sqx.max(sqy).min(0.0);
    let sd_shadow = (sox * sox + soy * soy).sqrt() + smx - 0.185;

    let mut shadow_a = 0.0_f32;
    if sd_shadow < 0.055 {
        let t = ((0.055 - sd_shadow) / 0.075).clamp(0.0, 1.0);
        if t > 0.0 {
            let s = t * t * (3.0 - 2.0 * t);
            shadow_a = 0.44 * s * s;
        }
    }

    if sd_body >= aa_edge {
        return [6.0, 8.0, 14.0, shadow_a];
    }
    let body_cov = if sd_body <= -aa_edge {
        1.0_f32
    } else {
        let bt = (aa_edge - sd_body) / (2.0 * aa_edge);
        bt * bt * (3.0 - 2.0 * bt)
    };

    // 3D sculpted graphite-to-obsidian metallic CRT chassis
    let ty = ((py - 0.075) / 0.83).clamp(0.0, 1.0);
    let ty_p = ty.powf(0.85);
    let cx_norm = (px - 0.5) / 0.415;
    let cyl_sheen = 1.0 - (cx_norm * cx_norm).min(1.0);
    let sheen_mod = cyl_sheen * (1.0 - 0.45 * ty);

    let inv_typ = 1.0 - ty_p;
    let mut cr = 68.0 * inv_typ + 22.0 * ty_p + 10.0 * sheen_mod;
    let mut cg = 75.0 * inv_typ + 25.0 * ty_p + 12.0 * sheen_mod;
    let mut cb = 92.0 * inv_typ + 34.0 * ty_p + 16.0 * sheen_mod;

    if sd_body > -0.022 {
        let et = ((sd_body + 0.022) / 0.020).clamp(0.0, 1.0);
        let k = et * et * (3.0 - 2.0 * et) * 0.72;
        let ik = 1.0 - k;
        cr = cr * ik + 12.0 * k;
        cg = cg * ik + 14.0 * k;
        cb = cb * ik + 20.0 * k;
    }
    if py < 0.49 && sd_body > -0.024 && sd_body < -0.004 {
        let rim_arch = (0.49 - py) / 0.415;
        let rt = (sd_body + 0.024) / 0.020;
        if rt > 0.0 && rt < 1.0 {
            let rts = rt * rt * (3.0 - 2.0 * rt);
            let k = 0.70 * rim_arch * (rts * std::f32::consts::PI).sin();
            let ik = 1.0 - k;
            cr = cr * ik + 138.0 * k;
            cg = cg * ik + 152.0 * k;
            cb = cb * ik + 180.0 * k;
        }
    }

    // Barrel-curved CRT screen aperture
    let ux = ((px - 0.50) / 0.315).clamp(-1.5, 1.5);
    let uy = ((py - 0.445) / 0.245).clamp(-1.5, 1.5);
    if (-1.3..=1.3).contains(&ux) && (-1.3..=1.3).contains(&uy) {
        let hw_eff = 0.315 * (1.0 - 0.045 * uy * uy);
        let hh_eff = 0.245 * (1.0 - 0.035 * ux * ux);
        let scx = (px - 0.50).abs() - (hw_eff - 0.055);
        let scy = (py - 0.445).abs() - (hh_eff - 0.055);
        let sd_scr =
            (scx.max(0.0).powi(2) + scy.max(0.0).powi(2)).sqrt() + scx.max(scy).min(0.0) - 0.055;

        if (-0.002..0.026).contains(&sd_scr) {
            let bt = ((0.026 - sd_scr) / 0.008).clamp(0.0, 1.0);
            let bezel_cov = bt * bt * (3.0 - 2.0 * bt);
            let (mut lr, mut lg, mut lb) = (12.0_f32, 14.0_f32, 20.0_f32);
            if py > 0.46 && (0.013..=0.026).contains(&sd_scr) {
                let p_t = ((py - 0.46) / 0.22).min(1.0);
                let s_t = (sd_scr - 0.013) / 0.013;
                if s_t > 0.0 && s_t < 1.0 {
                    let p_s = p_t * p_t * (3.0 - 2.0 * p_t);
                    let s_s = s_t * s_t * (3.0 - 2.0 * s_t);
                    let ck = 0.85 * p_s * (s_s * std::f32::consts::PI).sin();
                    let ick = 1.0 - ck;
                    lr = lr * ick + 58.0 * ck;
                    lg = lg * ick + 66.0 * ck;
                    lb = lb * ick + 84.0 * ck;
                }
            }
            let ibc = 1.0 - bezel_cov;
            cr = cr * ibc + lr * bezel_cov;
            cg = cg * ibc + lg * bezel_cov;
            cb = cb * ibc + lb * bezel_cov;
        }

        if sd_scr < aa_edge {
            let scr_cov = if sd_scr <= -aa_edge {
                1.0
            } else {
                let st = (aa_edge - sd_scr) / (2.0 * aa_edge);
                st * st * (3.0 - 2.0 * st)
            };
            let rad = (ux * ux + uy * uy).sqrt();
            let bloom = if rad >= 1.282 {
                0.0
            } else {
                (1.0 - rad * 0.78).powf(1.35)
            };
            let ibloom = 1.0 - bloom;
            let mut sr = 10.0 * ibloom + 32.0 * bloom;
            let mut sg = 22.0 * ibloom + 128.0 * bloom;
            let mut sb = 40.0 * ibloom + 168.0 * bloom;

            let scan_period = (size / 28).max(2);
            if (((py * size as f32) as u32 / (scan_period / 2).max(1)) & 1) == 1 {
                sr *= 0.86;
                sg *= 0.88;
                sb *= 0.90;
            }

            if (0.20..=0.80).contains(&px) && (0.20..=0.69).contains(&py) {
                let crest_d2 = ((px - 0.50) / 0.22).powi(2) + ((py - 0.305) / 0.075).powi(2);
                if crest_d2 < 1.0 {
                    let w = 0.16 * (1.0 - crest_d2.sqrt()).powi(2);
                    let iw = 1.0 - w;
                    sr = sr * iw + 255.0 * w;
                    sg = sg * iw + 198.0 * w;
                    sb = sb * iw + 72.0 * w;
                }
                let dpad_d2 = ((px - 0.352) / 0.14).powi(2) + ((py - 0.49) / 0.13).powi(2);
                if dpad_d2 < 1.0 {
                    let w = 0.14 * (1.0 - dpad_d2.sqrt()).powi(2);
                    let iw = 1.0 - w;
                    sr = sr * iw + 140.0 * w;
                    sg = sg * iw + 225.0 * w;
                    sb = sb * iw + 255.0 * w;
                }
                let btn_d2 = ((px - 0.64) / 0.15).powi(2) + ((py - 0.47) / 0.13).powi(2);
                if btn_d2 < 1.0 {
                    let w = 0.14 * (1.0 - btn_d2.sqrt()).powi(2);
                    let iw = 1.0 - w;
                    sr = sr * iw + 255.0 * w;
                    sg = sg * iw + 110.0 * w;
                    sb = sb * iw + 130.0 * w;
                }
            }

            if (0.244..0.756).contains(&px) && (0.264..0.616).contains(&py) {
                let gx_f = (px - 0.244) / 0.032;
                let gy_f = (py - 0.264) / 0.032;
                let gx = gx_f as i32;
                let gy = gy_f as i32;

                if gy == 1 {
                    if gx == 3 || gx == 12 {
                        sr = 92.0;
                        sg = 225.0;
                        sb = 230.0;
                    } else if (6..=9).contains(&gx) {
                        if gy_f - (gy as f32) < 0.55 {
                            sr = 255.0;
                            sg = 242.0;
                            sb = 178.0;
                        } else {
                            sr = 255.0;
                            sg = 210.0;
                            sb = 76.0;
                        }
                    } else if (4..=11).contains(&gx) {
                        sr = 255.0;
                        sg = 210.0;
                        sb = 76.0;
                    }
                } else if (gx == 4 && (4..=8).contains(&gy)) || (gy == 6 && (2..=6).contains(&gx)) {
                    if gx == 4 && gy == 6 {
                        sr = 104.0;
                        sg = 117.0;
                        sb = 140.0;
                    } else if gy == 4 || gx == 2 || (gy == 5 && gx == 4) || (gy == 6 && gx == 3) {
                        sr = 240.0;
                        sg = 244.0;
                        sb = 252.0;
                    } else {
                        sr = 184.0;
                        sg = 196.0;
                        sb = 216.0;
                    }
                } else if (gx == 9 || gx == 10) && (gy == 6 || gy == 7) {
                    if gx == 9 && gy == 6 {
                        sr = 255.0;
                        sg = 166.0;
                        sb = 184.0;
                    } else if gx == 10 && gy == 7 {
                        sr = 214.0;
                        sg = 44.0;
                        sb = 80.0;
                    } else {
                        sr = 255.0;
                        sg = 71.0;
                        sb = 105.0;
                    }
                } else if (gx == 12 || gx == 13) && (gy == 4 || gy == 5) {
                    if gx == 12 && gy == 4 {
                        sr = 255.0;
                        sg = 236.0;
                        sb = 158.0;
                    } else if gx == 13 && gy == 5 {
                        sr = 224.0;
                        sg = 148.0;
                        sb = 24.0;
                    } else {
                        sr = 255.0;
                        sg = 184.0;
                        sb = 46.0;
                    }
                }
            }

            let gloss_axis = (px - 0.22) * 0.72 + (py - 0.22) * 0.98;
            if (0.0..=0.28).contains(&gloss_axis) && py < 0.56 {
                let gt = ((0.56 - py) / 0.32).min(1.0);
                let sheen = (1.0 - gloss_axis / 0.28).powi(2) * (gt * gt * (3.0 - 2.0 * gt)) * 0.18;
                let ish = 1.0 - sheen;
                sr = sr * ish + 232.0 * sheen;
                sg = sg * ish + 246.0 * sheen;
                sb = sb * ish + 255.0 * sheen;
            }

            let isc = 1.0 - scr_cov;
            cr = cr * isc + sr * scr_cov;
            cg = cg * isc + sg * scr_cov;
            cb = cb * isc + sb * scr_cov;
        }
    }

    // Lower Control Deck
    if (0.75..=0.86).contains(&py) {
        if (0.175..=0.405).contains(&px) {
            let sx_o = ((px - 0.29).abs() - 0.094).max(0.0);
            for slot_y in [0.774_f32, 0.800_f32, 0.826_f32] {
                let sy_raw = (py - slot_y).abs() - 0.001;
                let sd_slot = (sx_o * sx_o + sy_raw.max(0.0).powi(2)).sqrt()
                    + sx_o.max(sy_raw).min(0.0)
                    - 0.006;
                if sd_slot < 0.003 {
                    let slt = ((aa_edge - sd_slot) / (2.0 * aa_edge)).clamp(0.0, 1.0);
                    let sc = slt * slt * (3.0 - 2.0 * slt) * 0.92;
                    let isc = 1.0 - sc;
                    cr = cr * isc + 10.0 * sc;
                    cg = cg * isc + 12.0 * sc;
                    cb = cb * isc + 18.0 * sc;
                } else if sd_slot < 0.009 && py > slot_y {
                    cr = cr * 0.65 + 76.0 * 0.35;
                    cg = cg * 0.65 + 84.0 * 0.35;
                    cb = cb * 0.65 + 102.0 * 0.35;
                }
            }
        }
        if (0.48..=0.67).contains(&px) {
            for pill_cx in [0.525_f32, 0.625_f32] {
                let px_raw = (px - pill_cx).abs() - 0.020;
                let py_raw = (py - 0.800).abs() - 0.002;
                let sd_pill = (px_raw.max(0.0).powi(2) + py_raw.max(0.0).powi(2)).sqrt()
                    + px_raw.max(py_raw).min(0.0)
                    - 0.015;
                if sd_pill < 0.003 {
                    let pt = ((aa_edge - sd_pill) / (2.0 * aa_edge)).clamp(0.0, 1.0);
                    let pc = pt * pt * (3.0 - 2.0 * pt);
                    let (pr, pg, pb) = if py < 0.800 {
                        (74.0, 82.0, 100.0)
                    } else {
                        (44.0, 50.0, 64.0)
                    };
                    let ipc = 1.0 - pc;
                    cr = cr * ipc + pr * pc;
                    cg = cg * ipc + pg * pc;
                    cb = cb * ipc + pb * pc;
                }
            }
        }
    }

    if (0.71..=0.86).contains(&px) && (0.72..=0.88).contains(&py) {
        let led_dist = (px - 0.785).hypot(py - 0.800);
        if led_dist < 0.072 {
            let halo = 0.36 * (1.0 - led_dist / 0.072).powf(2.2);
            let iha = 1.0 - halo;
            cr = cr * iha + 46.0 * halo;
            cg = cg * iha + 232.0 * halo;
            cb = cb * iha + 104.0 * halo;
            if led_dist < 0.025 {
                let lt = ((0.025 - led_dist) / 0.006).clamp(0.0, 1.0);
                let led_cov = lt * lt * (3.0 - 2.0 * lt);
                let spec = (px - 0.778).hypot(py - 0.793);
                let sp = (1.0 - spec / 0.014).max(0.0);
                let isp = 1.0 - sp;
                let lr = 50.0 * isp + 216.0 * sp;
                let lg = 242.0 * isp + 255.0 * sp;
                let lb = 106.0 * isp + 228.0 * sp;
                let ilc = 1.0 - led_cov;
                cr = cr * ilc + lr * led_cov;
                cg = cg * ilc + lg * led_cov;
                cb = cb * ilc + lb * led_cov;
            }
        }
    }

    if body_cov >= 0.999 || shadow_a <= 0.0 {
        return [cr, cg, cb, body_cov];
    }
    let out_a = body_cov + shadow_a * (1.0 - body_cov);
    if out_a <= 0.0 {
        return [0.0, 0.0, 0.0, 0.0];
    }
    let inv_a = 1.0 / out_a;
    let sh_factor = shadow_a * (1.0 - body_cov);
    [
        (cr * body_cov + 6.0 * sh_factor) * inv_a,
        (cg * body_cov + 8.0 * sh_factor) * inv_a,
        (cb * body_cov + 14.0 * sh_factor) * inv_a,
        out_a,
    ]
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn render_icon_pixel(x: u32, y: u32, size: u32) -> [u8; 4] {
    // Returns [B, G, R, A] for Windows BMP-in-ICO
    let (r, g, b, a) = if size <= 64 {
        let mut acc = [0.0_f32; 4];
        for sy in [0.25_f32, 0.75_f32] {
            let py = (y as f32 + sy) / size as f32;
            for sx in [0.25_f32, 0.75_f32] {
                let px = (x as f32 + sx) / size as f32;
                let s = sample_icon_rgba(px, py, size);
                acc[0] += s[0] * s[3];
                acc[1] += s[1] * s[3];
                acc[2] += s[2] * s[3];
                acc[3] += s[3];
            }
        }
        let out_a = acc[3] * 0.25;
        if out_a <= 0.001 {
            return [0, 0, 0, 0];
        }
        let inv = 1.0 / acc[3];
        (
            (acc[0] * inv).round().clamp(0.0, 255.0) as u8,
            (acc[1] * inv).round().clamp(0.0, 255.0) as u8,
            (acc[2] * inv).round().clamp(0.0, 255.0) as u8,
            (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
        )
    } else {
        let px = (x as f32 + 0.5) / size as f32;
        let py = (y as f32 + 0.5) / size as f32;
        let s = sample_icon_rgba(px, py, size);
        (
            s[0].round().clamp(0.0, 255.0) as u8,
            s[1].round().clamp(0.0, 255.0) as u8,
            s[2].round().clamp(0.0, 255.0) as u8,
            (s[3] * 255.0).round().clamp(0.0, 255.0) as u8,
        )
    };
    [b, g, r, a]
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
    let sizes = [16u32, 32u32, 48u32, 64u32, 256u32];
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
        let dim = if size >= 256 { 0u8 } else { size as u8 };
        ico.push(dim);
        ico.push(dim);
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
