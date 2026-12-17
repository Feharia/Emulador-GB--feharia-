//! API do protótipo da fase 1 (descartável).

use crate::prototype;
use std::sync::atomic::Ordering::Relaxed;

pub struct PrototypeStats {
    pub frames: u64,
    pub underruns: u64,
    pub worst_frame_us: u64,
    pub queued_samples: u32,
    pub max_callback_frames: u32,
    /// 0 se o callback ainda não rodou.
    pub min_queue_in_callback: u32,
    pub max_producer_gap_us: u64,
    pub gaps_over_20ms: u32,
    pub steady_underruns: u64,
    /// 0 se ainda não houve regime.
    pub steady_min_queue: u32,
    pub max_video_gap_us: u64,
    pub video_gaps_over_25ms: u32,
    pub video_gaps_under_5ms: u32,
    pub xruns: u32,
    pub other_stream_errors: u32,
    pub gaps_over_40ms: u32,
    pub sample_rate: u32,
    pub channels: u32,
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
        max_callback_frames: s.max_callback_frames.load(Relaxed),
        min_queue_in_callback: match s.min_queue_in_callback.load(Relaxed) {
            u32::MAX => 0,
            v => v,
        },
        max_producer_gap_us: s.max_producer_gap_us.load(Relaxed),
        gaps_over_20ms: s.gaps_over_20ms.load(Relaxed),
        steady_underruns: s.steady_underruns.load(Relaxed),
        steady_min_queue: match s.steady_min_queue.load(Relaxed) {
            u32::MAX => 0,
            v => v,
        },
        max_video_gap_us: s.max_video_gap_us.load(Relaxed),
        video_gaps_over_25ms: s.video_gaps_over_25ms.load(Relaxed),
        video_gaps_under_5ms: s.video_gaps_under_5ms.load(Relaxed),
        xruns: s.xruns.load(Relaxed),
        other_stream_errors: s.other_stream_errors.load(Relaxed),
        gaps_over_40ms: s.gaps_over_40ms.load(Relaxed),
        sample_rate: s.sample_rate.load(Relaxed),
        channels: s.channels.load(Relaxed),
    })
    .unwrap_or(PrototypeStats {
        frames: 0,
        underruns: 0,
        worst_frame_us: 0,
        queued_samples: 0,
        max_callback_frames: 0,
        min_queue_in_callback: 0,
        max_producer_gap_us: 0,
        gaps_over_20ms: 0,
        steady_underruns: 0,
        steady_min_queue: 0,
        max_video_gap_us: 0,
        video_gaps_over_25ms: 0,
        video_gaps_under_5ms: 0,
        xruns: 0,
        other_stream_errors: 0,
        gaps_over_40ms: 0,
        sample_rate: 0,
        channels: 0,
    })
}

/// Só vale para a próxima partida. O plano usa 3.
#[flutter_rust_bridge::frb(sync)]
pub fn prototype_set_target_frames(frames: u32) {
    prototype::TARGET_FRAMES.store(frames.clamp(1, 32), Relaxed);
}

pub fn prototype_stop() {
    prototype::stop();
}
