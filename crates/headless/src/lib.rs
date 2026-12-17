//! Ferramenta de linha de comando para inspecionar ROMs.

use gb_core::header::{CgbSupport, Mbc};
use gba_core::save::SaveKind;
use std::{fmt, fmt::Write as _, path::Path};

#[derive(Debug)]
pub enum InfoError {
    Io(std::io::Error),
    UnknownExtension(String),
    Gb(gb_core::header::HeaderError),
    Gba(gba_core::header::HeaderError),
}

impl fmt::Display for InfoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "não foi possível ler o arquivo: {e}"),
            Self::UnknownExtension(e) => {
                write!(f, "extensão desconhecida: \"{e}\" (use .gb, .gbc ou .gba)")
            }
            Self::Gb(e) => write!(f, "ROM de Game Boy inválida: {e}"),
            Self::Gba(e) => write!(f, "ROM de Game Boy Advance inválida: {e}"),
        }
    }
}

impl std::error::Error for InfoError {}

fn or_untitled(title: &str) -> &str {
    if title.is_empty() {
        "(sem título)"
    } else {
        title
    }
}

fn yes_no(v: bool) -> &'static str {
    if v { "sim" } else { "não" }
}

fn checksum(ok: bool) -> &'static str {
    if ok { "ok" } else { "incorreto" }
}

/// Descrição do cabeçalho da ROM, uma informação por linha.
pub fn info(path: &Path) -> Result<String, InfoError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if !matches!(ext.as_str(), "gb" | "gbc" | "gba") {
        return Err(InfoError::UnknownExtension(ext));
    }
    let rom = std::fs::read(path).map_err(InfoError::Io)?;
    let mut out = String::new();

    // `write!` em `String` não falha.
    if ext == "gba" {
        let h = gba_core::header::Header::parse(&rom).map_err(InfoError::Gba)?;
        let save = match gba_core::save::detect_save(&rom) {
            SaveKind::None => "nenhum",
            SaveKind::Sram32K => "SRAM 32 KiB",
            SaveKind::Flash64K => "Flash 64 KiB",
            SaveKind::Flash128K => "Flash 128 KiB",
            SaveKind::Eeprom => "EEPROM",
        };
        let _ = write!(
            out,
            "console: GBA\ntítulo: {}\ncódigo: {}\nfabricante: {}\nsave: {save}\nchecksum: {}\n",
            or_untitled(&h.title),
            h.game_code,
            h.maker_code,
            checksum(h.checksum_ok)
        );
    } else {
        let h = gb_core::header::Header::parse(&rom).map_err(InfoError::Gb)?;
        let console = match h.cgb {
            CgbSupport::None => "GB",
            CgbSupport::Enhanced => "GB/GBC",
            CgbSupport::Only => "GBC",
        };
        let mbc = match h.mbc {
            Mbc::None => "sem MBC",
            Mbc::Mbc1 => "MBC1",
            Mbc::Mbc2 => "MBC2",
            Mbc::Mbc3 => "MBC3",
            Mbc::Mbc5 => "MBC5",
        };
        let ram = if h.mbc == Mbc::Mbc2 {
            format!("{} bytes", h.ram_bytes)
        } else {
            format!("{} KiB", h.ram_bytes / 1024)
        };
        let _ = write!(
            out,
            "console: {console}\ntítulo: {}\ncartucho: {mbc}\nrom: {} KiB\nram: {ram}\nbateria: {}\nrelógio: {}\nchecksum: {}\n",
            or_untitled(&h.title),
            h.rom_banks * 16,
            yes_no(h.has_battery),
            yes_no(h.has_rtc),
            checksum(h.checksum_ok)
        );
    }
    Ok(out)
}
