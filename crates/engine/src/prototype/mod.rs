//! Protótipo descartável da fase 1: imagem, som e toque. Não vai para a `main`.

pub mod audio;
pub mod clock;
pub mod pattern;
pub mod video;

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Estado compartilhado entre a interface e a thread de emulação.
#[derive(Default)]
pub struct Shared {
    pub pressed: AtomicBool,
    pub stop: AtomicBool,
    pub frames: AtomicU64,
    pub underruns: Arc<AtomicU64>,
    pub worst_frame_us: AtomicU64,
    pub queued_samples: AtomicU32,
    /// Medidas do lado do callback de áudio e do produtor, para achar a causa dos estalos.
    pub max_callback_frames: AtomicU32,
    pub min_queue_in_callback: AtomicU32,
    pub max_producer_gap_us: AtomicU64,
    pub gaps_over_20ms: AtomicU32,
    /// Depois de ~5 s de execução: separa a partida do regime.
    pub steady_underruns: AtomicU64,
    pub steady_min_queue: AtomicU32,
    /// Intervalo entre quadros de vídeo entregues (depois de ~5 s): é o que o olho vê como trava.
    pub max_video_gap_us: AtomicU64,
    pub video_gaps_over_25ms: AtomicU32,
    pub video_gaps_under_5ms: AtomicU32,
    pub xruns: AtomicU32,
    pub other_stream_errors: AtomicU32,
    pub gaps_over_40ms: AtomicU32,
    pub sample_rate: AtomicU32,
    pub channels: AtomicU32,
}

struct Running {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);

/// Quadros de áudio na fila que disparam a geração de mais um (~16,7 ms cada).
/// O plano manda 3, mas no POCO X7 Pro isso dá estalos: o Android drena até ~2.300 amostras
/// de uma vez. Com 6 não houve underruns (docs/decisoes.md, item P1).
pub static TARGET_FRAMES: AtomicU32 = AtomicU32::new(6);

/// Duração de um quadro do GBA: 280_896 ciclos a 16_777_216 Hz.
const FRAME_NANOS: u64 = 280_896 * 1_000_000_000 / 16_777_216;

pub fn start(engine_handle: i64) -> Result<i64, String> {
    let mut slot = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    if slot.is_some() {
        return Err("o protótipo já está rodando".into());
    }
    let video = video::VideoOutput::create(engine_handle)?;
    let id = video.texture_id;
    let shared = Arc::new(Shared::default());
    let s = shared.clone();
    let thread = std::thread::spawn(move || run(video, s));
    *slot = Some(Running {
        shared,
        thread: Some(thread),
    });
    Ok(id)
}

/// Um quadro: imagem e, se houver som aberto, as amostras dele.
fn emit(video: &video::VideoOutput, s: &Shared, frame: &mut u64, last_emit: &mut Instant) {
    let t0 = Instant::now();
    if *frame >= 300 {
        let gap = t0.duration_since(*last_emit).as_micros() as u64;
        s.max_video_gap_us.fetch_max(gap, Relaxed);
        if gap > 25_000 {
            s.video_gaps_over_25ms.fetch_add(1, Relaxed);
        }
        // Dois quadros quase juntos: o Flutter só exibe o último.
        if gap < 5_000 {
            s.video_gaps_under_5ms.fetch_add(1, Relaxed);
        }
    }
    *last_emit = t0;
    video.push(pattern::render(*frame, s.pressed.load(Relaxed)));
    *frame += 1;
    s.frames.store(*frame, Relaxed);
    s.worst_frame_us
        .fetch_max(t0.elapsed().as_micros() as u64, Relaxed);
}

