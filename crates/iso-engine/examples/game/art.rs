//! The pictures of the game, painted here so that it needs no files. A real one loads an atlas and its manifest.

use iso_engine::assets::{
    AssetEntry, AssetKind, AssetManifest, InkBox, MANIFEST_SCHEMA_VERSION, SpriteAnchor,
    SpriteFrame, SwayParams,
};
use iso_engine::blocks::{BlockArt, BlockLook, BlockPick, BlockPlace, BlockWorld};
use iso_engine::lighting::{ShadowVolume, ShadowVolumes, VolumeColumn};
use iso_engine::macroquad::prelude::*;
use iso_engine::prelude::*;
use iso_engine::sprites::SpriteConfig;

/// Pixels of a block of height, where a tile is 64 pixels wide.
const BLOCK: f32 = 20.0;

/// A round part of a model: its centre in tiles and in blocks over the ground, its radius in tiles and its colour.
type Ball = ((f32, f32, f32), f32, u32);

const TREE: [Ball; 9] = [
    ((0.0, 0.0, 0.2), 0.12, 0x8a5a3c),
    ((0.0, 0.0, 0.6), 0.11, 0x8a5a3c),
    ((0.0, 0.0, 1.0), 0.11, 0x8a5a3c),
    ((0.0, 0.0, 1.4), 0.11, 0x8a5a3c),
    ((0.24, 0.0, 2.3), 0.3, 0x4f8d43),
    ((0.0, 0.24, 2.3), 0.3, 0x4f8d43),
    ((-0.22, 0.0, 2.1), 0.3, 0x5f9e4f),
    ((0.0, -0.22, 2.1), 0.3, 0x5f9e4f),
    ((0.0, 0.0, 3.1), 0.34, 0x6cae58),
];
const HERO: [Ball; 2] = [
    ((0.0, 0.0, 0.5), 0.17, 0xd9653b),
    ((0.0, 0.0, 1.2), 0.18, 0xf2c79b),
];
const MUSHROOM: [Ball; 3] = [
    ((0.0, 0.0, 0.2), 0.08, 0xf3e6cf),
    ((0.06, -0.06, 0.55), 0.16, 0xc8352f),
    ((-0.04, 0.04, 0.6), 0.15, 0xdc4a3f),
];
const HEN: [Ball; 3] = [
    ((0.0, 0.0, 0.35), 0.15, 0xf4ece0),
    ((-0.1, -0.1, 0.75), 0.09, 0xf4ece0),
    ((-0.13, -0.13, 1.0), 0.04, 0xd8433a),
];

const LAMP: [Ball; 9] = [
    ((0.0, 0.0, 0.10), 0.07, 0x6b5a4c),
    ((0.0, 0.0, 0.34), 0.07, 0x6b5a4c),
    ((0.0, 0.0, 0.58), 0.07, 0x6b5a4c),
    ((0.0, 0.0, 0.82), 0.07, 0x6b5a4c),
    ((0.0, 0.0, 1.06), 0.07, 0x6b5a4c),
    ((0.0, 0.0, 1.30), 0.07, 0x6b5a4c),
    ((0.0, 0.0, 1.54), 0.07, 0x6b5a4c),
    ((0.0, 0.0, 1.9), 0.13, 0xffd98a),
    ((0.0, 0.0, 2.25), 0.09, 0x6b5a4c),
];

/// How the trees bend: where, how far and how slowly.
const SWAY: SwayParams = SwayParams {
    cut: 0.72,
    amplitude: 1.6,
    period: 3_400.0,
};

/// The page holds its colours in the top two thirds and its normals, at half the size, below.
const PAGE: (u16, u16) = (400, 192);

