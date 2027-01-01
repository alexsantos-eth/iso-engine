use iso_engine_core::lighting::MapArea;
use macroquad::prelude::*;

use super::*;
use crate::gpu::{GpuSuite, check};
use crate::shadows::BakedShadowConfig;
use crate::shadows::world::tests::{SMALL, chunk};

const TINY: BakedShadowConfig = BakedShadowConfig {
    pixels_per_tile: 4,
    slots_across: 1,
    ..SMALL
};

async fn maps_patches_and_fires_land_in_their_places() {
    let layout = AtlasLayout::new(TINY);
    let side = layout.slot_texels();
    let mut atlas = ShadowAtlas::new(layout);
    let mut map = ShadowMap::new(MapArea::around(0, 0, 7, 7), 4);
    assert_eq!((map.width, map.height), (side, side));
    assert_eq!(atlas.put_rows(chunk(0, 0), &map, 0, side), None);
    map.alpha.fill(255);
    atlas.put_rows(chunk(0, 0), &map, side - 4, 100);
    let patch = PatchCopy {
        x: 8,
        y: 8,
        width: 4,
        height: 4,
        alpha: vec![255; 16],
    };
    atlas.put_patch(chunk(0, 0), &patch);
    atlas.put_patch(chunk(9, 0), &patch);
    next_frame().await;
    clear_background(WHITE);
    draw_texture(atlas.texture(), 0.0, 0.0, WHITE);
    let shot = get_screen_data();
    let light = |x, y| shot.get_pixel(x, u32::from(shot.height) - 1 - y).g;
    assert!(light(10, 10) < 0.1, "the patch");
    assert!(light(20, side - 2) < 0.1, "the last rows");
    assert!(light(20, 20) > 0.9, "the rest");

    assert!(atlas.holds(chunk(0, 0)));
    let turned_out = atlas.put_rows(chunk(1, 0), &map, 0, 4);
    assert_eq!(turned_out, Some(chunk(0, 0)));
    assert_eq!(atlas.origin_of(chunk(1, 0)), Some((0, 0)));
    atlas.release(chunk(1, 0));
    assert_eq!(atlas.origin_of(chunk(1, 0)), None);
}

#[test]
fn the_atlas_keeps_what_is_sent() {
    GpuSuite::DEFAULT.run(
        "shadows::atlas::tests::the_atlas_keeps_what_is_sent",
        &[("maps, patches and fires land in their places", || {
            check(maps_patches_and_fires_land_in_their_places())
        })],
    );
}
