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
