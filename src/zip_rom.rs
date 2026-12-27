use flate2::read::DeflateDecoder;
use std::cmp::Ordering;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

pub const MAX_ZIP_ARCHIVE_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_EXTRACTED_ROM_BYTES: u64 = 4 * 1024 * 1024;
const MAX_ZIP_ENTRIES: usize = 2048;
const MAX_CENTRAL_DIR_BYTES: u64 = 8 * 1024 * 1024;
const EOCD_SIGNATURE: [u8; 4] = [0x50, 0x4B, 0x05, 0x06];
const CD_SIGNATURE: u32 = 0x0201_4B50;
const LFH_SIGNATURE: u32 = 0x0403_4B50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZipRomMember {
    pub entry_name: String,
    pub file_stem: String,
    pub uncompressed_size: u64,
    pub crc32: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedZipRom {
    pub entry_name: String,
    pub file_stem: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone)]
struct ZipRecord {
    member: ZipRomMember,
    method: u16,
    compressed_size: u64,
    local_header_offset: u64,
    encrypted: bool,
}

pub fn is_zip_path(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
}

pub fn has_zip_magic(bytes: &[u8]) -> bool {
    bytes.len() >= 4 && &bytes[0..4] == b"PK\x03\x04"
}

fn read_u16_le(slice: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([slice[offset], slice[offset + 1]])
}

fn read_u32_le(slice: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        slice[offset],
        slice[offset + 1],
        slice[offset + 2],
        slice[offset + 3],
    ])
}

fn should_skip_entry_name(entry_name: &str) -> bool {
    if entry_name.is_empty() || entry_name.ends_with('/') || entry_name.ends_with('\\') {
        return true;
    }
    let trimmed = entry_name.trim_start_matches(['/', '\\']);
    let first_seg = trimmed.split(['/', '\\']).next().unwrap_or_default();
    if first_seg.eq_ignore_ascii_case("__MACOSX") {
        return true;
    }
    let base = entry_name.rsplit(['/', '\\']).next().unwrap_or(entry_name);
    if base.starts_with('.') || base.starts_with("._") {
        return true;
    }
    !base.to_ascii_lowercase().ends_with(".nes")
}

fn entry_stem(entry_name: &str) -> String {
    let base = entry_name.rsplit(['/', '\\']).next().unwrap_or(entry_name);
    if base.len() > 4 && base.to_ascii_lowercase().ends_with(".nes") {
        base[..base.len() - 4].to_string()
    } else {
        base.to_string()
    }
}

const FAST_EOCD_TAIL_BYTES: u64 = 512;
const MAX_EOCD_TAIL_BYTES: u64 = 65_557;

fn find_eocd_offset(tail: &[u8]) -> Option<usize> {
    if tail.len() < 22 {
        return None;
    }
    for pos in (0..=tail.len() - 22).rev() {
        if tail[pos..pos + 4] == EOCD_SIGNATURE {
            let comment_len = read_u16_le(tail, pos + 20) as usize;
            if pos + 22 + comment_len == tail.len() {
                return Some(pos);
            }
        }
    }
    None
}

fn read_eocd_tail(
    file: &mut File,
    file_len: u64,
    archive_path: &Path,
) -> io::Result<(Vec<u8>, usize)> {
    let fast_len = file_len.min(FAST_EOCD_TAIL_BYTES) as usize;
    file.seek(SeekFrom::End(-(fast_len as i64)))?;
    let mut fast_tail = vec![0u8; fast_len];
    file.read_exact(&mut fast_tail)?;
    if let Some(pos) = find_eocd_offset(&fast_tail) {
        return Ok((fast_tail, pos));
    }

    if file_len > FAST_EOCD_TAIL_BYTES {
        let full_len = file_len.min(MAX_EOCD_TAIL_BYTES) as usize;
        file.seek(SeekFrom::End(-(full_len as i64)))?;
        let mut full_tail = vec![0u8; full_len];
        file.read_exact(&mut full_tail)?;
        if let Some(pos) = find_eocd_offset(&full_tail) {
            return Ok((full_tail, pos));
        }
    }

    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "missing ZIP End of Central Directory: {}",
            archive_path.display()
        ),
    ))
}

