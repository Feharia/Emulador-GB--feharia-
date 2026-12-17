use gba_core::header::{Header, HeaderError};
use std::path::{Path, PathBuf};

fn externos() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/externos")
}

fn real(rel: &str) -> Vec<u8> {
    std::fs::read(externos().join(rel))
        .unwrap_or_else(|_| panic!("Rode: bash baixar-referencias.sh testes"))
}

#[test]
fn missing_fixed_byte() {
    assert_eq!(
        Header::parse(&[0; 0xC0]),
        Err(HeaderError::MissingFixedByte(0))
    );
}

#[test]
fn short_rom_is_safe() {
    for len in 0..0xC0 {
        assert_eq!(
            Header::parse(&vec![0; len]),
            Err(HeaderError::TooShort { len })
        );
    }
}

#[test]
fn rejects_over_32_mib() {
    let n = 32 * 1024 * 1024 + 1;
    assert_eq!(
        Header::parse(&vec![0; n]),
        Err(HeaderError::TooLarge { len: n })
    );
}

#[test]
fn invalid_text_bytes_become_question_marks() {
    let mut r = vec![0; 0xC0];
    r[0xB2] = 0x96;
    r[0xA0..0xA3].copy_from_slice(&[b'A', 0xFF, b'B']);
    assert_eq!(Header::parse(&r).unwrap().title, "A?B");
}

#[test]
#[ignore]
fn arm_gba() {
    let h = Header::parse(&real("gba-tests/arm/arm.gba")).unwrap();
    assert_eq!(
        (
            h.title.as_str(),
            h.game_code.as_str(),
            h.maker_code.as_str(),
            h.checksum_ok
        ),
        ("GBA Tests", "1337", "JS", true)
    );
}

#[test]
#[ignore]
fn haltcnt_gba() {
    let h = Header::parse(&real("nba-hw-test/haltcnt/haltcnt.gba")).unwrap();
    assert_eq!(
        (h.title.as_str(), h.maker_code.as_str(), h.checksum_ok),
        ("", "01", true)
    );
}
