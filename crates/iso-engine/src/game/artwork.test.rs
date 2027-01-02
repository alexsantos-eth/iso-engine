use iso_engine_core::assets::{
    AssetEntry, AssetKind, InkBox, MANIFEST_SCHEMA_VERSION, SheetLayout, SpriteAnchor, SpriteFrame,
};
use iso_engine_core::terrain::BasicMaterial;
use macroquad::prelude::{BLANK, BLUE, Color, GREEN, RED, WHITE};

use super::*;
use crate::blocks::{BlockArt, BlockSet};
use crate::gpu::{GpuSuite, check};

const fn frame(x: u32, width: u32, height: u32) -> SpriteFrame {
    SpriteFrame {
        x,
        y: 0,
        width,
        height,
    }
}

/// Where a drawing goes, in tiles, when it is centred and its bottom is `down` from the ground.
const fn ink(width: f64, height: f64, down: f64) -> InkBox {
    InkBox {
        x: -width / 2.0,
        y: down - height,
        width,
        height,
    }
}

fn entry(id: &str, frame: SpriteFrame, ink: InkBox) -> AssetEntry {
    AssetEntry {
        id: id.to_owned(),
        kind: AssetKind::Entity,
        source: id.to_owned(),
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

/// Plain rectangles that face up: green ground, red posts, white benches and someone blue.
pub fn artwork() -> Artwork<BlockSet<BasicMaterial>> {
    let blue = frame(104, 16, 32);
    let drawn = [
        ("/white.png", frame(0, 8, 8), ink(1.0, 1.0, 0.0), WHITE),
        (
            "/block.png",
            frame(8, 64, 52),
            ink(1.0, 0.8125, 0.25),
            GREEN,
        ),
        ("/post.png", frame(76, 24, 48), ink(0.375, 1.5, 0.1), RED),
        ("/hero.png", blue, ink(0.25, 0.5, 0.05), BLUE),
        (
            "/bench.png",
            frame(124, 64, 24),
            ink(2.0, 0.75, 0.25),
            WHITE,
        ),
    ];
    let mut page = Image::gen_image_color(192, 96, BLANK);
    for y in 64..96 {
        for x in 0..192 {
            page.set_pixel(x, y, Color::new(0.5, 0.5, 1.0, 1.0));
        }
    }
    let mut entries = Vec::new();
    for (name, frame, ink, color) in drawn {
        for x in frame.x..frame.x + frame.width {
            for y in 0..frame.height {
                page.set_pixel(x, y, color);
            }
        }
        entries.push(entry(name, frame, ink));
    }
    entries.push(AssetEntry {
        frame: None,
        frames: Some(vec![frame(104, 8, 32), frame(112, 8, 32)]),
        sheet: Some(SheetLayout {
            columns: 2,
            rows: 1,
            facings: vec!["east".to_owned()],
            poses: vec!["up".to_owned(), "down".to_owned()],
        }),
        ..entry("/walk.png", blue, ink(0.125, 0.5, 0.05))
    });
    let manifest = AssetManifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        atlas: "atlas.png".to_owned(),
        atlas_size: frame(0, 192, 96),
        entries,
    };
    let config = SpriteConfig {
        white_patch: "/white.png",
        ..SpriteConfig::DEFAULT
    };
    Artwork::with_config(config, &page, &manifest, |atlas| {
        let block = BlockArt::find(atlas, "/block.png").expect("it was just painted");
        BlockSet::new()
            .with_plain(BasicMaterial::Cover, block)
            .with_plain(BasicMaterial::Water, block)
    })
}

async fn the_look_is_chosen_from_the_atlas() {
    let artwork = artwork();
    assert!(artwork.look.plain(BasicMaterial::Cover).is_some());
    assert!(artwork.look.plain(BasicMaterial::Shore).is_none());
    assert!(artwork.atlas.asset("/post.png").is_some());
    let cover = artwork
        .atlas
        .cover_mask("/post.png")
        .expect("it is measured");
    assert!(cover.solid_at(0.5, 0.5));
    let same = artwork.with_volumes(ShadowVolumes::new([]));
    assert!(same.atlas.asset("/post.png").is_some());
}

#[test]
fn the_artwork_is_measured() {
    GpuSuite::DEFAULT.run(
        "game::artwork::tests::the_artwork_is_measured",
        &[("a page", || check(the_look_is_chosen_from_the_atlas()))],
    );
}
