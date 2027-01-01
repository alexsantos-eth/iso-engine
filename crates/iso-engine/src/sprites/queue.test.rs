use std::rc::Rc;

use iso_engine_core::assets::{
    AssetEntry, AssetKind, AssetManifest, InkBox, MANIFEST_SCHEMA_VERSION, SheetLayout,
    SpriteAnchor, SpriteBand, SpriteFrame, SpriteLayout, footprint_band,
};
use iso_engine_core::projection::{GridPoint, ProjectionConfig, ScreenPoint, voxel_faces};
use iso_engine_core::scene_order::DrawKey;

use super::*;
use crate::gpu::{GpuSuite, check};
use crate::lights::GlowMaterial;
use crate::presentation::{DEPTH_MIN, DEPTH_SPAN, DepthMap, DepthMaterial};
use crate::sprites::{GlowQuad, ShadeLattice, SpriteConfig};

const CLAY: Color = Color::new(0.8, 0.4, 0.2, 1.0);
const LEAF: Color = Color::new(0.2, 0.8, 0.2, 1.0);

/// Three squares of 16 pixels in a row: white, clay and leaf.
fn artwork() -> Image {
    let mut image = Image::gen_image_color(64, 16, BLANK);
    for (index, colour) in [WHITE, CLAY, LEAF].into_iter().enumerate() {
        for (x, y) in (0..16).flat_map(|x| (0..16).map(move |y| (x, y))) {
            image.set_pixel(index as u32 * 20 + x, y, colour);
        }
    }
    image
}

fn frame(index: u32) -> SpriteFrame {
    SpriteFrame {
        x: index * 20,
        y: 0,
        width: 16,
        height: 16,
    }
}

fn entry(name: &str, index: u32) -> AssetEntry {
    AssetEntry {
        id: name.to_owned(),
        kind: AssetKind::Entity,
        source: name.to_owned(),
        data_tiles: None,
        frame: Some(frame(index)),
        frames: None,
        texture: None,
        texture_size: None,
        sheet: None,
        anchor: SpriteAnchor { x: 0.5, y: 1.0 },
        ink: Some(InkBox {
            x: -0.5,
            y: -1.0,
            width: 1.0,
            height: 1.0,
        }),
        color_variants: 1,
        sway: None,
    }
}

fn manifest() -> AssetManifest {
    let walk = AssetEntry {
        frame: None,
        frames: Some(vec![frame(1), frame(2)]),
        texture: Some("walk.png".to_owned()),
        texture_size: Some(SpriteFrame {
            x: 0,
            y: 0,
            width: 64,
            height: 16,
        }),
        sheet: Some(SheetLayout {
            columns: 2,
            rows: 1,
            facings: vec!["east".to_owned()],
            poses: vec!["up".to_owned(), "down".to_owned()],
        }),
        ..entry("/walk.png", 0)
    };
    AssetManifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        atlas: "atlas.png".to_owned(),
        atlas_size: SpriteFrame {
            x: 0,
            y: 0,
            width: 64,
            height: 16,
        },
        entries: vec![
            entry("/white.png", 0),
            entry("/clay.png", 1),
            entry("/leaf.png", 2),
            walk,
        ],
    }
}

fn atlas() -> SpriteAtlas {
    let image = artwork();
    let config = SpriteConfig {
        white_patch: "/white.png",
        ..SpriteConfig::DEFAULT
    };
    let page = Texture2D::from_image(&image);
    let mut atlas =
        SpriteAtlas::with_config(config, vec![page], vec![(0, 0)], Vec::new(), &manifest());
    atlas.measure_cover(64, 16, &image.bytes);
    atlas
}

fn at(depth: f64) -> DrawKey {
    DrawKey { depth, layer: 3 }
}

/// A rectangle 40 pixels wide whose left side is `x`.
fn place(x: f64) -> SpriteLayout {
    SpriteLayout {
        x,
        y: 20.0,
        width: 40.0,
        height: 40.0,
    }
}

fn quad(x: f64) -> [(f64, f64); 4] {
    [(x, 20.0), (x + 40.0, 20.0), (x + 40.0, 60.0), (x, 60.0)]
}

/// The colours of the screen at `points`, after drawing `draws` on black.
async fn drawn(
    atlas: &mut SpriteAtlas,
    mut draws: Vec<SpriteDraw>,
    points: &[(u32, u32)],
) -> Vec<Color> {
    next_frame().await;
    set_default_camera();
    clear_background(BLACK);
    draw_sorted(atlas, None, &mut draws);
    let shot = get_screen_data();
    points
        .iter()
        .map(|&(x, y)| shot.get_pixel(x, shot.height() as u32 - 1 - y))
        .collect()
}

