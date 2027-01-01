use iso_engine_core::assets::{SpriteFrame, SpriteLayout};
use iso_engine_core::lighting::{ShadowProjection, SilhouetteCaster};
use iso_engine_core::projection::{GridPoint, ProjectionConfig, ScreenPoint, project_block};
use macroquad::prelude::{next_frame, screen_height, screen_width};

use super::*;
use crate::gpu::{GpuSuite, check};
use crate::shadows::world::tests::{Land, METRICS, SMALL, SUN, cell, chunk, masks, volumes};
use crate::shadows::{
    BakeSteps, SilhouetteArt, SilhouetteStyle, push_silhouette_shadow, receiver_of,
};
use crate::sprites::SpriteDraw;

const HOME: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };
const NOON: PhaseLight = PhaseLight {
    shadow: ShadowProjection {
        stretch: 0.5,
        ..SUN.shadow
    },
    ..SUN
};
const NIGHT: PhaseLight = PhaseLight {
    shadow_strength: 0.0,
    ..SUN
};

/// A view with the chunk at the origin on screen.
const VIEW: ProjectionConfig = ProjectionConfig {
    tile_width: 32.0,
    tile_height: 16.0,
    elevation_step: Some(16.0),
    origin_x: 160.0,
    origin_y: 160.0,
};

fn with(config: BakedShadowConfig) -> BakedShadows {
    BakedShadows::with_config(config, masks(), volumes(), METRICS, SUN)
}

/// Updates until everything is baked and eased in.
fn settle(shadows: &mut BakedShadows, land: &Land, shown: &[ChunkCoord]) {
    for _ in 0..10_000 {
        shadows.update(land, shown, 0.1);
        if shadows.settled(land, shown) {
            return;
        }
    }
    panic!("the shadows never settle");
}

fn ground(shadows: &BakedShadows, land: &Land, at: ChunkCoord) -> usize {
    let mut queue = Vec::new();
    let columns = land.columns(at).unwrap_or_default();
    shadows.collect_ground(at, columns, VIEW, &mut queue);
    queue.len()
}

fn faces(shadows: &BakedShadows, at: ChunkCoord, view: ProjectionConfig) -> usize {
    let mut queue = Vec::new();
    shadows.collect_faces(at, view, &mut queue);
    queue.len()
}

/// Whether the map of the home chunk has shadow on a cell.
fn is_dark(shadows: &BakedShadows, x: i32, y: i32) -> bool {
    shadows.chunks[&HOME].shades.ground[SMALL.grid.index_of(cell(x, y))]
}

async fn a_chunk_gets_every_kind_of_shadow() {
    let posts = [("/post.png", cell(1, 3)), ("/post.png", cell(2, 3))];
    let land = Land::new(&[HOME], &posts);
    let mut shadows = with(SMALL);
    assert!(shadows.texture().width() > 0.0 && shadows.casts());
    assert!(!shadows.settled(&land, &[HOME]));
    assert_eq!(
        (ground(&shadows, &land, HOME), faces(&shadows, HOME, VIEW)),
        (0, 0)
    );
    assert!(shadows.shade_on(HOME, cell(2, 3)).is_none());
    settle(&mut shadows, &land, &[HOME]);

    assert!(is_dark(&shadows, 3, 3) && is_dark(&shadows, 7, 5));
    assert!(!is_dark(&shadows, 0, 3) && !is_dark(&shadows, 3, 6));
    assert!(ground(&shadows, &land, HOME) >= 8);
    assert!(
        shadows.shade_on(HOME, cell(2, 3)).is_some(),
        "behind the other"
    );
    assert!(shadows.shade_on(HOME, cell(1, 3)).is_none(), "in the sun");
    assert!(shadows.shade_on(HOME, cell(0, 0)).is_none(), "nobody there");
    assert!(shadows.shade_on_stairs(HOME, cell(5, 1)).is_none());

    let away = ProjectionConfig {
        origin_x: -9000.0,
        ..VIEW
    };
    let mut queue = Vec::new();
    shadows.collect_ground(HOME, land.columns(HOME).expect("loaded"), away, &mut queue);
    assert!(
        queue.is_empty() && faces(&shadows, HOME, away) == 0,
        "off screen"
    );
}

async fn a_post_shades_the_stairs_and_the_side_of_a_step() {
    let posts = [("/cutout.png", cell(4, 1)), ("/cutout.png", cell(5, 4))];
    let land = Land::new(&[HOME], &posts);
    let mut shadows = with(SMALL);
    settle(&mut shadows, &land, &[HOME]);
    assert!(shadows.shade_on_stairs(HOME, cell(5, 1)).is_some());
    assert!(faces(&shadows, HOME, VIEW) >= 1);
}

