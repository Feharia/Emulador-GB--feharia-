//! API do protótipo da fase 1 (descartável).

use crate::prototype;
use std::sync::atomic::Ordering::Relaxed;

pub struct PrototypeStats {
    pub frames: u64,
    pub underruns: u64,
    pub worst_frame_us: u64,
    pub queued_samples: u32,
}

/// Devolve o id da textura.
pub fn prototype_start(engine_handle: i64) -> Result<i64, String> {
    prototype::start(engine_handle)
}

#[flutter_rust_bridge::frb(sync)]
pub fn prototype_set_pressed(pressed: bool) {
    prototype::with_shared(|s| s.pressed.store(pressed, Relaxed));
}

#[flutter_rust_bridge::frb(sync)]
pub fn prototype_stats() -> PrototypeStats {
    prototype::with_shared(|s| PrototypeStats {
        frames: s.frames.load(Relaxed),
        underruns: s.underruns.load(Relaxed),
        worst_frame_us: s.worst_frame_us.load(Relaxed),
        queued_samples: s.queued_samples.load(Relaxed),
    })
    .unwrap_or(PrototypeStats {
        frames: 0,
        underruns: 0,
        worst_frame_us: 0,
        queued_samples: 0,
    })
}

pub fn prototype_stop() {
    prototype::stop();
}
