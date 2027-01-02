use iso_engine_core::grid::WorldCoord;
use iso_engine_core::terrain::BasicMaterial;

use super::*;
use crate::game::LandConfig;
use crate::game::scenery::tests::{Meadow, at, bench};

fn land() -> Land<Meadow> {
    let mut land = Land::new(Meadow, LandConfig::DEFAULT);
    land.make_around(at(0, 0));
    land
}

/// Makes the edit written in `json`.
fn edit(land: &mut Land<Meadow>, json: &str) -> Result<(), String> {
    let edit: SceneEdit = serde_json::from_str(json).expect("a valid edit");
    edit.apply(land)
}

#[test]
fn the_ground_goes_up_and_down_and_changes() {
    let mut land = land();
    let column = |land: &Land<Meadow>, cell: WorldCoord| {
        let column = land.column_at(cell).expect("it is made");
        (column.elevation, column.surface)
    };
    edit(&mut land, r#"{ "raise": { "at": [1, 2], "times": 3 } }"#).expect("it goes up");
    assert_eq!(column(&land, at(1, 2)), (3, BasicMaterial::Cover));
    edit(&mut land, r#"{ "lower": { "at": [1, 2] } }"#).expect("it goes down");
    edit(
        &mut land,
        r#"{ "surface": { "at": [1, 2], "material": "bare" } }"#,
    )
    .expect("it changes");
    assert_eq!(column(&land, at(1, 2)), (2, BasicMaterial::Bare));
}

#[test]
fn things_are_put_up_and_taken_away() {
    let mut land = land();
    let put = r#"{ "place": { "at": [0, 2], "blueprint": "/bench.png" } }"#;
    edit(&mut land, put).expect("there is room");
    assert_eq!(land.entity_at(at(2, 2)), Some(&bench(0, 2)));
    edit(&mut land, r#"{ "erase": { "at": [1, 2] } }"#).expect("it is there");
    assert_eq!(land.entity_at(at(2, 2)), None);
}

#[test]
fn what_cannot_be_done_says_why() {
    let mut land = land();
    let mut error = |json: &str| edit(&mut land, json).expect_err(json);
    let far = error(r#"{ "erase": { "at": [9000, 0] } }"#);
    assert_eq!(far, "the edit at [9000, 0]: the world is not made there");
    assert!(error(r#"{ "erase": { "at": [1, 1] } }"#).contains("nothing stands"));
    assert!(error(r#"{ "lower": { "at": [1, 1] } }"#).contains("elevation zero"));
    let deep = format!(
        r#"{{ "raise": {{ "at": [1, 1], "times": {} }} }}"#,
        u32::MAX
    );
    assert!(error(&deep).contains("too many"));
    let deep = format!(
        r#"{{ "lower": {{ "at": [1, 7], "times": {} }} }}"#,
        u32::MAX
    );
    assert!(error(&deep).contains("too many"));
    let unknown = error(r#"{ "place": { "at": [1, 1], "blueprint": "nothing" } }"#);
    assert!(unknown.contains("nothing called nothing"), "{unknown}");
    let over = error(r#"{ "place": { "at": [3, 0], "blueprint": "/bench.png" } }"#);
    assert!(over.contains("/post.png is in the way"), "{over}");
    let wet = error(r#"{ "place": { "at": [0, 7], "blueprint": "/post.png" } }"#);
    assert!(wet.contains("dry and level"), "{wet}");
}
