//! Padrão de teste: barra branca que anda 1 pixel por quadro sobre fundo `#101418`.

pub const WIDTH: usize = 240;
pub const HEIGHT: usize = 160;
const BAR_WIDTH: usize = 8;
const BACKGROUND: [u8; 3] = [0x10, 0x14, 0x18];

/// RGBA de 240x160. Com `pressed`, as cores se invertem.
pub fn render(frame: u64, pressed: bool) -> Vec<u8> {
    let (bg, bar) = if pressed {
        ([!BACKGROUND[0], !BACKGROUND[1], !BACKGROUND[2]], [0, 0, 0])
    } else {
        (BACKGROUND, [0xFF; 3])
    };
    let start = (frame % WIDTH as u64) as usize;
    let mut out = Vec::with_capacity(WIDTH * HEIGHT * 4);
    for _ in 0..HEIGHT {
        for x in 0..WIDTH {
            let in_bar = (x + WIDTH - start) % WIDTH < BAR_WIDTH;
            out.extend_from_slice(if in_bar { &bar } else { &bg });
            out.push(0xFF);
        }
    }
    out
}
