use super::*;

const CONFIG: LightMapConfig = LightMapConfig::DEFAULT;
const VIEW: LightView = LightView {
    screen: (960.0, 960.0),
    tile: (100.0, 50.0),
};

fn aim_of(lamps: &[Lamp], panes: &[PaneLight]) -> Vec<Vec4> {
    aim_field((lamps, panes), VIEW, (&fades(&CONFIG), &CONFIG))
}

fn glow_of(lamps: &[Lamp], panes: &[PaneLight]) -> Vec<Vec4> {
    glow_field((lamps, panes), VIEW, 0.3, (&fades(&CONFIG), &CONFIG))
}

fn lamp(x: f32, y: f32) -> Lamp {
    Lamp {
        x,
        y,
        intensity: 0.3,
        radius: 3.2,
        cold: false,
    }
}

fn index(x: f32, y: f32) -> usize {
    let texel = VIEW.screen.0 / CONFIG.side as f32;
    (y / texel) as usize * CONFIG.side + (x / texel) as usize
}

#[test]
fn no_light_reads_as_exactly_none() {
    assert_eq!(aim_texel(Vec4::ZERO, &CONFIG), [128, 128, 128, 128]);
    assert_eq!(glow_texel(Vec4::ZERO, &CONFIG), [0, 0, 0, 0]);
}

#[test]
fn a_texel_gives_back_the_light_it_was_written_with() {
    let aim = vec3(0.21, -0.3, 0.11);
    let texel = aim_texel(aim.extend(0.0), &CONFIG);
    for (byte, value) in texel.iter().zip(aim.to_array()) {
        let read = (f32::from(*byte) - 128.0) / 127.0 * CONFIG.aim_range;
        assert!((read - value).abs() < 0.003, "{read} {value}");
    }
}

/// A face right-down on screen (`+x`) looks at a fire on its right, and turns its back on one on its left.
#[test]
fn only_the_side_that_looks_at_the_fire_is_lit() {
    let field = aim_of(&[lamp(480.0, 480.0)], &[]);

    let left_of_it = field[index(400.0, 480.0)];
    let right_of_it = field[index(560.0, 480.0)];

    assert!(left_of_it.x > 0.05, "{left_of_it}");
    assert!(right_of_it.x < -0.05, "{right_of_it}");
}

#[test]
fn the_light_stops_at_the_lamps_reach() {
    let lamps = [lamp(480.0, 480.0)];
    let reach = 3.2 * VIEW.tile.0 * std::f32::consts::FRAC_1_SQRT_2;

    let aim = aim_of(&lamps, &[]);
    let glow = glow_of(&lamps, &[]);

    assert!(glow[index(480.0 + reach * 0.8, 480.0)].x > 0.0);
    assert_eq!(aim[index(480.0 + reach + 20.0, 480.0)], Vec4::ZERO);
    assert_eq!(glow[index(480.0 + reach + 20.0, 480.0)], Vec4::ZERO);
}

/// Two fires side by side never glow brighter than the stronger one.
#[test]
fn the_glow_of_two_fires_is_the_strongest_and_not_their_sum() {
    let one = glow_of(&[lamp(480.0, 480.0)], &[]);
    let two = glow_of(&[lamp(480.0, 480.0), lamp(480.0, 480.0)], &[]);

    assert_eq!(one, two);
}

#[test]
fn a_fire_off_the_screen_paints_only_what_it_reaches() {
    let field = aim_of(&[lamp(-40.0, -40.0)], &[]);
    assert_ne!(field[0], Vec4::ZERO);
    let far = aim_of(&[lamp(-4000.0, 9000.0)], &[]);
    assert!(far.iter().all(|aim| *aim == Vec4::ZERO));
}

fn pane() -> PaneLight {
    PaneLight {
        lamp: lamp(480.0, 480.0),
        out: vec2(1.0, 0.0),
    }
}

#[test]
fn a_window_lights_what_stands_in_front_and_not_what_is_behind_its_wall() {
    let aim = aim_of(&[], &[pane()]);
    let glow = glow_of(&[], &[pane()]);

    let ahead = index(560.0, 480.0);
    let behind = index(400.0, 480.0);
    assert!(
        aim[ahead].x < -0.05 && aim[ahead].w > 0.05,
        "{}",
        aim[ahead]
    );
    assert!(glow[ahead].w > 0.0);
    assert_eq!(aim[behind], Vec4::ZERO);
    assert_eq!(glow[behind], Vec4::ZERO);
}

/// The patch a window lays on the ground is drawn apart, so its light adds nothing to flat ground.
#[test]
fn a_window_leaves_the_ground_as_it_is() {
    let aim = aim_of(&[], &[pane()]);
    let glow = glow_of(&[], &[pane()]);

    assert!(aim.iter().all(|light| light.z == 0.0));
    assert!(glow.iter().all(|light| light.truncate() == Vec3::ZERO));
}

/// Lightning reads as cold in both maps, and a fire beside it stays warm.
#[test]
fn a_cold_lamp_takes_its_light_off_the_warm_channels() {
    let bolt = Lamp {
        cold: true,
        ..lamp(480.0, 480.0)
    };
    let at = index(400.0, 480.0);
    let aim = aim_of(&[bolt], &[])[at];
    let fire = aim_of(&[lamp(480.0, 480.0)], &[])[at];
    let glow = glow_of(&[bolt], &[])[at];

    assert!((aim.w + aim.truncate().length()).abs() < 1e-5, "{aim}");
    assert_eq!((aim.truncate(), fire.w), (fire.truncate(), 0.0));
    assert!(glow.x > 0.0 && glow.w == 0.0, "{glow}");
}

#[test]
fn a_game_makes_its_light_reach_higher_and_its_halos_wider() {
    let config = LightMapConfig {
        side: 8,
        height: 4.0,
        halo_falloff: 2.0,
        ..LightMapConfig::default()
    };
    let lamps = [lamp(480.0, 480.0)];
    let own = (&fades(&config)[..], &config);
    let aim = aim_field((&lamps, &[]), VIEW, own);
    let glow = glow_field((&lamps, &[]), VIEW, 0.3, own);
    assert_eq!(aim.len(), 64);
    let brightest = |field: &[Vec4], of: fn(&Vec4) -> f32| field.iter().map(of).fold(0.0, f32::max);
    assert!(brightest(&aim, |light| light.z) > brightest(&aim, |light| light.x));
    assert!(fades(&config)[100].halo > fades(&CONFIG)[100].halo);
    assert!(brightest(&glow, |light| light.y) > 0.0);
}
