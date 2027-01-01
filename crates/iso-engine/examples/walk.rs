//! Someone to walk around with: running, jumping, climbing ledges, bumping into pillars and scaring the hens.
//!
//! Run it with `cargo run --example walk`. Move with WASD or the arrow keys, run with shift and jump with space, twice
//! for a higher one. Set `ISO_ENGINE_SHOT=shot.png` to save the thirtieth frame and quit.

use iso_engine::actors::{BodyConfig, elevation_at};
use iso_engine::camera::CAMERA_FOLLOW_HALF_LIFE_MS;
use iso_engine::creatures::FleeConfig;
use iso_engine::grid::chunks_around;
use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;

mod land;
use land::{LIMITS, TILE, darker, draw_column, quad};

/// The engine's own actor, in better shape: it pulls itself up ledges and jumps higher.
const HERO: WalkerConfig = WalkerConfig {
    body: BodyConfig {
        climbs_ledges: true,
        ..BodyConfig::DEFAULT
    },
    jump: JumpConfig {
        height: 1.1,
        ..JumpConfig::DEFAULT
    },
    ..WalkerConfig::DEFAULT
};

/// Side and height of the pillars.
const PILLAR: (f64, f64) = (0.5, 1.5);

/// The animals of this land: hens that stroll over the grass and run away from whoever runs at them.
#[derive(Clone, Copy)]
struct Hen;

impl Species for Hen {
    fn wander(&self) -> WanderConfig {
        WanderConfig {
            speed: 0.9,
            flee: Some(FleeConfig::DEFAULT),
            ..WanderConfig::DEFAULT
        }
    }

    fn body(&self) -> (f64, f64) {
        (0.3, 0.3)
    }

    fn looks(&self) -> LookRule {
        LookRule {
            tints: &[0xf4_ec_e0, 0xb0_6a_3c],
            scale: (0.8, 1.2),
        }
    }
}

/// How many hens each chunk has.
const HENS: BirthRule = BirthRule {
    label: "hens",
    per_chunk: 8,
    chance: 0.5,
    ..BirthRule::DEFAULT
};

/// The land, with a pillar here and there.
struct Land(TerrainGenerator);

impl Land {
    fn has_pillar(&self, x: i32, y: i32) -> bool {
        (x * 7 + y * 13).rem_euclid(41) == 5
            && self.0.column_at(WorldCoord { x, y }).surface != TerrainMaterial::Water
    }
}

impl Ground for Land {
    fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn> {
        Some(self.0.column_at(WorldCoord { x, y }))
    }

    fn obstacles_at(&self, x: i32, y: i32) -> Vec<Obstacle> {
        let pillar = Obstacle {
            side: Some(PILLAR.0),
            height: Some(PILLAR.1),
            ..Obstacle::WALL
        };
        self.has_pillar(x, y)
            .then_some(pillar)
            .into_iter()
            .collect()
    }
}

