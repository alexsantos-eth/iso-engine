use super::*;

const WIND: WindConfig = WindConfig::DEFAULT;
const SWAY: SwayParams = SwayParams {
    cut: 0.6,
    amplitude: 2.0,
    period: 3000.0,
};

#[test]
fn a_phase_repeats_and_differs_between_neighbours() {
    let phase = sway_phase("tree@4,9");
    assert_eq!(phase, sway_phase("tree@4,9"));
    assert!((0.0..TAU).contains(&phase));
    assert_ne!(phase, sway_phase("tree@4,10"));
    assert_ne!(phase, sway_phase("tree_2@4,9"));
}

#[test]
fn a_sway_never_goes_past_its_amplitude_times_the_strength() {
    for phase in [0.0, 1.3, 2.7, 5.9] {
        for ms in (0..3000).step_by(13) {
            let lean = WIND.sway(&SWAY, phase, f64::from(ms), 2.0);
            assert!(lean.abs() <= 4.0 + 1e-9, "{lean} at {ms} ms");
        }
    }
}

#[test]
fn without_wind_or_amplitude_nothing_leans() {
    assert_eq!(WIND.sway(&SWAY, 0.7, 1234.0, 0.0), 0.0);
    let still = SwayParams {
        amplitude: 0.0,
        ..SWAY
    };
    assert_eq!(WIND.sway(&still, 0.7, 1234.0, WIND.strength), 0.0);
}

#[test]
fn the_second_wave_keeps_it_from_ticking_like_a_metronome() {
    let plain = WindConfig {
        sway_gust: 0.0,
        ..WIND
    };
    let (ms, phase) = (1500.0, 2.0);
    let angle = TAU * ms / SWAY.period + phase;
    let lean = plain.sway(&SWAY, phase, ms, 1.0);
    assert!((lean - 2.0 * angle.sin()).abs() < 1e-12);
    assert!((lean - WIND.sway(&SWAY, phase, ms, 1.0)).abs() > 0.2);
}
