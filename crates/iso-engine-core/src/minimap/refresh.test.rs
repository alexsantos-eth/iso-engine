//! Tests for when the map is made again.

use super::*;

const HERE: WorldCoord = WorldCoord { x: 0, y: 0 };
const THERE: WorldCoord = WorldCoord { x: 1, y: 0 };

#[test]
fn it_is_made_first_then_when_the_middle_moves_and_now_and_then() {
    let map = MinimapConfig::DEFAULT;
    let mut refresh = MapRefresh::default();
    assert!(refresh.is_due(&map, HERE, 16.0));
    assert!(!refresh.is_due(&map, HERE, 16.0));
    assert!(refresh.is_due(&map, THERE, 16.0));
    assert!(!refresh.is_due(&map, THERE, 500.0));
    assert!(refresh.is_due(&map, THERE, 200.0));
    assert!(!refresh.is_due(&map, THERE, 16.0));
}

#[test]
fn how_often_is_a_matter_of_configuration() {
    let map = MinimapConfig {
        refresh_ms: 100.0,
        ..MinimapConfig::DEFAULT
    };
    let mut refresh = MapRefresh::default();
    refresh.is_due(&map, HERE, 0.0);
    assert!(refresh.is_due(&map, HERE, 120.0));
}
