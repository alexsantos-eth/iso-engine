use super::super::world::tests::{Table, Thing, at};
use super::*;
use crate::terrain::BasicMaterial::{Bare, Cover, Road, Water};

const HOME: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };
const NEXT: ChunkCoord = ChunkCoord { cx: 1, cy: 0 };

fn editor() -> MakerEditor<Thing> {
    let choices = MakerChoices {
        surfaces: vec![Bare, Cover, Road],
        tints: 3,
        tops: 2,
    };
    MakerEditor::new(MakerConfig::DEFAULT, choices)
}

const fn held(x: i32, y: i32) -> MakerPointer {
    MakerPointer {
        cell: Some(at(x, y)),
        down: true,
        on_interface: false,
    }
}

const UP: MakerPointer = MakerPointer {
    cell: None,
    down: false,
    on_interface: false,
};

#[test]
fn free_hands_paint_nothing_even_if_they_take_a_tool_while_pressed() {
    let (mut world, mut editor) = (Table::new(), editor());
    assert_eq!(editor.follow(&mut world, held(1, 1)), Painted::Nothing);
    editor.take(MakerTool::Raise);
    assert_eq!(editor.follow(&mut world, held(1, 1)), Painted::Nothing);
    editor.follow(&mut world, UP);
    let painted = editor.follow(&mut world, held(1, 1));
    let what = MakerStroke::Terrain;
    assert_eq!(
        painted,
        Painted::Changed {
            cell: at(1, 1),
            what
        }
    );
}

#[test]
fn a_held_press_strokes_each_cell_once() {
    let (mut world, mut editor) = (Table::new(), editor());
    editor.take(MakerTool::Raise);
    for x in [1, 1, 2, 2, 3] {
        editor.follow(&mut world, held(x, 1));
    }
    for x in 1..=3 {
        assert_eq!(world.ground_at(at(x, 1)).0, 2);
    }
    assert_eq!(editor.hovered(), Some(at(3, 1)));
}

#[test]
fn a_whole_drag_is_taken_back_at_once_in_every_chunk() {
    let (mut world, mut editor) = (Table::new(), editor());
    editor.take(MakerTool::Raise);
    for x in 30..34 {
        editor.follow(&mut world, held(x, 1));
    }
    assert_eq!(editor.undo_count(), 0, "the stroke goes on");
    assert_eq!(editor.undo(&mut world), Some(vec![HOME, NEXT]));
    for x in 30..34 {
        assert_eq!(world.ground_at(at(x, 1)).0, 1);
    }
    assert_eq!(editor.undo(&mut world), None);
}

#[test]
fn a_press_that_changes_nothing_is_not_a_step() {
    let (mut world, mut editor) = (Table::new(), editor());
    editor.take(MakerTool::Erase);
    assert_eq!(editor.follow(&mut world, held(1, 1)), Painted::Nothing);
    editor.follow(&mut world, UP);
    assert_eq!(editor.undo_count(), 0);
}

#[test]
fn a_press_on_the_interface_stays_there() {
    let (mut world, mut editor) = (Table::new(), editor());
    editor.take(MakerTool::Raise);
    let on_button = MakerPointer {
        on_interface: true,
        ..held(1, 1)
    };
    editor.follow(&mut world, on_button);
    assert_eq!(editor.hovered(), None);
    assert_eq!(editor.follow(&mut world, held(2, 1)), Painted::Nothing);
    editor.follow(&mut world, UP);
    editor.follow(&mut world, held(3, 1));
    assert_eq!(editor.follow(&mut world, on_button), Painted::Nothing);
    editor.follow(&mut world, held(4, 1));
    assert_eq!(world.ground_at(at(1, 1)).0, 1);
    assert_eq!(world.ground_at(at(4, 1)).0, 2, "the stroke goes on");
}

