use iso_engine_core::actors::RenderPosition;
use iso_engine_core::footprint::{Footprint, FootprintAxis};
use iso_engine_core::terrain::BasicMaterial;
use macroquad::prelude::{Color, RED, get_screen_data, next_frame, screen_height, screen_width};

use super::super::artwork::tests::artwork;
use super::super::play::tests::Stroll;
use super::super::scenery::tests::{Meadow, at, bench, post};
use super::super::{ActorArt, Game, LandConfig};
use super::*;
use crate::blocks::BlockSet;
use crate::gpu::{GpuSuite, check};
use crate::particles::push_glow;
use crate::sprites::GlowQuad;

/// A picture is never freed: Macroquad draws late, and its materials must outlive the frame.
type Shown = &'static mut Picture<BlockSet<BasicMaterial>>;

/// Someone who stays where they are told, under a sky.
struct Still {
    at: RenderPosition,
    sky: Sky,
    frames: u32,
    /// Something about to be built.
    ghost: Option<Ghost<'static>>,
    /// Where a light floats, in pixels of the screen.
    light: Option<(f64, f64)>,
}

impl Game for Still {
    type World = Meadow;
    type Look = BlockSet<BasicMaterial>;

    fn step(&mut self, _: &mut Engine<Meadow>) {}

    fn actors(&self, _: f64) -> Vec<Actor<'_>> {
        vec![
            Actor::new(ActorArt::Sprite("/hero.png"), self.at).followed(),
            Actor::new(ActorArt::Sprite("/none.png"), self.at),
        ]
    }

    fn sky(&self) -> Sky {
        self.sky
    }

    fn ghosts(&self) -> Vec<Ghost<'_>> {
        self.ghost.into_iter().collect()
    }

    fn draw(&self, _: &Engine<Meadow>, queue: &mut Vec<SpriteDraw>) {
        let Some((x, y)) = self.light else { return };
        let corners = [(-9.0, -9.0), (9.0, -9.0), (9.0, 9.0), (-9.0, 9.0)];
        let quad = GlowQuad {
            corners: corners.map(|(dx, dy)| (x + dx, y + dy)),
            alphas: [1.0; 4],
        };
        // Nearer than anything else.
        let key = scene_key(-20.0, -20.0, 0.0, 3, 32.0);
        push_glow(key, vec![quad], RED, queue);
    }

    fn interface(&mut self, _: &mut Engine<Meadow>) {
        self.frames += 1;
    }

    fn is_over(&self) -> bool {
        self.frames >= 5
    }
}

fn still(x: f64, y: f64, elevation: f64) -> Still {
    Still {
        at: RenderPosition {
            x,
            y,
            elevation,
            height: 0.0,
        },
        sky: Sky::DEFAULT,
        frames: 0,
        light: None,
        ghost: None,
    }
}

/// An engine with sharp edges and few chunks, and its picture.
fn start(config: EngineConfig, game: &Still) -> (Engine<Meadow>, Shown) {
    let mut engine = Engine::new(config, Meadow).expect("valid steps");
    engine.land.make_around(at(0, 0));
    let picture = Picture::new(&config, artwork(), game.sky);
    (engine, Box::leak(Box::new(picture)))
}

const PLAIN: EngineConfig = EngineConfig {
    land: LandConfig::DEFAULT,
    depth_of_field: false,
    ..EngineConfig::DEFAULT
};

/// Draws until nothing changes any more, and reads the colour `right` and `down` of the middle of the screen.
async fn seen(
    engine: &mut Engine<Meadow>,
    picture: &mut Picture<BlockSet<BasicMaterial>>,
    game: &mut Still,
    points: &[(f32, f32)],
) -> Vec<Color> {
    for _ in 0..600 {
        engine.frame(picture, game, 0.05);
        if game.frames > 30 && picture.settled(engine) {
            break;
        }
        next_frame().await;
    }
    assert!(picture.settled(engine), "its shadows never end");
    let shot = get_screen_data();
    let (x, y) = (screen_width() / 2.0, screen_height() / 2.0);
    let read = |&(right, down): &(f32, f32)| {
        shot.get_pixel((x + right) as u32, (screen_height() - y - down) as u32)
    };
    let colors = points.iter().map(read).collect();
    next_frame().await;
    colors
}

fn is_mostly(color: Color, channel: usize) -> bool {
    let all = [color.r, color.g, color.b];
    (0..3).all(|other| other == channel || all[channel] > all[other] + 0.2)
}

