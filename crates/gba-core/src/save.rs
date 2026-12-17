//! Detecção do tipo de save pelas strings de ID na ROM.
//! Fonte: GBATEK, seção "GBA Cart Backup IDs".

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveKind {
    None,
    Sram32K,
    Flash64K,
    Flash128K,
    Eeprom,
}

/// A ordem importa: `flash64.gba` contém dois identificadores.
const IDS: [(&[u8], SaveKind); 5] = [
    (b"FLASH1M_V", SaveKind::Flash128K),
    (b"FLASH512_V", SaveKind::Flash64K),
    (b"FLASH_V", SaveKind::Flash64K),
    (b"EEPROM_V", SaveKind::Eeprom),
    (b"SRAM_V", SaveKind::Sram32K),
];

pub fn detect_save(rom: &[u8]) -> SaveKind {
    for (id, kind) in IDS {
        // A string fica em endereço múltiplo de 4.
        if rom
            .chunks(4)
            .enumerate()
            .any(|(i, _)| rom[i * 4..].starts_with(id))
        {
            return kind;
        }
    }
    SaveKind::None
}
