//! Cabeçalho de cartucho GB/GBC.
//! Fonte: Pan Docs, `The_Cartridge_Header.md` (0134–014D).

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CgbSupport {
    None,
    Enhanced,
    Only,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mbc {
    None,
    Mbc1,
    Mbc2,
    Mbc3,
    Mbc5,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub title: String,
    pub cgb: CgbSupport,
    pub mbc: Mbc,
    pub has_battery: bool,
    pub has_rtc: bool,
    pub rom_banks: usize,
    pub ram_bytes: usize,
    pub checksum_ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeaderError {
    TooShort { len: usize },
    Truncated { expected: usize, actual: usize },
    UnsupportedCartridge(u8),
    InvalidRomSize(u8),
    InvalidRamSize(u8),
}

impl fmt::Display for HeaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort { len } => {
                write!(f, "arquivo pequeno demais para ser uma ROM ({len} bytes)")
            }
            Self::Truncated { expected, actual } => write!(
                f,
                "ROM incompleta: o cabeçalho indica {expected} bytes, mas o arquivo tem {actual}. O download pode ter sido interrompido"
            ),
            Self::UnsupportedCartridge(c) => {
                write!(f, "tipo de cartucho não suportado (0x{c:02X})")
            }
            Self::InvalidRomSize(c) => {
                write!(f, "tamanho de ROM inválido no cabeçalho (0x{c:02X})")
            }
            Self::InvalidRamSize(c) => {
                write!(f, "tamanho de RAM inválido no cabeçalho (0x{c:02X})")
            }
        }
    }
}

impl std::error::Error for HeaderError {}

impl Header {
    pub fn parse(rom: &[u8]) -> Result<Header, HeaderError> {
        if rom.len() < 0x150 {
            return Err(HeaderError::TooShort { len: rom.len() });
        }

        // Pan Docs, "0143 — CGB flag": bit 7 ligado indica suporte a CGB; 0xC0 é só CGB.
        let cgb = match rom[0x143] {
            0xC0 => CgbSupport::Only,
            b if b & 0x80 != 0 => CgbSupport::Enhanced,
            _ => CgbSupport::None,
        };

        // Pan Docs, "0134-0143 — Title": com flag CGB o título vai até 0x142.
        // Divergência registrada em docs/decisoes.md (item 3).
        let title_end = if cgb == CgbSupport::None {
            0x144
        } else {
            0x143
        };
        let title = rom[0x134..title_end]
            .iter()
            .take_while(|&&b| b != 0)
            .map(|&b| {
                if (0x20..=0x7E).contains(&b) {
                    b as char
                } else {
                    '?'
                }
            })
            .collect();

        // Pan Docs, "0147 — Cartridge type". Os não suportados estão em docs/decisoes.md (itens 4 e 5).
        let kind = rom[0x147];
        let mbc = match kind {
            0x00 | 0x08 | 0x09 => Mbc::None,
            0x01..=0x03 => Mbc::Mbc1,
            0x05 | 0x06 => Mbc::Mbc2,
            0x0F..=0x13 => Mbc::Mbc3,
            0x19..=0x1E => Mbc::Mbc5,
            _ => return Err(HeaderError::UnsupportedCartridge(kind)),
        };
        let has_battery = matches!(kind, 0x03 | 0x06 | 0x09 | 0x0F | 0x10 | 0x13 | 0x1B | 0x1E);
        let has_rtc = matches!(kind, 0x0F | 0x10);

        // Pan Docs, "0148 — ROM size": 32 KiB × (1 << código), ou seja, 2 << código bancos de 16 KiB.
        let rom_code = rom[0x148];
        if rom_code > 8 {
            return Err(HeaderError::InvalidRomSize(rom_code));
        }
        let rom_banks = 2usize << rom_code;

        // Pan Docs, "0149 — RAM size". O código 0x01 está em docs/decisoes.md (item 2).
        let ram_code = rom[0x149];
        let ram_bytes = match ram_code {
            0 => 0,
            1 => 2048,
            2 => 8192,
            3 => 32768,
            4 => 131072,
            5 => 65536,
            _ => return Err(HeaderError::InvalidRamSize(ram_code)),
        };
        // Pan Docs, "0149 — RAM size": a RAM do MBC2 fica dentro do próprio chip, 512 x 4 bits.
        let ram_bytes = if mbc == Mbc::Mbc2 { 512 } else { ram_bytes };

        let expected = rom_banks * 16384;
        if rom.len() < expected {
            return Err(HeaderError::Truncated {
                expected,
                actual: rom.len(),
            });
        }

        // Pan Docs, "014D — Header checksum". Checksum errado não impede abrir (docs/decisoes.md, item 1).
        let sum = rom[0x134..=0x14C]
            .iter()
            .fold(0u8, |x, &b| x.wrapping_sub(b).wrapping_sub(1));

        Ok(Header {
            title,
            cgb,
            mbc,
            has_battery,
            has_rtc,
            rom_banks,
            ram_bytes,
            checksum_ok: sum == rom[0x14D],
        })
    }
}
