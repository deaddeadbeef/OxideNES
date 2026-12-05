use crc32fast::Hasher;
use std::fs;
use std::path::Path;

const PNG_SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
const MAX_STORED_DEFLATE_BLOCK: usize = 65_535;

fn adler32(data: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65521;
    const NMAX: usize = 5552;
    let mut s1: u32 = 1;
    let mut s2: u32 = 0;
    for chunk in data.chunks(NMAX) {
        for &byte in chunk {
            s1 += byte as u32;
            s2 += s1;
        }
        s1 %= MOD_ADLER;
        s2 %= MOD_ADLER;
    }
    (s2 << 16) | s1
}

fn push_chunk(out: &mut Vec<u8>, chunk_type: [u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(&chunk_type);
    out.extend_from_slice(data);
    let mut hasher = Hasher::new();
    hasher.update(&chunk_type);
    hasher.update(data);
    out.extend_from_slice(&hasher.finalize().to_be_bytes());
}

/// Encode a `0x00RRGGBB` pixel slice into a valid 24-bit RGB PNG file.
pub fn encode_png_rgb(pixels_argb: &[u32], width: usize, height: usize) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 {
        return Err("PNG dimensions must be non-zero".to_string());
    }
    let expected_pixels = width
        .checked_mul(height)
        .ok_or_else(|| "PNG dimensions overflow usize".to_string())?;
    if pixels_argb.len() < expected_pixels {
        return Err(format!(
            "pixel buffer too small: got {}, need {} ({}x{})",
            pixels_argb.len(),
            expected_pixels,
            width,
            height
        ));
    }

    let row_bytes = 1 + width * 3;
    let raw_len = row_bytes * height;
    let mut raw_scanlines = Vec::with_capacity(raw_len);
    for y in 0..height {
        raw_scanlines.push(0); // Filter type 0 (None)
        let row_start = y * width;
        for &pixel in &pixels_argb[row_start..row_start + width] {
            raw_scanlines.push(((pixel >> 16) & 0xFF) as u8);
            raw_scanlines.push(((pixel >> 8) & 0xFF) as u8);
            raw_scanlines.push((pixel & 0xFF) as u8);
        }
    }

    let num_blocks = raw_scanlines.len().div_ceil(MAX_STORED_DEFLATE_BLOCK);
    let mut zlib = Vec::with_capacity(2 + raw_scanlines.len() + num_blocks * 5 + 4);
    zlib.push(0x78); // CMF: DEFLATE with 32K window
    zlib.push(0x01); // FLG: no preset dictionary, fastest flags, FCHECK valid

    let total_chunks = raw_scanlines.chunks(MAX_STORED_DEFLATE_BLOCK).len();
    for (idx, chunk) in raw_scanlines.chunks(MAX_STORED_DEFLATE_BLOCK).enumerate() {
        let is_last = idx + 1 == total_chunks;
        let len = chunk.len() as u16;
        let nlen = !len;
        zlib.push(if is_last { 0x01 } else { 0x00 });
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&nlen.to_le_bytes());
        zlib.extend_from_slice(chunk);
    }

    let checksum = adler32(&raw_scanlines);
    zlib.extend_from_slice(&checksum.to_be_bytes());

    let mut out = Vec::with_capacity(PNG_SIGNATURE.len() + 25 + 12 + zlib.len() + 12);
    out.extend_from_slice(&PNG_SIGNATURE);

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&(width as u32).to_be_bytes());
    ihdr[4..8].copy_from_slice(&(height as u32).to_be_bytes());
    ihdr[8] = 8; // bit depth
    ihdr[9] = 2; // color type: RGB
    ihdr[10] = 0; // compression
    ihdr[11] = 0; // filter
    ihdr[12] = 0; // interlace
    push_chunk(&mut out, *b"IHDR", &ihdr);
    push_chunk(&mut out, *b"IDAT", &zlib);
    push_chunk(&mut out, *b"IEND", &[]);

    Ok(out)
}

/// Write a `0x00RRGGBB` pixel buffer to disk as a 24-bit RGB PNG file.
pub fn write_png_rgb(
    path: &Path,
    pixels_argb: &[u32],
    width: usize,
    height: usize,
) -> Result<(), String> {
    let encoded = encode_png_rgb(pixels_argb, width, height)?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|err| format!("failed to create directory {}: {err}", parent.display()))?;
        }
    }
    fs::write(path, encoded).map_err(|err| format!("failed to write PNG {}: {err}", path.display()))
}

