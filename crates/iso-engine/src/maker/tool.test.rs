use iso_engine_core::projection::GridPoint;
use iso_engine_core::terrain::BasicMaterial;
use macroquad::prelude::{BLACK, clear_background, get_screen_data, next_frame};

use super::super::blueprints::tests::Workshop;
use super::*;
use crate::game::EngineConfig;
use crate::game::scenery::tests::at;
use crate::gpu::{GpuSuite, check};
use crate::maker::{MakerStroke, MakerTool};

fn start() -> (Engine<Workshop>, Maker<Workshop>) {
    let mut engine = Engine::new(EngineConfig::DEFAULT, Workshop).expect("valid steps");
    engine.land.make_around(at(0, 0));
    let choices = MakerChoices {
        surfaces: vec![BasicMaterial::Bare],
        tints: 2,
        tops: 2,
    };
    (engine, Maker::new(MakerConfig::DEFAULT, choices))
}

/// Where the middle of a cell of the ground is on the screen.
fn over(engine: &Engine<Workshop>, x: f64, y: f64) -> ScreenPoint {
    engine.on_screen(GridPoint { x, y }, 0.0)
}

#[test]
fn the_cell_under_the_pointer_is_the_one_that_changes() {
    let (mut engine, mut maker) = start();
    maker.editor.take(MakerTool::Raise);
    let point = over(&engine, 2.0, -3.0);
    let on_button = maker.point_at(&mut engine, point, (true, true));
    assert_eq!(on_button, Painted::Nothing);
    maker.point_at(&mut engine, point, (false, false));
    let painted = maker.point_at(&mut engine, point, (true, false));
    let (cell, what) = (at(2, -3), MakerStroke::Terrain);
    assert_eq!(painted, Painted::Changed { cell, what });
}

/// Draws the marks of `maker` on black, and says how many pixels they take.
async fn marked(engine: &Engine<Workshop>, maker: &Maker<Workshop>) -> usize {
    next_frame().await;
    clear_background(BLACK);
    maker.draw(engine);
    let shot = get_screen_data();
    shot.bytes.chunks(4).filter(|pixel| pixel[0] > 128).count()
}

async fn the_cell_in_hand_is_marked() {
    next_frame().await;
    let (mut engine, mut maker) = start();
    engine.camera.x = 4.0;
    engine.camera.y = 8.0;
    assert_eq!(maker.play(&mut engine, true), Painted::Nothing);
    let point = over(&engine, 2.0, 1.0);
    maker.point_at(&mut engine, point, (false, false));
    assert_eq!(marked(&engine, &maker).await, 0, "with free hands");
    maker.editor.take(MakerTool::Raise);
    assert!(marked(&engine, &maker).await > 50);
    maker.point_at(&mut engine, point, (false, true));
    assert_eq!(marked(&engine, &maker).await, 0, "on the interface");
}

#[test]
fn the_maker_draws() {
    GpuSuite::DEFAULT.run(
        "maker::tool::tests::the_maker_draws",
        &[("the cell in hand is marked", || {
            check(the_cell_in_hand_is_marked())
        })],
    );
}
