//! Keys the player can change, a stick under the thumb and a view to look around with.
//!
//! Run it with `cargo run --example controls`. Walk with the keys of the list or press the left button and drag: the
//! mouse stands for a finger. Click a key of the list and press another one to change it. Drag with the right button and
//! turn the wheel to look around. Set `ISO_ENGINE_SHOT=shot.png` to save a frame and quit.

use iso_engine::input::{
    Action, Bindings, Button, PointerLook, Slots, StickStyle, mouse_as_touch, read_touches,
    screen_rect,
};
use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;
use iso_engine::touch::{Touch, TouchControls, TouchPhase, add_walks};

mod land;
use land::{LIMITS, TILE, darker, draw_column, quad};

/// What the player can ask for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Do {
    Up,
    Down,
    Left,
    Right,
    Run,
    Jump,
}

impl Action for Do {
    const LISTED: &'static [Self] = &[
        Self::Up,
        Self::Down,
        Self::Left,
        Self::Right,
        Self::Run,
        Self::Jump,
    ];

    fn id(self) -> Option<&'static str> {
        Some(match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Left => "left",
            Self::Right => "right",
            Self::Run => "run",
            Self::Jump => "jump",
        })
    }

    fn defaults(self) -> Slots {
        use mq::KeyCode as Key;
        let (main, other) = match self {
            Self::Up => (Key::W, Some(Key::Up)),
            Self::Down => (Key::S, Some(Key::Down)),
            Self::Left => (Key::A, Some(Key::Left)),
            Self::Right => (Key::D, Some(Key::Right)),
            Self::Run => (Key::LeftShift, Some(Key::RightShift)),
            Self::Jump => (Key::Space, None),
        };
        [Some(Button::Key(main)), other.map(Button::Key)]
    }
}

const ROW: f32 = 34.0;
const PANEL: mq::Rect = mq::Rect {
    x: 16.0,
    y: 16.0,
    w: 330.0,
    h: 6.0 * ROW + 16.0,
};

/// Where a key of the list goes.
fn key_area(row: usize, slot: usize) -> mq::Rect {
    let x = PANEL.x + 96.0 + 114.0 * slot as f32;
    let y = PANEL.y + 10.0 + ROW * row as f32;
    mq::Rect::new(x, y, 108.0, ROW - 6.0)
}

/// The list of actions and the key that waits for another one.
#[derive(Default)]
struct Settings {
    waiting: Option<(Do, usize)>,
}

impl Settings {
    fn update(&mut self, bindings: &mut Bindings<Do>) {
        if let Some((action, slot)) = self.waiting
            && let Some(key) = mq::get_last_key_pressed()
        {
            if let Some(button) = Bindings::<Do>::button_of(key) {
                // A real game would save `bindings.to_json()` here.
                bindings.bind(action, slot, button);
            }
            self.waiting = None;
        }
        if mq::is_mouse_button_pressed(mq::MouseButton::Left) {
            let at = mq::Vec2::from(mq::mouse_position());
            let keys = Do::LISTED.iter().enumerate();
            self.waiting = keys
                .flat_map(|(row, action)| [(row, *action, 0), (row, *action, 1)])
                .find(|(row, _, slot)| key_area(*row, *slot).contains(at))
                .map(|(_, action, slot)| (action, slot));
        }
    }

    fn draw(&self, bindings: &Bindings<Do>) {
        let back = mq::Color::from_rgba(20, 28, 38, 210);
        mq::draw_rectangle(PANEL.x, PANEL.y, PANEL.w, PANEL.h, back);
        for (row, action) in Do::LISTED.iter().enumerate() {
            let y = key_area(row, 0).y + 20.0;
            mq::draw_text(format!("{action:?}"), PANEL.x + 14.0, y, 24.0, mq::WHITE);
            for (slot, button) in bindings.buttons(*action).into_iter().enumerate() {
                let area = key_area(row, slot);
                let waits = self.waiting == Some((*action, slot));
                let held = button.is_some_and(Button::is_down);
                let color = match (waits, held) {
                    (true, _) => mq::Color::from_rgba(224, 140, 60, 255),
                    (_, true) => mq::Color::from_rgba(104, 160, 96, 255),
                    _ => mq::Color::from_rgba(70, 86, 104, 255),
                };
                mq::draw_rectangle(area.x, area.y, area.w, area.h, color);
                let label = match button {
                    _ if waits => "press a key".to_owned(),
                    Some(button) => button.label(),
                    None => "-".to_owned(),
                };
                mq::draw_text(label, area.x + 8.0, y, 20.0, mq::WHITE);
            }
        }
    }
}

/// The land, without anything in the way.
struct Land(TerrainGenerator);

impl Ground for Land {
    fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn> {
        Some(self.0.column_at(WorldCoord { x, y }))
    }

    fn obstacles_at(&self, _: i32, _: i32) -> Vec<Obstacle> {
        Vec::new()
    }
}

