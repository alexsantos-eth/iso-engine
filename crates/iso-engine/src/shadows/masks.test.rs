use iso_engine_core::assets::{AssetEntry, AssetKind, MANIFEST_SCHEMA_VERSION, SpriteAnchor};
use macroquad::prelude::{BLANK, WHITE};

use super::*;

const INK: InkBox = InkBox {
    x: -0.1,
    y: -0.2,
    width: 0.2,
    height: 0.3,
};

/// A page whose left half is painted.
fn page() -> Image {
    let mut page = Image::gen_image_color(8, 8, BLANK);
    for (x, y) in (0..4).flat_map(|x| (0..8).map(move |y| (x, y))) {
        page.set_pixel(x, y, WHITE);
    }
    page
}

/// A manifest with one sprite over the whole page, drawn from a `texture` of its own if it has one.
fn manifest(source: &str, texture: Option<&str>) -> AssetManifest {
    let frame = SpriteFrame {
        x: 0,
        y: 0,
        width: 8,
        height: 8,
    };
    let entry = AssetEntry {
        id: source.to_owned(),
        kind: AssetKind::Entity,
        source: source.to_owned(),
        data_tiles: None,
        frame: Some(frame),
        frames: None,
        texture: texture.map(str::to_owned),
        texture_size: None,
        sheet: None,
        anchor: SpriteAnchor { x: 0.5, y: 1.0 },
        ink: Some(INK),
        color_variants: 0,
        sway: None,
    };
    AssetManifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        atlas: "atlas.png".to_owned(),
        atlas_size: frame,
        entries: vec![entry],
    }
}

fn cover(masks: &SilhouetteMasks, u: f64, v: f64) -> f64 {
    let index = masks.index_of("/post/block.png").expect("it is there");
    masks.silhouette_of(index).expect("it has one").at(u, v)
}

#[test]
fn a_mask_is_the_page_reduced() {
    for scale in [1, 2, MASK_SCALE] {
        let masks = SilhouetteMasks::with_scale(&page(), &manifest("/post/block.png", None), scale);
        assert!((cover(&masks, 0.1, 0.5) - 1.0).abs() < 1e-9, "{scale}");
        assert_eq!(cover(&masks, 0.95, 0.5), 0.0, "{scale}");
        assert_eq!(cover(&masks, -0.1, 0.5), 0.0, "left of the artwork");
        assert_eq!(cover(&masks, 0.5, 1.4), 0.0, "below it");
    }
}

#[test]
fn what_is_not_in_the_atlas_has_no_outline() {
    let sheet = manifest("/post/block.png", Some("post.png"));
    let masks = SilhouetteMasks::new(&page(), &sheet);
    assert_eq!(
        masks.index_of("/post/block.png"),
        None,
        "it has a texture of its own"
    );
    assert_eq!(masks.ink_of("/none.png"), None);
    assert!(masks.silhouette_of(7).is_none());

    let mut unpacked = manifest("/post/block.png", None);
    unpacked.entries[0].frame = None;
    let masks = SilhouetteMasks::new(&page(), &unpacked);
    assert_eq!(masks.index_of("/post/block.png"), None);
}

/// A game may name the drawing while the atlas holds its repaint, in another format.
#[test]
fn a_sprite_is_found_whatever_the_format_of_its_file() {
    let masks = SilhouetteMasks::new(&page(), &manifest("/post/block.png", None));
    assert_eq!(
        masks.index_of("/post/block.svg"),
        masks.index_of("/post/block.png")
    );
    assert_eq!(masks.ink_of("/post/block.svg"), Some(INK));
}
