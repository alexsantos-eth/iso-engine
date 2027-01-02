//! An island of blocks: a road that climbs, grass that gives way to sand, and waves on its shores.
//!
//! Run it with `cargo run --example blocks`. Press the left button on a cell to lay a road, and the right one to take it
//! away. Set `ISO_ENGINE_SHOT=shot.png` to save a frame and quit.

use iso_engine::assets::{AssetManifest, InkBox, MANIFEST_SCHEMA_VERSION, SpriteFrame};
use iso_engine::blocks::{BlockArt, BlockSet, BlockWorld, MaskArt, RoadArt, collect_blocks};
use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;
use iso_engine::scene::{SceneConfig, SceneLight, SceneMaterial, SceneWater};
use iso_engine::sprites::{SpriteAtlas, draw_sorted};
use iso_engine::terrain::BasicMaterial::{Bare, Cover, Road, Shore, Stairs, Water};
use iso_engine::water::{ShoreField, WaterCell};

/// The island, a letter for each cell: water, shore, cover, bare ground, road and stairs.
const ISLAND: [&str; 14] = [
    "~~~~~~~~~~~~~~",
    "~~~....~~~~~~~",
    "~~..cccc..~~~~",
    "~..ccccccc..~~",
    "~.cccrrrccc.~~",
    "~.cccrcrccc..~",
    "~.cccrrrrrsrr.",
    "~..ccbbccccr.~",
    "~~.cbbbcccc.~~",
    "~~.ccbbccc..~~",
    "~~..cccc...~~~",
    "~~~....~~~~~~~",
    "~~~~~~~~~~~~~~",
    "~~~~~~~~~~~~~~",
];
/// How many cells of the island, from its left edge, are one block higher.
const PLATEAU: std::ops::RangeInclusive<i32> = 3..=10;

/// A block on the screen: a tile of 64 by 32 pixels, 20 pixels high.
const TILE: ProjectionConfig = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 0.0,
    origin_y: 0.0,
};
const BLOCK: f32 = 20.0;
/// The level of the water, under the shore.
const SEA_LEVEL: i32 = -1;
const FRAME: (u32, u32) = (64, 52);
/// Blocks across the page, and the room each takes.
const ACROSS: u32 = 16;
const PITCH: (u32, u32) = (66, 54);
const ROWS: u32 = 4;

const fn rgb(red: u8, green: u8, blue: u8) -> mq::Color {
    mq::Color::new(
        red as f32 / 255.0,
        green as f32 / 255.0,
        blue as f32 / 255.0,
        1.0,
    )
}
const GRASS: mq::Color = rgb(134, 185, 88);
const SAND: mq::Color = rgb(235, 213, 151);
const EARTH: mq::Color = rgb(176, 131, 93);
const PAVED: mq::Color = rgb(206, 196, 178);
const SEA: mq::Color = rgb(64, 138, 176);

fn darker(color: mq::Color, by: f32) -> mq::Color {
    mq::Color::new(color.r * by, color.g * by, color.b * by, color.a)
}

/// Where a block is on the page.
fn slot(index: u32) -> SpriteFrame {
    SpriteFrame {
        x: index % ACROSS * PITCH.0,
        y: index / ACROSS * PITCH.1,
        width: FRAME.0,
        height: FRAME.1,
    }
}

fn art(index: u32) -> BlockArt {
    // The middle of the cell at the bottom of the block is 36 pixels down the frame.
    BlockArt {
        frame: slot(index),
        ink: InkBox {
            x: -0.5,
            y: -36.0 / 64.0,
            width: 1.0,
            height: 52.0 / 64.0,
        },
    }
}

/// Paints a block whose top has the colour `top` at each point of its cell, from 0 to 1 along x and y.
fn paint(image: &mut mq::Image, index: u32, side: mq::Color, top: impl Fn(f32, f32) -> mq::Color) {
    let frame = slot(index);
    for (px, py) in (0..FRAME.0).flat_map(|x| (0..FRAME.1).map(move |y| (x, y))) {
        let across = (px as f32 + 0.5 - 32.0) / 32.0;
        let down = (py as f32 + 0.5 - 16.0) / 16.0;
        let edge = 1.0 - across.abs();
        let (x, y) = ((1.0 - down + across) / 2.0, (1.0 - down - across) / 2.0);
        let mut color = if down <= edge + 0.1 {
            top(x.clamp(0.0, 1.0), y.clamp(0.0, 1.0))
        } else {
            darker(side, if across < 0.0 { 0.68 } else { 0.82 })
        };
        // What is outside keeps its colour without opacity, or smoothing would draw a dark line around it.
        if down < 0.03 - edge || down > edge + BLOCK / 16.0 {
            color.a = 0.0;
        }
        image.set_pixel(frame.x + px, frame.y + py, color);
    }
}

