#[allow(dead_code)]
pub const FIXTURE_PROVENANCE: &str =
    "Generated synthetic iNES fixture: deterministic byte patterns only, no ROM content.";

pub fn prg_bank_marker(bank: u8) -> u8 {
    0x80 | (bank & 0x3F)
}

pub fn chr_bank_marker(bank: u8) -> u8 {
    0x40 | (bank & 0x3F)
}

pub fn make_ines_rom(prg_banks: u8, chr_banks: u8, mapper: u16, flags6_low: u8) -> Vec<u8> {
    assert!(
        mapper <= 0xFF,
        "synthetic iNES helper supports mapper IDs up to 255"
    );

    let prg_size = prg_banks as usize * 16384;
    let chr_size = chr_banks as usize * 8192;
    let mut rom = vec![0u8; 16 + prg_size + chr_size];

    rom[0] = 0x4E;
    rom[1] = 0x45;
    rom[2] = 0x53;
    rom[3] = 0x1A;
    rom[4] = prg_banks;
    rom[5] = chr_banks;
    rom[6] = (((mapper as u8) & 0x0F) << 4) | (flags6_low & 0x0F);
    rom[7] = (mapper as u8) & 0xF0;

    for bank in 0..prg_banks as usize {
        let start = 16 + bank * 16384;
        let end = start + 16384;
        rom[start..end].fill(prg_bank_marker(bank as u8));
    }

    for bank in 0..chr_banks as usize {
        let start = 16 + prg_size + bank * 8192;
        let end = start + 8192;
        rom[start..end].fill(chr_bank_marker(bank as u8));
    }

    rom
}

#[allow(dead_code)]
pub fn build_test_zip(entries: &[(&str, &[u8], bool)]) -> Vec<u8> {
    use flate2::{write::DeflateEncoder, Compression};
    use std::io::Write;

    let mut out = Vec::new();
    let mut cd = Vec::new();
    for &(name, data, compress) in entries {
        let local_off = out.len() as u32;
        let crc = crc32fast::hash(data);
        let (method, payload) = if compress {
            let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
            enc.write_all(data).unwrap();
            (8u16, enc.finish().unwrap())
        } else {
            (0u16, data.to_vec())
        };
        let name_bytes = name.as_bytes();

        out.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(&payload);

        cd.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        cd.extend_from_slice(&20u16.to_le_bytes());
        cd.extend_from_slice(&20u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&method.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&crc.to_le_bytes());
        cd.extend_from_slice(&(payload.len() as u32).to_le_bytes());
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
    out.extend_from_slice(&[0x50, 0x4B, 0x05, 0x06]);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_len.to_le_bytes());
    out.extend_from_slice(&cd_off.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}
