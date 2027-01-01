use super::*;
use crate::footprint::FootprintAxis;

const ANCHOR: WorldCoord = WorldCoord { x: 10, y: 20 };

const fn cell(dx: i32, dy: i32) -> WorldCoord {
    WorldCoord {
        x: ANCHOR.x + dx,
        y: ANCHOR.y + dy,
    }
}

#[test]
fn a_uniform_collision_is_the_same_in_every_cell() {
    let plot = Footprint::new(2, 1, FootprintAxis::X);
    let half = Collision::Uniform(0.5);
    assert_eq!(half.side_at(plot, (0, 0)), 0.5);
    assert_eq!(half.side_at(plot, (1, 0)), 0.5);
    assert_eq!(half.side_at(plot, (2, 0)), 0.0);
    assert_eq!(half.centre_at(plot, ANCHOR, cell(0, 0)), None);
}

#[test]
fn a_list_repeats_across_rows_or_goes_cell_by_cell() {
    let plot = Footprint::new(2, 2, FootprintAxis::X);
    let row = Collision::PerCell(vec![1.0, 0.5]);
    assert_eq!(row.side_at(plot, (0, 1)), 1.0);
    assert_eq!(row.side_at(plot, (1, 1)), 0.5);
    let all = Collision::PerCell(vec![1.0, 0.0, 0.25, 0.75]);
    assert_eq!(all.side_at(plot, (1, 0)), 0.0);
    assert_eq!(all.side_at(plot, (0, 1)), 0.25);
}

#[test]
fn a_cell_the_list_forgets_is_solid() {
    let plot = Footprint::new(2, 1, FootprintAxis::X);
    assert_eq!(Collision::PerCell(vec![0.5]).side_at(plot, (1, 0)), 1.0);
}

#[test]
fn a_whole_collision_is_one_square_over_the_middle() {
    let ship = Footprint::new(2, 2, FootprintAxis::X);
    let hull = Collision::Whole(0.4);
    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        let squares = hull.squares_at(ship, ANCHOR, cell(dx, dy), &[]);
        assert_eq!(squares.len(), 1);
        assert_eq!(squares[0].centre, GridPoint { x: 10.5, y: 20.5 });
        assert!((squares[0].side - 0.8).abs() < 1e-9);
    }
    assert_eq!(hull.centre_at(ship, ANCHOR, cell(2, 0)), None);
}

#[test]
fn arms_reach_the_edges_they_point_to() {
    let post = Footprint::default();
    let arms = [
        CollisionArm::Px,
        CollisionArm::Mx,
        CollisionArm::Py,
        CollisionArm::My,
    ];
    let squares = Collision::Uniform(0.3).squares_at(post, ANCHOR, ANCHOR, &arms);
    assert_eq!(squares.len(), 5);
    for (square, arm) in squares[1..].iter().zip(arms) {
        let (dx, dy) = arm.step();
        let edge = (
            square.centre.x + dx * square.side / 2.0,
            square.centre.y + dy * square.side / 2.0,
        );
        assert!((edge.0 - (10.0 + dx * 0.5)).abs() < 1e-9);
        assert!((edge.1 - (20.0 + dy * 0.5)).abs() < 1e-9);
    }
}

#[test]
fn what_does_not_block_has_no_arms() {
    let none = Collision::Uniform(0.0);
    let squares = none.squares_at(Footprint::default(), ANCHOR, ANCHOR, &[CollisionArm::Px]);
    assert_eq!(squares.len(), 1);
    assert_eq!(squares[0].side, 0.0);
}
