use super::*;
use crate::assets::{ATLAS_PAGE_ROWS, validate_manifest};

/// A tree in the atlas and a two-pose crab sheet, with the half-size artwork of both.
fn fixture() -> (AssetManifest, LiteAtlas) {
    let full = r#"{
        "schemaVersion": 2,
        "atlas": "atlas.png",
        "atlasSize": { "width": 4096, "height": 64 },
        "entries": [
            { "id": "tree", "kind": "entity", "source": "/tree.png",
              "frame": { "x": 0, "y": 0, "width": 33, "height": 64 },
              "anchor": { "x": 0.5, "y": 1.0 } },
            { "id": "crab", "kind": "entity", "source": "/crab.png",
              "frames": [
                  { "x": 0, "y": 0, "width": 20, "height": 10 },
                  { "x": 20, "y": 0, "width": 20, "height": 10 }
              ],
              "texture": "crab.png",
              "textureSize": { "width": 40, "height": 10 },
              "sheet": { "columns": 2, "rows": 1, "facings": ["east"] },
              "anchor": { "x": 0.5, "y": 1.0 } }
        ]
    }"#;
    let lite = r#"{
        "atlas": "atlas.lite.png",
        "height": 32,
        "frames": { "tree": [0, 0, 17, 32] },
        "sheets": { "crab": { "texture": "crab.lite.png", "cell": [10, 5] } }
    }"#;
    (
        serde_json::from_str(full).expect("the manifest is valid JSON"),
        serde_json::from_str(lite).expect("the lite atlas is valid JSON"),
    )
}

#[test]
fn a_phone_always_takes_the_lite_artwork() {
    assert!(wants_lite_atlas(true, 100, 16384));
}

#[test]
fn a_desktop_keeps_the_full_artwork_while_its_gpu_draws_it_in_one_batch() {
    let four_pages = ATLAS_PAGE_ROWS * 4;

    assert!(!wants_lite_atlas(false, 100, 4096));
    assert!(!wants_lite_atlas(false, four_pages, 8192));
    assert!(wants_lite_atlas(false, four_pages, 4096));
    assert!(wants_lite_atlas(false, four_pages + 1, 8192));
}

#[test]
fn every_frame_moves_to_its_half_size_copy() {
    let (full, lite) = fixture();

    let light = lighten_manifest(full.clone(), &lite).expect("the lite atlas holds everything");

    validate_manifest(&light).expect("the lightened manifest validates");
    assert_eq!(light.atlas, "atlas.lite.png");
    assert_eq!(light.atlas_size.height, 32);
    for (small, large) in light.entries.iter().zip(&full.entries) {
        let (half, whole) = (
            small.primary_frame().unwrap(),
            large.primary_frame().unwrap(),
        );
        assert_eq!(half.width, whole.width.div_ceil(2), "{}", small.id);
        assert_eq!(half.height, whole.height.div_ceil(2), "{}", small.id);
        assert_eq!(small.frame_count(), large.frame_count());
    }
    assert_eq!(light.entries[1].texture.as_deref(), Some("crab.lite.png"));
}

#[test]
fn artwork_the_lite_atlas_lacks_is_named() {
    let (full, mut lite) = fixture();
    lite.frames.clear();
    assert_eq!(
        lighten_manifest(full, &lite),
        Err("tree".to_owned()),
        "a still sprite"
    );

    let (full, mut lite) = fixture();
    lite.sheets.clear();
    assert_eq!(
        lighten_manifest(full, &lite),
        Err("crab".to_owned()),
        "a sheet of poses"
    );
}