/// O som dita o ritmo. Sem saída de som, o temporizador mantém a imagem e tenta reabrir a cada segundo.
fn run(video: video::VideoOutput, s: Arc<Shared>) {
    #[cfg(target_os = "android")]
    // SAFETY: `setpriority` só muda a prioridade da thread que chama; falhar é inofensivo.
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS as _, 0, -16);
    }
    let retry = Duration::from_secs(1);
    let mut audio: Option<audio::AudioOutput> = None;
    let mut next_retry = Instant::now();
    let mut clock = clock::SampleClock::new(48_000);
    let (mut phase, mut frame) = (0.0f32, 0u64);
    let mut buf: Vec<f32> = Vec::new();
    let mut deadline = Instant::now();
    let mut last_pass = Instant::now();
    let mut last_emit = Instant::now();
    s.min_queue_in_callback.store(u32::MAX, Relaxed);
    s.steady_min_queue.store(u32::MAX, Relaxed);

    let target_frames = TARGET_FRAMES.load(Relaxed) as usize;

    while !s.stop.load(Relaxed) {
        let gap = last_pass.elapsed().as_micros() as u64;
        last_pass = Instant::now();
        // Só depois de ~5 s: a partida (abrir e iniciar o som) bloqueia por centenas de ms.
        if frame >= 300 {
            s.max_producer_gap_us.fetch_max(gap, Relaxed);
            if gap > 20_000 {
                s.gaps_over_20ms.fetch_add(1, Relaxed);
            }
            if gap > 40_000 {
                s.gaps_over_40ms.fetch_add(1, Relaxed);
            }
        }
        if audio.as_ref().is_some_and(|a| a.lost()) {
            audio = None;
            next_retry = Instant::now() + retry;
            s.queued_samples.store(0, Relaxed);
        }
        if audio.is_none() && Instant::now() >= next_retry {
            match audio::AudioOutput::open(s.clone()) {
                Ok(a) => {
                    // A abertura do dispositivo demora e não conta como atraso do produtor.
                    last_pass = Instant::now();
                    clock = clock::SampleClock::new(a.rate);
                    audio = Some(a);
                }
                Err(_) => next_retry = Instant::now() + retry,
            }
        }

        if let Some(a) = audio.as_mut() {
            let target = target_frames * a.frame_len();
            if a.is_playing() {
                // Temporizador no ritmo do GBA. O nível da fila só ajusta o período em até 0,5%
                // (design, seção 5: "a taxa varia de leve"), em vez de disparar quadros em rajadas.
                let now = Instant::now();
                if deadline > now {
                    std::thread::sleep(deadline - now);
                } else if now - deadline > Duration::from_millis(100) {
                    deadline = now;
                }
                let error = (a.queued() as f64 - target as f64) / target as f64;
                let factor = 1.0 + 0.005 * error.clamp(-1.0, 1.0);
                deadline += Duration::from_nanos((FRAME_NANOS as f64 * factor) as u64);
            }
            let queued = a.queued();
            s.queued_samples.store(queued as u32, Relaxed);
            buf.resize(clock.next_frame_samples() * 2, 0.0);
            let hz = if s.pressed.load(Relaxed) {
                880.0
            } else {
                440.0
            };
            audio::tone(&mut phase, a.rate, hz, &mut buf);
            a.push(&buf);
            emit(&video, &s, &mut frame, &mut last_emit);
            // Antes de tocar, enche a fila até o alvo sem esperar.
            if !a.is_playing() && a.queued() >= target {
                a.play();
                deadline = Instant::now();
            }
        } else {
            let now = Instant::now();
            if deadline > now {
                std::thread::sleep(deadline - now);
            } else if now - deadline > Duration::from_millis(100) {
                deadline = now;
            }
            deadline += Duration::from_nanos(FRAME_NANOS);
            emit(&video, &s, &mut frame, &mut last_emit);
        }
    }
}

pub fn with_shared<T>(f: impl FnOnce(&Shared) -> T) -> Option<T> {
    let slot = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    slot.as_ref().map(|r| f(&r.shared))
}

pub fn stop() {
    let running = RUNNING.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(mut r) = running {
        r.shared.stop.store(true, Relaxed);
        if let Some(t) = r.thread.take() {
            let _ = t.join();
        }
    }
}
