use iso_engine_core::actors::RenderPosition;
use iso_engine_core::grid::ChunkGrid;
use iso_engine_core::terrain::BasicMaterial;

use super::super::scenery::tests::{Meadow, at};
use super::super::{ActorArt, CameraConfig, LandConfig};
use super::*;

fn engine_with(config: EngineConfig) -> Engine<Meadow> {
    let mut engine = Engine::new(config, Meadow).expect("valid steps");
    engine.screen = ScreenSize {
        width: 800.0,
        height: 600.0,
    };
    engine.land.make_around(at(0, 0));
    engine
}

fn someone(x: f64, height: f64) -> Actor<'static> {
    let at = RenderPosition {
        x,
        y: 0.0,
        elevation: 0.0,
        height,
    };
    Actor::new(ActorArt::Sprite("/hero.png"), at).followed()
}

fn close(a: ScreenPoint, b: (f64, f64)) -> bool {
    (a.x - b.0).abs() < 1e-6 && (a.y - b.1).abs() < 1e-6
}

#[test]
fn what_the_camera_looks_at_is_in_the_middle() {
    let mut engine = engine_with(EngineConfig::DEFAULT);
    let middle = (400.0, 300.0);
    assert!(close(
        engine.on_screen(GridPoint { x: 0.0, y: 0.0 }, 0.0),
        middle
    ));
    engine.camera = Camera {
        x: 7.0,
        y: -3.0,
        zoom: 1.5,
    };
    assert!(close(
        engine.on_screen(GridPoint { x: 7.0, y: -3.0 }, 0.0),
        middle
    ));
    let up = engine.on_screen(GridPoint { x: 7.0, y: -3.0 }, 1.0);
    assert!(close(up, (400.0, 300.0 - 20.0 * 1.5)));
}

#[test]
fn a_point_of_the_screen_is_over_the_cell_that_is_drawn_there() {
    let mut engine = engine_with(EngineConfig::DEFAULT);
    engine.zoom_by(1.3);
    let raised = at(2, 1);
    engine
        .land
        .edit(raised, 3, BasicMaterial::Cover)
        .expect("it is there");
    let point = |cell: WorldCoord, level| {
        let at = GridPoint {
            x: f64::from(cell.x),
            y: f64::from(cell.y),
        };
        engine.on_screen(at, level)
    };
    assert_eq!(engine.cell_under(point(at(0, 0), 0.0)), Some(at(0, 0)));
    assert_eq!(engine.cell_under(point(at(-3, 2), 0.0)), Some(at(-3, 2)));
    assert_eq!(engine.cell_under(point(at(1, 7), -1.0)), Some(at(1, 7)));
    assert_eq!(engine.cell_under(point(raised, 3.0)), Some(raised));
    let nowhere = ScreenPoint { x: 1e6, y: 0.0 };
    assert_eq!(engine.cell_under(nowhere), None);
}

#[test]
fn the_zoom_stays_within_its_limits() {
    let mut config = EngineConfig::DEFAULT;
    config.camera.limits.max_zoom = 3.0;
    let mut engine = engine_with(config);
    engine.zoom_by(2.5);
    assert_eq!(engine.camera.zoom, 2.5);
    engine.zoom_by(9.0);
    assert_eq!(engine.camera.zoom, 3.0);
    engine.zoom_by(0.0);
    assert_eq!(engine.camera.zoom, config.camera.limits.min_zoom);
}

#[test]
fn the_camera_starts_on_who_it_follows_and_then_goes_after_them() {
    let mut engine = engine_with(EngineConfig::DEFAULT);
    engine.follow(&[someone(5.0, 0.0)], 16.0);
    assert_eq!((engine.camera.x, engine.camera.y), (5.0, 0.0));
    let half_life = engine.config().camera.follow_half_life_ms;
    engine.follow(&[someone(7.0, 0.0)], half_life);
    assert!((engine.camera.x - 6.0).abs() < 1e-6, "{}", engine.camera.x);
}

#[test]
fn the_world_comes_with_whoever_is_followed() {
    let mut engine = engine_with(EngineConfig::DEFAULT);
    engine.follow(&[someone(2000.0, 0.0)], 16.0);
    let home = engine.land.chunks().grid().chunk_of(at(2000, 0));
    assert_eq!(engine.land.chunks().focus(), [home]);

    let mut alone = engine_with(EngineConfig::DEFAULT);
    alone.camera.x = -2000.0;
    alone.follow(&[], 16.0);
    let home = alone.land.chunks().grid().chunk_of(at(-2000, 0));
    assert_eq!(alone.land.chunks().focus(), [home]);
}

#[test]
fn things_are_heard_from_where_the_player_is() {
    let mut engine = engine_with(EngineConfig::DEFAULT);
    engine.follow(&[someone(3.0, 0.0)], 16.0);
    assert_eq!(engine.listener(), GridPoint { x: 3.0, y: 0.0 });
    assert_eq!(engine.loudness(GridPoint { x: 3.0, y: 1.0 }), 1.0);
    assert_eq!(engine.loudness(GridPoint { x: 300.0, y: 0.0 }), 0.0);
    let waves = engine.loudness_of(|column| column.surface == BasicMaterial::Water);
    assert_eq!(waves, engine.config().hearing.gain(6.0));
    assert!(waves > 0.0);
    assert_eq!(engine.loudness_of(|column| column.elevation > 50), 0.0);
}

#[test]
fn lights_just_off_the_screen_count() {
    let engine = engine_with(EngineConfig::DEFAULT);
    let (shown, lit) = (engine.shown(), engine.lit_chunks());
    assert!(shown.iter().all(|chunk| lit.contains(chunk)));
    let mut config = EngineConfig::DEFAULT;
    config.lamps.margin = 40.0;
    assert!(engine_with(config).lit_chunks().len() > shown.len());
}

#[test]
fn only_chunks_on_screen_are_shown() {
    let mut engine = engine_with(EngineConfig::DEFAULT);
    let shown = engine.shown();
    assert!(shown.contains(&ChunkCoord { cx: 0, cy: 0 }));
    assert!(shown.len() < engine.land.chunks().terrain().discovered_chunks().len());
    engine.camera.x = 9000.0;
    assert!(engine.shown().is_empty(), "nothing is made there yet");
}

#[test]
fn a_game_configures_everything_in_one_place() {
    let mut config = EngineConfig {
        camera: CameraConfig {
            zoom: 1.5,
            ..CameraConfig::DEFAULT
        },
        land: LandConfig::DEFAULT,
        ..EngineConfig::DEFAULT
    };
    config.land.stream.grid = ChunkGrid::new(16).expect("a valid size");
    let engine = engine_with(config);
    assert_eq!(engine.camera.zoom, 1.5);
    assert_eq!(
        engine.config().shadows.grid.size(),
        16,
        "shadows go by the same chunks"
    );
    assert_eq!(engine.screen().width, 800.0);

    config.grade.lights.side = 32;
    let engine = engine_with(config);
    assert_eq!(
        engine.config().scene.lights.side,
        32,
        "one map for both shaders"
    );

    config.time.step_ms = 0.0;
    assert!(Engine::new(config, Meadow).is_err());
}
