//! Leitura de ROMs para a interface.

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    flutter_rust_bridge::setup_default_user_utils();
}

/// Título da ROM. `extension` vale `gb`, `gbc` ou `gba`, com ou sem ponto e em qualquer caixa.
pub fn rom_title(bytes: Vec<u8>, extension: String) -> Result<String, String> {
    let ext = extension.trim_start_matches('.').to_lowercase();
    match ext.as_str() {
        "gb" | "gbc" => gb_core::header::Header::parse(&bytes)
            .map(|h| h.title)
            .map_err(|e| e.to_string()),
        "gba" => gba_core::header::Header::parse(&bytes)
            .map(|h| h.title)
            .map_err(|e| e.to_string()),
        _ => Err(format!(
            "extensão desconhecida: \"{ext}\" (use .gb, .gbc ou .gba)"
        )),
    }
}