const HERO: (f32, f32) = (0.0, -8.0);

async fn a_world_is_drawn_with_who_is_on_it() {
    let mut game = still(0.0, 0.0, 0.0);
    let (mut engine, picture) = start(PLAIN, &game);
    // The post of the chunk is four cells to the right and up.
    let post = (128.0, -64.0 - 30.0);
    let look = [HERO, (-60.0, 10.0), post];
    let colors = seen(&mut engine, picture, &mut game, &look).await;
    assert!(is_mostly(colors[0], 2), "someone: {:?}", colors[0]);
    assert!(is_mostly(colors[1], 1), "the ground: {:?}", colors[1]);
    assert!(is_mostly(colors[2], 0), "a post: {:?}", colors[2]);

    engine.land.take(at(4, 0));
    let without = seen(&mut engine, picture, &mut game, &[post]).await;
    assert!(is_mostly(without[0], 1), "no post: {:?}", without[0]);
}

async fn what_is_about_to_be_built_is_seen_through() {
    let mut game = still(0.0, 0.0, 0.0);
    let (mut engine, picture) = start(PLAIN, &game);
    // Two cells along x: the middle of the first and the edge they share.
    let (body, edge) = ((-64.0, -32.0 - 30.0), (-48.0, -40.0));
    let before = seen(&mut engine, picture, &mut game, &[body, edge]).await;
    let ghost = Ghost {
        source: Some("/post.png"),
        cell: at(0, 2),
        footprint: Footprint::new(2, 1, FootprintAxis::X),
        fits: true,
    };
    game.ghost = Some(ghost);
    let fits = seen(&mut engine, picture, &mut game, &[body, edge]).await;
    assert!(fits[0].r > before[0].r + 0.1, "red comes in: {:?}", fits[0]);
    assert!(fits[1].b > before[1].b + 0.2, "a white edge: {:?}", fits[1]);
    game.ghost = Some(Ghost {
        fits: false,
        ..ghost
    });
    let taken = seen(&mut engine, picture, &mut game, &[body, edge]).await;
    assert!(is_mostly(taken[1], 0), "a red edge: {:?}", taken[1]);

    game.ghost = Some(Ghost {
        source: None,
        ..ghost
    });
    let alone = seen(&mut engine, picture, &mut game, &[body, edge]).await;
    assert!((alone[0].r - before[0].r).abs() < 0.05, "only its cells");
    assert!(alone[1].b > before[1].b + 0.2);
}

async fn what_hides_the_player_lets_them_be_seen() {
    let mut game = still(1.0, 1.0, 0.0);
    let (mut engine, picture) = start(PLAIN, &game);
    assert!(engine.land.put(post(0, 0)));
    let around: Vec<_> = (-6..6)
        .flat_map(|x| (-14..-2).map(move |y| (x as f32, y as f32)))
        .collect();
    let colors = seen(&mut engine, picture, &mut game, &around).await;
    let blue = colors.iter().filter(|color| is_mostly(**color, 2)).count();
    let red = colors.iter().filter(|color| is_mostly(**color, 0)).count();
    assert!(blue > 20 && red > 20, "{blue} blue and {red} red");
}

async fn a_bench_is_before_and_behind() {
    let mut game = still(1.0, 1.0, 0.0);
    let (mut engine, picture) = start(PLAIN, &game);
    assert!(engine.land.put(bench(0, 2)));
    let before = seen(&mut engine, picture, &mut game, &[HERO]).await;
    assert!(is_mostly(before[0], 2), "{:?}", before[0]);
}

async fn the_night_is_darker() {
    let mut game = still(0.0, 0.0, 0.0);
    let (mut engine, picture) = start(PLAIN, &game);
    let grass = [(-60.0, 10.0)];
    let day = seen(&mut engine, picture, &mut game, &grass).await[0];
    game.sky.grade.tint = Color::new(0.3, 0.3, 0.6, 1.0);
    game.sky.night = 1.0;
    game.frames = 0;
    let night = seen(&mut engine, picture, &mut game, &grass).await[0];
    assert!(night.g < day.g * 0.7, "{day:?} {night:?}");
}