async fn a_neighbour_that_loads_throws_its_shadows_in() {
    let mut land = Land::new(&[HOME], &[("/post.png", cell(-1, 3))]);
    let mut shadows = with(SMALL);
    settle(&mut shadows, &land, &[HOME]);
    assert!(!is_dark(&shadows, 0, 3));
    land.load(chunk(-1, 0));
    assert!(!shadows.settled(&land, &[HOME]));
    settle(&mut shadows, &land, &[HOME]);
    assert!(is_dark(&shadows, 0, 3));
    assert_eq!(shadows.fade_of(HOME), 1.0, "without fading again");

    land.unload(HOME);
    shadows.update(&land, &[HOME], 0.1);
    assert_eq!(shadows.fade_of(HOME), 0.0, "what is gone is forgotten");
}

async fn a_neighbour_that_loads_halfway_starts_the_bake_again() {
    let mut land = Land::new(&[HOME], &[("/post.png", cell(-1, 3))]);
    let mut shadows = with(BakedShadowConfig {
        budget_ms: 0.0,
        steps: BakeSteps {
            upload_rows: 7,
            columns: 5,
            sprites: 1,
            faces: 1,
        },
        ..SMALL
    });
    for _ in 0..3 {
        shadows.update(&land, &[HOME], 0.1);
    }
    assert!(shadows.job.is_some());
    land.load(chunk(-1, 0));
    settle(&mut shadows, &land, &[HOME]);
    assert!(is_dark(&shadows, 0, 3));
}

async fn what_leaves_the_world_takes_its_shadow_with_it() {
    let posts = [("/post.png", cell(1, 3)), ("/post.png", cell(1, 6))];
    let mut land = Land::new(&[HOME, chunk(1, 0)], &posts);
    let shown = [HOME];
    let mut shadows = with(SMALL);
    settle(&mut shadows, &land, &shown);
    assert!(is_dark(&shadows, 2, 3) && is_dark(&shadows, 2, 6));
    land.posts.remove(0);
    let area = WorldRect {
        min_x: 0,
        min_y: 2,
        max_x: 4,
        max_y: 4,
    };
    shadows.erase(&land, area);
    assert!(!shadows.settled(&land, &shown));
    settle(&mut shadows, &land, &shown);
    assert!(!is_dark(&shadows, 2, 3) && is_dark(&shadows, 2, 6));

    land.posts.push(("/post.png", cell(1, 1)));
    shadows.erase(&land, area);
    shadows.forget(HOME);
    assert_eq!(shadows.fade_of(HOME), 0.0);
    settle(&mut shadows, &land, &shown);
    assert!(is_dark(&shadows, 2, 1), "what is new needs the whole chunk");
}

async fn a_new_light_eases_in() {
    let land = Land::new(&[HOME], &[("/post.png", cell(1, 3))]);
    let mut shadows = with(SMALL);
    settle(&mut shadows, &land, &[HOME]);
    shadows.set_light(SUN);
    assert!(shadows.settled(&land, &[HOME]), "nothing has changed");
    shadows.set_light(NOON);
    assert_eq!(shadows.light(), NOON);
    while !shadows.chunks.contains_key(&HOME) {
        shadows.update(&land, &[HOME], 0.0);
    }
    assert_eq!(shadows.fade_of(HOME), 0.0);
    shadows.update(&land, &[HOME], SMALL.fade_seconds / 2.0);
    assert!((shadows.fade_of(HOME) - 0.5).abs() < 1e-3);

    shadows.set_light(NIGHT);
    shadows.update(&land, &[HOME], 0.1);
    assert!(!shadows.casts() && shadows.settled(&land, &[HOME]));
    assert_eq!(ground(&shadows, &land, HOME), 0);
}

async fn more_chunks_than_fit_still_settle() {
    let shown: Vec<ChunkCoord> = (0..6).map(|n| chunk(n, 0)).collect();
    let land = Land::new(&shown, &[]);
    let mut shadows = with(SMALL);
    settle(&mut shadows, &land, &shown);
    assert_eq!(shadows.chunks.len(), SMALL.chunks());
    settle(&mut shadows, &land, &shown[2..]);
    assert!(shadows.fade_of(shown[5]) > 0.0 && shadows.fade_of(shown[0]) <= 0.0);
}

async fn who_walks_into_a_shadow_gets_dark() {
    let land = Land::new(&[HOME], &[("/post.png", cell(1, 3))]);
    let mut shadows = with(SMALL);
    let receiver = |x: f64| {
        let layout = SpriteLayout {
            x: 90.0,
            y: 40.0,
            width: 20.0,
            height: 60.0,
        };
        receiver_of(layout, ScreenPoint { x: 100.0, y: 100.0 }, (x, 3.5), 0.0)
    };
    assert!(shadows.shade_moving(&land, &receiver(2.3)).is_none());
    settle(&mut shadows, &land, &[HOME]);
    assert!(shadows.shade_moving(&land, &receiver(2.3)).is_some());
    assert!(shadows.shade_moving(&land, &receiver(0.3)).is_none());

    let at = |x| ShadowPoint {
        x,
        y: 3.5,
        elevation: 0.0,
    };
    assert!(shadows.darkness_at(&land, &[]).is_empty());
    let dark = shadows.darkness_at(&land, &[at(7.1), at(0.2)]);
    assert_eq!(dark, vec![0.5, 0.0], "as dark as the light makes them");
}

