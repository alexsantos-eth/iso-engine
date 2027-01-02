use iso_engine_core::lighting::{BoxMetrics, ShadowVolume, ShadowVolumes, VolumeColumn};
use macroquad::prelude::Color;

use super::super::artwork::tests::artwork;
use super::super::scenery::tests::{Meadow, at, bench, post};
use super::super::{LandConfig, Shine, Sky};
use super::*;
use crate::gpu::{GpuSuite, check};

const VIEW: ProjectionConfig = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 160.0,
    origin_y: 120.0,
};
const HOME: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };

fn moment(night: f32) -> Moment {
    let dark = 1.0 - 0.7 * night;
    let grade = PhaseGrade {
        tint: Color::new(dark, dark, dark, 1.0),
        ..Sky::DEFAULT.grade
    };
    Moment {
        grade,
        night,
        seconds: 1.0,
    }
}

/// A post that is solid, so that lights throw its shadow.
fn shadows(config: &EngineConfig) -> BakedShadows {
    let column = VolumeColumn {
        x: 0.0,
        y: 0.0,
        runs: [(0.0, 2.0); 2],
        len: 1,
    };
    let post = ShadowVolume::new(0.25, vec![column]);
    let volumes = ShadowVolumes::new([("/post.png".to_owned(), post)]);
    let metrics = BoxMetrics {
        tile_width: 64.0,
        box_height: 20.0,
    };
    let masks = artwork().masks;
    BakedShadows::with_config(
        config.shadows,
        masks,
        volumes,
        metrics,
        Sky::DEFAULT.shadows,
    )
}

async fn lamps_are_found_and_throw_shadows_at_night() {
    let config = EngineConfig::DEFAULT;
    let mut land = Land::new(Meadow, LandConfig::DEFAULT);
    land.make_around(at(0, 0));
    land.put(bench(1, 2));
    land.put(post(3, 3));
    let mut shadows = shadows(&config);
    let mut lit = Lit::new(&config, (320.0, 200.0));
    let carried = Shine::FIRE.spot(GridPoint { x: 0.5, y: 0.5 }, 0.0, &config.lamps);
    let with = (&land, &config);
    lit.gather(with, &[HOME], std::iter::once(carried), &shadows);
    let middles: Vec<_> = lit.spots.iter().map(|spot| (spot.x, spot.y)).collect();
    assert_eq!(
        middles,
        [(0.5, 0.5), (2.5, 2.5)],
        "benches shine from their middle"
    );
    assert_eq!(lit.casters.len(), 2, "the two posts");

    let mut cast = |night| {
        let mut queue = Vec::new();
        lit.cast(with, moment(night), &mut shadows, VIEW, &mut queue);
        queue.len()
    };
    assert_eq!(cast(0.0), 0);
    assert!(cast(1.0) > 0);
}

async fn lamps_shape_things_only_at_night() {
    let config = EngineConfig::DEFAULT;
    let mut lit = Lit::new(&config, (320.0, 200.0));
    lit.paint(&config, moment(1.0), VIEW, (320.0, 200.0));
    assert!(
        lit.aim().is_none() && lit.glow().is_none(),
        "nothing is lit"
    );
    let at = GridPoint { x: 0.5, y: 0.5 };
    lit.spots.push(Shine::FIRE.spot(at, 0.0, &config.lamps));
    lit.paint(&config, moment(1.0), VIEW, (320.0, 200.0));
    assert!(lit.aim().is_some() && lit.glow().is_some());
    lit.paint(&config, moment(0.0), VIEW, (320.0, 200.0));
    assert!(lit.aim().is_none() && lit.glow().is_some());
}

#[test]
fn the_world_is_lit() {
    GpuSuite::DEFAULT.run(
        "game::lit::tests::the_world_is_lit",
        &[
            ("lamps", || {
                check(lamps_are_found_and_throw_shadows_at_night())
            }),
            ("maps", || check(lamps_shape_things_only_at_night())),
        ],
    );
}