/// Draws whoever the player moves as a box standing at `at`.
fn draw_walker(at: GridPoint, feet: f64, view: CameraTransform) {
    let corner = |dx: f64, dy: f64, level: f64| {
        let point = GridPoint {
            x: at.x + dx * 0.2,
            y: at.y + dy * 0.2,
        };
        let on = project_block(point, level, TILE);
        mq::vec2(
            (on.screen_x * view.scale + view.x) as f32,
            (on.screen_y * view.scale + view.y) as f32,
        )
    };
    let top = feet + 1.1;
    let [near, left, right, far] =
        [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)].map(|(x, y)| corner(x, y, top));
    let [low, low_left, low_right] =
        [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0)].map(|(x, y)| corner(x, y, feet));
    quad([left, near, low, low_left], darker(mq::ORANGE, 0.68));
    quad([near, right, low_right, low], darker(mq::ORANGE, 0.82));
    quad([near, right, far, left], mq::ORANGE);
}

/// A thumb that pushes the stick up and to the right, for the picture of this example.
fn thumb(frame: u32) -> Touch {
    let away = frame.min(12) as f32;
    let phase = if frame == 0 {
        TouchPhase::Started
    } else {
        TouchPhase::Moved
    };
    Touch {
        id: 1,
        phase,
        x: 980.0 + away * 4.5,
        y: 600.0 - away * 3.0,
    }
}

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: controls".to_owned(),
        window_width: 1200,
        window_height: 760,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let config = TerrainConfig {
        seed: 11,
        height_scale: 20.0,
        ..TerrainConfig::default()
    };
    let land = Land(TerrainGenerator::new(config).expect("a valid landscape"));
    let rules = WalkerConfig::DEFAULT;
    let start = rules
        .body
        .find_spawn(&land, GridPoint { x: 0.0, y: 0.0 }, 64);
    let start = GridPoint {
        x: start.x,
        y: start.y,
    };
    let mut walker = rules.spawn(&land, start);
    let mut stepper = FixedStepper::new(StepperOptions::default()).expect("the defaults are valid");
    let mut focus = CameraFocus::new(&walker.render_position(1.0));

    let mut bindings = Bindings::<Do>::default();
    let mut settings = Settings::default();
    let mut fingers = TouchControls::new(false);
    fingers.set_blocks(vec![screen_rect(PANEL)]);
    let mut pointer = PointerLook::default();
    let mut look = CameraLook::default();
    let mut frame = 0;

    loop {
        let elapsed_ms = f64::from(mq::get_frame_time()) * 1000.0;
        let (width, height) = (mq::screen_width(), mq::screen_height());
        settings.update(&mut bindings);

        let mut touches = read_touches();
        touches.extend(mouse_as_touch());
        touches.extend(shot.is_some().then(|| thumb(frame)));
        let asked = fingers.update(width, height, &touches, mq::get_time() * 1000.0);

        // The keys and the stick ask for the same things, and both can be used at once.
        let keys = bindings.directions([Do::Up, Do::Down, Do::Left, Do::Right]);
        walker.walk = add_walks(keys.on_ground(), asked.walk);
        walker.running = bindings.down(Do::Run) || asked.run;
        walker.jump_held = bindings.down(Do::Jump) || asked.tap_held;
        if bindings.pressed(Do::Jump) || asked.tapped {
            rules.jump(&mut walker);
        }
        let steps = stepper.consume_frame(elapsed_ms);
        rules.step(&mut walker, &land, &mut NoMoves, steps as u32);

        // The view follows the walker, and the player can pull it aside for a while.
        let mut input = pointer.read(fingers.camera_gesture(), elapsed_ms);
        input.idle = walker.walk == GridPoint::default() && touches.is_empty();
        look.step(input, elapsed_ms, (width, height));
        let at = walker.render_position(stepper.interpolation_alpha());
        focus.advance(&at, false, elapsed_ms);
        let target = focus.ground(&at, TILE);
        let camera = Camera {
            x: target.x,
            y: target.y,
            zoom: (f64::from(look.zoom()) * 1.3).clamp(LIMITS.min_zoom, LIMITS.max_zoom),
        };
        let screen = ScreenSize {
            width: f64::from(width),
            height: f64::from(height),
        };
        let (aside_x, aside_y) = look.offset((width, height));
        let mut view = camera_transform(camera, screen, TILE);
        view.x += f64::from(aside_x);
        view.y += f64::from(aside_y);

        mq::clear_background(mq::Color::from_rgba(37, 52, 70, 255));
        let (centre_x, centre_y) = (camera.x.round() as i32, camera.y.round() as i32);
        let mut cells: Vec<(i32, i32)> = (-26..=26)
            .flat_map(|dx| (-26..=26).map(move |dy| (centre_x + dx, centre_y + dy)))
            .collect();
        cells.sort_by_key(|(x, y)| std::cmp::Reverse(x + y));
        for (x, y) in cells {
            let column = land.0.column_at(WorldCoord { x, y });
            let drop_to = |x, y| column.elevation - land.0.height_at(WorldCoord { x, y });
            draw_column(
                column,
                view,
                mq::WHITE,
                [drop_to(x - 1, y), drop_to(x, y - 1)],
            );
            if (x, y) == (at.x.round() as i32, at.y.round() as i32) {
                let feet = GridPoint { x: at.x, y: at.y };
                draw_walker(feet, at.elevation + at.height, view);
            }
        }
        StickStyle::DEFAULT.draw(&fingers.view(width, height));
        settings.draw(&bindings);

        frame += 1;
        if frame == 40
            && let Some(path) = &shot
        {
            mq::get_screen_data().export_png(path);
            return;
        }
        mq::next_frame().await;
    }
}
