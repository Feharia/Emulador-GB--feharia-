//! Relógio de amostras: quantas amostras de áudio cabem em cada quadro.

/// Um quadro do GBA tem 280_896 ciclos a 16_777_216 Hz (~59,7275 quadros por segundo).
/// GBATEK, "LCD Dimensions and Timings": 1232 ciclos por linha, 228 linhas.
const CYCLES_PER_FRAME: u64 = 280_896;
const CPU_HZ: u64 = 16_777_216;

pub struct SampleClock {
    rate: u64,
    frame: u64,
}

impl SampleClock {
    pub fn new(rate: u32) -> Self {
        Self {
            rate: rate as u64,
            frame: 0,
        }
    }

    fn total(&self, frames: u64) -> u64 {
        frames * self.rate * CYCLES_PER_FRAME / CPU_HZ
    }

    /// Diferença entre os totais acumulados, para não somar erro de arredondamento.
    pub fn next_frame_samples(&mut self) -> usize {
        let before = self.total(self.frame);
        self.frame += 1;
        (self.total(self.frame) - before) as usize
    }
}
