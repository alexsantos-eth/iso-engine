use super::*;

#[test]
fn the_defaults_are_the_ones_of_the_engine() {
    assert_eq!(BakedShadowConfig::default(), BakedShadowConfig::DEFAULT);
    assert_eq!(BakeSteps::default(), BakeSteps::DEFAULT);
    assert_eq!(CastFireConfig::default(), CastFireConfig::DEFAULT);
}

/// A piece of work that reads rows or columns in tiles must not leave any out.
#[test]
fn the_margin_is_as_wide_as_the_blur() {
    let config = BakedShadowConfig::DEFAULT;
    assert!(config.margin as u32 * config.pixels_per_tile >= config.ground.blur_texels);
}

#[test]
fn a_shadow_eases_in_and_lands() {
    assert_eq!(eased(0.0, 0.6), 0.0);
    assert_eq!(eased(0.6, 0.6), 1.0);
    assert_eq!(eased(1.2, 0.6), 1.0);
    assert!((eased(0.3, 0.6) - 0.5).abs() < 1e-6);
    let steps: Vec<f32> = (0..=40).map(|n| eased(n as f32, 40.0)).collect();
    assert!(steps.windows(2).all(|pair| pair[1] >= pair[0]));
}

#[test]
fn no_time_to_ease_is_there_at_once() {
    assert_eq!(eased(0.0, 0.0), 1.0);
}