#[track_caller]
fn assert_near(seen: Color, wanted: Color) {
    let far = (seen.r - wanted.r).abs() + (seen.g - wanted.g).abs() + (seen.b - wanted.b).abs();
    assert!(far < 0.03, "{seen:?} is not {wanted:?}");
}

async fn what_is_nearer_covers_what_is_behind() {
    let mut atlas = atlas();
    assert!(atlas.has_white_patch());
    let near = SpriteDraw::whole(at(2.0), ATLAS_TEXTURE, frame(2), place(20.0));
    let far = SpriteDraw::whole(at(1.0), ATLAS_TEXTURE, frame(1), place(0.0));
    let seen = drawn(&mut atlas, vec![near, far], &[(10, 40), (30, 40), (50, 40)]).await;
    assert_near(seen[0], CLAY);
    assert_near(seen[1], LEAF);
    assert_near(seen[2], LEAF);
}

async fn a_sprite_takes_a_tint_a_shade_and_an_opacity() {
    let mut atlas = atlas();
    let white = |x| SpriteDraw::whole(at(1.0), ATLAS_TEXTURE, frame(0), place(x));
    let half = Rc::new(ShadeLattice::from_coverage(1, 1, vec![0.5; 4]));
    let shaded = |x, shade: &Rc<ShadeLattice>| {
        SpriteDraw::shaded(at(1.0), ATLAS_TEXTURE, frame(0), place(x), shade.clone())
    };
    let leaning = SpriteDraw::leaning(
        at(1.0),
        ATLAS_TEXTURE,
        frame(0),
        quad(200.0),
        Some(half.clone()),
    );
    let draws = vec![
        white(0.0).tinted_by(CLAY),
        white(50.0).see_through(0.5),
        shaded(100.0, &half),
        shaded(150.0, &half).tinted_by(LEAF),
        leaning,
    ];
    let points = [(20, 40), (70, 40), (120, 40), (170, 40), (220, 40)];
    let seen = drawn(&mut atlas, draws, &points).await;
    let grey = Color::new(0.5, 0.5, 0.5, 1.0);
    assert_near(seen[0], CLAY);
    assert_near(seen[1], grey);
    assert_near(seen[2], grey);
    assert_near(seen[3], Color::new(0.1, 0.4, 0.1, 1.0));
    assert_near(seen[4], grey);
}

async fn a_band_shows_only_its_cell() {
    let mut atlas = atlas();
    let ground = ScreenPoint { x: 0.0, y: 60.0 };
    let band = footprint_band(place(0.0), ground, (20.0, 10.0), 0, 2, 0.0).expect("two bands");
    let other = footprint_band(place(0.0), ground, (20.0, 10.0), 1, 2, 0.0).expect("two bands");
    let shade = Rc::new(ShadeLattice::from_coverage(2, 2, vec![0.5; 9]));
    let plain = SpriteDraw::band(at(1.0), ATLAS_TEXTURE, frame(0), place(0.0), Some(band));
    let shaded = SpriteDraw::shaded_band(at(1.0), ATLAS_TEXTURE, frame(0), place(0.0), shade, band);
    let middle = |band: &SpriteBand| {
        let count = band.corners().len() as f64;
        let sum = |side: fn(&(f64, f64)) -> f64| band.corners().iter().map(side).sum::<f64>();
        (
            (sum(|at| at.0) / count) as u32,
            (sum(|at| at.1) / count) as u32,
        )
    };
    let points = [middle(&band), middle(&other)];
    for (draw, light) in [(plain, 1.0), (shaded, 0.5)] {
        let seen = drawn(&mut atlas, vec![draw], &points).await;
        assert_near(seen[0], Color::new(light, light, light, 1.0));
        assert_near(seen[1], BLACK);
    }
}

async fn shadows_darken_what_is_under_them() {
    let mut atlas = atlas();
    let ground = |x| SpriteDraw::whole(at(1.0), ATLAS_TEXTURE, frame(0), place(x));
    let whole = Rc::new(ShadeLattice::from_coverage(1, 1, vec![1.0; 4]));
    let uv = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let centre = ScreenPoint { x: 120.0, y: 40.0 };
    let (still, clip) = ([[1.0, 0.0], [0.0, 1.0]], vec![quad(100.0)]);
    let draws = vec![
        ground(0.0),
        ground(50.0),
        ground(100.0),
        SpriteDraw::face_shadow(at(2.0), quad(0.0), whole, 0.5),
        SpriteDraw::silhouette(
            at(2.0),
            ATLAS_TEXTURE,
            frame(1),
            (quad(50.0).to_vec(), uv, vec![0.5; 4]),
        ),
        SpriteDraw::ground_ellipse(at(2.0), centre, 30.0, 30.0, 0.8, still, clip),
    ];
    let points = [(20, 40), (70, 40), (120, 40), (102, 22)];
    let seen = drawn(&mut atlas, draws, &points).await;
    let grey = Color::new(0.5, 0.5, 0.5, 1.0);
    assert_near(seen[0], grey);
    assert_near(seen[1], grey);
    assert!(seen[2].r < 0.35, "dark in the middle: {:?}", seen[2]);
    assert_near(seen[3], WHITE);
}

