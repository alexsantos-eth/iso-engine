use iso_engine_core::maker::CellDressing;
use iso_engine_core::terrain::BasicMaterial::{self, Bare, Cover, Road, Shore, Stairs, Water};
use macroquad::prelude::WHITE;

use super::*;
use crate::blocks::place::tests::{Land, art};
use crate::blocks::{BlockPick, BlockSet, MaskArt};
use crate::sprites::DrawKind;

const VIEW: ProjectionConfig = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 400.0,
    origin_y: 300.0,
};
const SCREEN: (f64, f64) = (800.0, 600.0);
const PAINT: Color = Color::new(0.2, 0.3, 0.4, 1.0);
const SAND: Color = Color::new(1.0, 0.5, 0.0, 1.0);

/// A set whose shore is tinted.
struct Tinted(BlockSet<BasicMaterial>);

impl BlockLook for Tinted {
    type Material = BasicMaterial;

    fn pick<W: BlockWorld<Material = BasicMaterial>>(
        &self,
        place: &BlockPlace<'_, W>,
    ) -> Option<BlockPick<BasicMaterial>> {
        self.0.pick(place)
    }

    fn tint(&self, material: BasicMaterial, _cell: WorldCoord) -> Color {
        if material == Shore { SAND } else { WHITE }
    }

    fn tint_dressed(&self, material: BasicMaterial, cell: WorldCoord, by: CellDressing) -> Color {
        let own = self.tint(material, cell);
        by.tint.map_or(own, |_| PAINT)
    }
}

/// A land whose cells were all given a colour by hand.
struct Painted(Land);

impl BlockWorld for Painted {
    type Material = BasicMaterial;

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn> {
        self.0.column_at(cell)
    }

    fn dressing_at(&self, _: WorldCoord) -> CellDressing {
        CellDressing {
            tint: Some(0),
            top: None,
        }
    }
}

fn look() -> Tinted {
    let blocks = [Water, Shore, Bare, Cover, Road, Stairs]
        .into_iter()
        .zip(1..)
        .fold(BlockSet::new(), |set, (material, x)| {
            set.with_plain(material, art(x))
        });
    Tinted(
        blocks
            .with_blend(Cover, Shore, MaskArt::new(|_| Some(art(10))))
            .with_road_patches(Shore, MaskArt::new(|_| Some(art(11)))),
    )
}

/// The draws of the column at the origin.
fn drawn_with(config: &BlockConfig, land: &Land, view: ProjectionConfig) -> Vec<SpriteDraw> {
    let mut out = Vec::new();
    let column = [land.columns[&(0, 0)]];
    collect_blocks_with(config, (land, &look()), &column, view, SCREEN, &mut out);
    out
}

fn drawn(land: &Land) -> Vec<SpriteDraw> {
    drawn_with(&BlockConfig::DEFAULT, land, VIEW)
}

/// Where in the atlas each sprite comes from, with its tint.
fn sprites(draws: &[SpriteDraw]) -> Vec<(u32, Color)> {
    draws
        .iter()
        .filter_map(|draw| match &draw.kind {
            DrawKind::Sprite { frame, tint, .. } => Some((frame.x, *tint)),
            _ => None,
        })
        .collect()
}

fn count(draws: &[SpriteDraw], kind: fn(&DrawKind) -> bool) -> usize {
    draws.iter().filter(|draw| kind(&draw.kind)).count()
}

const WATER: fn(&DrawKind) -> bool = |kind| matches!(kind, DrawKind::Water { .. });
const FOAM: fn(&DrawKind) -> bool = |kind| matches!(kind, DrawKind::Foam { .. });
const WALL_FOAM: fn(&DrawKind) -> bool = |kind| matches!(kind, DrawKind::WallFoam { .. });

#[test]
fn level_ground_draws_only_its_top() {
    assert_eq!(sprites(&drawn(&Land::flat(Cover))), [(4, WHITE)]);
    assert_eq!(exposed_floor(3, [None; 3], 10), 3);
}

#[test]
fn a_drop_in_front_shows_what_is_under_the_top() {
    let corner = Land::flat(Cover).with(0, 0, 2, Cover);
    let wanted = [(3, WHITE), (3, WHITE), (4, WHITE)];
    assert_eq!(sprites(&drawn(&corner)), wanted);
}

#[test]
fn a_cliff_is_only_followed_down_so_far() {
    assert_eq!(exposed_floor(3, [Some(-40), Some(3), None], 10), -7);
    let shallow = BlockConfig {
        deepest: 1,
        ..BlockConfig::DEFAULT
    };
    let cliff = Land::flat(Cover).with(0, 0, 9, Cover);
    assert_eq!(drawn_with(&shallow, &cliff, VIEW).len(), 2);
}

#[test]
fn a_blend_takes_part_of_the_tint_of_its_fringe() {
    let land = Land::flat(Cover).with(1, 0, 0, Shore);
    let (x, tint) = sprites(&drawn(&land))[0];
    assert_eq!(x, 10);
    assert!((tint.g - (1.0 - 0.5 * 0.6)).abs() < 1e-6);
}

#[test]
fn a_patch_lies_on_its_road() {
    let land = Land::flat(Cover).with(0, 0, 0, Road).with(1, 0, 0, Shore);
    assert_eq!(sprites(&drawn(&land)), [(5, WHITE), (11, SAND)]);
}

