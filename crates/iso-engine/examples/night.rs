//! A night in the hills: the colour of each hour, campfires that light the ground and a lens that blurs what is far.
//!
//! Run it with `cargo run --example night`. Move with WASD or the arrow keys, press space for the next phase of the day
//! and hold M to blur everything, as behind a menu. Set `ISO_ENGINE_SHOT=shot.png` to save the thirtieth frame and quit.

use iso_engine::camera::CAMERA_FOLLOW_HALF_LIFE_MS;
use iso_engine::lights::{LampConfig, LampSpot, LightMap, LightView, night_share};
use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;
use iso_engine::presentation::{
    BlurFade, DepthFrame, DepthMap, DepthMaterial, FrameLook, GradeConfig, GradeMaterial,
    GradeTransition, LensConfig, PhaseGrade, SceneTarget, ScreenEffect,
};

mod land;
use land::{LIMITS, TILE, draw_column};

/// A phase whose light is `tint` and whose far land fades into `haze`.
const fn phase(tint: [f32; 3], saturation: f32, haze: [f32; 4]) -> PhaseGrade {
    PhaseGrade {
        tint: mq::Color::new(tint[0], tint[1], tint[2], 1.0),
        saturation,
        haze: mq::Color::new(haze[0], haze[1], haze[2], haze[3]),
        ..PhaseGrade::NEUTRAL
    }
}

const DUSK: PhaseGrade = phase([0.62, 0.56, 0.82], 0.92, [0.36, 0.34, 0.58, 0.3]);
const NIGHT: PhaseGrade = phase([0.32, 0.42, 0.74], 0.75, [0.07, 0.11, 0.24, 0.32]);

/// The game's phases, from the night the example starts in.
const PHASES: [PhaseGrade; 4] = [
    NIGHT,
    phase([1.0, 0.86, 0.7], 1.0, [1.0, 0.84, 0.74, 0.34]),
    phase([1.0, 1.0, 1.0], 1.0, [0.78, 0.88, 1.0, 0.26]),
    DUSK,
];

/// The engine's look, through a lens with darker corners.
const LOOK: GradeConfig = GradeConfig {
    lens: LensConfig {
        vignette: 0.25,
        ..LensConfig::DEFAULT
    },
    ..GradeConfig::DEFAULT
};

const LAMPS: LampConfig = LampConfig {
    max: 16,
    ..LampConfig::DEFAULT
};

