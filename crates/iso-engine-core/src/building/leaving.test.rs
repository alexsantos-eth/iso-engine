//! Tests for how the player gets off what they are building.

use super::*;

const PLACING: PlacingConfig = PlacingConfig::DEFAULT;
const HERE: (WorldCoord, (i32, i32)) = (WorldCoord { x: 0, y: 0 }, (1, 1));

fn leaving(to: Option<WorldCoord>) -> Leaving {
    Leaving {
        to,
        left_ms: PLACING.leave_ms,
    }
}

const fn on(x: f64) -> GridPoint {
    GridPoint { x, y: 0.0 }
}

#[test]
fn they_are_taken_to_the_way_out_until_they_are_off() {
    let mut leaving = leaving(Some(WorldCoord { x: 1, y: 0 }));
    let way = leaving.advance(&PLACING, (on(0.1), false), HERE, 16.0);
    assert_eq!(way, Exit::Walks(Some(GridPoint { x: 1.0, y: 0.0 })));
    let done = leaving.advance(&PLACING, (on(0.9), false), HERE, 16.0);
    assert_eq!(done, Exit::Clear);
}

#[test]
fn whoever_walks_on_their_own_takes_the_time_they_want() {
    let to = WorldCoord { x: 1, y: 0 };
    for (mut leaving, steers) in [(leaving(Some(to)), true), (leaving(None), false)] {
        let way = leaving.advance(&PLACING, (on(0.1), steers), HERE, 1e6);
        assert_eq!(way, Exit::Walks(None));
    }
}

#[test]
fn a_way_that_is_blocked_is_given_up() {
    let mut leaving = leaving(Some(WorldCoord { x: 1, y: 0 }));
    for _ in 0..24 {
        let way = leaving.advance(&PLACING, (on(0.1), false), HERE, 100.0);
        assert!(matches!(way, Exit::Walks(Some(_))));
    }
    let way = leaving.advance(&PLACING, (on(0.1), false), HERE, 100.0);
    assert_eq!(way, Exit::Stuck);
}
