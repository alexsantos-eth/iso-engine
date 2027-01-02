use iso_engine_core::grid::ChunkCoord;
use iso_engine_core::projection::{GridPoint, project_block};

use super::super::LandConfig;
use super::super::artwork::tests::artwork;
use super::super::scenery::tests::{Meadow, at};
use super::*;
use crate::gpu::{GpuSuite, check};
use crate::sprites::DrawKind;

const VIEW: ProjectionConfig = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 100.0,
    origin_y: 400.0,
};

/// The columns of the atlas that the water shows of a post on the row `y`.
fn shown(land: &Land<Meadow>, y: f64, mirrored: Mirrored<'_>) -> Vec<u32> {
    let atlas = artwork().atlas;
    let on = project_block(GridPoint { x: 3.5, y }, -1.0, VIEW);
    let feet = ScreenPoint {
        x: on.screen_x,
        y: on.screen_y,
    };
    let (frame, layout) = atlas
        .standing("/post.png", feet, VIEW.tile_width)
        .expect("it is there");
    let sprite = ReflectionSprite {
        texture: 0,
        frame,
        layout,
        feet,
        elevation: -1.0,
        lift: 0.0,
    };
    let mut queue = Vec::new();
    let with = (land, &EngineConfig::DEFAULT);
    push_mirrored(with, &atlas, (&sprite, mirrored), VIEW, &mut queue);
    let frames = queue.iter().map(|draw| match &draw.kind {
        DrawKind::Reflection { frame, .. } => frame.x,
        _ => panic!("the water only shows reflections"),
    });
    frames.collect()
}

async fn the_water_shows_what_stands_by_it() {
    let mut land = Land::new(Meadow, LandConfig::DEFAULT);
    land.make_around(at(0, 0));
    land.measure_shores(&[ChunkCoord { cx: 0, cy: 0 }]);
    let own = shown(&land, 9.5, Mirrored::Standing);
    assert!(!own.is_empty() && own.iter().all(|&x| x == 76));
    assert!(shown(&land, 9.5, Mirrored::Nothing).is_empty());
    assert!(
        shown(&land, 2.5, Mirrored::Standing).is_empty(),
        "it is dry"
    );
    let drawn = shown(&land, 9.5, Mirrored::Artwork("/bench.png"));
    assert!(!drawn.is_empty() && drawn.iter().all(|&x| x == 124));
    assert_eq!(shown(&land, 9.5, Mirrored::Artwork("/none.png")), own);
}

#[test]
fn things_are_mirrored() {
    GpuSuite::DEFAULT.run(
        "game::mirrored::tests::things_are_mirrored",
        &[("a shore", || check(the_water_shows_what_stands_by_it()))],
    );
}
