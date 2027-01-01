use super::*;

const fn radii(load: i32, prefetch: i32, keep: i32) -> ChunkRadii {
    ChunkRadii {
        load,
        prefetch,
        keep,
    }
}

#[test]
fn radii_always_grow_outwards() {
    assert_eq!(radii(0, 0, 0).normalized(), radii(1, 1, 1));
    assert_eq!(radii(2, 1, 1).normalized(), radii(2, 2, 2));
    assert_eq!(radii(1, 3, 5).normalized(), radii(1, 3, 5));
}

#[test]
fn the_defaults_are_valid_and_make_progress() {
    let config = StreamConfig::default();
    assert_eq!(config, StreamConfig::DEFAULT);
    assert_eq!(config.radii, ChunkRadii::default());
    assert_eq!(config.radii.normalized(), config.radii);
    assert!(config.discovered_per_tick > 0);
    assert!(config.shown_per_tick > 0 && config.hidden_per_tick > 0);
}
