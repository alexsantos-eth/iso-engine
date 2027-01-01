use super::*;
use crate::shadows::world::tests::{Land, METRICS, SMALL, SUN, cell, chunk, masks, volumes};

fn sun() -> Sun {
    let shapes = Shapes {
        masks: masks(),
        volumes: volumes(),
        metrics: METRICS,
    };
    Sun::new(SMALL, shapes, SUN)
}

const ALL: MapArea = MapArea {
    min_x: 0,
    min_y: 0,
    max_x: 7,
    max_y: 7,
};

/// The mean coverage of a cell.
fn cover_of(map: &ShadowMap, x: i32, y: i32) -> f64 {
    let (left, top) = map.square_of(x, y).expect("on the map");
    let side = map.pixels_per_tile;
    let texels = (0..side).flat_map(|dx| (0..side).map(move |dy| (left + dx, top + dy)));
    let total: f64 = texels
        .map(|(x, y)| f64::from(map.alpha[(y * map.width + x) as usize]))
        .sum();
    total / f64::from(side * side) / 255.0
}

#[test]
fn it_lays_the_shadow_of_a_volume_and_of_an_outline_away_from_it() {
    let land = Land::new(
        &[chunk(0, 0)],
        &[("/post.png", cell(1, 2)), ("/cutout.png", cell(1, 5))],
    );
    let sun = sun();
    let casters = sun.casters_in(&land, chunk(0, 0));
    let heights = sun.heights(&land, ALL);
    let mut map = ShadowMap::new(ALL, SMALL.pixels_per_tile);
    let mut bake = sun.ground_bake(&land, &map);
    while sun.lay(&mut map, &mut bake, &casters, &heights) {}
    for y in [2, 5] {
        assert!(cover_of(&map, 2, y) > 0.1, "row {y} has a shadow");
        assert_eq!(cover_of(&map, 0, y), 0.0, "and none towards the sun");
    }
    assert!(cover_of(&map, 7, 4) > 0.3, "behind the step");
}

#[test]
fn a_volume_is_laid_once_for_each_light() {
    let mut sun = sun();
    let first = sun.stamp(0).expect("the post has a volume");
    assert!(Rc::ptr_eq(&first, &sun.stamp(0).expect("kept")));
    assert!(sun.stamp(1).is_none());
    let low = PhaseLight {
        shadow: iso_engine_core::lighting::ShadowProjection {
            stretch: 3.0,
            ..SUN.shadow
        },
        ..SUN
    };
    sun.move_to(low);
    assert_eq!(sun.light(), low);
    assert!(sun.stamp(0).expect("laid again").width > first.width);
}

#[test]
fn the_ground_shades_a_point_and_a_sprite_behind_it() {
    let land = Land::new(&[chunk(0, 0)], &[]);
    let sun = sun();
    let heights = sun.heights(&land, ALL);
    let at = |x| ShadowPoint {
        x,
        y: 4.5,
        elevation: 0.0,
    };
    assert_eq!(sun.cover(at(7.1), &[], &heights), 1.0);
    assert_eq!(sun.cover(at(3.0), &[], &heights), 0.0);
    let receiver = |x| ShadowReceiver {
        foot: (x, 4.5),
        elevation: 0.0,
        extent: super::super::extent_of_ink(masks().ink_of("/post.png").expect("known"), 64.0),
    };
    let shade = |x| sun.shade(&receiver(x), &[], &heights, (2, 5));
    let grid = shade(7.5).expect("its foot is in the shadow");
    assert_eq!((grid.columns(), grid.rows()), (2, 5));
    assert!(grid.at(1, 5) > grid.at(1, 0), "darker at the foot");
    assert!(shade(3.5).is_none());
}
