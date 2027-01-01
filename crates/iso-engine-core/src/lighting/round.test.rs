use super::*;
use crate::lighting::ShadowProjection;
use crate::projection::project_block;

const fn sun(dir: (f64, f64), stretch: f64, shadow_strength: f64) -> PhaseLight {
    let shadow = ShadowProjection {
        dir_x: dir.0,
        dir_y: dir.1,
        stretch,
        alpha: 0.34,
    };
    PhaseLight {
        shadow,
        shadow_strength,
    }
}

const DAWN: PhaseLight = sun((-1.0, 0.0), 1.6, 0.9);
const DAY: PhaseLight = sun((0.0, 1.0), 1.1, 1.0);
const SUNSET: PhaseLight = sun((1.0, 0.0), 1.8, 0.9);
const NIGHT: PhaseLight = sun((0.0, 1.0), 1.1, 0.3);

const PROJECTION: ProjectionConfig = ProjectionConfig {
    tile_width: 280.0,
    tile_height: 140.0,
    elevation_step: Some(70.0),
    origin_x: 400.0,
    origin_y: 300.0,
};

fn ground() -> ScreenPoint {
    let point = project_block(GridPoint { x: 5.5, y: 5.5 }, 2.0, PROJECTION);
    ScreenPoint {
        x: point.screen_x,
        y: point.screen_y,
    }
}

#[test]
fn the_shadow_is_centred_on_the_feet_in_every_phase() {
    let ground = ground();
    for light in [DAWN, DAY, SUNSET, NIGHT] {
        let shadow = round_shadow(ground, 0.0, PROJECTION, light);
        assert_eq!(
            shadow.centre, ground,
            "grounded shadow stays centred on the feet"
        );
    }
}

#[test]
fn shadow_stays_with_the_caster_and_shrinks_in_the_air() {
    let ground = ground();
    let grounded = round_shadow(ground, 0.0, PROJECTION, DAY);
    let airborne = round_shadow(ground, 2.0, PROJECTION, DAY);

    let (ux, uy, _) = shadow_direction(DAY, PROJECTION);
    let shift = |s: RoundShadow| (s.centre.x - ground.x) * ux + (s.centre.y - ground.y) * uy;
    assert!(shift(airborne) > shift(grounded));
    assert!(airborne.width < grounded.width);
    assert!(airborne.alpha < grounded.alpha);
}

#[test]
fn shadow_uses_an_isometric_flattening() {
    let shadow = round_shadow(ground(), 0.0, PROJECTION, DAY);

    assert!(shadow.width > shadow.height);
    assert!(shadow.width < 280.0);
}

#[test]
fn the_shadow_leans_where_the_phase_casts_its_shadows() {
    let origin = project_grid_point(GridPoint { x: 0.0, y: 0.0 }, PROJECTION);
    for (light, expected) in [
        (DAWN, (-1.0f64, 1.0f64)),
        (DAY, (-1.0f64, -1.0f64)),
        (SUNSET, (1.0f64, -1.0f64)),
        (NIGHT, (-1.0f64, -1.0f64)),
    ] {
        let (ux, uy, px) = shadow_direction(light, PROJECTION);
        let toward = project_grid_point(
            GridPoint {
                x: light.shadow.dir_x,
                y: light.shadow.dir_y,
            },
            PROJECTION,
        );
        let (dx, dy) = (toward.x - origin.x, toward.y - origin.y);
        assert!(
            (px - dx.hypot(dy)).abs() < 1e-9
                && (ux - dx / px).abs() < 1e-9
                && (uy - dy / px).abs() < 1e-9,
            "the screen direction is the projection of the world shadow direction"
        );
        assert_eq!(ux.signum(), expected.0.signum());
        assert_eq!(uy.signum(), expected.1.signum());
        assert!((ux.hypot(uy) - 1.0).abs() < 1e-12);
    }
}

#[test]
fn a_body_above_the_ground_pushes_its_shadow_down_the_sun() {
    let ground = ground();
    let (ux, uy, _) = shadow_direction(DAWN, PROJECTION);

    let lifted = round_shadow(ground, 2.0, PROJECTION, DAWN);

    let along = (lifted.centre.x - ground.x) * ux + (lifted.centre.y - ground.y) * uy;
    let across = (lifted.centre.x - ground.x) * -uy + (lifted.centre.y - ground.y) * ux;
    assert!(
        along > 0.0,
        "the shadow must move down the sun when the body rises"
    );
    assert!(across.abs() < 1e-9, "and only along the shadow direction");
}

#[test]
fn the_shear_stretches_the_blob_by_a_damped_share_of_the_phases_stretch() {
    let dawn = round_shadow(ground(), 0.0, PROJECTION, DAWN);
    let night = round_shadow(ground(), 0.0, PROJECTION, NIGHT);

    let damped =
        |light: PhaseLight| 1.0 + (light.shadow.stretch - 1.0) * RoundShadowConfig::DEFAULT.stretch;
    let area = |shear: [[f64; 2]; 2]| shear[0][0] * shear[1][1] - shear[0][1] * shear[1][0];
    assert!(
        (area(dawn.shear).abs() - damped(DAWN)).abs() < 1e-9,
        "the shear keeps only a damped share of the phase's stretch"
    );
    assert!((area(night.shear).abs() - damped(NIGHT)).abs() < 1e-9);
    assert!(area(dawn.shear).abs() > area(night.shear).abs());
}

#[test]
fn the_phases_own_light_dims_the_blob() {
    let day = round_shadow(ground(), 0.0, PROJECTION, DAY);
    let night = round_shadow(ground(), 0.0, PROJECTION, NIGHT);

    assert!(
        day.alpha > night.alpha,
        "the dim phase casts a fainter shadow"
    );
    assert!(day.alpha <= 0.28);
}

#[test]
fn a_game_sets_the_size_and_a_scale_keeps_the_rest() {
    let wide = RoundShadowConfig {
        size: (1.0, 0.5),
        ..RoundShadowConfig::default()
    };
    let shadow = wide.shadow(ground(), 0.0, PROJECTION, DAY);
    assert_eq!((shadow.width, shadow.height), (280.0, 140.0));
    let half = shadow.scaled(0.5);
    assert_eq!(
        (half.width, half.height, half.alpha),
        (140.0, 70.0, shadow.alpha)
    );
}

#[test]
fn a_light_that_points_nowhere_falls_to_the_right() {
    assert_eq!(
        shadow_direction(sun((0.0, 0.0), 1.0, 1.0), PROJECTION),
        (1.0, 0.0, 1.0)
    );
}
