use engine::prototype::clock::SampleClock;
use engine::prototype::pattern::render;

#[test]
fn clock_spreads_samples_without_drift() {
    let mut c = SampleClock::new(48_000);
    assert_eq!(
        [
            c.next_frame_samples(),
            c.next_frame_samples(),
            c.next_frame_samples()
        ],
        [803, 804, 803]
    );
    let mut c = SampleClock::new(48_000);
    assert_eq!(
        (0..3600).map(|_| c.next_frame_samples()).sum::<usize>(),
        2_893_139
    );
}

#[test]
fn pattern_has_right_size_and_wraps() {
    assert_eq!(render(0, false).len(), 240 * 160 * 4);
    assert_eq!(render(240, false), render(0, false));
}

#[test]
fn pressed_inverts_colors() {
    assert_ne!(render(0, true), render(0, false));
}

use engine::prototype::audio::tone;

#[test]
fn tone_has_equal_channels() {
    let (mut phase, mut out) = (0.0, vec![0.0; 800]);
    tone(&mut phase, 48_000, 440.0, &mut out);
    assert!(out.chunks(2).all(|c| c[0] == c[1]));
}

#[test]
fn tone_never_exceeds_amplitude() {
    let (mut phase, mut out) = (0.0, vec![0.0; 96_000]);
    tone(&mut phase, 48_000, 440.0, &mut out);
    assert!(out.iter().all(|s| s.abs() <= 0.2 + 1e-6));
    assert!(
        out.iter().any(|s| s.abs() > 0.19),
        "o tom deve chegar perto da amplitude"
    );
}

#[test]
fn tone_is_continuous_across_calls() {
    let mut phase = 0.0;
    let (mut a, mut b) = (vec![0.0; 800], vec![0.0; 800]);
    tone(&mut phase, 48_000, 440.0, &mut a);
    tone(&mut phase, 48_000, 440.0, &mut b);
    let mut whole_phase = 0.0;
    let mut whole = vec![0.0; 1600];
    tone(&mut whole_phase, 48_000, 440.0, &mut whole);
    assert!(
        a.iter()
            .chain(&b)
            .zip(&whole)
            .all(|(x, y)| (x - y).abs() < 1e-3)
    );
}
