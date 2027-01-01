use iso_engine_core::grid::{CHUNK_SIZE, ChunkGrid};
use iso_engine_core::lighting::{MapArea, ShadowMap};

use super::*;

const LAYOUT: AtlasLayout = AtlasLayout::new(BakedShadowConfig::DEFAULT);

fn chunk(cx: i32, cy: i32) -> ChunkCoord {
    ChunkCoord { cx, cy }
}

fn full() -> SlotMap {
    let mut slots = SlotMap::new(LAYOUT.slots());
    for n in 0..LAYOUT.slots() as i32 {
        assert_eq!(slots.claim(chunk(n, 0)), (n as usize, None));
    }
    slots
}

/// The smallest texture a desktop or a WebGL2 browser may offer is 4096 pixels wide.
#[test]
fn the_atlas_fits_in_any_texture() {
    assert_eq!(LAYOUT.slot_texels(), (32 + 2) * 36);
    assert_eq!((LAYOUT.slots(), LAYOUT.fire_slots()), (9, 14));
    assert!(LAYOUT.height() <= 4096);
}

#[test]
fn each_slot_has_its_place() {
    let side = LAYOUT.slot_texels();
    assert_eq!(LAYOUT.slot_origin(0), (0, 0));
    assert_eq!(LAYOUT.slot_origin(1), (side, 0));
    assert_eq!(LAYOUT.slot_origin(3), (0, side));
    assert_eq!(LAYOUT.slot_origin(8), (2 * side, 2 * side));
    assert_eq!(LAYOUT.fire_origin(2), (512, 3 * side));
}

#[test]
fn a_game_sets_the_size_of_everything() {
    let config = BakedShadowConfig {
        grid: ChunkGrid::new(16).expect("a valid size"),
        pixels_per_tile: 10,
        margin: 2,
        slots_across: 4,
        ..BakedShadowConfig::DEFAULT
    };
    let layout = AtlasLayout::new(config);
    assert_eq!(layout.slot_texels(), 200);
    assert_eq!(
        (layout.slots(), layout.width(), layout.fire_slots()),
        (16, 800, 3)
    );
    assert_eq!(layout.square(chunk(1, 0), 16, 0), Some((20, 20)));
}

/// The square a column is drawn from is the one the bake laid it in.
#[test]
fn a_column_reads_where_it_was_baked() {
    let at = chunk(2, -3);
    let (x, y) = (at.cx * CHUNK_SIZE, at.cy * CHUNK_SIZE);
    let area = MapArea::around(x, y, x + CHUNK_SIZE - 1, y + CHUNK_SIZE - 1);
    let map = ShadowMap::new(area, 36);
    for (x, y) in [(x, y), (x + 7, y + 11), (x - 1, y - 1), (x + 31, y)] {
        assert_eq!(LAYOUT.square(at, x, y), map.square_of(x, y), "({x}, {y})");
    }
    assert_eq!(LAYOUT.square(at, x - 2, y), None, "past the margin");
}

#[test]
fn texture_coordinates_span_the_atlas() {
    let (width, height) = (f64::from(LAYOUT.width()), f64::from(LAYOUT.height()));
    assert_eq!(LAYOUT.uv((0, 0), (0.0, 0.0)), (0.0, 0.0));
    assert_eq!(LAYOUT.uv((0, 0), (width, height)), (1.0, 1.0));
    let (u, v) = LAYOUT.uv(LAYOUT.slot_origin(4), (0.5, 0.5));
    assert!((f64::from(u) - 1224.5 / width).abs() < 1e-7, "{u}");
    assert!((f64::from(v) - 1224.5 / height).abs() < 1e-7, "{v}");
}

#[test]
fn a_chunk_keeps_its_slot() {
    let mut slots = SlotMap::new(4);
    let (slot, _) = slots.claim(chunk(1, 1));
    assert_eq!(slots.claim(chunk(1, 1)), (slot, None));
    assert_eq!(slots.slot_of(chunk(1, 1)), Some(slot));
    assert_eq!(slots.slot_of(chunk(0, 0)), None);
}

/// The chunks on screen are touched every frame, so the one that leaves is not among them.
#[test]
fn the_chunk_wanted_longest_ago_leaves_a_full_atlas() {
    let mut slots = full();
    for n in 1..9 {
        slots.touch(chunk(n, 0));
    }
    slots.touch(chunk(50, 0));
    assert_eq!(slots.claim(chunk(99, 0)), (0, Some(chunk(0, 0))));
    assert_eq!(slots.slot_of(chunk(0, 0)), None);
}

#[test]
fn a_slot_set_free_is_taken_first() {
    let mut slots = full();
    slots.release(chunk(3, 0));
    slots.release(chunk(77, 0));
    assert_eq!(slots.claim(chunk(99, 0)), (3, None));
}
