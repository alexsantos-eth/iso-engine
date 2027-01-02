use super::*;

#[test]
fn the_defaults_are_the_engines_own() {
    let config = MakerConfig::default();
    assert_eq!((config.lowest, config.highest), (-3, 8));
    assert_eq!(config.undo_steps, 40);
    assert_eq!(config.water, BasicMaterial::Water);
    assert_eq!(config.shore, BasicMaterial::Shore);
}