/// Whether the point `(x, y)` of a cell is on a road that joins the sides of `mask`.
fn on_road(mask: u8, x: f32, y: f32) -> bool {
    let within = |at: f32| (0.22..=0.78).contains(&at);
    let arms = [
        (1, x > 0.5 && within(y)),
        (2, y > 0.5 && within(x)),
        (4, x < 0.5 && within(y)),
        (8, y < 0.5 && within(x)),
    ];
    within(x) && within(y) || arms.iter().any(|(bit, inside)| mask & bit != 0 && *inside)
}

/// How near the point `(x, y)` of a cell is to the corners of `mask`, from 0 to 1.
fn near_corners(mask: u8, x: f32, y: f32) -> f32 {
    let corners = [
        (1, x * (1.0 - y)),
        (2, x * y),
        (4, (1.0 - x) * y),
        (8, (1.0 - x) * (1.0 - y)),
    ];
    let taken = corners.iter().filter(|(bit, _)| mask & bit != 0);
    taken.map(|(_, share)| share).sum()
}

/// Paints the page and says which block is for what.
fn blocks() -> (mq::Image, BlockSet<BasicMaterial>) {
    let (width, height) = (ACROSS * PITCH.0, ROWS * PITCH.1);
    // Under the colours go the normals, at half the size. The ground is flat, so all of them point up.
    let up = mq::Color::new(0.5, 0.5, 1.0, 1.0);
    let mut image = mq::Image::gen_image_color(width as u16, (height * 3 / 2) as u16, up);
    let mut set = BlockSet::new();
    let plain = [
        (Water, SEA),
        (Shore, SAND),
        (Bare, EARTH),
        (Cover, GRASS),
        (Road, PAVED),
        (Stairs, PAVED),
    ];
    for (index, (material, color)) in (0..).zip(plain) {
        let side = if material == Cover { EARTH } else { color };
        paint(&mut image, index, side, |_, _| color);
        set = set.with_plain(material, art(index));
    }
    // Stairs are bands that get lighter as they go up.
    for (index, (dx, dy)) in (6..).zip([(1, 0), (0, 1), (-1, 0), (0, -1)]) {
        paint(&mut image, index, PAVED, |x, y| {
            let along = (x - 0.5) * dx as f32 + (y - 0.5) * dy as f32 + 0.5;
            darker(PAVED, 0.7 + 0.1 * (along * 3.99).floor())
        });
        set = set.with_stairs(WorldCoord { x: dx, y: dy }, art(index));
    }
    for mask in 0..16u8 {
        let index = u32::from(mask);
        paint(&mut image, ACROSS + index, EARTH, |x, y| {
            if on_road(mask, x, y) { PAVED } else { GRASS }
        });
        for (row, soft) in [(2, SAND), (3, EARTH)] {
            paint(&mut image, row * ACROSS + index, EARTH, |x, y| {
                if near_corners(mask, x, y) > 0.5 {
                    soft
                } else {
                    GRASS
                }
            });
        }
    }
    let row = |row: u32| MaskArt::new(move |mask| Some(art(row * ACROSS + u32::from(mask))));
    let set = set
        .with_roads(RoadArt::new(row(1)))
        .with_blend(Cover, Shore, row(2))
        .with_blend(Cover, Bare, row(3));
    (image, set)
}

/// The columns of the island and how far its water is from the shore.
struct Island {
    columns: Vec<TerrainColumn>,
    shore: ShoreField,
}

const SIDE: i32 = ISLAND.len() as i32;

impl Island {
    fn new() -> Self {
        let columns: Vec<TerrainColumn> = (0..SIDE)
            .flat_map(|x| (0..SIDE).map(move |y| WorldCoord { x, y }))
            .map(|cell| {
                let surface = match ISLAND[cell.y as usize].as_bytes()[cell.x as usize] {
                    b'~' => Water,
                    b'.' => Shore,
                    b'b' => Bare,
                    b'r' => Road,
                    b's' => Stairs,
                    _ => Cover,
                };
                let level = match surface {
                    Water => SEA_LEVEL,
                    Shore => 0,
                    _ => i32::from(PLATEAU.contains(&cell.x)),
                };
                TerrainColumn::new(cell, level, surface)
            })
            .collect();
        let is_water = |x: i32, y: i32| {
            let inside = (0..SIDE).contains(&x) && (0..SIDE).contains(&y);
            !inside || columns[(x * SIDE + y) as usize].surface == Water
        };
        let shore = ShoreField::new((-1, -1), (SIDE, SIDE), is_water);
        Self { columns, shore }
    }

