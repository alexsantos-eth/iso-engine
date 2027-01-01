use super::*;

const UNITS: ModelUnits = ModelUnits::DEFAULT;

const JSON: &str = r#"{
    "voxelsPerTile": 128,
    "voxelsPerBlock": 85,
    "entities": {
        "tree/oak": {
            "tiles": [1, 1, 2],
            "parts": [
                { "piece": "trunk", "at": [0, 0, 0], "sprite": "pieces/a" },
                { "piece": "crown", "at": [0, 0, 85], "sprite": "pieces/b", "shift": [64, 64], "collect": true }
            ]
        }
    },
    "looks": { "coin": { "sprite": "pieces/c" } }
}"#;

#[test]
fn reads_the_parts_of_a_model_and_the_loose_pieces() {
    let catalog = PartsCatalog::parse(JSON, UNITS).expect("a catalog");
    let oak = &catalog.entities["tree/oak"];
    assert_eq!(oak.tiles, [1, 1, 2]);
    assert_eq!(oak.parts[0].piece, "trunk");
    assert_eq!(
        (oak.parts[0].shift, oak.parts[0].collect),
        ([0.0; 2], false)
    );
    assert_eq!(
        (oak.parts[1].shift, oak.parts[1].collect),
        ([64.0; 2], true)
    );
    assert_eq!(catalog.looks["coin"].sprite, "pieces/c");
    assert_eq!(catalog.looks["coin"].shift, [0.0; 2]);
}

#[test]
fn rejects_other_units_and_other_json() {
    let halves = ModelUnits {
        per_tile: 64.0,
        ..UNITS
    };
    let wrong = PartsCatalog::parse(JSON, halves).unwrap_err();
    assert!(matches!(wrong, PartsError::Units));
    assert!(wrong.to_string().contains("do not match"));
    let wrong = PartsCatalog::parse("{}", UNITS).unwrap_err();
    assert!(matches!(wrong, PartsError::Json(_)));
    assert!(wrong.to_string().starts_with("entity parts: missing field"));
}

#[test]
fn the_models_axes_run_the_other_way_to_the_grids() {
    assert_eq!(UNITS.to_grid(64.0, 0.0), GridPoint { x: -0.0, y: -0.5 });
    assert_eq!(UNITS.to_grid(0.0, -128.0), GridPoint { x: 1.0, y: -0.0 });
}

#[test]
fn a_wide_piece_goes_back_to_the_foot_of_its_tile() {
    assert_eq!(UNITS.shift_to_grid([0.0; 2]), GridPoint { x: 0.0, y: 0.0 });
    assert_eq!(UNITS.shift_to_grid([64.0; 2]), GridPoint { x: 0.5, y: 0.5 });
}

#[test]
fn a_volume_is_drawn_from_its_far_corner() {
    assert_eq!(volume_offset([3, 2, 1]), GridPoint { x: 1.0, y: 2.0 });
    assert_eq!(volume_offset([0, 1, 1]), GridPoint { x: 0.0, y: 0.0 });
}
