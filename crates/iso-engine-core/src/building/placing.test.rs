//! Tests for something in hand: following the player, going up when they are off it and lines of things.

use super::*;

const CONFIG: PlacingConfig = PlacingConfig::DEFAULT;
const WALL: ((i32, i32), bool) = ((1, 1), false);
const ROAD: ((i32, i32), bool) = ((1, 1), true);

const fn cell(x: i32) -> WorldCoord {
    WorldCoord { x, y: 0 }
}

const fn on(x: f64) -> GridPoint {
    GridPoint { x, y: 0.0 }
}

const fn standing(x: f64) -> PlacingPlayer {
    PlacingPlayer {
        at: on(x),
        steers: false,
        holds: false,
    }
}

const fn holding(x: f64) -> PlacingPlayer {
    PlacingPlayer {
        at: on(x),
        steers: true,
        holds: true,
    }
}

/// There is no room from `x` 5 on.
fn room(_: &&str, cell: WorldCoord) -> bool {
    cell.x < 5
}

fn flat(_: WorldCoord) -> Option<i32> {
    Some(0)
}

#[test]
fn it_follows_the_player_and_knows_whether_it_fits() {
    let mut wall = Placing::new(&CONFIG, "wall", WALL, on(0.0), room);
    assert!(wall.fits);
    assert_eq!(
        wall.follow(&CONFIG, standing(6.0), 16.0, room),
        PlacingStep::Waits
    );
    assert_eq!((wall.cell, wall.fits), (cell(6), false));
    assert_eq!(wall.confirm(&CONFIG, on(6.0), flat), PlacingStep::Stuck);
}

#[test]
fn it_goes_up_once_the_player_is_off_it() {
    let mut wall = Placing::new(&CONFIG, "wall", WALL, on(0.0), room);
    assert_eq!(wall.confirm(&CONFIG, on(0.0), flat), PlacingStep::Waits);
    let step = wall.follow(&CONFIG, standing(0.1), 16.0, room);
    assert!(matches!(step, PlacingStep::Walks(_)));
    assert_eq!(
        wall.confirm(&CONFIG, on(0.1), flat),
        PlacingStep::Waits,
        "said twice"
    );
    assert_eq!(
        wall.follow(&CONFIG, standing(1.0), 16.0, room),
        PlacingStep::Raises
    );
    assert_eq!(wall.cell, cell(0), "it stays where they said yes");
    wall.raised(false);
    wall.follow(&CONFIG, standing(1.0), 16.0, room);
    assert_eq!(
        (wall.cell, wall.leaving),
        (cell(1), None),
        "the next one is in hand"
    );
}

#[test]
fn it_is_not_built_around_a_player_who_cannot_get_out() {
    let mut wall = Placing::new(&CONFIG, "wall", WALL, on(0.0), room);
    assert_eq!(wall.confirm(&CONFIG, on(0.0), |_| None), PlacingStep::Stuck);
    wall.confirm(&CONFIG, on(0.0), flat);
    let step = wall.follow(&CONFIG, standing(0.0), CONFIG.leave_ms, room);
    assert_eq!((step, wall.leaving), (PlacingStep::Stuck, None));
}

#[test]
fn a_line_goes_up_behind_a_player_who_holds_the_button() {
    let mut wall = Placing::new(&CONFIG, "wall", WALL, on(0.0), room);
    wall.raised(true);
    let mut built = Vec::new();
    for tenth in 10..80 {
        let player = holding(f64::from(tenth) / 10.0);
        if wall.follow(&CONFIG, player, 16.0, room) == PlacingStep::Raises {
            built.push(wall.cell.x);
            wall.raised(true);
        }
    }
    assert_eq!(built, [1, 2, 3, 4]);
}

#[test]
fn letting_go_of_the_button_ends_the_line() {
    let mut wall = Placing::new(&CONFIG, "wall", WALL, on(0.0), room);
    wall.raised(true);
    wall.follow(&CONFIG, holding(1.0), 16.0, room);
    assert!(wall.leaving.is_some());
    wall.follow(&CONFIG, standing(1.0), 16.0, room);
    assert!(wall.leaving.is_none() && !wall.laying);
}

#[test]
fn the_ground_is_laid_under_the_players_feet() {
    let mut road = Placing::new(&CONFIG, "road", ROAD, on(0.0), room);
    assert_eq!(
        road.confirm(&CONFIG, on(0.0), |_| None),
        PlacingStep::Raises
    );
    road.raised(true);
    assert_eq!(
        road.follow(&CONFIG, holding(1.0), 16.0, room),
        PlacingStep::Raises
    );
}