fn parse_zip_records(file: &mut File, archive_path: &Path) -> io::Result<Vec<ZipRecord>> {
    let file_len = file.metadata()?.len();
    if file_len < 22 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("archive too short: {}", archive_path.display()),
        ));
    }
    if file_len > MAX_ZIP_ARCHIVE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("archive exceeds size cap: {}", archive_path.display()),
        ));
    }

    let (tail, pos) = read_eocd_tail(file, file_len, archive_path)?;

    let disk_num = read_u16_le(&tail, pos + 4);
    let cd_disk = read_u16_le(&tail, pos + 6);
    if disk_num != 0 || cd_disk != 0 {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "multi-disk ZIP archives are not supported",
        ));
    }
    let total_entries = read_u16_le(&tail, pos + 10) as usize;
    let cd_size = read_u32_le(&tail, pos + 12) as u64;
    let cd_offset = read_u32_le(&tail, pos + 16) as u64;
    if cd_offset == u32::MAX as u64
        || cd_size == u32::MAX as u64
        || total_entries == u16::MAX as usize
    {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Zip64 archives are not supported",
        ));
    }
    if total_entries == 0 || cd_size == 0 {
        return Ok(Vec::new());
    }
    if cd_size > MAX_CENTRAL_DIR_BYTES || cd_offset.saturating_add(cd_size) > file_len {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "invalid ZIP central directory bounds: {}",
                archive_path.display()
            ),
        ));
    }

    file.seek(SeekFrom::Start(cd_offset))?;
    let mut cd = vec![0u8; cd_size as usize];
    file.read_exact(&mut cd)?;

    let archive_stem = archive_path
        .file_stem()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    let mut records = Vec::new();
    let mut cursor = 0usize;
    let mut parsed_count = 0usize;
    while cursor + 46 <= cd.len() && parsed_count < MAX_ZIP_ENTRIES {
        if read_u32_le(&cd, cursor) != CD_SIGNATURE {
            break;
        }
        parsed_count += 1;
        let flags = read_u16_le(&cd, cursor + 8);
        let method = read_u16_le(&cd, cursor + 10);
        let crc32 = read_u32_le(&cd, cursor + 16);
        let compressed_size = read_u32_le(&cd, cursor + 20) as u64;
        let uncompressed_size = read_u32_le(&cd, cursor + 24) as u64;
        let name_len = read_u16_le(&cd, cursor + 28) as usize;
        let extra_len = read_u16_le(&cd, cursor + 30) as usize;
        let comment_len = read_u16_le(&cd, cursor + 32) as usize;
        let local_header_offset = read_u32_le(&cd, cursor + 42) as u64;

        let name_start = cursor + 46;
        let next_cursor = name_start
            .saturating_add(name_len)
            .saturating_add(extra_len)
            .saturating_add(comment_len);
        if next_cursor > cd.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "truncated ZIP central directory record",
            ));
        }

        let entry_name =
            String::from_utf8_lossy(&cd[name_start..name_start + name_len]).to_string();
        cursor = next_cursor;

        if should_skip_entry_name(&entry_name) {
            continue;
        }
        let stem = entry_stem(&entry_name);
        if stem.is_empty() {
            continue;
        }
        records.push(ZipRecord {
            member: ZipRomMember {
                entry_name,
                file_stem: stem,
                uncompressed_size,
                crc32,
            },
            method,
            compressed_size,
            local_header_offset,
            encrypted: (flags & 0x01) != 0,
        });
    }

    records.sort_by(|a, b| {
        let a_pref =
            !archive_stem.is_empty() && a.member.file_stem.to_ascii_lowercase() == archive_stem;
        let b_pref =
            !archive_stem.is_empty() && b.member.file_stem.to_ascii_lowercase() == archive_stem;
        match b_pref.cmp(&a_pref) {
            Ordering::Equal => {
                let a_low = a.member.entry_name.to_ascii_lowercase();
                let b_low = b.member.entry_name.to_ascii_lowercase();
                a_low
                    .cmp(&b_low)
                    .then_with(|| a.member.entry_name.cmp(&b.member.entry_name))
            }
            ord => ord,
        }
    });
    Ok(records)
}

