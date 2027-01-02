use iso_engine_core::footprint::FootprintAxis;

use super::*;

const VIEW: ProjectionConfig = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 0.0,
    origin_y: 0.0,
};
const LAYER: i32 = 3;

/// A wall whose nearest cell is the one at the origin of the screen.
fn wall(footprint: Footprint, layout: SpriteLayout) -> Standing<'static> {
    Standing {
        layout,
        mask: None,
        cell: (0.5, 0.5),
        elevation: 0.0,
        anchor: ScreenPoint { x: 0.0, y: 0.0 },
        footprint,
        bleed: 0.0,
    }
}

/// Three cells to the right and up, and as tall as two blocks.
fn long() -> Standing<'static> {
    let layout = SpriteLayout {
        x: -32.0,
        y: -72.0,
        width: 128.0,
        height: 88.0,
    };
    wall(Footprint::new(3, 1, FootprintAxis::X), layout)
}

/// Someone on the cell (`x`, `y`), a tile wide and tall.
fn someone(x: f64, y: f64) -> Occludee {
    let (on_x, on_y) = ((x - y) * 32.0, 16.0 - (x + y) * 16.0);
    Occludee {
        area: SpriteLayout {
            x: on_x - 10.0,
            y: on_y - 40.0,
            width: 20.0,
            height: 40.0,
        },
        key: scene_key(x, y, 0.0, LAYER, VIEW.tile_height),
    }
}

#[test]
fn what_stands_on_one_cell_is_drawn_whole() {
    let one = SpriteLayout {
        x: -20.0,
        y: -80.0,
        width: 40.0,
        height: 90.0,
    };
    let pieces = wall(Footprint::default(), one).pieces(VIEW);
    assert_eq!(pieces.len(), 1);
    assert_eq!(pieces[0].0, (0.5, 0.5));
    assert_eq!(bounding_layout(pieces[0].1.corners()), Some(one));
}

#[test]
fn a_long_drawing_has_a_part_on_each_cell() {
    let wall = long();
    let pieces = wall.pieces(VIEW);
    let cells: Vec<_> = pieces.iter().map(|piece| piece.0).collect();
    assert_eq!(cells, [(0.5, 0.5), (1.5, 0.5), (2.5, 0.5)]);
    let corners: Vec<_> = pieces
        .iter()
        .flat_map(|piece| piece.1.corners().iter().copied())
        .collect();
    let together = bounding_layout(&corners).expect("it has parts");
    assert_eq!(
        (together.x, together.width),
        (wall.layout.x, wall.layout.width)
    );
}

#[test]
fn the_parts_overlap_as_much_as_they_are_told() {
    let width = |bleed| {
        let wall = Standing { bleed, ..long() };
        bounding_layout(wall.pieces(VIEW)[1].1.corners()).map(|area| area.width)
    };
    assert!(width(2.0) > width(0.0));
}

#[test]
fn only_who_is_behind_a_part_is_hidden_by_it() {
    let wall = long();
    let hides = |subject| wall.hides(&OcclusionConfig::DEFAULT, &subject, LAYER, VIEW);
    assert!(hides(someone(1.5, 1.5)), "behind it");
    assert!(!hides(someone(1.5, -0.5)), "before it");
    assert!(!hides(someone(9.0, 9.0)), "far from it");
}

#[test]
fn a_hole_in_the_drawing_hides_nobody() {
    let empty = CoverMask::from_alpha(16, 16, |_, _| 0);
    let solid = CoverMask::from_alpha(16, 16, |_, _| 255);
    let hides = |mask| {
        let wall = Standing {
            mask: Some(mask),
            ..long()
        };
        wall.hides(&OcclusionConfig::DEFAULT, &someone(1.5, 1.5), LAYER, VIEW)
    };
    assert!(hides(&solid) && !hides(&empty));
}
