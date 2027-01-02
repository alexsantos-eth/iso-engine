//! Tests for the map on the screen: what it shows, which way it is turned and when it is made again.

use iso_engine_core::terrain::BasicMaterial;

use super::*;
use crate::gpu::{GpuSuite, check};
use crate::minimap::{CompassStyle, MinimapStyle};

const HERE: WorldCoord = WorldCoord { x: 4, y: 9 };
const MIDDLE: (f32, f32) = (150.0, 150.0);

/// Water where `x` is over that of the middle, and grass elsewhere. All of it at the level 0.
fn shore(cell: WorldCoord) -> Option<TerrainColumn<BasicMaterial>> {
    Some(TerrainColumn {
        coord: cell,
        elevation: 0,
        surface: if cell.x > HERE.x {
            BasicMaterial::Water
        } else {
            BasicMaterial::Cover
        },
        walkable: true,
    })
}

fn colour(column: &TerrainColumn<BasicMaterial>) -> [u8; 3] {
    match column.surface {
        BasicMaterial::Water => [0, 0, 250],
        _ => [0, 250, 0],
    }
}

/// The colour of the screen some pixels right and down of the middle, once `draw` has drawn over black.
async fn seen(draw: impl Fn(), (right, down): (i32, i32)) -> Color {
    next_frame().await;
    clear_background(BLACK);
    draw();
    let shot = get_screen_data();
    let (x, y) = (MIDDLE.0 as i32 + right, MIDDLE.1 as i32 + down);
    shot.get_pixel(x as u32, u32::from(shot.height) - 1 - y as u32)
}

async fn the_land_is_round_and_turned_like_the_world() {
    let mut map = Minimap::<()>::default();
    let nothing = seen(|| map.draw_land(MIDDLE, 200.0), (0, 0)).await;
    assert_eq!(nothing, BLACK, "not made yet");
    assert!(map.update(HERE, 16.0, shore, colour));
    assert!(!map.update(HERE, 16.0, shore, colour), "it is still good");
    let land = || map.draw_land(MIDDLE, 200.0);
    let (sea, grass) = (seen(land, (40, -40)).await, seen(land, (-40, 40)).await);
    assert!(sea.b > 0.9 && sea.g < 0.1, "x goes up and to the right");
    assert!(grass.g > 0.9 && grass.b < 0.1);
    assert_eq!(seen(land, (0, -110)).await, BLACK, "the edge is round");
}

async fn it_is_made_again_when_the_player_moves() {
    let mut map = Minimap::<()>::default();
    map.update(HERE, 16.0, shore, colour);
    let out_at_sea = WorldCoord { x: 60, ..HERE };
    assert!(map.update(out_at_sea, 16.0, shore, colour));
    assert_eq!(map.centre(), out_at_sea);
    let now = seen(|| map.draw_land(MIDDLE, 200.0), (-40, 40)).await;
    assert!(now.b > 0.9, "the sea is all around");
}

async fn the_plain_look_has_a_ring_the_signs_and_the_player() {
    let mut map = Minimap::default();
    map.update(HERE, 16.0, shore, colour);
    let east = WorldCoord { x: 14, ..HERE };
    let far = WorldCoord { x: 90, ..HERE };
    map.set_marks([(east, RED), (far, RED)]);
    assert_eq!((map.marks().len(), map.radius()), (1, 20));
    let style = MinimapStyle::DEFAULT;
    let draw = || style.draw(&map, MIDDLE, 200.0, |colour| *colour);
    let (_, (x, y)) = map
        .placed_marks(MIDDLE, 200.0 * style.land_share)
        .next()
        .unwrap();
    let sign = ((x - MIDDLE.0) as i32, (y - MIDDLE.1) as i32);
    assert!(sign.0 > 20 && sign.1 < -20);
    assert!(seen(draw, sign).await.r > 0.8, "the sign is on its place");
    assert_eq!(
        seen(draw, (0, 0)).await,
        WHITE,
        "the player is in the middle"
    );
    assert_eq!(seen(draw, (0, -97)).await, style.ring);
}

async fn the_compass_points_the_way() {
    let style = CompassStyle::DEFAULT;
    let from = iso_engine_core::projection::GridPoint { x: 0.0, y: 0.0 };
    let to = iso_engine_core::projection::GridPoint { x: 9.0, y: 9.0 };
    let way = crate::minimap::Bearing::between(from, to);
    let pointing = || style.draw(MIDDLE, 200.0, way);
    assert_eq!(seen(pointing, (0, -40)).await, style.needle, "straight up");
    assert_eq!(seen(pointing, (0, 40)).await, style.tail);
    let lost = || style.draw(MIDDLE, 200.0, None);
    assert_eq!(seen(lost, (0, -40)).await, style.face);
    assert_eq!(seen(lost, (0, -95)).await, style.ring);
}

#[test]
fn the_map_draws() {
    GpuSuite::DEFAULT.run(
        "minimap::map::tests::the_map_draws",
        &[
            ("the land is round and turned like the world", || {
                check(the_land_is_round_and_turned_like_the_world())
            }),
            ("it is made again when the player moves", || {
                check(it_is_made_again_when_the_player_moves())
            }),
            (
                "the plain look has a ring, the signs and the player",
                || check(the_plain_look_has_a_ring_the_signs_and_the_player()),
            ),
            ("the compass points the way", || {
                check(the_compass_points_the_way())
            }),
        ],
    );
}