fn extract_record(file: &mut File, rec: &ZipRecord) -> io::Result<Vec<u8>> {
    if rec.encrypted {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!(
                "encrypted ZIP entry is unsupported: {}",
                rec.member.entry_name
            ),
        ));
    }
    if rec.member.uncompressed_size == 0 || rec.member.uncompressed_size > MAX_EXTRACTED_ROM_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "ZIP entry size {} out of valid iNES bounds: {}",
                rec.member.uncompressed_size, rec.member.entry_name
            ),
        ));
    }
    if !matches!(rec.method, 0 | 8) {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!(
                "unsupported ZIP compression method {} in {}",
                rec.method, rec.member.entry_name
            ),
        ));
    }

    file.seek(SeekFrom::Start(rec.local_header_offset))?;
    let mut lfh = [0u8; 30];
    file.read_exact(&mut lfh)?;
    if read_u32_le(&lfh, 0) != LFH_SIGNATURE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "invalid ZIP local file header for {}",
                rec.member.entry_name
            ),
        ));
    }
    let name_len = read_u16_le(&lfh, 26) as i64;
    let extra_len = read_u16_le(&lfh, 28) as i64;
    file.seek(SeekFrom::Current(name_len + extra_len))?;

    let mut bytes = Vec::with_capacity((rec.member.uncompressed_size as usize).min(1024 * 1024));
    match rec.method {
        0 => {
            if rec.compressed_size != rec.member.uncompressed_size {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "stored ZIP entry size mismatch in {}",
                        rec.member.entry_name
                    ),
                ));
            }
            file.take(rec.compressed_size.min(MAX_EXTRACTED_ROM_BYTES + 1))
                .read_to_end(&mut bytes)?;
        }
        8 => {
            let limited_comp = file.take(rec.compressed_size);
            let decoder = DeflateDecoder::new(limited_comp);
            decoder
                .take(MAX_EXTRACTED_ROM_BYTES + 1)
                .read_to_end(&mut bytes)?;
        }
        _ => unreachable!(),
    }

    if bytes.len() as u64 > MAX_EXTRACTED_ROM_BYTES
        || bytes.len() as u64 != rec.member.uncompressed_size
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "decompressed size mismatch for ZIP entry {}",
                rec.member.entry_name
            ),
        ));
    }
    let actual_crc = crc32fast::hash(&bytes);
    if actual_crc != rec.member.crc32 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("CRC32 mismatch in ZIP entry {}", rec.member.entry_name),
        ));
    }
    if bytes.len() < 16 || &bytes[0..4] != b"NES\x1A" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("ZIP entry is not an iNES ROM: {}", rec.member.entry_name),
        ));
    }
    Ok(bytes)
}

pub fn list_zip_nes_members(path: &Path) -> io::Result<Vec<ZipRomMember>> {
    let mut file = File::open(path)?;
    let records = parse_zip_records(&mut file, path)?;
    Ok(records
        .into_iter()
        .filter(|r| {
            !r.encrypted
                && matches!(r.method, 0 | 8)
                && r.member.uncompressed_size >= 16
                && r.member.uncompressed_size <= MAX_EXTRACTED_ROM_BYTES
        })
        .map(|r| r.member)
        .collect())
}