const fn frame(x: u32, width: u32, height: u32) -> SpriteFrame {
    SpriteFrame {
        x,
        y: 0,
        width,
        height,
    }
}
const WHITE_PATCH: SpriteFrame = frame(0, 8, 8);
const BLOCK_FRAME: SpriteFrame = frame(280, 64, 52);
const MODELS: [(&str, SpriteFrame, &[Ball]); 5] = [
    ("/tree.png", frame(16, 96, 112), &TREE),
    ("/hero.png", frame(120, 48, 64), &HERO),
    ("/mushroom.png", frame(176, 40, 48), &MUSHROOM),
    ("/hen.png", frame(224, 40, 56), &HEN),
    ("/lamp.png", frame(352, 32, 72), &LAMP),
];

/// Where a model goes on a tile of 64 pixels: its feet are 16 pixels over the bottom of the frame.
fn ink(frame: SpriteFrame) -> InkBox {
    let (width, height) = (f64::from(frame.width), f64::from(frame.height));
    InkBox {
        x: -width / 128.0,
        y: (16.0 - height) / 64.0,
        width: width / 64.0,
        height: height / 64.0,
    }
}

/// Where a block goes: the middle of the cell at its bottom is 36 pixels down the frame.
const BLOCK_INK: InkBox = InkBox {
    x: -0.5,
    y: -36.0 / 64.0,
    width: 1.0,
    height: 52.0 / 64.0,
};

/// Paints a model and, under it on the page, the direction each of its points faces.
fn paint(image: &mut Image, frame: SpriteFrame, model: &[Ball]) {
    let feet = (
        frame.x as f32 + frame.width as f32 / 2.0,
        frame.height as f32 - 16.0,
    );
    for &((x, y, z), radius, color) in model {
        let centre = (feet.0 + (x - y) * 32.0, feet.1 - (x + y) * 16.0 - z * BLOCK);
        let radius = radius * 64.0;
        let box_of = |at: f32| (at - radius) as u32..=(at + radius) as u32;
        for (px, py) in box_of(centre.0).flat_map(|px| box_of(centre.1).map(move |py| (px, py))) {
            let across = (px as f32 - centre.0) / radius;
            let down = (py as f32 - centre.1) / radius;
            if across * across + down * down > 1.0 {
                continue;
            }
            let toward = (1.0 - across * across - down * down).sqrt();
            // The screen seen from above: right is between two walls, and up is part height and part depth.
            let normal = vec3(
                0.7 * across + 0.4 * toward,
                -0.7 * across + 0.4 * toward,
                0.8 * toward - 0.6 * down,
            );
            let coded = ((normal.normalize() + 1.0) / 2.0).extend(1.0);
            image.set_pixel(px, py, Color::from_hex(color));
            image.set_pixel(px / 2, 128 + py / 2, Color::from_vec(coded));
        }
    }
}

/// Paints a white block: its top and the two darker sides the camera sees.
fn paint_block(image: &mut Image) {
    let up = Color::new(0.5, 0.5, 1.0, 1.0);
    for (x, y) in (0..64u32).flat_map(|x| (0..52u32).map(move |y| (x, y))) {
        let across = x as f32 + 0.5 - 32.0;
        let down = y as f32 + 0.5 - 16.0;
        let edge = 16.0 - across.abs() / 2.0;
        image.set_pixel((BLOCK_FRAME.x + x) / 2, 128 + y / 2, up);
        let inside = down >= 0.5 - edge && down <= edge + BLOCK;
        let light = match (down <= edge + 1.5, across < 0.0) {
            (true, _) => 1.0,
            (false, true) => 0.68,
            (false, false) => 0.82,
        };
        // What is outside keeps the colour without its opacity, or smoothing would draw a dark line around it.
        let color = Color::new(light, light, light, f32::from(u8::from(inside)));
        image.set_pixel(BLOCK_FRAME.x + x, y, color);
    }
}

/// One white block, tinted with the colour of each material.
pub struct Ground(BlockArt);

impl BlockLook for Ground {
    type Material = BasicMaterial;

