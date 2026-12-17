use gb_core::header::{CgbSupport, Header, HeaderError, Mbc};
use std::path::{Path, PathBuf};

/// Monta uma ROM sintética com título `TESTE` e checksum correto.
fn rom(tipo: u8, cod_rom: u8, cod_ram: u8) -> Vec<u8> {
    let banks = 2usize << cod_rom.min(8);
    let mut r = vec![0; (banks * 16384).max(0x150)];
    r[0x134..0x139].copy_from_slice(b"TESTE");
    r[0x147] = tipo;
    r[0x148] = cod_rom;
    r[0x149] = cod_ram;
    r[0x14D] = r[0x134..=0x14C]
        .iter()
        .fold(0u8, |x, &b| x.wrapping_sub(b).wrapping_sub(1));
    r
}

#[test]
fn reads_title_and_defaults() {
    let h = Header::parse(&rom(0x00, 0, 0)).unwrap();
    assert_eq!(
        (h.title.as_str(), h.cgb, h.mbc),
        ("TESTE", CgbSupport::None, Mbc::None)
    );
    assert_eq!((h.rom_banks, h.ram_bytes, h.checksum_ok), (2, 0, true));
}

#[test]
fn mbc3_with_clock_and_battery() {
    let h = Header::parse(&rom(0x10, 1, 3)).unwrap();
    assert_eq!(
        (h.mbc, h.has_battery, h.has_rtc, h.ram_bytes),
        (Mbc::Mbc3, true, true, 32768)
    );
}

#[test]
fn mbc2_always_has_512_bytes() {
    assert_eq!(Header::parse(&rom(0x06, 0, 0)).unwrap().ram_bytes, 512);
}

#[test]
fn truncated_file_is_an_error() {
    let mut r = rom(0x01, 1, 0);
    r.truncate(40_000);
    assert_eq!(
        Header::parse(&r),
        Err(HeaderError::Truncated {
            expected: 65536,
            actual: 40_000
        })
    );
}

#[test]
fn every_short_length_is_safe() {
    for len in 0..0x150 {
        assert_eq!(
            Header::parse(&vec![0xFF; len]),
            Err(HeaderError::TooShort { len })
        );
    }
}

#[test]
fn unsupported_cartridge() {
    assert_eq!(
        Header::parse(&rom(0xFC, 0, 0)),
        Err(HeaderError::UnsupportedCartridge(0xFC))
    );
}

#[test]
fn invalid_title_bytes_become_question_marks() {
    let mut r = rom(0x00, 0, 0);
    r[0x134] = 0xFF;
    assert_eq!(Header::parse(&r).unwrap().title, "?ESTE");
}

#[test]
fn wrong_checksum_still_opens() {
    let mut r = rom(0x00, 0, 0);
    r[0x14D] ^= 1;
    assert!(!Header::parse(&r).unwrap().checksum_ok);
}

fn externos() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/externos/game-boy-test-roms")
}

fn real(rel: &str) -> Header {
    let bytes = std::fs::read(externos().join(rel))
        .unwrap_or_else(|_| panic!("Rode: bash baixar-referencias.sh testes"));
    Header::parse(&bytes).unwrap()
}

#[test]
#[ignore]
fn real_roms() {
    use CgbSupport::*;
    // (arquivo, título, cgb, mbc, bancos, ram, bateria, relógio)
    let casos = [
        (
            "dmg-acid2/dmg-acid2.gb",
            "DMG-ACID2",
            None,
            Mbc::None,
            2,
            0,
            false,
            false,
        ),
        (
            "cgb-acid2/cgb-acid2.gbc",
            "CGB-ACID2",
            Only,
            Mbc::None,
            2,
            0,
            false,
            false,
        ),
        (
            "blargg/cpu_instrs/cpu_instrs.gb",
            "CPU_INSTRS",
            Enhanced,
            Mbc::Mbc1,
            4,
            0,
            false,
            false,
        ),
        (
            "mbc3-tester/mbc3-tester.gb",
            "MBC TEST V1.0",
            None,
            Mbc::Mbc3,
            256,
            0,
            false,
            false,
        ),
        (
            "rtc3test/rtc3test.gb",
            "MBC3RTCTESTRTC3",
            Enhanced,
            Mbc::Mbc3,
            2,
            0,
            true,
            true,
        ),
    ];
    for (arq, titulo, cgb, mbc, bancos, ram, bat, rtc) in casos {
        let h = real(arq);
        assert_eq!(
            (
                h.title.as_str(),
                h.cgb,
                h.mbc,
                h.rom_banks,
                h.ram_bytes,
                h.has_battery,
                h.has_rtc
            ),
            (titulo, cgb, mbc, bancos, ram, bat, rtc),
            "{arq}"
        );
    }
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else if let Some(ext) = p.extension().and_then(|e| e.to_str())
            && matches!(ext.to_ascii_lowercase().as_str(), "gb" | "gbc")
        {
            out.push(p);
        }
    }
}

#[test]
#[ignore]
fn all_collection_roms_parse() {
    let dir = externos();
    assert!(dir.is_dir(), "Rode: bash baixar-referencias.sh testes");
    let mut files = Vec::new();
    collect(&dir, &mut files);
    let falhas: Vec<_> = files
        .iter()
        .filter_map(|p| {
            Header::parse(&std::fs::read(p).unwrap())
                .err()
                .map(|e| format!("{}: {e}", p.display()))
        })
        .collect();
    assert!(
        falhas.is_empty(),
        "{} de {} falharam:\n{}",
        falhas.len(),
        files.len(),
        falhas.join("\n")
    );
    assert_eq!(files.len(), 4510);
}
