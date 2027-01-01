use super::*;

/// A low sun, which throws long shadows, and a high one.
const LOW: ShadowProjection = ShadowProjection {
    dir_x: -1.0,
    dir_y: 0.0,
    stretch: 1.6,
    alpha: 0.34,
};
const HIGH: ShadowProjection = ShadowProjection {
    dir_x: 0.6,
    dir_y: 0.8,
    stretch: 1.0,
    alpha: 0.34,
};

const PROJECTION: ProjectionConfig = ProjectionConfig {
    tile_width: 280.0,
    tile_height: 140.0,
    elevation_step: Some(70.0),
    origin_x: 400.0,
    origin_y: 300.0,
};

fn caster(elevation: f64) -> SilhouetteCaster {
    let foot = (5.5, 5.5);
    let at = project_block(
        GridPoint {
            x: foot.0,
            y: foot.1,
        },
        elevation,
        PROJECTION,
    );
    let feet = (at.screen_x, at.screen_y);
    SilhouetteCaster {
        quad: [
            (feet.0 - 40.0, feet.1 - 160.0),
            (feet.0 + 40.0, feet.1 - 160.0),
            (feet.0 + 40.0, feet.1),
            (feet.0 - 40.0, feet.1),
        ],
        feet,
        foot,
        elevation,
    }
}

fn total_area(pieces: &[SilhouettePiece]) -> f64 {
    pieces
        .iter()
        .map(|piece| {
            let n = piece.world.len();
            (0..n)
                .map(|i| {
                    let (a, b) = (piece.world[i], piece.world[(i + 1) % n]);
                    a.0 * b.1 - b.0 * a.1
                })
                .sum::<f64>()
                .abs()
                / 2.0
        })
        .sum()
}

#[test]
fn flat_ground_gets_the_whole_silhouette_once() {
    let caster = caster(0.0);
    let pieces = silhouette_pieces(&caster, &LOW, PROJECTION, |_, _| Some(0));
    let matrix = silhouette_matrix(&LOW, caster.foot, 0.0, 280.0, 70.0);
    let whole: Vec<_> = [(-40.0, -160.0), (40.0, -160.0), (40.0, 0.0), (-40.0, 0.0)]
        .map(|p| matrix.apply(p))
        .to_vec();
    let expected = {
        let n = whole.len();
        (0..n)
            .map(|i| whole[i].0 * whole[(i + 1) % n].1 - whole[(i + 1) % n].0 * whole[i].1)
            .sum::<f64>()
            .abs()
            / 2.0
    };
    assert!(pieces.len() > 1, "the shadow is cut by cell");
    assert!((total_area(&pieces) - expected).abs() < 1e-6);
}

#[test]
fn the_feet_land_under_the_feet_on_flat_ground() {
    let caster = caster(0.0);
    let pieces = silhouette_pieces(&caster, &HIGH, PROJECTION, |_, _| Some(0));
    let reads_feet = pieces.iter().any(|piece| {
        piece.points.iter().zip(&piece.uv).any(|(point, uv)| {
            (uv.1 - 1.0).abs() < 1e-9
                && (uv.0 - 0.5).abs() < 0.51
                && (point.1 - caster.feet.1).abs() < 70.0
        })
    });
    assert!(reads_feet);
}

#[test]
fn a_wall_between_the_sun_and_the_ground_takes_the_shadow_once() {
    let caster = caster(0.0);
    let (dx, dy) = (LOW.dir_x, LOW.dir_y);
    let wall = |x: i32, y: i32| {
        let along = (f64::from(x) + 0.5 - 5.5) * dx + (f64::from(y) + 0.5 - 5.5) * dy;
        Some(if (0.4..2.0).contains(&along) { 1 } else { 0 })
    };
    let flat = silhouette_pieces(&caster, &LOW, PROJECTION, |_, _| Some(0));
    let walled = silhouette_pieces(&caster, &LOW, PROJECTION, wall);
    assert!(walled.iter().any(|piece| piece.level == 1));
    assert!(total_area(&walled) < total_area(&flat) * 1.02);
}

#[test]
fn ground_that_rises_toward_the_sun_receives_only_what_stands_above_it() {
    let caster = caster(0.0);
    let flat = silhouette_pieces(&caster, &HIGH, PROJECTION, |_, _| Some(0));
    let high = silhouette_pieces(&caster, &HIGH, PROJECTION, |_, _| Some(1));
    assert!(total_area(&high) < total_area(&flat));
}

#[test]
fn a_longer_step_to_the_sun_can_miss_a_thin_wall() {
    let mut caster = caster(0.0);
    caster.quad[0].1 -= 400.0;
    caster.quad[1].1 -= 400.0;
    let wall = |x: i32, _: i32| Some(if x == 4 { 3 } else { 0 });
    let blind = SilhouetteConfig {
        ray_step: 50.0,
        ..SilhouetteConfig::default()
    };
    let on_the_floor =
        |pieces: &[SilhouettePiece]| pieces.iter().filter(|piece| piece.level == 0).count();
    let seen = silhouette_pieces(&caster, &LOW, PROJECTION, wall);
    let missed = silhouette_pieces_with(blind, &caster, &LOW, PROJECTION, wall);
    assert!(on_the_floor(&seen) < on_the_floor(&missed));
}
