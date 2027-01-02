use super::super::world::tests::{Table, at};
use super::*;
use crate::terrain::BasicMaterial::{Bare, Cover, Shore, Water};

const CELL: WorldCoord = at(5, 5);

/// Strokes `cell` with `change` made to a new brush.
fn stroke(
    world: &mut Table,
    cell: WorldCoord,
    change: impl FnOnce(&mut MakerBrush),
) -> MakerStroke {
    let mut brush = MakerBrush::new(Cover);
    change(&mut brush);
    apply_brush(world, &MakerConfig::DEFAULT, &brush, cell)
}

fn with(world: &mut Table, tool: MakerTool) -> MakerStroke {
    stroke(world, CELL, |brush| brush.tool = tool)
}

#[test]
fn the_ground_goes_up_and_down_between_its_limits() {
    let mut world = Table::new();
    assert_eq!(with(&mut world, MakerTool::Raise), MakerStroke::Terrain);
    assert_eq!(world.ground_at(CELL), (2, Cover));
    for _ in 0..20 {
        with(&mut world, MakerTool::Raise);
    }
    assert_eq!(world.ground_at(CELL), (8, Cover));
    assert_eq!(with(&mut world, MakerTool::Raise), MakerStroke::Nothing);
    for _ in 0..20 {
        with(&mut world, MakerTool::Lower);
    }
    assert_eq!(world.ground_at(CELL), (-3, Water));
    assert_eq!(with(&mut world, MakerTool::Lower), MakerStroke::Nothing);
}

#[test]
fn a_game_moves_the_limits_and_names_its_shore() {
    let mut world = Table::new();
    let config = MakerConfig {
        lowest: -1,
        highest: 1,
        shore: Bare,
        ..MakerConfig::DEFAULT
    };
    let mut go = |tool| {
        let brush = MakerBrush {
            tool,
            ..MakerBrush::new(Cover)
        };
        let done = apply_brush(&mut world, &config, &brush, CELL);
        (done, world.ground_at(CELL))
    };
    assert_eq!(go(MakerTool::Raise).0, MakerStroke::Nothing);
    go(MakerTool::Lower);
    assert_eq!(go(MakerTool::Lower).1, (-1, Water));
    assert_eq!(go(MakerTool::Lower).0, MakerStroke::Nothing);
    assert_eq!(go(MakerTool::Raise).1, (0, Bare));
}

#[test]
fn ground_past_a_limit_stays_and_comes_back() {
    let mut world = Table::new();
    world.edit_column(CELL, 12, Cover);
    assert_eq!(with(&mut world, MakerTool::Raise), MakerStroke::Nothing);
    with(&mut world, MakerTool::Lower);
    assert_eq!(world.ground_at(CELL), (11, Cover));
}

#[test]
fn the_ground_changes_and_water_sinks_it() {
    let mut world = Table::new();
    let mut paint = |surface| {
        let done = stroke(&mut world, CELL, |brush| {
            (brush.tool, brush.surface) = (MakerTool::Surface, surface);
        });
        (done, world.ground_at(CELL))
    };
    assert_eq!(paint(Cover).0, MakerStroke::Nothing);
    assert_eq!(paint(Bare), (MakerStroke::Terrain, (1, Bare)));
    assert_eq!(paint(Water), (MakerStroke::Terrain, (-1, Water)));
    assert_eq!(paint(Water).0, MakerStroke::Nothing);
    assert_eq!(paint(Shore), (MakerStroke::Terrain, (0, Shore)));
}

#[test]
fn a_colour_and_a_top_are_laid_once() {
    let mut world = Table::new();
    let mut lay = |tool| {
        stroke(&mut world, CELL, |brush| {
            (brush.tool, brush.tint, brush.top) = (tool, 3, None);
        })
    };
    for tool in [MakerTool::Tint, MakerTool::Top] {
        assert_eq!(lay(tool), MakerStroke::Dressing);
        assert_eq!(lay(tool), MakerStroke::Nothing);
    }
    assert_eq!(world.dressing.tint(CELL), Some(3));
    assert_eq!(world.dressing.top(CELL), Some(None));
}

#[test]
fn things_go_up_where_there_is_room_and_come_down_before_the_dressing() {
    let mut world = Table::new();
    let put = |world: &mut Table, cell| {
        stroke(world, cell, |brush| {
            (brush.tool, brush.blueprint) = (MakerTool::Place, 1);
        })
    };
    assert_eq!(put(&mut world, CELL), MakerStroke::Entities);
    assert_eq!(put(&mut world, at(6, 5)), MakerStroke::Nothing);
    world.dressing.set_tint(at(6, 5), Some(1));
    let mut erase = || stroke(&mut world, at(6, 5), |brush| brush.tool = MakerTool::Erase);
    assert_eq!(erase(), MakerStroke::Entities);
    assert_eq!(erase(), MakerStroke::Dressing);
    assert_eq!(erase(), MakerStroke::Nothing);
}

#[test]
fn nothing_happens_where_there_is_no_world() {
    let mut world = Table::new();
    for tool in MakerTool::ALL {
        let done = stroke(&mut world, at(-1, 0), |brush| brush.tool = tool);
        assert_eq!(done, MakerStroke::Nothing, "{tool:?}");
    }
    assert!(world.dressing.is_empty());
}