    fn index_of(cell: WorldCoord) -> Option<usize> {
        let inside = (0..SIDE).contains(&cell.x) && (0..SIDE).contains(&cell.y);
        inside.then_some((cell.x * SIDE + cell.y) as usize)
    }
}

impl BlockWorld for Island {
    type Material = BasicMaterial;

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn> {
        Self::index_of(cell).map(|index| self.columns[index])
    }

    fn water_at(&self, cell: WorldCoord) -> Option<WaterCell> {
        let column = self.column_at(cell)?;
        (column.surface == Water).then(|| WaterCell {
            level: f64::from(SEA_LEVEL),
            elevation: f64::from(SEA_LEVEL),
            shore: self.shore.corners(cell.x, cell.y),
        })
    }
}

/// The cell under a point of the screen, looking at the highest ground first.
fn cell_under(island: &Island, at: (f64, f64), view: ProjectionConfig) -> Option<WorldCoord> {
    (0..=1).rev().find_map(|level| {
        let lift = f64::from(level) * view.elevation_step.unwrap_or_default();
        let across = (at.0 - view.origin_x) / view.tile_width;
        let up = (view.origin_y - lift - at.1) / view.tile_height;
        let cell = WorldCoord {
            x: (up + across).floor() as i32,
            y: (up - across).floor() as i32,
        };
        let column = island.column_at(cell)?;
        (column.elevation == level).then_some(cell)
    })
}

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: blocks".to_owned(),
        window_width: 1200,
        window_height: 760,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let (image, set) = blocks();
    let manifest = AssetManifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        atlas: "blocks.png".to_owned(),
        atlas_size: SpriteFrame {
            x: 0,
            y: 0,
            width: u32::from(image.width),
            height: u32::from(image.height),
        },
        entries: Vec::new(),
    };
    let page = mq::Texture2D::from_image(&image);
    let mut atlas = SpriteAtlas::new(vec![page], vec![(0, 0)], Vec::new(), &manifest);
    // Nothing casts a baked shadow here, so the map of shadows is empty.
    let no_shadows = mq::Texture2D::from_image(&mq::Image::gen_image_color(1, 1, mq::BLANK));
    let scene = match SceneMaterial::load(SceneConfig::DEFAULT, &no_shadows) {
        Ok(scene) => Some(scene),
        Err(error) => {
            mq::warn!("there will be no waves: {}", error);
            None
        }
    };
    let mut island = Island::new();
    let mut frame = 0;

    loop {
        let (width, height) = (mq::screen_width(), mq::screen_height());
        let zoom = f64::from(width) / 1200.0 * 1.3;
        let middle = f64::from(SIDE) * TILE.tile_height / 2.0;
        let view = ProjectionConfig {
            tile_width: TILE.tile_width * zoom,
            tile_height: TILE.tile_height * zoom,
            elevation_step: TILE.elevation_step.map(|step| step * zoom),
            origin_x: f64::from(width) / 2.0,
            origin_y: f64::from(height) / 2.0 + middle * zoom,
        };

        let pressed = [
            (mq::MouseButton::Left, Road),
            (mq::MouseButton::Right, Cover),
        ];
        for (button, surface) in pressed {
            let (x, y) = mq::mouse_position();
            let under = || cell_under(&island, (f64::from(x), f64::from(y)), view);
            if mq::is_mouse_button_down(button)
                && let Some(index) = under().and_then(Island::index_of)
                && !matches!(island.columns[index].surface, Water | Shore)
            {
                island.columns[index].surface = surface;
            }
        }

        if let Some(scene) = &scene {
            let light = SceneLight {
                sun: mq::vec3(0.55, 0.15, 0.8),
                moon: 0.0,
                relief: 1.0,
                shade: mq::Color::new(0.2, 0.25, 0.5, 0.3),
                lamps: None,
            };
            scene.set_light(&light, (width, height));
            scene.set_water(&SceneWater {
                seconds: if shot.is_some() {
                    2.0
                } else {
                    mq::get_time() as f32
                },
                wake: &[[0.0; 4]; 6],
                view,
                level: f64::from(SEA_LEVEL),
            });
        }

        mq::clear_background(mq::Color::from_rgba(37, 52, 70, 255));
        let mut queue = Vec::new();
        let screen = (f64::from(width), f64::from(height));
        collect_blocks(&island, &set, &island.columns, view, screen, &mut queue);
        let material = scene.as_ref().map(SceneMaterial::material);
        draw_sorted(&mut atlas, material, &mut queue);

        let help = "Left button to lay a road, right button to take it away.";
        mq::draw_text(help, 16.0, 28.0, 24.0, mq::WHITE);
        frame += 1;
        if frame == 5
            && let Some(path) = &shot
        {
            mq::get_screen_data().export_png(path);
            return;
        }
        mq::next_frame().await;
    }
}
