//! Saída de som com `cpal` e fila `rtrb`. O callback só copia amostras: sem alocar, sem travas.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, SampleFormat, Stream};
use rtrb::{Consumer, Producer, RingBuffer};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

const AMPLITUDE: f32 = 0.2;
/// A fila comporta 8 quadros de áudio.
const QUEUE_FRAMES: usize = 8;

/// Seno estéreo intercalado (L, R, L, R...), com amplitude 0,2. `phase` vai de 0 a 1 e continua entre chamadas.
pub fn tone(phase: &mut f32, rate: u32, hz: f32, out: &mut [f32]) {
    let step = hz / rate as f32;
    for frame in out.chunks_exact_mut(2) {
        let s = (*phase * std::f32::consts::TAU).sin() * AMPLITUDE;
        frame[0] = s;
        frame[1] = s;
        *phase = (*phase + step).fract();
    }
}

pub struct AudioOutput {
    _stream: Stream,
    producer: Producer<f32>,
    capacity: usize,
    lost: Arc<AtomicBool>,
    playing: bool,
    pub rate: u32,
}

impl AudioOutput {
    /// Abre o dispositivo padrão, com a taxa padrão dele. O som só começa em `play`.
    pub fn open(underruns: Arc<AtomicU64>) -> Result<Self, String> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("nenhum dispositivo de som")?;
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        if supported.sample_format() != SampleFormat::F32 {
            return Err(format!(
                "formato de amostra {:?} ainda não suportado",
                supported.sample_format()
            ));
        }
        let config = supported.config();
        let (rate, channels) = (config.sample_rate, config.channels as usize);

        let per_frame = (rate as u64 * 280_896 / 16_777_216) as usize + 1;
        let capacity = QUEUE_FRAMES * per_frame * 2;
        let (producer, mut consumer): (Producer<f32>, Consumer<f32>) = RingBuffer::new(capacity);

        let lost = Arc::new(AtomicBool::new(false));
        let lost_cb = lost.clone();
        let stream = device
            .build_output_stream(
                config,
                move |data: &mut [f32], _| {
                    let mut short = false;
                    for out in data.chunks_mut(channels) {
                        let (l, r) = if consumer.slots() >= 2 {
                            (consumer.pop().unwrap_or(0.0), consumer.pop().unwrap_or(0.0))
                        } else {
                            short = true;
                            (0.0, 0.0)
                        };
                        match out {
                            [m] => *m = (l + r) / 2.0,
                            [a, b, rest @ ..] => {
                                (*a, *b) = (l, r);
                                rest.fill(0.0);
                            }
                            [] => {}
                        }
                    }
                    if short {
                        underruns.fetch_add(1, Relaxed);
                    }
                },
                move |e| {
                    // Troca de rota e falhas leves não pedem uma saída nova.
                    if !matches!(
                        e.kind(),
                        ErrorKind::DeviceChanged | ErrorKind::Xrun | ErrorKind::RealtimeDenied
                    ) {
                        lost_cb.store(true, Relaxed);
                    }
                },
                None,
            )
            .map_err(|e| e.to_string())?;

        Ok(Self {
            _stream: stream,
            producer,
            capacity,
            lost,
            playing: false,
            rate,
        })
    }

    /// Amostras estéreo que cabem em um quadro.
    pub fn frame_len(&self) -> usize {
        (self.rate as u64 * 280_896 / 16_777_216) as usize + 1
    }

    pub fn lost(&self) -> bool {
        self.lost.load(Relaxed)
    }

    /// Quadros estéreo esperando na fila.
    pub fn queued(&self) -> usize {
        (self.capacity - self.producer.slots()) / 2
    }

    pub fn push(&mut self, samples: &[f32]) {
        for &s in samples {
            if self.producer.push(s).is_err() {
                break;
            }
        }
    }

    pub fn play(&mut self) {
        if !self.playing && self._stream.play().is_ok() {
            self.playing = true;
        }
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }
}
