use std::path::PathBuf;

use iso_engine_core::actors::FACINGS;
use iso_engine_core::assets::{
    ATLAS_PAGE_HEIGHT, ATLAS_PAGE_ROWS, ATLAS_PAGE_WIDTH, AssetEntry, AssetManifest, LiteAtlas,
    MANIFEST_SCHEMA_VERSION, TEMPLATE_BLOCK_HEIGHT, TEMPLATE_TILE_WIDTH, lighten_manifest,
    parse_sheet, template_canvas, tile_counts, validate_manifest,
};
use iso_engine_core::lighting::ShadowVolumes;

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn kit(file: &str) -> Vec<u8> {
    let path = repository().join("crates/iso-engine/examples/kit/content");
    std::fs::read(path.join(file)).expect("the kit has the file")
}

fn manifest() -> AssetManifest {
    serde_json::from_slice(&kit("assets.json")).expect("a manifest")
}

fn entry<'a>(manifest: &'a AssetManifest, id: &str) -> &'a AssetEntry {
    let mut entries = manifest.entries.iter();
    entries.find(|entry| entry.id == id).expect("the entry")
}

/// The value of `name` in the constants of the tools.
fn constant(name: &str) -> String {
    let file = repository().join("tools/iso_assets/template.py");
    let source = std::fs::read_to_string(file).expect("the constants of the tools");
    let line = source.lines().find_map(|line| {
        line.strip_prefix(name)?
            .strip_prefix(" = ")
            .map(str::to_owned)
    });
    let line = line.expect("the constant exists");
    line.split('#')
        .next()
        .expect("it has a value")
        .trim()
        .to_owned()
}

#[test]
fn both_sides_agree_on_the_format() {
    assert_eq!(constant("TILE_WIDTH"), TEMPLATE_TILE_WIDTH.to_string());
    assert_eq!(constant("BLOCK_HEIGHT"), TEMPLATE_BLOCK_HEIGHT.to_string());
    assert_eq!(constant("PAGE_WIDTH"), ATLAS_PAGE_WIDTH.to_string());
    assert_eq!(constant("PAGE_ROWS"), ATLAS_PAGE_ROWS.to_string());
    assert_eq!(
        constant("SCHEMA_VERSION"),
        MANIFEST_SCHEMA_VERSION.to_string()
    );
    assert_eq!(ATLAS_PAGE_HEIGHT, ATLAS_PAGE_ROWS + ATLAS_PAGE_ROWS / 2);
    let file = repository().join("tools/iso_assets/template.py");
    let source = std::fs::read_to_string(file).expect("the constants of the tools");
    let quoted = FACINGS.map(|facing| source.find(&format!("\"{facing}\"")).expect("the facing"));
    assert!(quoted.is_sorted(), "the facings are in the same order");
}

#[test]
fn the_manifest_is_valid_and_knows_its_footprints() {
    let manifest = manifest();
    assert_eq!(validate_manifest(&manifest), Ok(()));
    let tall = entry(&manifest, "plant_tree");
    assert_eq!(tile_counts(tall.data_tiles.as_deref()), (1, 1, 2));
    assert_eq!(template_canvas(tall.data_tiles.as_deref()).3, 1194.0);
}

#[test]
fn a_block_fills_its_tile() {
    let manifest = manifest();
    let ink = entry(&manifest, "ground_grass").ink.expect("it has ink");
    assert!((ink.x + 0.5).abs() < 0.01 && (ink.width - 1.0).abs() < 0.01);
    assert!((ink.y + ink.height - 0.25).abs() < 0.01);
}

#[test]
fn the_sheet_has_a_row_for_each_facing() {
    let manifest = manifest();
    let walk = entry(&manifest, "walker_walk");
    let sheet = walk.sheet.as_ref().expect("it is a sheet");
    assert_eq!(sheet.facings, FACINGS);
    assert_eq!(walk.frame_count(), 16 * 6);
    let grid = r#"{"frames": 6, "cell": [372, 322, 280, 310], "facings": ["east"]}"#;
    let grid = parse_sheet(grid).expect("a grid");
    assert_eq!(walk.ink, Some(grid.ink().rounded()));
}

#[test]
fn the_lite_copy_has_everything_at_half_the_size() {
    let lite: LiteAtlas = serde_json::from_slice(&kit("lite.json")).expect("a lite atlas");
    let full = manifest();
    let light = lighten_manifest(full.clone(), &lite).expect("nothing is missing");
    assert_eq!(validate_manifest(&light), Ok(()));
    for (full, light) in full.entries.iter().zip(&light.entries) {
        let (full, light) = (full.primary_frame(), light.primary_frame());
        let half = full.map(|frame| (frame.width.div_ceil(2), frame.height.div_ceil(2)));
        assert_eq!(light.map(|frame| (frame.width, frame.height)), half);
    }
}

#[test]
fn volumes_have_the_shape_of_their_models() {
    let volumes = ShadowVolumes::read(&kit("volumes.bin")).expect("volumes");
    let index = volumes
        .index_of("/assets/plant/tree.png")
        .expect("it throws a shadow");
    let (left, back, right, front) = volumes.get(index).expect("its volume").bounds;
    for side in [-left, -back, right, front] {
        assert!((0.3..0.5).contains(&side), "the crown is {side} tiles wide");
    }
    assert_eq!(volumes.index_of("/assets/ground/grass.png"), None);
}