async fn particles_light_and_reflections_are_drawn() {
    let mut atlas = atlas();
    let faces = |x: f64| {
        let mut faces = voxel_faces(1.0, 40.0, 20.0, 20.0);
        for side in [&mut faces.top, &mut faces.left, &mut faces.right] {
            for point in side.iter_mut() {
                *point = (point.0 + x, point.1 + 50.0);
            }
        }
        faces
    };
    let puff = |x| SpriteDraw::voxel(at(1.0), faces(x), [CLAY; 3]);
    let light = GlowQuad {
        corners: quad(150.0),
        alphas: [0.5; 4],
    };
    let uv = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let mirrored = SpriteDraw::reflection(
        at(1.0),
        ATLAS_TEXTURE,
        frame(2),
        quad(200.0).to_vec(),
        uv,
        WHITE,
    );
    let draws = vec![
        puff(20.0),
        puff(70.0).cloud_seeded(4),
        puff(120.0).lit(1.0),
        SpriteDraw::glow(at(1.0), vec![light], WHITE),
        mirrored,
    ];
    let points = [(20, 40), (70, 40), (120, 40), (170, 40), (220, 40), (2, 22)];
    let seen = drawn(&mut atlas, draws, &points).await;
    for blob in &seen[..3] {
        assert_near(*blob, CLAY);
    }
    assert_near(seen[3], Color::new(0.5, 0.5, 0.5, 1.0));
    assert_near(seen[4], LEAF);
    assert_near(seen[5], BLACK);
}

async fn without_its_shader_the_water_is_not_drawn() {
    let mut atlas = atlas();
    let (world, shore) = ([(0.0, 0.0); 4], [1.0; 4]);
    let draws = vec![
        SpriteDraw::water(at(1.0), quad(0.0), world, shore),
        SpriteDraw::foam(at(1.0), quad(0.0), world, shore),
        SpriteDraw::wall_foam(at(1.0), quad(0.0), world),
    ];
    assert_near(drawn(&mut atlas, draws, &[(20, 40)]).await[0], BLACK);
}

async fn a_sheet_that_arrives_late_can_be_drawn() {
    let mut atlas = atlas();
    assert!(atlas.sheet("/walk.png").is_none());
    let texture = Texture2D::from_image(&artwork());
    atlas.add_sheets(vec![("walk.png".to_owned(), texture)], &manifest());
    let sheet = atlas.sheet("/walk.png").expect("it has arrived").clone();
    assert_eq!((sheet.columns(), sheet.rows()), (2, 1));
    assert_eq!(sheet.poses(), ["up", "down"]);
    assert_eq!(sheet.frame(3, 3), frame(2), "poses go round");

    let pose = SpriteDraw::whole(at(1.0), sheet.texture, sheet.frame(0, 1), place(0.0));
    assert_near(drawn(&mut atlas, vec![pose], &[(20, 40)]).await[0], LEAF);
}

async fn a_sprite_stands_on_the_ground() {
    let atlas = atlas();
    let ground = ScreenPoint { x: 100.0, y: 80.0 };
    let (cut, layout) = atlas.standing("/clay.png", ground, 40.0).expect("packed");
    assert_eq!(cut, frame(1));
    assert_eq!(
        (layout.x, layout.y, layout.width, layout.height),
        (80.0, 40.0, 40.0, 40.0)
    );
    assert!(atlas.standing("/nothing.png", ground, 40.0).is_none());
    assert!(SpriteAtlas::on_screen(layout));
    assert!(!SpriteAtlas::on_screen(SpriteLayout { x: -41.0, ..layout }));
    let mask = atlas.cover_mask("/clay.png").expect("measured");
    assert!(mask.solid_at(0.5, 0.5));
}

fn view() -> ProjectionConfig {
    ProjectionConfig {
        tile_width: 40.0,
        tile_height: 20.0,
        elevation_step: Some(16.0),
        origin_x: 0.0,
        origin_y: 0.0,
    }
}

