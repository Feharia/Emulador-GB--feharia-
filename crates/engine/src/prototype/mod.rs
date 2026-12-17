//! Protótipo descartável da fase 1: imagem, som e toque. Não vai para a `main`.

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
    pub underruns: AtomicU64,
    pub worst_frame_us: AtomicU64,
    pub queued_samples: AtomicU32,
}

struct Running {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);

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
    let thread = std::thread::spawn(move || {
        let mut deadline = Instant::now();
        let mut frame = 0u64;
        while !s.stop.load(Relaxed) {
            let t0 = Instant::now();
            video.push(pattern::render(frame, s.pressed.load(Relaxed)));
            frame += 1;
            s.frames.store(frame, Relaxed);
            s.worst_frame_us
                .fetch_max(t0.elapsed().as_micros() as u64, Relaxed);
            // Temporizador: o som assumirá o ritmo na tarefa 6.
            deadline += Duration::from_nanos(FRAME_NANOS);
            std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
        }
    });
    *slot = Some(Running {
        shared,
        thread: Some(thread),
    });
    Ok(id)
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
