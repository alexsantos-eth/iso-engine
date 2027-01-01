use super::*;

#[test]
fn the_default_is_the_same_everywhere() {
    assert_eq!(SpriteConfig::default(), SpriteConfig::DEFAULT);
    assert_eq!(SpriteConfig::DEFAULT.clumps, ClumpConfig::default());
}