pub fn read_zip_nes_rom(path: &Path, member_name: Option<&str>) -> io::Result<ExtractedZipRom> {
    let mut file = File::open(path)?;
    let records = parse_zip_records(&mut file, path)?;
    if records.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("no .nes ROM found inside {}", path.display()),
        ));
    }

    if let Some(target) = member_name {
        let rec = records
            .into_iter()
            .find(|r| r.member.entry_name == target)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("member '{target}' not found in {}", path.display()),
                )
            })?;
        let bytes = extract_record(&mut file, &rec)?;
        return Ok(ExtractedZipRom {
            entry_name: rec.member.entry_name,
            file_stem: rec.member.file_stem,
            bytes,
        });
    }

    let mut last_err = None;
    for rec in &records {
        match extract_record(&mut file, rec) {
            Ok(bytes) => {
                return Ok(ExtractedZipRom {
                    entry_name: rec.member.entry_name.clone(),
                    file_stem: rec.member.file_stem.clone(),
                    bytes,
                });
            }
            Err(err) => last_err = Some(err),
        }
    }
    Err(last_err.unwrap_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("no valid iNES ROM found inside {}", path.display()),
        )
    }))
}

pub fn extract_all_valid_zip_nes_roms(path: &Path) -> io::Result<Vec<ExtractedZipRom>> {
    let mut file = File::open(path)?;
    let records = parse_zip_records(&mut file, path)?;
    let mut out = Vec::new();
    for rec in &records {
        if let Ok(bytes) = extract_record(&mut file, rec) {
            out.push(ExtractedZipRom {
                entry_name: rec.member.entry_name.clone(),
                file_stem: rec.member.file_stem.clone(),
                bytes,
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::DeflateEncoder;
    use flate2::Compression;
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("oxidenes_zip_test_{name}_{nonce}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn make_synthetic_nes(marker: u8) -> Vec<u8> {
        let mut rom = vec![0u8; 16 + 16384 + 8192];
        rom[0..4].copy_from_slice(b"NES\x1A");
        rom[4] = 1;
        rom[5] = 1;
        rom[16] = marker;
        rom[16384 + 16 - 4] = marker;
        rom
    }

    fn build_test_zip(entries: &[(&str, &[u8], bool, bool)]) -> Vec<u8> {
        // tuple: (name, payload, deflate, corrupt_crc)
        let mut out = Vec::new();
        let mut cd = Vec::new();
        for &(name, data, deflate, corrupt_crc) in entries {
            let local_off = out.len() as u32;
            let raw_crc = crc32fast::hash(data);
            let stored_crc = if corrupt_crc {
                raw_crc ^ 0xFFFF
            } else {
                raw_crc
            };
            let (method, compressed) = if deflate {
                let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
                enc.write_all(data).unwrap();
                (8u16, enc.finish().unwrap())
            } else {
                (0u16, data.to_vec())
            };
            let name_bytes = name.as_bytes();

            // Local File Header
            out.extend_from_slice(&LFH_SIGNATURE.to_le_bytes());
            out.extend_from_slice(&20u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&method.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&stored_crc.to_le_bytes());
            out.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(name_bytes);
            out.extend_from_slice(&compressed);

            // Central Directory File Header
            cd.extend_from_slice(&CD_SIGNATURE.to_le_bytes());
            cd.extend_from_slice(&20u16.to_le_bytes());
            cd.extend_from_slice(&20u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&method.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&stored_crc.to_le_bytes());
            cd.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
            cd.extend_from_slice(&(data.len() as u32).to_le_bytes());
            cd.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&local_off.to_le_bytes());
            cd.extend_from_slice(name_bytes);
        }
        let cd_off = out.len() as u32;
        let cd_len = cd.len() as u32;
        out.extend_from_slice(&cd);

        let count = entries.len() as u16;
        out.extend_from_slice(&EOCD_SIGNATURE);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&cd_len.to_le_bytes());
        out.extend_from_slice(&cd_off.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }

    #[test]
    fn stored_and_deflated_zip_extracts_matching_stem_and_ignores_macos_metadata() {
        let dir = temp_dir("stored_deflated");
        let rom_a = make_synthetic_nes(0x41);
        let rom_b = make_synthetic_nes(0x42);

        let stored_path = dir.join("star_knight.zip");
        fs::write(
            &stored_path,
            build_test_zip(&[
                ("readme.txt", b"docs", false, false),
                ("__MACOSX/._star_knight.nes", b"junk", false, false),
                ("roms/alpha_bonus.nes", &rom_b, false, false),
                ("roms/star_knight.nes", &rom_a, false, false),
            ]),
        )
        .unwrap();

        let members = list_zip_nes_members(&stored_path).unwrap();
        assert_eq!(members.len(), 2);
        // Stem matching zip name is ordered first
        assert_eq!(members[0].entry_name, "roms/star_knight.nes");
        assert_eq!(members[1].entry_name, "roms/alpha_bonus.nes");

        let extracted_default = read_zip_nes_rom(&stored_path, None).unwrap();
        assert_eq!(extracted_default.entry_name, "roms/star_knight.nes");
        assert_eq!(extracted_default.bytes, rom_a);

        let deflated_path = dir.join("cyber_pack.zip");
        fs::write(
            &deflated_path,
            build_test_zip(&[
                ("cart_one.nes", &rom_a, true, false),
                ("cart_two.nes", &rom_b, true, false),
            ]),
        )
        .unwrap();
        let all = extract_all_valid_zip_nes_roms(&deflated_path).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].bytes, rom_a);
        assert_eq!(all[1].bytes, rom_b);

        let specific = read_zip_nes_rom(&deflated_path, Some("cart_two.nes")).unwrap();
        assert_eq!(specific.bytes, rom_b);

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn rejects_non_rom_corrupt_crc_and_oversized_entries() {
        let dir = temp_dir("rejects");
        let rom = make_synthetic_nes(0x99);

        let docs_only = dir.join("docs.zip");
        fs::write(
            &docs_only,
            build_test_zip(&[("notes.txt", b"hello", true, false)]),
        )
        .unwrap();
        assert!(list_zip_nes_members(&docs_only).unwrap().is_empty());
        assert!(read_zip_nes_rom(&docs_only, None).is_err());

        let bad_crc = dir.join("bad_crc.zip");
        fs::write(
            &bad_crc,
            build_test_zip(&[("broken_rom.nes", &rom, true, true)]),
        )
        .unwrap();
        assert!(read_zip_nes_rom(&bad_crc, None).is_err());

        // Craft an oversized entry claiming 8 MiB uncompressed size in CD
        let oversized = dir.join("bomb.zip");
        let mut raw = build_test_zip(&[("huge.nes", &rom, false, false)]);
        // Patch CD uncompressed_size (search CD signature backwards)
        let cd_pos = raw
            .windows(4)
            .rposition(|w| w == CD_SIGNATURE.to_le_bytes())
            .unwrap();
        raw[cd_pos + 24..cd_pos + 28].copy_from_slice(&((8 * 1024 * 1024) as u32).to_le_bytes());
        fs::write(&oversized, raw).unwrap();
        assert!(list_zip_nes_members(&oversized).unwrap().is_empty());
        assert!(read_zip_nes_rom(&oversized, None).is_err());

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn fast_eocd_probe_handles_short_and_long_comments() {
        let dir = temp_dir("eocd_comments");
        let rom = make_synthetic_nes(0x5A);
        let base_zip = build_test_zip(&[("commented.nes", &rom, false, false)]);

        // Standard comment-free archive fits in the 512-byte fast tail probe
        let short_path = dir.join("short.zip");
        fs::write(&short_path, &base_zip).unwrap();
        let short_ext = read_zip_nes_rom(&short_path, None).unwrap();
        assert_eq!(short_ext.bytes, rom);

        // Long 1200-byte archive comment requires the 65557-byte fallback tail read
        let mut long_zip = base_zip;
        let comment = vec![b'C'; 1200];
        let eocd_comment_len_pos = long_zip.len() - 2;
        long_zip[eocd_comment_len_pos..eocd_comment_len_pos + 2]
            .copy_from_slice(&(comment.len() as u16).to_le_bytes());
        long_zip.extend_from_slice(&comment);

        let long_path = dir.join("long.zip");
        fs::write(&long_path, &long_zip).unwrap();
        let long_ext = read_zip_nes_rom(&long_path, None).unwrap();
        assert_eq!(long_ext.bytes, rom);

        let _ = fs::remove_dir_all(dir);
    }
}
