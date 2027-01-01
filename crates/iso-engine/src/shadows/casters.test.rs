use iso_engine_core::footprint::{Footprint, FootprintAxis};
use iso_engine_core::lighting::{ShadeLatticeSpec, shade_grid};

use super::*;
use crate::shadows::world::tests::{METRICS, SUN, cell, masks, volumes};

fn shapes() -> Shapes {
    Shapes {
        masks: masks(),
        volumes: volumes(),
        metrics: METRICS,
    }
}

fn sprite(source: &str, footprint: Footprint) -> StandingSprite<'_> {
    StandingSprite {
        source,
        cell: cell(3, 4),
        footprint,
        elevation: 2.0,
    }
}

#[test]
fn artwork_takes_the_place_its_ink_says() {
    let ink = InkBox {
        x: -0.2,
        y: -0.5,
        width: 0.4,
        height: 0.6,
    };
    let extent = extent_of_ink(ink, 200.0);
    assert_eq!((extent.left, extent.top), (-40.0, -100.0));
    assert_eq!((extent.width, extent.height), (80.0, 120.0));
}

#[test]
fn a_receiver_keeps_its_artwork_around_its_feet() {
    let layout = SpriteLayout {
        x: 460.0,
        y: 200.0,
        width: 80.0,
        height: 120.0,
    };
    let receiver = receiver_of(layout, ScreenPoint { x: 500.0, y: 300.0 }, (4.5, 7.5), 2.0);
    assert_eq!((receiver.foot, receiver.elevation), ((4.5, 7.5), 2.0));
    assert_eq!((receiver.extent.left, receiver.extent.top), (-40.0, -100.0));
}

#[test]
fn a_sprite_of_one_cell_casts_once() {
    let casters = shapes().casters_of(&sprite("/post.png", Footprint::default()));
    assert_eq!(casters.len(), 1);
    assert_eq!((casters[0].foot, casters[0].elevation), ((3.5, 4.5), 2.0));
    assert_eq!(casters[0].cast, GroundCast::Volume(0));
    assert_eq!(casters[0].crop, None);

    let flat = shapes().casters_of(&sprite("/cutout.png", Footprint::default()));
    assert_eq!(flat[0].cast, GroundCast::Silhouette);
}

#[test]
fn artwork_the_atlas_lacks_casts_nothing_and_receives_nothing() {
    let unknown = sprite("/none.png", Footprint::default());
    assert!(shapes().casters_of(&unknown).is_empty());
    assert!(shapes().receiver_of(&unknown).is_none());
}

/// Each strip of a long sprite shades other sprites from its own cell; the volume is laid once, from the anchor.
#[test]
fn a_long_sprite_casts_in_strips_and_its_volume_once() {
    for axis in [FootprintAxis::X, FootprintAxis::Y] {
        let casters = shapes().casters_of(&sprite("/post.png", Footprint::new(3, 1, axis)));
        let volumes: Vec<_> = casters
            .iter()
            .filter(|caster| caster.cast == GroundCast::Volume(0))
            .collect();
        assert_eq!(volumes.len(), 1, "{axis:?}");
        assert_eq!(volumes[0].foot, (3.5, 4.5), "{axis:?}");
        assert!(
            casters
                .iter()
                .all(|caster| caster.cast != GroundCast::Silhouette)
        );
    }
    let wide = shapes().casters_of(&sprite("/post.png", Footprint::new(2, 2, FootprintAxis::X)));
    assert_eq!(
        wide.len(),
        4,
        "three strips, and the volume that no strip starts from"
    );
    assert_eq!(wide[3].crop, Some((0.0, 0.0)), "which shades no sprite");
}

#[test]
fn the_strips_of_a_drawing_cover_it_whole() {
    assert_eq!(strip_crop(0, 1, 32.0), None);
    assert_eq!(strip_crop(0, 3, 32.0), Some((f64::NEG_INFINITY, 32.0)));
    assert_eq!(strip_crop(1, 3, 32.0), Some((0.0, 32.0)));
    assert_eq!(strip_crop(2, 3, 32.0), Some((0.0, f64::INFINITY)));
    assert_eq!(strip_crop(1, 3, -32.0), Some((-32.0, 0.0)));
}

#[test]
fn a_lattice_fades_the_shadows_of_its_grid() {
    let shapes = shapes();
    let caster = shapes.casters_of(&sprite("/post.png", Footprint::default()));
    let receiver = ShadowReceiver {
        foot: (4.5, 4.5),
        ..shapes
            .receiver_of(&sprite("/post.png", Footprint::default()))
            .expect("it is known")
    };
    let parts = ShadeLatticeSpec {
        columns: 4,
        rows: 4,
        opacity: 1.0,
    };
    let light = SUN.shadow;
    let masks = &shapes.masks;
    let silhouette = |index| masks.silhouette_of(index);
    let grid = shade_grid(
        &receiver,
        &caster,
        &light,
        METRICS,
        &silhouette,
        None,
        parts,
    )
    .expect("it is in the shadow");
    assert!(lattice_of(&grid, 0.0).is_none());
    let (half, whole) = (lattice_of(&grid, 0.5), lattice_of(&grid, 1.0));
    let (half, whole) = (half.expect("half shows"), whole.expect("all shows"));
    for (row, column) in (0..=4).flat_map(|row| (0..=4).map(move |column| (row, column))) {
        let (along, down) = (column as f32 / 4.0, row as f32 / 4.0);
        let cover = grid.at(column, row);
        assert!((half.light_in(along, down) - (1.0 - cover * 0.5)).abs() < 1e-6);
        assert!((whole.light_in(along, down) - (1.0 - cover)).abs() < 1e-6);
    }
}
