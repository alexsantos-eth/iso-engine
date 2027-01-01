//! A landscape to fly over: seeded terrain, chunks that come and go, a camera that follows and a day that passes.
//!
//! Run it with `cargo run --example terrain`. Move with WASD or the arrow keys, zoom with the wheel and press
//! space for another world. Hold T to make time fly. Set `ISO_ENGINE_SHOT=shot.png` to save the thirtieth frame and quit.

use iso_engine::camera::CAMERA_FOLLOW_HALF_LIFE_MS;
use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;

const TILE: ProjectionConfig = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 0.0,
    origin_y: 0.0,
};

const LIMITS: CameraLimits = CameraLimits {
    min_zoom: 0.4,
    max_zoom: 2.0,
    bounds: CameraBounds {
        min_x: -4096.0,
        min_y: -4096.0,
        max_x: 4096.0,
        max_y: 4096.0,
    },
};

/// The colour the light of a phase gives to the land. The phases, their names and their light are the game's.
type Light = [f32; 3];

const fn phase(light: Light, ticks: u64, hours: u64) -> DayPhase<Light> {
    DayPhase {
        phase: light,
        ticks,
        minutes: hours * 60,
    }
}

const PHASES: [DayPhase<Light>; 4] = [
    phase([1.0, 0.86, 0.78], 300, 3),
    phase([1.0, 1.0, 1.0], 1200, 9),
    phase([1.0, 0.76, 0.6], 300, 3),
    phase([0.42, 0.5, 0.78], 600, 9),
];

/// Two minutes long. The first phase starts with the world, at six in the morning.
const DAY: DayCycle<Light> = match DayCycle::new(&PHASES, 0, 6 * 60) {
    Ok(day) => day,
    Err(_) => panic!("the phases make a day"),
};

/// The light at `tick`, which fades into the next phase instead of jumping to it.
fn light_at(tick: u64) -> mq::Color {
    const FADE: u64 = 100;
    let now = DAY.at(tick);
    let next = DAY.phase_at(tick + now.to_change);
    let left = now.to_change.min(FADE) as f32 / FADE as f32;
    let [r, g, b] = std::array::from_fn(|i| next[i] + (now.phase[i] - next[i]) * left);
    mq::Color::new(r, g, b, 1.0)
}

/// The engine's defaults make gentle land; this game wants hills, so it overrides three of them.
fn world(seed: u64) -> TerrainGenerator {
    TerrainGenerator::new(TerrainConfig {
        seed,
        max_elevation: 7,
        height_scale: 30.0,
        ..TerrainConfig::default()
    })
    .expect("a valid landscape")
}

/// Enough chunks around the camera to fill the view at its farthest zoom.
const STREAM: StreamConfig = StreamConfig {
    radii: ChunkRadii {
        load: 3,
        prefetch: 3,
        keep: 4,
    },
    discovered_per_tick: 4,
    shown_per_tick: 4,
    ..StreamConfig::DEFAULT
};

fn color(material: TerrainMaterial) -> mq::Color {
    match material {
        TerrainMaterial::Water => mq::Color::from_rgba(74, 157, 196, 255),
        TerrainMaterial::Sand => mq::Color::from_rgba(235, 213, 151, 255),
        TerrainMaterial::Ground => mq::Color::from_rgba(176, 131, 93, 255),
        TerrainMaterial::Grass => mq::Color::from_rgba(134, 185, 88, 255),
        _ => mq::Color::from_rgba(204, 196, 180, 255),
    }
}

fn darker(color: mq::Color, by: f32) -> mq::Color {
    mq::Color::new(color.r * by, color.g * by, color.b * by, 1.0)
}

fn quad(corners: [mq::Vec2; 4], color: mq::Color) {
    mq::draw_triangle(corners[0], corners[1], corners[2], color);
    mq::draw_triangle(corners[0], corners[2], corners[3], color);
}