/// Whether there is a campfire on this column of dry land.
fn has_fire(column: &TerrainColumn) -> bool {
    let WorldCoord { x, y } = column.coord;
    (x * 5 + y * 11).rem_euclid(67) == 1 && column.surface != TerrainMaterial::Water
}

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: night".to_owned(),
        window_width: 1200,
        window_height: 760,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let land = TerrainGenerator::new(TerrainConfig {
        seed: 5,
        height_scale: 30.0,
        ..TerrainConfig::default()
    })
    .expect("a valid landscape");

    let (width, height) = (mq::screen_width(), mq::screen_height());
    let mut scene = SceneTarget::new(width, height);
    let mut depth = DepthMap::new(width, height);
    let mut lights = LightMap::new();
    // A game without its shaders still works, only plainer.
    let last_pass = GradeMaterial::load(LOOK, &ScreenEffect::default())
        .inspect_err(|error| eprintln!("{error}"))
        .ok();
    let depth_pass = DepthMaterial::load().ok();

    let mut now = 0;
    let mut colour = GradeTransition::new(PHASES[now]);
    let mut blur = 0.0;
    let mut target = GridPoint { x: 0.0, y: 0.0 };
    let mut camera = Camera {
        x: 0.0,
        y: 0.0,
        zoom: 1.0,
    };
    let mut frame = 0;

    loop {
        let elapsed_ms = f64::from(mq::get_frame_time()) * 1000.0;
        let held = |a, b| f64::from(u8::from(mq::is_key_down(a) || mq::is_key_down(b)));
        let right =
            held(mq::KeyCode::D, mq::KeyCode::Right) - held(mq::KeyCode::A, mq::KeyCode::Left);
        let up = held(mq::KeyCode::W, mq::KeyCode::Up) - held(mq::KeyCode::S, mq::KeyCode::Down);
        target.x += (up + right) * elapsed_ms * 0.008;
        target.y += (up - right) * elapsed_ms * 0.008;
        camera = follow_camera(
            camera,
            target,
            elapsed_ms,
            LIMITS,
            CAMERA_FOLLOW_HALF_LIFE_MS,
        );
        if mq::is_key_pressed(mq::KeyCode::Space) {
            now = (now + 1) % PHASES.len();
            colour.set_target(PHASES[now]);
        }
        let grade = colour.advance((elapsed_ms / 1000.0) as f32);
        blur = BlurFade::DEFAULT.step(blur, mq::is_key_down(mq::KeyCode::M), elapsed_ms);

        let (width, height) = (mq::screen_width(), mq::screen_height());
        let screen = ScreenSize {
            width: f64::from(width),
            height: f64::from(height),
        };
        let view = camera_transform(camera, screen, TILE);
        // The same projection as the land's, in pixels of the screen.
        let on_screen = ProjectionConfig {
            tile_width: TILE.tile_width * view.scale,
            tile_height: TILE.tile_height * view.scale,
            elevation_step: TILE.elevation_step.map(|step| step * view.scale),
            origin_x: view.x,
            origin_y: view.y,
        };

        // 1. The world, on a texture.
        scene.resize(width, height);
        scene.begin();
        mq::clear_background(mq::Color::from_rgba(37, 52, 70, 255));
        let (centre_x, centre_y) = (camera.x.round() as i32, camera.y.round() as i32);
        let mut columns: Vec<TerrainColumn> = (-28..=28)
            .flat_map(|dx| (-28..=28).map(move |dy| (centre_x + dx, centre_y + dy)))
            .map(|(x, y)| land.column_at(WorldCoord { x, y }))
            .collect();
        columns.sort_by_key(|column| std::cmp::Reverse(column.coord.x + column.coord.y));
        let mut fires = Vec::new();
        for column in columns {
            let WorldCoord { x, y } = column.coord;
            let drop_to = |x, y| column.elevation - land.height_at(WorldCoord { x, y });
            draw_column(
                column,
                view,
                mq::WHITE,
                [drop_to(x - 1, y), drop_to(x, y - 1)],
            );
            if has_fire(&column) {
                let (ground, middle) = (
                    f64::from(column.elevation),
                    GridPoint {
                        x: f64::from(x),
                        y: f64::from(y),
                    },
                );
                let at = project_block(middle, ground + 0.15, on_screen);
                let (at, size) = (
                    mq::vec2(at.screen_x as f32, at.screen_y as f32),
                    (4.0 * view.scale) as f32,
                );
                mq::draw_circle(at.x, at.y, size, mq::Color::from_rgba(255, 140, 50, 255));
                mq::draw_circle(
                    at.x,
                    at.y - size * 0.6,
                    size * 0.6,
                    mq::Color::from_rgba(255, 220, 120, 255),
                );
                fires.push(LampSpot {
                    x: middle.x,
                    y: middle.y,
                    ground,
                    light: 1.0,
                    steady: false,
                    cold: false,
                });
            }
        }

        // 2. An empty depth map: each pixel is as far as its height on the screen says.
        depth.resize(width, height);
        let focus = DepthFrame::new(
            ProjectionConfig {
                origin_y: screen.height * 0.55,
                ..on_screen
            },
            0.0,
            height,
            GridPoint { x: 0.0, y: 0.0 },
        );
        if let Some(pass) = &depth_pass {
            depth.begin(pass, &focus);
            depth.end();
        }

        // 3. The light of the fires.
        let response = LAMPS.response(&grade);
        let time_ms = mq::get_time() * 1000.0;
        let lamps = LAMPS.lamps(&fires, time_ms, on_screen, response, (width, height));
        let light_view = LightView {
            screen: (width, height),
            tile: (on_screen.tile_width as f32, on_screen.tile_height as f32),
        };
        lights.paint_glow(&lamps, &[], light_view, response);

        // 4. All of it together, on the screen, and the interface on top.
        scene.present(
            last_pass.as_ref(),
            &FrameLook {
                grade,
                night: night_share(&grade, &DUSK, &NIGHT),
                depth: depth_pass.is_some().then_some((&depth, &focus)),
                lamps: (!lamps.is_empty()).then_some(&lights),
                blur,
                ..FrameLook::default()
            },
        );
        mq::draw_text(
            "WASD to move, space for the next phase, M to blur",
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
