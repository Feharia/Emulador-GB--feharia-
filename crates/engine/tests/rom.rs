use engine::api::rom::rom_title;

fn gb_rom() -> Vec<u8> {
    let mut r = vec![0; 32768];
    r[0x134..0x139].copy_from_slice(b"TESTE");
    r[0x14D] = r[0x134..=0x14C]
        .iter()
        .fold(0u8, |x, &b| x.wrapping_sub(b).wrapping_sub(1));
    r
}

#[test]
fn gb_rom_returns_title() {
    assert_eq!(rom_title(gb_rom(), "gb".into()), Ok("TESTE".to_string()));
    assert_eq!(rom_title(gb_rom(), "GBC".into()), Ok("TESTE".to_string()));
}

#[test]
fn unknown_extension_is_an_error() {
    assert!(rom_title(gb_rom(), "txt".into()).is_err());
}

#[test]
fn empty_list_is_an_error() {
    assert!(rom_title(vec![], "gb".into()).is_err());
}