#[test]
fn stairs_take_the_shadow_that_falls_on_them() {
    let mut land = Land::flat(Cover).with(0, 0, 0, Stairs);
    assert_eq!(sprites(&drawn(&land)).len(), 1);
    land.shaded_stairs = true;
    let draws = drawn(&land);
    assert!(matches!(draws[0].kind, DrawKind::Shaded { .. }));
}

#[test]
fn what_is_off_the_screen_is_not_drawn() {
    for (x, y) in [(-900.0, 0.0), (900.0, 0.0), (0.0, -900.0), (0.0, 900.0)] {
        let view = ProjectionConfig {
            origin_x: VIEW.origin_x + x,
            origin_y: VIEW.origin_y + y,
            ..VIEW
        };
        let land = Land::flat(Cover);
        assert!(drawn_with(&BlockConfig::DEFAULT, &land, view).is_empty());
    }
}

#[test]
fn the_blocks_over_the_edge_of_the_screen_are_left_out() {
    let cliff = Land::flat(Cover).with(0, 0, 9, Cover);
    let low = ProjectionConfig {
        origin_y: 720.0,
        ..VIEW
    };
    let (whole, cut) = (
        drawn(&cliff),
        drawn_with(&BlockConfig::DEFAULT, &cliff, low),
    );
    assert!(!cut.is_empty() && cut.len() < whole.len());
}

#[test]
fn open_water_is_painted_without_its_block() {
    let sea = (-1..=1)
        .flat_map(|x| (-1..=1).map(move |y| (x, y)))
        .fold(Land::default(), |land, (x, y)| land.with_water(x, y, 6.0));
    let draws = drawn(&sea);
    assert_eq!(draws.len(), 1);
    assert_eq!(count(&draws, WATER), 1);
}

#[test]
fn water_that_falls_keeps_its_block() {
    let fall = Land::default().with_water(0, 0, 6.0).with(-1, 0, -1, Cover);
    let draws = drawn(&fall);
    assert_eq!(sprites(&draws).len(), 2);
    assert_eq!(count(&draws, WATER), 1);
}

#[test]
fn water_the_world_does_not_describe_is_a_plain_block() {
    let land = Land::flat(Shore)
        .with(0, 0, 0, Water)
        .with(-1, 0, -1, Shore);
    let draws = drawn(&land);
    assert_eq!(count(&draws, WATER), 0);
    assert_eq!(sprites(&draws).len(), draws.len());
}

#[test]
fn foam_is_only_near_the_shore_and_over_the_water() {
    let draws = drawn(&Land::default().with_water(0, 0, 0.5));
    assert_eq!(count(&draws, FOAM), 1);
    let layer = |kind: fn(&DrawKind) -> bool| {
        let draw = draws.iter().find(|draw| kind(&draw.kind));
        draw.expect("it is drawn").key.layer
    };
    assert_eq!((layer(WATER), layer(FOAM)), (0, 2));
    let calm = BlockConfig {
        foam_reach: 0.0,
        ..BlockConfig::DEFAULT
    };
    let land = Land::default().with_water(0, 0, 0.5);
    assert_eq!(count(&drawn_with(&calm, &land, VIEW), FOAM), 0);
}

#[test]
fn waves_climb_the_banks_behind_the_water() {
    let banks = Land::default()
        .with_water(0, 0, 6.0)
        .with(1, 0, 1, Cover)
        .with(0, 1, 1, Cover);
    assert_eq!(count(&drawn(&banks), WALL_FOAM), 2);
    let level = Land::flat(Cover).with_water(0, 0, 6.0);
    assert_eq!(count(&drawn(&level), WALL_FOAM), 0);
}

#[test]
fn a_bank_is_not_drawn_under_the_water_in_front() {
    let bank = Land::default()
        .with(0, 0, 1, Cover)
        .with_water(-1, 0, 0.0)
        .with(0, -1, -3, Water);
    assert_eq!(sprites(&drawn(&bank)), [(4, WHITE)]);
}

#[test]
fn without_a_height_a_block_is_half_a_tile_high() {
    let view = ProjectionConfig {
        elevation_step: None,
        ..VIEW
    };
    assert_eq!(block_height(view), 16.0);
}

#[test]
fn the_defaults_draw_the_same() {
    let land = Land::flat(Cover);
    let mut out = Vec::new();
    let column = [land.columns[&(0, 0)]];
    collect_blocks(&land, &look(), &column, VIEW, SCREEN, &mut out);
    assert_eq!(sprites(&out), sprites(&drawn(&land)));
}

#[test]
fn a_cell_takes_the_colour_it_was_given_by_hand() {
    let land = Painted(Land::flat(Cover));
    let mut out = Vec::new();
    let column = [land.0.columns[&(0, 0)]];
    collect_blocks(&land, &look(), &column, VIEW, SCREEN, &mut out);
    assert_eq!(sprites(&out)[0].1, PAINT);
    let place = BlockPlace {
        world: &land,
        column: column[0],
        material: Cover,
        on_top: true,
    };
    assert_eq!(place.dressing().tint, Some(0));
    assert_eq!(
        BlockWorld::dressing_at(&land.0, at_origin()),
        CellDressing::default()
    );
}

const fn at_origin() -> WorldCoord {
    WorldCoord { x: 0, y: 0 }
}