/// Decode a stored-DEFLATE 24-bit RGB PNG file back into `(width, height, pixels_0rgb)`.
/// Validates PNG signature, `IHDR`, chunk CRCs, zlib header, DEFLATE blocks, and Adler-32.
pub fn decode_png_rgb(bytes: &[u8]) -> Result<(usize, usize, Vec<u32>), String> {
    if bytes.len() < PNG_SIGNATURE.len() || bytes[..8] != PNG_SIGNATURE {
        return Err("invalid PNG signature".to_string());
    }

    let mut pos = 8usize;
    let mut width = 0usize;
    let mut height = 0usize;
    let mut seen_ihdr = false;
    let mut seen_iend = false;
    let mut idat_bytes = Vec::new();

    while pos < bytes.len() {
        if pos + 12 > bytes.len() {
            return Err("truncated PNG chunk header".to_string());
        }
        let len = u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
            as usize;
        pos += 4;
        let chunk_type: [u8; 4] = [bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]];
        pos += 4;
        let data_end = pos
            .checked_add(len)
            .ok_or_else(|| "PNG chunk length overflow".to_string())?;
        let crc_end = data_end
            .checked_add(4)
            .ok_or_else(|| "PNG chunk CRC overflow".to_string())?;
        if crc_end > bytes.len() {
            return Err("truncated PNG chunk payload".to_string());
        }
        let data = &bytes[pos..data_end];
        let expected_crc = u32::from_be_bytes([
            bytes[data_end],
            bytes[data_end + 1],
            bytes[data_end + 2],
            bytes[data_end + 3],
        ]);
        let mut hasher = Hasher::new();
        hasher.update(&chunk_type);
        hasher.update(data);
        let actual_crc = hasher.finalize();
        if actual_crc != expected_crc {
            return Err(format!(
                "PNG chunk {:?} CRC mismatch: expected {expected_crc:#010x}, got {actual_crc:#010x}",
                String::from_utf8_lossy(&chunk_type)
            ));
        }

        match &chunk_type {
            b"IHDR" => {
                if data.len() != 13 {
                    return Err("invalid IHDR length".to_string());
                }
                width = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
                height = u32::from_be_bytes([data[4], data[5], data[6], data[7]]) as usize;
                if width == 0 || height == 0 {
                    return Err("PNG IHDR has zero dimension".to_string());
                }
                if data[8] != 8 || data[9] != 2 || data[10] != 0 || data[11] != 0 || data[12] != 0 {
                    return Err("unsupported PNG IHDR format (expected 8-bit RGB)".to_string());
                }
                seen_ihdr = true;
            }
            b"IDAT" => {
                if !seen_ihdr {
                    return Err("IDAT encountered before IHDR".to_string());
                }
                idat_bytes.extend_from_slice(data);
            }
            b"IEND" => {
                seen_iend = true;
                break;
            }
            _ => {}
        }

        pos = crc_end;
    }

    if !seen_ihdr || !seen_iend {
        return Err("missing required PNG IHDR or IEND chunk".to_string());
    }
    if idat_bytes.len() < 6 {
        return Err("truncated zlib stream in IDAT".to_string());
    }

    let cmf = idat_bytes[0];
    let flg = idat_bytes[1];
    if (cmf & 0x0F) != 8 {
        return Err("unsupported zlib compression method".to_string());
    }
    if !((cmf as u16) * 256 + flg as u16).is_multiple_of(31) {
        return Err("invalid zlib FCHECK header".to_string());
    }
    if (flg & 0x20) != 0 {
        return Err("unsupported zlib preset dictionary".to_string());
    }

    let mut zpos = 2usize;
    let mut raw_scanlines = Vec::new();
    loop {
        if zpos >= idat_bytes.len().saturating_sub(4) {
            return Err("unexpected end of DEFLATE stream".to_string());
        }
        let bfinal_btype = idat_bytes[zpos];
        zpos += 1;
        let is_final = (bfinal_btype & 0x01) != 0;
        let btype = (bfinal_btype >> 1) & 0x03;
        if btype != 0 || (bfinal_btype >> 3) != 0 {
            return Err(format!(
                "unsupported DEFLATE block header {bfinal_btype:#04x}"
            ));
        }
        if zpos + 4 > idat_bytes.len().saturating_sub(4) {
            return Err("truncated stored DEFLATE block header".to_string());
        }
        let len = u16::from_le_bytes([idat_bytes[zpos], idat_bytes[zpos + 1]]) as usize;
        let nlen = u16::from_le_bytes([idat_bytes[zpos + 2], idat_bytes[zpos + 3]]);
        zpos += 4;
        if (len as u16) != !nlen {
            return Err("corrupt stored DEFLATE block length complement".to_string());
        }
        let block_end = zpos
            .checked_add(len)
            .ok_or_else(|| "DEFLATE block length overflow".to_string())?;
        if block_end > idat_bytes.len().saturating_sub(4) {
            return Err("truncated stored DEFLATE block payload".to_string());
        }
        raw_scanlines.extend_from_slice(&idat_bytes[zpos..block_end]);
        zpos = block_end;
        if is_final {
            break;
        }
    }

    if zpos + 4 != idat_bytes.len() {
        return Err("trailing or missing Adler-32 checksum in zlib stream".to_string());
    }
    let expected_adler = u32::from_be_bytes([
        idat_bytes[zpos],
        idat_bytes[zpos + 1],
        idat_bytes[zpos + 2],
        idat_bytes[zpos + 3],
    ]);
    let actual_adler = adler32(&raw_scanlines);
    if actual_adler != expected_adler {
        return Err(format!(
            "zlib Adler-32 mismatch: expected {expected_adler:#010x}, got {actual_adler:#010x}"
        ));
    }

    let row_bytes = 1 + width * 3;
    if raw_scanlines.len() != row_bytes * height {
        return Err(format!(
            "unexpected scanline byte length: got {}, expected {}",
            raw_scanlines.len(),
            row_bytes * height
        ));
    }

    let mut pixels = Vec::with_capacity(width * height);
    for y in 0..height {
        let row = &raw_scanlines[y * row_bytes..(y + 1) * row_bytes];
        if row[0] != 0 {
            return Err(format!("unsupported PNG scanline filter {}", row[0]));
        }
        for x in 0..width {
            let base = 1 + x * 3;
            let r = row[base] as u32;
            let g = row[base + 1] as u32;
            let b = row[base + 2] as u32;
            pixels.push((r << 16) | (g << 8) | b);
        }
    }

    Ok((width, height, pixels))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_rgb_png_round_trips_losslessly() {
        let pixels = vec![
            0x00FF0000, 0x0000FF00, 0x000000FF, 0x00FFFFFF, //
            0x00123456, 0x00ABCDEF, 0x00000000, 0x00F2C14E, //
            0x0052D6C5, 0x00091017, 0x00AFBBC0, 0x0017343C,
        ];
        let encoded = encode_png_rgb(&pixels, 4, 3).expect("encode 4x3 PNG");
        assert_eq!(&encoded[..8], &PNG_SIGNATURE);

        let (w, h, decoded) = decode_png_rgb(&encoded).expect("decode 4x3 PNG");
        assert_eq!((w, h), (4, 3));
        assert_eq!(decoded, pixels);
    }

    #[test]
    fn multi_deflate_block_nes_and_cabinet_sizes_round_trip() {
        for (w, h) in [(256usize, 240usize), (1092usize, 880usize)] {
            let pixels: Vec<u32> = (0..w * h)
                .map(|i| {
                    let r = ((i * 7) % 251) as u32;
                    let g = ((i * 13) % 241) as u32;
                    let b = ((i * 29) % 239) as u32;
                    (r << 16) | (g << 8) | b
                })
                .collect();
            let encoded = encode_png_rgb(&pixels, w, h).expect("encode multi-block PNG");
            let (dw, dh, decoded) = decode_png_rgb(&encoded).expect("decode multi-block PNG");
            assert_eq!((dw, dh), (w, h));
            assert_eq!(decoded, pixels);
        }
    }

    #[test]
    fn decode_rejects_corrupt_crc() {
        let pixels = vec![0x00112233; 4 * 4];
        let mut encoded = encode_png_rgb(&pixels, 4, 4).expect("encode PNG");
        let last_idx = encoded.len() - 1;
        encoded[last_idx] ^= 0xFF;

        let err = decode_png_rgb(&encoded).unwrap_err();
        assert!(err.contains("CRC mismatch"), "unexpected error: {err}");
    }
}
