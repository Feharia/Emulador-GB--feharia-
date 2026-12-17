use headless::{InfoError, info};
use std::path::{Path, PathBuf};

fn gb_rom(tipo: u8, cod_rom: u8, cod_ram: u8, titulo: &[u8]) -> Vec<u8> {
    let mut r = vec![0; (2usize << cod_rom) * 16384];
    r[0x134..0x134 + titulo.len()].copy_from_slice(titulo);
    r[0x147] = tipo;
    r[0x148] = cod_rom;
    r[0x149] = cod_ram;
    r[0x14D] = r[0x134..=0x14C]
        .iter()
        .fold(0u8, |x, &b| x.wrapping_sub(b).wrapping_sub(1));
    r
}

/// Grava em uma pasta temporária própria de cada teste.
fn write(test: &str, name: &str, bytes: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("headless-test-{test}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn gb_info_with_accents_spaces_and_upper_extension() {
    let path = write("gb", "Pokémon cópia 1.GB", &gb_rom(0x01, 1, 0, b"TESTE"));
    assert_eq!(
        info(&path).unwrap(),
        "\
console: GB
título: TESTE
cartucho: MBC1
rom: 64 KiB
ram: 0 KiB
bateria: não
relógio: não
checksum: ok
"
    );
}

#[test]
fn empty_title_wrong_checksum_and_mbc2() {
    let mut rom = gb_rom(0x06, 0, 0, b"");
    rom[0x14D] ^= 1;
    let out = info(&write("mbc2", "a.gb", &rom)).unwrap();
    assert!(out.contains("título: (sem título)\n"), "{out}");
    assert!(out.contains("ram: 512 bytes\n"), "{out}");
    assert!(out.contains("bateria: sim\n"), "{out}");
    assert!(out.ends_with("checksum: incorreto\n"), "{out}");
}

#[test]
fn console_names() {
    let mut rom = gb_rom(0x00, 0, 0, b"X");
    rom[0x143] = 0x80;
    rom[0x14D] = 0;
    assert!(
        info(&write("cgb1", "a.gbc", &rom))
            .unwrap()
            .starts_with("console: GB/GBC\n")
    );
    rom[0x143] = 0xC0;
    assert!(
        info(&write("cgb2", "a.gbc", &rom))
            .unwrap()
            .starts_with("console: GBC\n")
    );
}

#[test]
fn gba_info() {
    let mut rom = vec![0; 0xC0];
    rom[0xA0..0xA3].copy_from_slice(b"ABC");
    rom[0xAC..0xB0].copy_from_slice(b"XYZ1");
    rom[0xB0..0xB2].copy_from_slice(b"01");
    rom[0xB2] = 0x96;
    rom[0xBD] = rom[0xA0..=0xBC]
        .iter()
        .fold(0u8, |x, &b| x.wrapping_sub(b))
        .wrapping_sub(0x19);
    rom.extend_from_slice(b"EEPROM_V124");
    assert_eq!(
        info(&write("gba", "a.gba", &rom)).unwrap(),
        "\
console: GBA
título: ABC
código: XYZ1
fabricante: 01
save: EEPROM
checksum: ok
"
    );
}

#[test]
fn unknown_extension() {
    let path = write("txt", "a.txt", b"x");
    assert!(matches!(info(&path), Err(InfoError::UnknownExtension(e)) if e == "txt"));
}

#[test]
fn missing_file_is_io_error() {
    assert!(matches!(
        info(Path::new("nao-existe.gb")),
        Err(InfoError::Io(_))
    ));
}

#[test]
fn bad_rom_is_header_error() {
    assert!(matches!(
        info(&write("short", "a.gb", &[0; 10])),
        Err(InfoError::Gb(_))
    ));
    assert!(matches!(
        info(&write("short2", "a.gba", &[0; 10])),
        Err(InfoError::Gba(_))
    ));
}

#[test]
#[ignore]
fn arm_gba() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/externos/gba-tests/arm/arm.gba");
    assert_eq!(
        info(&path).unwrap(),
        "\
console: GBA
título: GBA Tests
código: 1337
fabricante: JS
save: nenhum
checksum: ok
"
    );
}