    fn pick<W: BlockWorld<Material = BasicMaterial>>(
        &self,
        _: &BlockPlace<'_, W>,
    ) -> Option<BlockPick<BasicMaterial>> {
        Some(self.0.into())
    }

    fn tint(&self, material: BasicMaterial, cell: WorldCoord) -> Color {
        let color = match material {
            BasicMaterial::Water => 0x4a9dc4,
            BasicMaterial::Shore => 0xebd597,
            BasicMaterial::Bare => 0xb0835d,
            _ => 0x86b958,
        };
        let color = Color::from_hex(color).to_vec();
        let light = 1.0 - 0.03 * ((cell.x + cell.y) & 1) as f32;
        Color::from_vec((color * light).truncate().extend(1.0))
    }
}

/// Everything the engine needs to draw the game.
pub fn artwork() -> Artwork<Ground> {
    let mut image = Image::gen_image_color(PAGE.0, PAGE.1, BLANK);
    for (x, y) in (0..8).flat_map(|x| (0..8).map(move |y| (x, y))) {
        image.set_pixel(x, y, WHITE);
    }
    paint_block(&mut image);
    let mut entries = vec![
        entry(SpriteConfig::DEFAULT.white_patch, WHITE_PATCH, BLOCK_INK),
        entry("/block.png", BLOCK_FRAME, BLOCK_INK),
    ];
    for (name, frame, model) in MODELS {
        paint(&mut image, frame, model);
        entries.push(AssetEntry {
            sway: (name == "/tree.png").then_some(SWAY),
            ..entry(name, frame, ink(frame))
        });
    }
    let manifest = AssetManifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        atlas: "atlas.png".to_owned(),
        atlas_size: frame(0, u32::from(PAGE.0), u32::from(PAGE.1)),
        entries,
    };
    Artwork::new(&image, &manifest, |atlas| {
        Ground(BlockArt::find(atlas, "/block.png").expect("the block was just painted"))
    })
    .with_volumes(ShadowVolumes::new([(
        "/tree.png".to_owned(),
        volume(&TREE),
    )]))
}

/// The solid shape of a tree, in columns of a sixteenth of a tile, which the light of the lamps throws on the ground.
fn volume(model: &[Ball]) -> ShadowVolume {
    const SIDE: f64 = 1.0 / 16.0;
    let (trunk, crown) = model.split_at(4);
    let mut columns = Vec::new();
    for (i, j) in (-10..10).flat_map(|i| (-10..10).map(move |j| (i, j))) {
        let (x, y) = ((f64::from(i) + 0.5) * SIDE, (f64::from(j) + 0.5) * SIDE);
        let run = |balls: &[Ball]| {
            let runs = balls.iter().filter_map(|&((bx, by, bz), radius, _)| {
                let away = (x - f64::from(bx)).hypot(y - f64::from(by)) / f64::from(radius);
                let half = (1.0 - away * away).sqrt() * f64::from(radius * 64.0 / BLOCK);
                (away < 1.0).then(|| (f64::from(bz) - half, f64::from(bz) + half))
            });
            runs.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
        };
        let runs: Vec<(f64, f64)> = [run(trunk), run(crown)].into_iter().flatten().collect();
        if let Some(&first) = runs.first() {
            columns.push(VolumeColumn {
                x,
                y,
                runs: [first, runs.get(1).copied().unwrap_or(first)],
                len: runs.len() as u8,
            });
        }
    }
    ShadowVolume::new(SIDE, columns)
}

fn entry(name: &str, frame: SpriteFrame, ink: InkBox) -> AssetEntry {
    AssetEntry {
        id: name.to_owned(),
        kind: AssetKind::Entity,
        source: name.to_owned(),
        data_tiles: None,
        frame: Some(frame),
        frames: None,
        texture: None,
        texture_size: None,
        sheet: None,
        anchor: SpriteAnchor { x: 0.5, y: 1.0 },
        ink: Some(ink),
        color_variants: 1,
        sway: None,
    }
}