async fn a_body_throws_its_own_outline() {
    let land = Land::new(&[HOME], &[]);
    let mut shadows = with(SMALL);
    settle(&mut shadows, &land, &[HOME]);
    let foot = GridPoint { x: 2.5, y: 4.5 };
    let feet = project_block(foot, 0.0, VIEW);
    let (x, y) = (feet.screen_x, feet.screen_y);
    let caster = SilhouetteCaster {
        quad: [
            (x - 8.0, y - 30.0),
            (x + 8.0, y - 30.0),
            (x + 8.0, y),
            (x - 8.0, y),
        ],
        feet: (x, y),
        foot: (foot.x, foot.y),
        elevation: 0.0,
    };
    let art = SilhouetteArt {
        texture: 0,
        frame: SpriteFrame {
            x: 0,
            y: 0,
            width: 16,
            height: 32,
        },
    };
    let queued = |world: &Land, baked| {
        let mut queue: Vec<SpriteDraw> = Vec::new();
        let sun = (world, SUN, baked);
        push_silhouette_shadow(
            &SilhouetteStyle::DEFAULT,
            sun,
            (art, &caster),
            VIEW,
            &mut queue,
        );
        queue.len()
    };
    let alone = queued(&land, None);
    assert!(alone >= 10 && alone.is_multiple_of(5), "{alone}");
    assert_eq!(queued(&land, Some(&shadows)), alone);
    assert_eq!(
        queued(&Land::new(&[], &[]), None),
        0,
        "no ground, no shadow"
    );
}

async fn fires_throw_shadows_of_their_own() {
    let posts = [("/post.png", cell(3, 3))];
    let land = Land::new(&[HOME], &posts);
    let mut shadows = with(SMALL);
    let volume = shadows.volume_of("/post.png").expect("the post has one");
    assert_eq!(shadows.volume_of("/cutout.png"), None);
    let caster = FireCaster {
        volume,
        cell: cell(3, 3),
    };
    let fire = FireSource {
        x: 1.5,
        y: 3.5,
        intensity: 1.0,
    };
    let level = |at: WorldCoord| land.column_at(at).map(|column| f64::from(column.elevation));
    let mut queue = Vec::new();
    shadows.plan_fires(&[caster], &[fire], 1.0);
    shadows.collect_fires(level, VIEW, &mut queue);
    assert!(!queue.is_empty());
    queue.clear();
    shadows.collect_fires(|_| None, VIEW, &mut queue);
    assert!(queue.is_empty(), "no ground to fall on");
    shadows.plan_fires(&[], &[fire], 1.0);
    shadows.collect_fires(level, VIEW, &mut queue);
    assert!(queue.is_empty());
}

async fn the_engine_has_shadows_ready() {
    next_frame().await;
    let shadows = BakedShadows::new(masks(), volumes(), METRICS, SUN);
    assert_eq!(shadows.config, BakedShadowConfig::DEFAULT);
    assert!(screen_width() > 0.0 && screen_height() > 0.0);
}

#[test]
fn baked_shadows_follow_the_world() {
    GpuSuite::DEFAULT.run(
        "shadows::baked::tests::baked_shadows_follow_the_world",
        &[
            ("the engine has shadows ready", || {
                check(the_engine_has_shadows_ready())
            }),
            ("a chunk gets every kind of shadow", || {
                check(a_chunk_gets_every_kind_of_shadow())
            }),
            ("a post shades the stairs and the side of a step", || {
                check(a_post_shades_the_stairs_and_the_side_of_a_step())
            }),
            ("a neighbour that loads throws its shadows in", || {
                check(a_neighbour_that_loads_throws_its_shadows_in())
            }),
            (
                "a neighbour that loads halfway starts the bake again",
                || check(a_neighbour_that_loads_halfway_starts_the_bake_again()),
            ),
            ("what leaves the world takes its shadow with it", || {
                check(what_leaves_the_world_takes_its_shadow_with_it())
            }),
            ("a new light eases in", || check(a_new_light_eases_in())),
            ("more chunks than fit still settle", || {
                check(more_chunks_than_fit_still_settle())
            }),
            ("who walks into a shadow gets dark", || {
                check(who_walks_into_a_shadow_gets_dark())
            }),
            ("a body throws its own outline", || {
                check(a_body_throws_its_own_outline())
            }),
            ("fires throw shadows of their own", || {
                check(fires_throw_shadows_of_their_own())
            }),
        ],
    );
}

#[test]
fn a_chunk_has_eight_around_it() {
    let all = around(chunk(3, -2));
    assert_eq!(
        (all[0], all[4], all[8]),
        (chunk(2, -3), chunk(3, -2), chunk(4, -1))
    );
    let land = Land::new(&[chunk(3, -2), chunk(4, -2)], &[]);
    assert_eq!(neighbours(&land, chunk(3, -2)), 0b0_0011_0000);
}
