use iso_engine_core::maker::{
    MakerChoices, MakerConfig, MakerEditor, MakerPointer, MakerTool, Painted,
};
use iso_engine_core::terrain::BasicMaterial;

use super::super::blueprints::tests::{Workshop, workshop};
use super::*;
use crate::game::scenery::tests::{at, bench, post};

fn editor() -> MakerEditor<Land<Workshop>> {
    let choices = MakerChoices {
        surfaces: vec![BasicMaterial::Bare],
        tints: 2,
        tops: 2,
    };
    MakerEditor::new(MakerConfig::DEFAULT, choices)
}

/// Presses `cell` with `tool` and lets go.
fn press(
    editor: &mut MakerEditor<Land<Workshop>>,
    land: &mut Land<Workshop>,
    tool: MakerTool,
    cell: WorldCoord,
) -> Painted {
    editor.take(tool);
    let pointer = MakerPointer {
        cell: Some(cell),
        down: true,
        on_interface: false,
    };
    let painted = editor.follow(land, pointer);
    editor.follow(land, MakerPointer::default());
    painted
}

#[test]
fn a_land_is_edited_and_goes_back() {
    let (mut land, mut editor) = (workshop(), editor());
    press(&mut editor, &mut land, MakerTool::Raise, at(1, 1));
    press(&mut editor, &mut land, MakerTool::Tint, at(1, 1));
    editor.brush.blueprint = 1;
    press(&mut editor, &mut land, MakerTool::Place, at(0, 2));
    press(&mut editor, &mut land, MakerTool::Erase, at(4, 0));
    assert_eq!(land.entity_at(at(2, 2)), Some(&bench(0, 2)));
    assert_eq!(land.entity_at(at(4, 0)), None);
    assert_eq!(land.dressing().tint(at(1, 1)), Some(0));

    while editor.undo(&mut land).is_some() {}
    assert_eq!(land.column_at(at(1, 1)).expect("made").elevation, 0);
    assert_eq!(land.entity_at(at(2, 2)), None);
    assert_eq!(land.entity_at(at(4, 0)), Some(&post(4, 0)));
    assert!(land.dressing().is_empty());
}

#[test]
fn blueprints_are_counted_and_turned_by_the_content() {
    let land = workshop();
    assert_eq!(land.blueprint_count(), 3);
    assert_eq!(EditableWorld::turned(&land, 2), None);
}

#[test]
fn a_chunk_that_is_not_made_is_neither_kept_nor_put_back() {
    let mut land = workshop();
    let far = ChunkCoord { cx: 900, cy: 0 };
    assert!(land.contents(far).is_none());
    let empty = PlacedChunk {
        columns: Vec::new(),
        entities: Vec::new(),
    };
    assert!(!EditableWorld::put_back(&mut land, far, empty));
}