async fn a_lamp_lights_the_ground_at_night() {
    let mut game = still(0.0, 0.0, 0.0);
    game.sky.grade.tint = Color::new(0.3, 0.3, 0.6, 1.0);
    game.sky.night = 1.0;
    let (mut engine, picture) = start(PLAIN, &game);
    let grass = [(-60.0, 10.0)];
    let dark = seen(&mut engine, picture, &mut game, &grass).await[0];
    engine.land.put(bench(-3, 1));
    let lit = seen(&mut engine, picture, &mut game, &grass).await[0];
    assert!(lit.g > dark.g + 0.05, "{dark:?} {lit:?}");
}

async fn light_is_drawn_apart() {
    for depth_of_field in [true, false] {
        let config = EngineConfig {
            depth_of_field,
            ..PLAIN
        };
        let mut game = still(0.0, 0.0, 0.0);
        let (mut engine, picture) = start(config, &game);
        let place = [(-60.0, 10.0)];
        let without = seen(&mut engine, picture, &mut game, &place).await[0];
        let middle = (screen_width() / 2.0, screen_height() / 2.0);
        game.light = Some((f64::from(middle.0 - 60.0), f64::from(middle.1 + 10.0)));
        game.frames = 0;
        let with = seen(&mut engine, picture, &mut game, &place).await[0];
        assert!(with.r > without.r + 0.3, "{without:?} {with:?}");
    }
}

async fn who_walks_in_the_water_stirs_it() {
    let mut game = still(0.0, 8.0, -1.0);
    let (mut engine, picture) = start(EngineConfig::DEFAULT, &game);
    let lake = seen(&mut engine, picture, &mut game, &[(60.0, 0.0)]).await;
    assert!(lake[0].b > lake[0].r, "{:?}", lake[0]);
    assert!(!picture.wake.points().is_empty());
}

async fn a_game_is_played_until_it_is_over() {
    let game = still(3.0, 0.0, 0.0);
    let engine = Engine::new(PLAIN, Meadow).expect("valid steps");
    let (engine, game) = engine.run(artwork(), game).await;
    assert_eq!(game.frames, 5);
    assert_eq!(engine.camera.x, 3.0);
    assert!(engine.screen().width > 1.0);
}

async fn time_goes_by_in_steps() {
    let mut game = Stroll::default();
    let (mut engine, picture) = start(PLAIN, &still(0.0, 0.0, 0.0));
    engine.frame(picture, &mut game, 0.125);
    assert_eq!(game.steps, 2, "two steps of 50 ms, and half of one");
    engine.time.paused = true;
    engine.frame(picture, &mut game, 0.125);
    assert_eq!(game.steps, 2);
    next_frame().await;
}

#[test]
fn what_sways_is_cut_where_it_bends() {
    let layout = SpriteLayout {
        x: 0.0,
        y: 0.0,
        width: 10.0,
        height: 20.0,
    };
    let whole = iso_engine_core::assets::sway_band(layout, 0.999, 0.0, true).expect("a band");
    let parts = swayed(vec![((0.5, 0.5), whole)], layout, 0.5, 3.0);
    assert_eq!(parts.len(), 2);
    let right = |part: &Piece| part.1.corners().iter().map(|at| at.0).fold(0.0, f64::max);
    assert_eq!((right(&parts[0]), right(&parts[1])), (10.0, 13.0));
    let stiff = swayed(vec![((0.5, 0.5), whole)], layout, 1.0, 3.0);
    assert_eq!(stiff.len(), 1, "it has no bend");
}

#[test]
fn what_fails_to_load_is_left_out() {
    assert_eq!(or_without(Ok(3), "nothing"), Some(3));
}

#[test]
fn a_game_is_drawn() {
    GpuSuite::DEFAULT.run(
        "game::picture::tests::a_game_is_drawn",
        &[
            ("a world", || check(a_world_is_drawn_with_who_is_on_it())),
            ("seeing through", || {
                check(what_hides_the_player_lets_them_be_seen())
            }),
            ("a bench", || check(a_bench_is_before_and_behind())),
            ("a ghost", || {
                check(what_is_about_to_be_built_is_seen_through())
            }),
            ("the night", || check(the_night_is_darker())),
            ("a lamp", || check(a_lamp_lights_the_ground_at_night())),
            ("light", || check(light_is_drawn_apart())),
            ("the water", || check(who_walks_in_the_water_stirs_it())),
            ("the loop", || check(a_game_is_played_until_it_is_over())),
            ("steps", || check(time_goes_by_in_steps())),
        ],
    );
}
