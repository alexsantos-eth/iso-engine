use super::super::world::tests::{Table, Thing, at};
use super::*;
use crate::terrain::BasicMaterial::{Bare, Cover};

#[test]
fn a_step_puts_back_the_chunks_it_kept() {
    let mut world = Table::new();
    world.place(0, at(1, 1));
    let mut step = MakerStep::new(&world);
    step.keep(&world, at(1, 1));
    world.edit_column(at(1, 1), 4, Bare);
    step.keep(&world, at(2, 2));
    world.edit_column(at(33, 1), 4, Bare);
    world.erase(at(1, 1));
    world.dressing.set_tint(at(1, 1), Some(1));

    let restored = step.restore(&mut world);
    assert_eq!(restored, [ChunkCoord { cx: 0, cy: 0 }]);
    assert_eq!(world.ground_at(at(1, 1)), (1, Cover));
    assert_eq!(world.ground_at(at(33, 1)), (4, Bare), "nobody kept it");
    assert_eq!(world.things, [(0, at(1, 1))]);
    assert!(world.dressing.is_empty());
}

#[test]
fn what_is_not_made_is_not_kept() {
    let mut world = Table::new();
    let mut step = MakerStep::new(&world);
    step.keep(&world, at(-1, 0));
    assert!(step.restore(&mut world).is_empty());
}

#[test]
fn a_chunk_that_left_is_not_put_back() {
    let mut world = Table::new();
    let mut step = MakerStep::new(&world);
    step.keep(&world, at(0, 0));
    world.ground.unload_chunk(ChunkCoord { cx: 0, cy: 0 });
    assert!(step.restore(&mut world).is_empty());
}

#[test]
fn the_oldest_steps_are_forgotten() {
    let mut world = Table::new();
    let mut history = History::new(2);
    assert!(history.is_empty());
    for level in 2..5 {
        let mut step = MakerStep::new(&world);
        step.keep(&world, at(0, 0));
        history.record(step);
        world.edit_column(at(0, 0), level, Cover);
    }
    assert_eq!(history.len(), 2);
    for level in [3, 2] {
        history.undo().expect("there are two").restore(&mut world);
        assert_eq!(world.ground_at(at(0, 0)).0, level);
    }
    assert!(history.undo().is_none());
}

#[test]
fn a_history_without_room_keeps_nothing() {
    let world = Table::new();
    let mut history: History<Thing> = History::new(0);
    history.record(MakerStep::new(&world));
    assert!(history.is_empty());
}
