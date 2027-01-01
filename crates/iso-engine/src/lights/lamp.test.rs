use super::*;
use macroquad::prelude::Color;

const LAMPS: LampConfig = LampConfig::DEFAULT;

const fn tinted(r: f32, g: f32, b: f32) -> PhaseGrade {
    PhaseGrade {
        tint: Color::new(r, g, b, 1.0),
        ..PhaseGrade::NEUTRAL
    }
}

const DAY: PhaseGrade = PhaseGrade::NEUTRAL;
const DAWN: PhaseGrade = tinted(1.0, 0.86, 0.7);
const SUNSET: PhaseGrade = tinted(1.0, 0.7, 0.45);
const DUSK: PhaseGrade = tinted(0.62, 0.56, 0.82);
const NIGHT: PhaseGrade = tinted(0.32, 0.42, 0.74);

fn projection() -> ProjectionConfig {
    ProjectionConfig {
        tile_width: 320.0,
        tile_height: 160.0,
        elevation_step: Some(110.0),
        origin_x: 0.0,
        origin_y: 0.0,
    }
}

fn spot(x: f64, y: f64) -> LampSpot {
    LampSpot {
        x,
        y,
        ground: 0.0,
        light: 1.0,
        steady: false,
        cold: false,
    }
}

#[test]
fn the_light_is_faint_by_day_and_full_at_night() {
    assert!((LAMPS.response(&DAY) - LAMPS.day * LAMPS.strength).abs() < 1e-6);
    assert!((LAMPS.response(&NIGHT) - LAMPS.strength).abs() < 0.01);
    let dusk = LAMPS.response(&SUNSET);
    let dawn = LAMPS.response(&DAWN);
    assert!(dusk > dawn && dawn > LAMPS.day * LAMPS.strength && dusk < LAMPS.strength);
}

#[test]
fn the_flicker_stays_within_its_band_and_moves() {
    let samples: Vec<f32> = (0..400)
        .map(|i| LAMPS.flicker(i as f64 * 25.0, 0.3))
        .collect();
    assert!(samples.iter().all(|f| (0.8..=1.2).contains(f)));
    let (lo, hi) = samples
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), f| (lo.min(*f), hi.max(*f)));
    assert!(hi - lo > 0.1, "the flame should breathe");
}

#[test]
fn only_the_eight_nearest_fires_become_lamps() {
    let projection = projection();
    let spots: Vec<LampSpot> = (0..12).map(|i| spot(f64::from(i) * 3.0, 0.0)).collect();
    let lights = LAMPS.lamps(&spots, 0.0, projection, 1.0, (1920.0, 1080.0));
    assert_eq!(lights.len(), LAMPS.max);
    let far = lights.iter().map(|l| l.x).fold(f32::MIN, f32::max);
    let kept = project_grid_point(GridPoint { x: 21.0, y: 0.0 }, projection).x as f32;
    assert!(far <= kept + 1.0, "the farthest fires were dropped");
}

#[test]
fn a_lamp_sits_above_the_coals_and_scales_with_the_response() {
    let projection = projection();
    let at = project_grid_point(GridPoint { x: 4.0, y: 2.0 }, projection);
    let lit = LAMPS.lamps(&[spot(4.0, 2.0)], 0.0, projection, 1.0, (1920.0, 1080.0))[0];
    let dim = LAMPS.lamps(&[spot(4.0, 2.0)], 0.0, projection, 0.5, (1920.0, 1080.0))[0];
    assert!((f64::from(lit.x) - at.x).abs() < 1e-3);
    assert!(f64::from(lit.y) < at.y, "above the ground is up the screen");
    assert!((dim.intensity * 2.0 - lit.intensity).abs() < 1e-5);
}

#[test]
fn a_fire_just_off_screen_still_counts_but_a_far_one_does_not() {
    let screen = (1200.0, 760.0);
    let margin = LAMPS.margin * 320.0;
    assert!(near_view((600.0, 300.0), screen, margin));
    assert!(near_view((-margin + 1.0, 300.0), screen, margin));
    assert!(near_view((600.0, screen.1 + margin - 1.0), screen, margin));
    assert!(!near_view((-margin - 1.0, 300.0), screen, margin));
    assert!(!near_view((600.0, screen.1 + margin + 1.0), screen, margin));
}

#[test]
fn the_margin_reaches_further_than_the_light_does() {
    // The light reaches `LAMPS.radius` over the ground, at most that many tiles of width
    // across the screen.
    const { assert!(LAMPS.margin > LAMPS.radius as f64) };
}

#[test]
fn a_stronger_light_burns_brighter_and_reaches_further() {
    let projection = projection();
    let at = |light| LampSpot {
        light,
        ..spot(4.0, 2.0)
    };
    let base = LAMPS.lamps(&[at(1.0)], 0.0, projection, 1.0, (1920.0, 1080.0))[0];
    let strong = LAMPS.lamps(&[at(2.0)], 0.0, projection, 1.0, (1920.0, 1080.0))[0];
    assert!((strong.intensity - 2.0 * base.intensity).abs() < 1e-5);
    assert!(strong.radius > base.radius);
}

#[test]
fn the_night_share_runs_from_nothing_by_day_to_one_at_night() {
    assert_eq!(night_share(&DAY, &DUSK, &NIGHT), 0.0);
    assert_eq!(night_share(&DUSK, &DUSK, &NIGHT), 0.0);
    assert_eq!(night_share(&NIGHT, &DUSK, &NIGHT), 1.0);
    let dawn = night_share(&DAWN, &DUSK, &NIGHT);
    assert!((0.0..=1.0).contains(&dawn));
}

#[test]
fn lamps_dim_to_the_night_share_and_vanish_when_it_is_zero() {
    let lamp = Lamp {
        x: 3.0,
        y: 4.0,
        intensity: 1.0,
        radius: 5.0,
        cold: false,
    };
    assert!(Lamp::dimmed(&[lamp], 0.0).is_empty());
    assert!(Lamp::dimmed(&[lamp], -1.0).is_empty());
    let dimmed = Lamp::dimmed(&[lamp, lamp], 0.5);
    assert_eq!(dimmed.len(), 2);
    assert_eq!(dimmed[0].intensity, 0.5);
    assert_eq!(
        (dimmed[0].x, dimmed[0].y, dimmed[0].radius),
        (3.0, 4.0, 5.0)
    );
}

#[test]
fn edge_fade_hides_far_fires_and_keeps_near_ones() {
    let screen = (1000.0, 600.0);
    assert_eq!(edge_fade((500.0, 300.0), screen, 900.0, 400.0), 1.0);
    assert_eq!(edge_fade((1900.0, 300.0), screen, 900.0, 400.0), 0.0);
    let mid = edge_fade((1600.0, 300.0), screen, 900.0, 400.0);
    assert!(mid > 0.0 && mid < 1.0);
}