/// Draws the top of a column and the two sides the camera sees, down to its lower neighbours.
fn draw_column(column: TerrainColumn, view: CameraTransform, light: mq::Color, drop: [i32; 2]) {
    let (x, y) = (f64::from(column.coord.x), f64::from(column.coord.y));
    let corner = |dx: f64, dy: f64, level: i32| {
        let at = project_block(
            GridPoint {
                x: x + dx,
                y: y + dy,
            },
            f64::from(level),
            TILE,
        );
        mq::vec2(
            (at.screen_x * view.scale + view.x) as f32,
            (at.screen_y * view.scale + view.y) as f32,
        )
    };
    let top = column.elevation;
    let own = color(column.surface);
    let tint = mq::Color::new(own.r * light.r, own.g * light.g, own.b * light.b, 1.0);
    let [near, left, right, far] = [
        corner(-0.5, -0.5, top),
        corner(-0.5, 0.5, top),
        corner(0.5, -0.5, top),
        corner(0.5, 0.5, top),
    ];
    if drop[0] > 0 {
        let low = top - drop[0];
        quad(
            [left, near, corner(-0.5, -0.5, low), corner(-0.5, 0.5, low)],
            darker(tint, 0.68),
        );
    }
    if drop[1] > 0 {
        let low = top - drop[1];
        quad(
            [near, right, corner(0.5, -0.5, low), corner(-0.5, -0.5, low)],
            darker(tint, 0.82),
        );
    }
    let height = 0.88 + 0.03 * top as f32;
    let tile = 0.03 * ((column.coord.x + column.coord.y) & 1) as f32;
    quad(
        [near, right, far, left],
        darker(tint, height.min(1.1) - tile),
    );
}

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: terrain".to_owned(),
        window_width: 1200,
        window_height: 760,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let mut seed = 5;
    let mut land = ChunkManager::with_config(world(seed), STREAM);
    let mut target = GridPoint { x: 0.0, y: 0.0 };
    let mut clock = WorldClock::new(DAY.ticks_per_day() / 5);
    let mut stepper = FixedStepper::new(StepperOptions::default()).expect("the defaults are valid");
    let mut camera = Camera {
        x: 0.0,
        y: 0.0,
        zoom: 0.55,
    };
    let mut frame = 0;

    loop {
        let elapsed_ms = f64::from(mq::get_frame_time()) * 1000.0;
        let held = |a, b| f64::from(u8::from(mq::is_key_down(a) || mq::is_key_down(b)));
        let right =
            held(mq::KeyCode::D, mq::KeyCode::Right) - held(mq::KeyCode::A, mq::KeyCode::Left);
        let up = held(mq::KeyCode::W, mq::KeyCode::Up) - held(mq::KeyCode::S, mq::KeyCode::Down);
        let step = elapsed_ms * 0.02;
        target.x += (up + right) * step;
        target.y += (up - right) * step;
        let speed = if mq::is_key_down(mq::KeyCode::T) {
            20
        } else {
            1
        };
        let steps = stepper.consume_frame(elapsed_ms);
        clock.advance(steps * speed).expect("the world is young");
        camera.zoom += f64::from(mq::mouse_wheel().1).clamp(-1.0, 1.0) * 0.1;
        if mq::is_key_pressed(mq::KeyCode::Space) {
            seed += 1;
            land = ChunkManager::with_config(world(seed), STREAM);
        }
        camera = follow_camera(
            camera,
            target,
            elapsed_ms,
            LIMITS,
            CAMERA_FOLLOW_HALF_LIFE_MS,
        );

        let screen = ScreenSize {
            width: f64::from(mq::screen_width()),
            height: f64::from(mq::screen_height()),
        };
        let view = camera_transform(camera, screen, TILE);
        land.set_focus(&[to_chunk_coord(WorldCoord {
            x: camera.x.round() as i32,
            y: camera.y.round() as i32,
        })]);
        land.tick();
        if let Some(far) = land.next_unload_candidate() {
            // Nothing changes in this world, so there is no need to keep what is left behind.
            let _ = land.unload_chunk(far);
        }

        let chunks: Vec<&[TerrainColumn]> = visible_chunks(camera, screen, TILE, 0.05)
            .into_iter()
            .filter(|&chunk| land.terrain().is_visible(chunk))
            .filter_map(|chunk| land.terrain().chunk(chunk))
            .collect();
        let mut columns: Vec<TerrainColumn> = chunks.concat();
        columns.sort_by_key(|column| std::cmp::Reverse(column.coord.x + column.coord.y));

        let light = light_at(clock.tick);
        mq::clear_background(mq::Color::from_rgba(37, 52, 70, 255));
        for column in columns {
            let WorldCoord { x, y } = column.coord;
            let drop_to = |x, y| column.elevation - land.content().height_at(WorldCoord { x, y });
            draw_column(column, view, light, [drop_to(x - 1, y), drop_to(x, y - 1)]);
        }
        mq::draw_text(
            format!(
                "{}   seed {seed}   {} chunks   {} fps",
                DAY.clock_time(clock.tick),
                chunks.len(),
                mq::get_fps()
            ),
            16.0,
            28.0,
            24.0,
            mq::WHITE,
        );

        frame += 1;
        if frame == 30
            && let Some(path) = &shot
        {
            mq::get_screen_data().export_png(path);
            return;
        }
        mq::next_frame().await;
    }
}
