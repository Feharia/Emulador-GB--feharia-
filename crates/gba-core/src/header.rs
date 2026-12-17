//! Cabeçalho de cartucho GBA.
//! Fonte: GBATEK, seção "GBA Cartridge Header" (0A0h–0BDh).

use std::fmt;

const HEADER_LEN: usize = 0xC0;
const MAX_ROM_LEN: usize = 32 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub title: String,
    pub game_code: String,
    pub maker_code: String,
    pub version: u8,
    pub checksum_ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeaderError {
    TooShort { len: usize },
    TooLarge { len: usize },
    MissingFixedByte(u8),
}

impl fmt::Display for HeaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort { len } => {
                write!(f, "arquivo pequeno demais para ser uma ROM ({len} bytes)")
            }
            Self::TooLarge { len } => write!(
                f,
                "arquivo grande demais para ser uma ROM de GBA ({len} bytes, máximo 32 MiB)"
            ),
            Self::MissingFixedByte(b) => write!(
                f,
                "cabeçalho inválido: o byte fixo 0xB2 deveria ser 0x96, mas é 0x{b:02X}"
            ),
        }
    }
}

impl std::error::Error for HeaderError {}

/// Texto até o primeiro zero; byte fora de `0x20..=0x7E` vira `?`.
fn text(bytes: &[u8]) -> String {
    bytes
        .iter()
        .take_while(|&&b| b != 0)
        .map(|&b| {
            if (0x20..=0x7E).contains(&b) {
                b as char
            } else {
                '?'
            }
        })
        .collect()
}

impl Header {
    pub fn parse(rom: &[u8]) -> Result<Header, HeaderError> {
        if rom.len() < HEADER_LEN {
            return Err(HeaderError::TooShort { len: rom.len() });
        }
        if rom.len() > MAX_ROM_LEN {
            return Err(HeaderError::TooLarge { len: rom.len() });
        }
        // GBATEK, "0B2h - Fixed value": deve ser 0x96.
        if rom[0xB2] != 0x96 {
            return Err(HeaderError::MissingFixedByte(rom[0xB2]));
        }

        // GBATEK, "0BDh - Complement check": chk = -(soma de 0A0h..=0BCh) - 0x19.
        let sum = rom[0xA0..=0xBC]
            .iter()
            .fold(0u8, |x, &b| x.wrapping_sub(b))
            .wrapping_sub(0x19);

        Ok(Header {
            title: text(&rom[0xA0..0xAC]),
            game_code: text(&rom[0xAC..0xB0]),
            maker_code: text(&rom[0xB0..0xB2]),
            version: rom[0xBC],
            checksum_ok: sum == rom[0xBD],
        })
    }
}
