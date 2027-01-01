use iso_engine_core::terrain::BasicMaterial::{self, Bare, Cover, Road, Shore, Stairs, Water};

use super::*;
use crate::blocks::place::tests::{Land, art};

/// Artwork numbered from `first` by mask, without one for the mask 0.
fn corners(first: u32) -> MaskArt {
    MaskArt::new(|mask| (mask != 0).then(|| art(first + u32::from(mask))))
}

fn sides(first: u32) -> MaskArt {
    MaskArt::new(|mask| Some(art(first + u32::from(mask))))
}

fn roads() -> RoadArt {
    RoadArt::new(sides(100))
        .with_wide(sides(200))
        .with_tapers([((0b0011, 0b0100), art(300))])
}

fn set() -> BlockSet<BasicMaterial> {
    BlockSet::new()
        .with_plain(Water, art(1))
        .with_plain(Shore, art(2))
        .with_plain(Bare, art(3))
        .with_plain(Cover, art(4))
        .with_plain(Road, art(5))
        .with_plain(Stairs, art(6))
        .with_roads(roads())
        .with_stairs(WorldCoord { x: 1, y: 0 }, art(7))
        .with_blend(Cover, Bare, corners(400))
        .with_blend(Cover, Shore, corners(500))
        .with_road_patches(Bare, corners(600))
}

fn picked(land: &Land) -> BlockPick<BasicMaterial> {
    set().pick(&land.top()).expect("every material has a block")
}

#[test]
fn a_block_alone_is_plain() {
    for (material, wanted) in [(Water, 1), (Shore, 2), (Bare, 3), (Cover, 4)] {
        assert_eq!(picked(&Land::flat(material)), art(wanted).into());
    }
}

#[test]
fn a_material_without_a_block_is_not_drawn() {
    let land = Land::flat(Cover);
    assert_eq!(BlockSet::new().pick(&land.top()), None);
}

#[test]
fn the_last_plain_block_of_a_material_wins() {
    let set = set().with_plain(Cover, art(9));
    assert_eq!(set.plain(Cover), Some(art(9)));
}

#[test]
fn a_block_under_the_top_is_plain() {
    let land = Land::flat(Cover).with(1, 0, 0, Shore);
    let place = BlockPlace {
        on_top: false,
        ..land.top()
    };
    assert_eq!(set().pick(&place), Some(art(4).into()));
}

#[test]
fn a_block_gives_way_to_what_touches_it() {
    let pick = picked(&Land::flat(Cover).with(1, 0, 0, Shore));
    assert_eq!(pick.art, art(503));
    let blend = Blend {
        fringe: Shore,
        corners: 2,
    };
    assert_eq!(pick.blend, Some(blend));
}

#[test]
fn the_material_on_more_corners_wins_and_the_first_on_a_tie() {
    let more = Land::flat(Cover).with(1, 1, 0, Bare).with(-1, 0, 0, Shore);
    assert_eq!(picked(&more).art, art(512));
    let tie = Land::flat(Cover).with(1, 1, 0, Bare).with(-1, -1, 0, Shore);
    assert_eq!(picked(&tie).art, art(402));
}

#[test]
fn a_blend_without_artwork_leaves_the_plain_block() {
    let set = set().with_blend(Shore, Bare, MaskArt::EMPTY);
    let land = Land::flat(Shore).with(1, 0, 0, Bare);
    assert_eq!(set.pick(&land.top()), Some(art(2).into()));
}

#[test]
fn a_road_joins_its_neighbours() {
    let land = Land::flat(Cover).with(0, 0, 0, Road).with(0, 1, 0, Road);
    assert_eq!(picked(&land).art, art(102));
    let bare = BlockSet::new().with_plain(Road, art(5));
    assert_eq!(bare.pick(&land.top()), Some(art(5).into()));
}

#[test]
fn bare_ground_lies_over_the_corners_of_a_road() {
    let land = Land::flat(Cover).with(0, 0, 0, Road).with(1, 0, 0, Bare);
    assert_eq!(picked(&land).patch, Some((art(603), Bare)));
    let away = Land::flat(Cover).with(0, 0, 0, Road);
    assert_eq!(picked(&away).patch, None);
}

#[test]
fn a_wide_road_tapers_where_it_can() {
    let shape = |sides, wide, narrow| RoadShape {
        sides,
        wide,
        narrow,
    };
    let roads = roads();
    assert_eq!(roads.pick(shape(0b0011, true, 0)), Some(art(203)));
    assert_eq!(roads.pick(shape(0b0111, true, 0b0100)), Some(art(300)));
    assert_eq!(roads.pick(shape(0b1011, true, 0b1000)), Some(art(211)));
    let narrow = RoadArt::new(sides(100));
    assert_eq!(narrow.pick(shape(0b0011, true, 0)), Some(art(103)));
}

#[test]
fn stairs_face_the_way_they_climb() {
    let up_x = Land::flat(Cover).with(0, 0, 1, Stairs).with(-1, 0, 0, Road);
    assert_eq!(picked(&up_x).art, art(7));
    let up_y = Land::flat(Cover).with(0, 0, 1, Stairs).with(0, -1, 0, Road);
    assert_eq!(picked(&up_y).art, art(6), "nobody drew that side");
}

#[test]
fn a_set_reaches_as_far_as_its_tallest_block() {
    let mut tall = art(8);
    tall.ink.y = -1.5;
    tall.ink.height = 1.75;
    assert_eq!(set().with_plain(Cover, tall).reach(), (1.5, 0.25));
    assert_eq!(BlockSet::<BasicMaterial>::new().reach(), (0.0, 0.0));
}