async fn the_scene_writes_its_depth_and_hides_the_light_behind_it() {
    let mut atlas = atlas();
    let frame_of = DepthFrame::new(view(), 0.0, screen_height(), GridPoint { x: 0.0, y: 0.0 });
    let water = SpriteDraw::water(at(150.0), quad(150.0), [(0.0, 0.0); 4], [1.0; 4]);
    let puff = SpriteDraw::voxel(at(150.0), voxel_faces(1.0, 40.0, 20.0, 20.0), [CLAY; 3]);
    let shade = Rc::new(ShadeLattice::from_coverage(1, 1, vec![0.0; 4]));
    let mut body = SpriteDraw::shaded(at(150.0), ATLAS_TEXTURE, frame(1), place(100.0), shade);
    body.focus = Focus::Subject;
    let scene = vec![
        SpriteDraw::whole(at(150.0), ATLAS_TEXTURE, frame(1), place(0.0)),
        SpriteDraw::leaning(at(150.0), ATLAS_TEXTURE, frame(1), quad(200.0), None),
        water,
        body,
        puff,
    ];
    let map = DepthMap::new(screen_width(), screen_height());
    let pass = Box::leak(Box::new(DepthMaterial::load().expect("depth loads")));
    map.begin(pass, &frame_of);
    draw_depth(&mut atlas, &scene, &frame_of);
    map.end();
    set_default_camera();

    let image = map.texture().get_texture_data();
    let drawn_texels = image.get_image_data().iter().filter(|texel| texel[2] > 0);
    let depths: Vec<f32> = drawn_texels
        .map(|texel| f32::from(u16::from_be_bytes([texel[0], texel[1]])))
        .map(|code| code / 65535.0 * DEPTH_SPAN + DEPTH_MIN)
        .collect();
    assert!(depths.len() > 1000, "{}", depths.len());
    let standing = 150.0 / screen_height();
    assert!(depths.iter().any(|depth| (depth - standing).abs() < 1e-3));

    let glow = |x| {
        let light = GlowQuad {
            corners: quad(x),
            alphas: [1.0; 4],
        };
        SpriteDraw::glow(at(100.0), vec![light], WHITE)
    };
    assert!(!atlas.aim_glow(&map, &frame_of), "there is no material yet");
    atlas.set_glow_material(Some(GlowMaterial::load().expect("glow loads")));
    assert!(atlas.has_glow_material() && atlas.aim_glow(&map, &frame_of));
    let points = [(20, 40), (70, 40)];
    let seen = drawn(&mut atlas, vec![glow(0.0), glow(50.0)], &points).await;
    assert_near(seen[0], BLACK);
    assert_near(seen[1], WHITE);
    atlas.release_glow();
    assert_near(drawn(&mut atlas, vec![glow(0.0)], &points).await[0], WHITE);
    std::mem::forget(atlas);
}

async fn artwork_in_front_takes_the_corners_of_a_light() {
    let atlas = atlas();
    let scene = [SpriteDraw::whole(
        at(20.0),
        ATLAS_TEXTURE,
        frame(1),
        place(20.0),
    )];
    let light = GlowQuad {
        corners: [(0.0, 30.0), (40.0, 30.0), (40.0, 50.0), (0.0, 50.0)],
        alphas: [1.0; 4],
    };
    let mut glows = [SpriteDraw::glow(at(10.0), vec![light], WHITE).hidden_by_scene(None)];
    crate::sprites::hide_behind_scene(&atlas, &scene, &mut glows);
    let DrawKind::Glow { quads, .. } = &glows[0].kind else {
        unreachable!("it was a glow");
    };
    assert_eq!(quads[0].alphas, [1.0, 0.0, 0.0, 1.0]);
}

#[test]
fn an_atlas_draws_every_kind_of_sprite() {
    GpuSuite::DEFAULT.run(
        "sprites::queue::tests::an_atlas_draws_every_kind_of_sprite",
        &[
            ("the draw order", || {
                check(what_is_nearer_covers_what_is_behind())
            }),
            ("tint, shade and opacity", || {
                check(a_sprite_takes_a_tint_a_shade_and_an_opacity())
            }),
            ("a band", || check(a_band_shows_only_its_cell())),
            ("shadows", || check(shadows_darken_what_is_under_them())),
            ("particles, light and reflections", || {
                check(particles_light_and_reflections_are_drawn())
            }),
            ("water without a shader", || {
                check(without_its_shader_the_water_is_not_drawn())
            }),
            ("a late sheet", || {
                check(a_sheet_that_arrives_late_can_be_drawn())
            }),
            ("a standing sprite", || {
                check(a_sprite_stands_on_the_ground())
            }),
            ("the depth of the scene", || {
                check(the_scene_writes_its_depth_and_hides_the_light_behind_it())
            }),
            ("a light behind artwork", || {
                check(artwork_in_front_takes_the_corners_of_a_light())
            }),
        ],
    );
}
