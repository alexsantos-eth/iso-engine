use super::*;

#[test]
fn the_defaults_agree_with_the_parts_they_read() {
    let scene = SceneConfig::default();
    assert_eq!(scene, SceneConfig::DEFAULT);
    assert_eq!(scene.light, ShadingConfig::default());
    assert_eq!(scene.water, WaterLook::default());
    assert_eq!(scene.ripple, SpriteConfig::default().ripple);
    assert_eq!(scene.lights, LightMapConfig::default());
}
