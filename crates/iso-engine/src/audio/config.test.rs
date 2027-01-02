use super::*;

#[test]
fn the_default_plays_everything_at_its_own_volume() {
    let config = AudioConfig::default();
    assert_eq!(config, AudioConfig::DEFAULT);
    assert_eq!(config.volume, 1.0);
    assert!(config.silence < 0.01);
}