/// Draws a box standing at `at`, with its base at the level `base`.
fn draw_box(
    at: GridPoint,
    base: f64,
    (side, height): (f64, f64),
    view: CameraTransform,
    color: mq::Color,
) {
    let corner = |dx: f64, dy: f64, level: f64| {
        let point = GridPoint {
            x: at.x + dx * side / 2.0,
            y: at.y + dy * side / 2.0,
        };
        let on = project_block(point, level, TILE);
        mq::vec2(
            (on.screen_x * view.scale + view.x) as f32,
            (on.screen_y * view.scale + view.y) as f32,
        )
    };
    let top = base + height;
    let (near, left, right) = (
        corner(-1.0, -1.0, top),
        corner(-1.0, 1.0, top),
        corner(1.0, -1.0, top),
    );
    let low = corner(-1.0, -1.0, base);
    quad(
        [left, near, low, corner(-1.0, 1.0, base)],
        darker(color, 0.68),
    );
    quad(
        [near, right, corner(1.0, -1.0, base), low],
        darker(color, 0.82),
    );
    quad([near, right, corner(1.0, 1.0, top), left], color);
}

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: walk".to_owned(),
        window_width: 1200,
        window_height: 760,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let config = TerrainConfig {
        seed: 5,
        height_scale: 30.0,
        ..TerrainConfig::default()
    };
    let land = Land(TerrainGenerator::new(config).expect("a valid landscape"));
    let start = HERO
        .body
        .find_spawn(&land, GridPoint { x: 0.0, y: 0.0 }, 64);
    let mut hero = HERO.spawn(
        &land,
        GridPoint {
            x: start.x,
            y: start.y,
        },
    );
    let mut stepper = FixedStepper::new(StepperOptions::default()).expect("the defaults are valid");
    let mut focus = CameraFocus::new(&hero.render_position(1.0));
    let start = focus.ground(&hero.render_position(1.0), TILE);
    let mut camera = Camera {
        x: start.x,
        y: start.y,
        zoom: 1.0,
    };
    let mut hens = Crowd::default();
    let mut frame = 0;

    loop {
        let elapsed_ms = f64::from(mq::get_frame_time()) * 1000.0;
        let held = |a, b| mq::is_key_down(a) || mq::is_key_down(b);
        hero.walk = ScreenDirections {
            up: held(mq::KeyCode::W, mq::KeyCode::Up),
            down: held(mq::KeyCode::S, mq::KeyCode::Down),
            left: held(mq::KeyCode::A, mq::KeyCode::Left),
            right: held(mq::KeyCode::D, mq::KeyCode::Right),
        }
        .on_ground();
        hero.running = held(mq::KeyCode::LeftShift, mq::KeyCode::RightShift);
        hero.jump_held = mq::is_key_down(mq::KeyCode::Space);
        if mq::is_key_pressed(mq::KeyCode::Space) {
            HERO.jump(&mut hero);
        }
        let steps = stepper.consume_frame(elapsed_ms);
        HERO.step(&mut hero, &land, &mut NoMoves, steps as u32);

        // The hens of the chunks around live their own life, make way for the hero and fear it when it runs.
        let cell = WorldCoord {
            x: hero.x.round() as i32,
            y: hero.y.round() as i32,
        };
        hens.sync(&chunks_around(to_chunk_coord(cell), 1), |chunk| {
            HENS.births(config.seed, chunk, &land, Hen, |_, column| {
                column.surface == TerrainMaterial::Grass
            })
        });
        hens.set_threat(hero.running.then_some(cell));
        hens.set_presser(Some(Presser {
            at: GridPoint {
                x: hero.x,
                y: hero.y,
            },
            feet: hero.elevation + hero.height,
            radius: HERO.body.radius,
        }));
        hens.step(&land, |taken| taken == cell, steps as u32);

        // The rules run twenty times a second. Between two ticks, the actor says where to draw it.
        let alpha = stepper.interpolation_alpha();
        let at = hero.render_position(alpha);
        let feet = GridPoint { x: at.x, y: at.y };
        // The camera rises with the land and with a climb, and stays still during a jump.
        focus.advance(&at, hero.ledge_progress(alpha).is_some(), elapsed_ms);
        let target = focus.ground(&at, TILE);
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

        mq::clear_background(mq::Color::from_rgba(37, 52, 70, 255));
        let (centre_x, centre_y) = (camera.x.round() as i32, camera.y.round() as i32);
        let mut cells: Vec<(i32, i32)> = (-26..=26)
            .flat_map(|dx| (-26..=26).map(move |dy| (centre_x + dx, centre_y + dy)))
            .collect();
        cells.sort_by_key(|(x, y)| std::cmp::Reverse(x + y));
        let own = (at.x.round() as i32, at.y.round() as i32);
        for (x, y) in cells {
            let column = land.0.column_at(WorldCoord { x, y });
            let drop_to = |x, y| column.elevation - land.0.height_at(WorldCoord { x, y });
            let drop = [drop_to(x - 1, y), drop_to(x, y - 1)];
            draw_column(column, view, mq::WHITE, drop);
            if land.has_pillar(x, y) {
                let middle = GridPoint {
                    x: f64::from(x),
                    y: f64::from(y),
                };
                let base = elevation_at(&land, middle);
                draw_box(
                    middle,
                    base,
                    PILLAR,
                    view,
                    mq::Color::from_rgba(190, 184, 176, 255),
                );
            }
            for hen in hens.iter() {
                let pose = hen.render_pose(alpha);
                if (pose.x.round() as i32, pose.y.round() as i32) != (x, y) {
                    continue;
                }
                let middle = GridPoint {
                    x: pose.x,
                    y: pose.y,
                };
                let body = hen.body();
                draw_box(
                    middle,
                    pose.elevation + pose.height,
                    (body.side, body.height),
                    view,
                    mq::Color::from_hex(hen.look().tint),
                );
            }
            if (x, y) == own {
                let size = (HERO.body.radius * 2.0, HERO.body.height);
                draw_box(feet, at.elevation + at.height, size, view, mq::ORANGE);
            }
        }
        mq::draw_text(
            "WASD to walk, shift to run, space to jump. Run at the hens!",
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
