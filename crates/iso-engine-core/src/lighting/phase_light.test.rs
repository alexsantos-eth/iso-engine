use super::*;

#[test]
fn a_weaker_phase_draws_lighter_shadows() {
    let light = PhaseLight {
        shadow: ShadowProjection {
            dir_x: 0.6,
            dir_y: 0.8,
            stretch: 1.0,
            alpha: 0.4,
        },
        shadow_strength: 0.5,
    };
    assert!((light.opacity() - 0.2).abs() < 1e-12);
}
