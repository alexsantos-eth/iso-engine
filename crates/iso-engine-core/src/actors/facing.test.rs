use super::*;

#[test]
fn get_walk_direction_basic() {
    assert_eq!(
        ScreenDirections {
            up: true,
            ..Default::default()
        }
        .on_ground(),
        GridPoint {
            x: 1.0 / 2.0_f64.sqrt(),
            y: 1.0 / 2.0_f64.sqrt()
        }
    );
}

#[test]
fn get_walk_direction_diagonal_cancels() {
    assert_eq!(
        ScreenDirections {
            up: true,
            down: true,
            left: true,
            right: true
        }
        .on_ground(),
        GridPoint { x: 0.0, y: 0.0 }
    );
}

#[test]
fn facing_undefined_for_zero() {
    assert!(facing_of(GridPoint { x: 0.0, y: 0.0 }, 16).is_none());
}

#[test]
fn facing_east() {
    assert_eq!(facing_of(GridPoint { x: 1.0, y: -1.0 }, 16), Some(0));
}

/// The sixteen facings divide the turn evenly, counter-clockwise on screen from east, and a
/// direction between two of them takes the nearer.
#[test]
fn facing_takes_the_nearest_of_sixteen() {
    let index = |x: f64, y: f64| FACINGS[facing_of(GridPoint { x, y }, 16).unwrap()];
    assert_eq!(index(1.0, 1.0), "north", "up the screen");
    assert_eq!(index(-1.0, 1.0), "west");
    assert_eq!(index(-1.0, -1.0), "south", "towards the camera");
    assert_eq!(index(1.0, 0.0), "north-east");
    assert_eq!(index(1.0, -0.4142), "east-north-east");
    assert_eq!(index(0.4142, -1.0), "east-south-east");
    assert_eq!(index(-1.0, -0.4142), "south-south-west");
}

#[test]
fn a_game_may_draw_fewer_facings() {
    let up = GridPoint { x: 1.0, y: 1.0 };
    assert_eq!(facing_of(up, 4), Some(1));
    assert_eq!(facing_of(up, 8), Some(2));
    assert_eq!(facing_of(up, 0), None);
}
