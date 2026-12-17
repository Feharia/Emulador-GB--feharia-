//! Saída de som com `cpal` e fila `rtrb`. O callback só copia amostras: sem alocar, sem travas.

use super::Shared;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, ErrorKind, SampleFormat, Stream, StreamConfig, SupportedBufferSize};
use rtrb::{Consumer, Producer, RingBuffer};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

const AMPLITUDE: f32 = 0.2;
/// A fila comporta o alvo mais 5 quadros de folga (8 no plano, com alvo 3).
const QUEUE_EXTRA_FRAMES: usize = 5;
/// Tamanho de buffer pedido ao dispositivo: 10 ms a 48 kHz.
const TARGET_BUFFER_FRAMES: u32 = 480;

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
    pub fn open(shared: Arc<Shared>) -> Result<Self, String> {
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
        let base = supported.config();
        let (rate, channels) = (base.sample_rate, base.channels as usize);
        shared.sample_rate.store(rate, Relaxed);
        shared.channels.store(channels as u32, Relaxed);

        let per_frame = (rate as u64 * 280_896 / 16_777_216) as usize + 1;
        let target = super::TARGET_FRAMES.load(Relaxed) as usize;
        let capacity = (target + QUEUE_EXTRA_FRAMES) * per_frame * 2;

        // O buffer padrão do Android chega a ~2000 amostras (~43 ms), quase o tamanho da fila de
        // 3 quadros. Pede-se um menor e, se o dispositivo recusar, volta ao padrão.
        let mut attempts = Vec::new();
        // No Android a faixa é `Unknown`; no Windows, `Range`.
        let wanted = match supported.buffer_size() {
            SupportedBufferSize::Range { min, max } => TARGET_BUFFER_FRAMES.clamp(*min, *max),
            SupportedBufferSize::Unknown => TARGET_BUFFER_FRAMES,
        };
        attempts.push(StreamConfig {
            buffer_size: BufferSize::Fixed(wanted),
            ..base
        });
        attempts.push(base);

        let mut last_err = String::from("nenhuma configuração tentada");
        for config in attempts {
            let (producer, mut consumer): (Producer<f32>, Consumer<f32>) =
                RingBuffer::new(capacity);
            let lost = Arc::new(AtomicBool::new(false));
            let (lost_cb, shared_cb, shared_err) = (lost.clone(), shared.clone(), shared.clone());
            let built = device.build_output_stream(
                config,
                move |data: &mut [f32], _| {
                    let mut short = false;
                    shared_cb
                        .max_callback_frames
                        .fetch_max((data.len() / channels) as u32, Relaxed);
                    shared_cb
                        .min_queue_in_callback
                        .fetch_min((consumer.slots() / 2) as u32, Relaxed);
                    if shared_cb.frames.load(Relaxed) >= 300 {
                        shared_cb
                            .steady_min_queue
                            .fetch_min((consumer.slots() / 2) as u32, Relaxed);
                    }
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
                        shared_cb.underruns.fetch_add(1, Relaxed);
                        if shared_cb.frames.load(Relaxed) >= 300 {
                            shared_cb.steady_underruns.fetch_add(1, Relaxed);
                        }
                    }
                },
                move |e| {
                    match e.kind() {
                        ErrorKind::Xrun => shared_err.xruns.fetch_add(1, Relaxed),
                        _ => shared_err.other_stream_errors.fetch_add(1, Relaxed),
                    };
                    // Troca de rota e falhas leves não pedem uma saída nova.
                    if !matches!(
                        e.kind(),
                        ErrorKind::DeviceChanged | ErrorKind::Xrun | ErrorKind::RealtimeDenied
                    ) {
                        lost_cb.store(true, Relaxed);
                    }
                },
                None,
            );
            match built {
                Ok(stream) => {
                    return Ok(Self {
                        _stream: stream,
                        producer,
                        capacity,
                        lost,
                        playing: false,
                        rate,
                    });
                }
                Err(e) => last_err = e.to_string(),
            }
        }
        Err(last_err)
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
