use super::*;

#[test]
fn every_default_is_that_of_its_own_system() {
    let config = EngineConfig::default();
    assert_eq!(config, EngineConfig::DEFAULT);
    assert_eq!(config.land.stream, StreamConfig::default());
    assert_eq!(config.shadows, BakedShadowConfig::default());
    assert_eq!(config.grade, GradeConfig::default());
    assert_eq!(config.scene, SceneConfig::default());
    assert_eq!(config.camera, CameraConfig::default());
    assert_eq!(config.land, LandConfig::default());
    assert_eq!(config.layers, LayerConfig::default());
}

#[test]
fn a_block_is_as_tall_as_the_tile_says() {
    let mut config = EngineConfig::DEFAULT;
    assert_eq!(config.block_height(), 20.0);
    config.tile.elevation_step = None;
    assert_eq!(config.block_height(), 16.0);
}
