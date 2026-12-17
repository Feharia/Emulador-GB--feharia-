use gba_core::save::{SaveKind, detect_save};
use std::path::Path;

#[test]
fn unaligned_id_is_ignored() {
    let mut r = vec![0; 64];
    r[2..8].copy_from_slice(b"SRAM_V");
    assert_eq!(detect_save(&r), SaveKind::None);
}

#[test]
fn id_at_end_of_file() {
    let mut r = vec![0; 14];
    r[8..14].copy_from_slice(b"SRAM_V");
    assert_eq!(detect_save(&r), SaveKind::Sram32K);
}

#[test]
fn empty_rom_has_no_save() {
    assert_eq!(detect_save(&[]), SaveKind::None);
}

#[test]
fn flash1m_wins_over_flash512() {
    let mut r = vec![0; 32];
    r[0..10].copy_from_slice(b"FLASH512_V");
    r[16..25].copy_from_slice(b"FLASH1M_V");
    assert_eq!(detect_save(&r), SaveKind::Flash128K);
}

#[test]
fn each_id_maps_to_its_kind() {
    for (id, kind) in [
        (&b"FLASH_V"[..], SaveKind::Flash64K),
        (b"FLASH512_V", SaveKind::Flash64K),
        (b"EEPROM_V", SaveKind::Eeprom),
    ] {
        let mut r = vec![0; 16];
        r[4..4 + id.len()].copy_from_slice(id);
        assert_eq!(detect_save(&r), kind);
    }
}

#[test]
#[ignore]
fn real_save_roms() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/externos/gba-tests/save");
    for (nome, kind) in [
        ("none", SaveKind::None),
        ("sram", SaveKind::Sram32K),
        ("flash64", SaveKind::Flash64K),
        ("flash128", SaveKind::Flash128K),
    ] {
        let rom = std::fs::read(dir.join(format!("{nome}.gba")))
            .unwrap_or_else(|_| panic!("Rode: bash baixar-referencias.sh testes"));
        assert_eq!(detect_save(&rom), kind, "{nome}");
    }
}