#[test]
fn an_editor_of_one_chunk_leaves_the_others_alone() {
    let (mut world, editor) = (Table::new(), editor());
    let mut editor = editor.within(HOME);
    world.place(1, at(31, 1));
    world.place(0, at(34, 1));
    editor.take(MakerTool::Raise);
    assert_eq!(editor.follow(&mut world, held(32, 1)), Painted::Outside);
    assert_eq!(world.ground_at(at(32, 1)).0, 1);
    editor.only = Some(NEXT);
    editor.take(MakerTool::Erase);
    assert_eq!(editor.follow(&mut world, held(32, 1)), Painted::Outside);
    editor.follow(&mut world, held(34, 1));
    assert_eq!(world.things, [(1, at(31, 1))]);
}

#[test]
fn what_is_erased_comes_back_though_its_anchor_is_in_another_chunk() {
    let (mut world, mut editor) = (Table::new(), editor());
    world.place(1, at(31, 1));
    editor.take(MakerTool::Erase);
    editor.follow(&mut world, held(32, 1));
    assert!(world.things.is_empty());
    editor.undo(&mut world);
    assert_eq!(world.things, [(1, at(31, 1))]);
}

#[test]
fn a_change_of_the_game_can_be_taken_back_too() {
    let (mut world, mut editor) = (Table::new(), editor());
    let mut step = MakerStep::new(&world);
    step.keep(&world, at(0, 0));
    world.place(0, at(0, 0));
    editor.remember(step);
    assert!(editor.obey(MakerCommand::Undo, &mut world));
    assert!(world.things.is_empty());
    assert!(!editor.obey(MakerCommand::Undo, &mut world));
}

#[test]
fn commands_take_tools_and_put_them_down() {
    let (mut world, mut editor) = (Table::new(), editor());
    assert!(editor.obey(MakerCommand::Take(MakerTool::Tint), &mut world));
    assert_eq!((editor.brush.tool, editor.armed), (MakerTool::Tint, true));
    assert!(editor.obey(MakerCommand::PutDown, &mut world));
    assert!(!editor.obey(MakerCommand::PutDown, &mut world));
}

#[test]
fn commands_go_round_every_choice() {
    use MakerCommand::*;
    let (mut world, mut editor) = (Table::new(), editor());
    let mut round = |command, read: fn(&MakerBrush) -> usize| {
        let steps = [(); 4].map(|()| {
            editor.obey(command, &mut world);
            read(&editor.brush)
        });
        steps.to_vec()
    };
    assert_eq!(round(NextTint, |it| it.tint), [1, 2, 0, 1]);
    assert_eq!(round(PreviousTint, |it| it.tint), [0, 2, 1, 0]);
    let top = |it: &MakerBrush| it.top.unwrap_or(9);
    assert_eq!(round(NextTop, top), [0, 1, 9, 0]);
    assert_eq!(round(PreviousTop, top), [9, 1, 0, 9]);
    assert_eq!(round(NextBlueprint, |it| it.blueprint), [1, 2, 0, 1]);
    assert_eq!(round(PreviousBlueprint, |it| it.blueprint), [0, 2, 1, 0]);
    let surface = |it: &MakerBrush| it.surface as usize;
    let (bare, cover, road) = (Bare as usize, Cover as usize, Road as usize);
    assert_eq!(round(NextSurface, surface), [cover, road, bare, cover]);
    assert_eq!(round(PreviousSurface, surface), [bare, road, cover, bare]);
}

#[test]
fn only_what_has_another_side_turns() {
    let (mut world, mut editor) = (Table::new(), editor());
    assert!(!editor.obey(MakerCommand::Turn, &mut world));
    editor.brush.blueprint = 1;
    assert!(editor.obey(MakerCommand::Turn, &mut world));
    assert_eq!(editor.brush.blueprint, 2);
}

#[test]
fn with_nothing_to_choose_from_the_brush_stays() {
    let mut world = Table::new();
    let choices = MakerChoices {
        surfaces: Vec::new(),
        tints: 0,
        tops: 0,
    };
    let mut editor: MakerEditor<Thing> = MakerEditor::new(MakerConfig::DEFAULT, choices);
    assert_eq!(editor.config(), &MakerConfig::DEFAULT);
    editor.brush.surface = Water;
    for command in [
        MakerCommand::NextSurface,
        MakerCommand::PreviousTint,
        MakerCommand::NextTop,
    ] {
        assert!(!editor.obey(command, &mut world), "{command:?}");
    }
}
