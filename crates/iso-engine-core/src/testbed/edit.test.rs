use super::*;

fn read(json: &str) -> Result<SceneEdit, String> {
    serde_json::from_str(json).map_err(|error| error.to_string())
}

#[test]
fn every_edit_says_its_cell() {
    let edits = [
        r#"{ "raise": { "at": [1, -2] } }"#,
        r#"{ "lower": { "at": [1, -2], "times": 3 } }"#,
        r#"{ "surface": { "at": [1, -2], "material": "road" } }"#,
        r#"{ "place": { "at": [1, -2], "blueprint": "lamp" } }"#,
        r#"{ "erase": { "at": [1, -2] } }"#,
    ];
    for json in edits {
        let edit = read(json).expect(json);
        assert_eq!(edit.cell(), WorldCoord { x: 1, y: -2 }, "{json}");
    }
}

#[test]
fn the_ground_moves_one_block_unless_it_says_more() {
    let times = |json| match read(json) {
        Ok(SceneEdit::Raise { times, .. } | SceneEdit::Lower { times, .. }) => times.get(),
        other => panic!("{other:?}"),
    };
    assert_eq!(times(r#"{ "raise": { "at": [0, 0] } }"#), 1);
    assert_eq!(times(r#"{ "lower": { "at": [0, 0], "times": 4 } }"#), 4);
    assert!(read(r#"{ "raise": { "at": [0, 0], "times": 0 } }"#).is_err());
}
