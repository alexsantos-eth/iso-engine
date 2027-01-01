use super::*;

const RISE_MS: f64 = FocusConfig::DEFAULT.rise_ms_per_block;

/// A focus that shows the level it heads for, without smoothing.
fn sharp(at: &RenderPosition) -> CameraFocus {
    CameraFocus::with_config(
        at,
        FocusConfig {
            smooth_ms: 0.0,
            ..FocusConfig::DEFAULT
        },
    )
}

const PROJECTION: ProjectionConfig = ProjectionConfig {
    tile_width: 40.0,
    tile_height: 20.0,
    elevation_step: Some(10.0),
    origin_x: 0.0,
    origin_y: 0.0,
};

/// Blocks of level the projection turns into one block of lift along both world axes.
const LIFT_PER_LEVEL: f64 = 0.5;

fn at(elevation: f64, height: f64) -> RenderPosition {
    RenderPosition {
        x: 4.0,
        y: 6.0,
        elevation,
        height,
    }
}

#[test]
fn opens_on_the_top_it_stands_on() {
    let focus = sharp(&at(3.0, 0.0));
    assert_eq!(focus.level(), 3.0, "a session opens settled, with no swoop");
    assert!(!focus.rising());
}

#[test]
fn looks_at_the_column_it_follows_lifted_by_its_level() {
    let focus = CameraFocus::new(&at(2.0, 0.0));
    let ground = focus.ground(&at(2.0, 0.0), PROJECTION);
    assert_eq!(ground.x, 4.0 + 2.0 * LIFT_PER_LEVEL);
    assert_eq!(ground.y, 6.0 + 2.0 * LIFT_PER_LEVEL);
}

#[test]
fn a_jump_does_not_bob_the_camera() {
    let mut focus = sharp(&at(2.0, 0.0));
    for height in [0.2, 0.5, 0.75, 0.5, 0.2] {
        focus.advance(&at(2.0, height), false, 16.0);
        assert_eq!(
            focus.level(),
            2.0,
            "the level stays on the top it took off from"
        );
    }
    focus.advance(&at(2.0, 0.0), false, 16.0);
    assert_eq!(focus.level(), 2.0);
}

#[test]
fn a_fall_is_followed_down_as_the_feet_fall() {
    let mut focus = sharp(&at(4.0, 0.0));
    focus.advance(&at(2.0, 2.0), false, 16.0);
    assert_eq!(
        focus.level(),
        4.0,
        "it starts where the feet left the ground"
    );
    focus.advance(&at(2.0, 1.0), false, 16.0);
    assert_eq!(
        focus.level(),
        3.0,
        "the camera is half way down with the feet, not waiting to land"
    );
    focus.advance(&at(2.0, 0.0), false, 16.0);
    assert_eq!(
        focus.level(),
        2.0,
        "landing on the lower top is no jolt, it was on the way"
    );
    assert!(!focus.rising());
}

#[test]
fn a_jump_onto_a_higher_top_rises_on_the_climbs_curve() {
    let mut focus = sharp(&at(2.0, 0.0));
    let landed = at(3.0, 0.0);
    let mut levels = vec![];
    let step = RISE_MS / 10.0;
    for frame in 1..=10 {
        focus.advance(&landed, false, step);
        levels.push(focus.level());
        let risen = LedgeConfig::DEFAULT.rise(f64::from(frame) * step / RISE_MS);
        let expected = if risen < 1.0 { 2.0 + risen } else { 3.0 };
        assert!(
            (levels[levels.len() - 1] - expected).abs() < 1e-12,
            "frame {frame}: {} is not the climb curve's {expected}",
            levels[levels.len() - 1],
        );
    }
    assert!(
        levels[0] > 2.0 && levels[0] < 2.1,
        "it starts slowly, not in one jolt"
    );
    assert!(
        levels.windows(2).all(|pair| pair[1] >= pair[0]),
        "it only ever rises"
    );
    assert_eq!(
        *levels.last().unwrap(),
        3.0,
        "and it gets all the way there"
    );
    focus.advance(&landed, false, step);
    assert!(!focus.rising(), "once on the aim the rise is over");
}

#[test]
fn a_higher_top_part_way_up_a_rise_restarts_it_from_where_it_is() {
    let mut focus = sharp(&at(0.0, 0.0));
    focus.advance(&at(1.0, 0.0), false, RISE_MS / 2.0);
    let part_way = focus.level();
    assert!(part_way > 0.0 && part_way < 1.0);
    focus.advance(&at(2.0, 0.0), false, 0.0);
    assert_eq!(
        focus.level(),
        part_way,
        "the new rise starts where the old one had got to"
    );
    for _ in 0..40 {
        focus.advance(&at(2.0, 0.0), false, RISE_MS / 4.0);
    }
    assert_eq!(focus.level(), 2.0);
}

#[test]
fn it_goes_up_with_the_feet_when_asked_to() {
    let mut focus = sharp(&at(2.0, 0.0));
    focus.advance(&at(2.0, 0.4), true, 16.0);
    assert_eq!(focus.level(), 2.4);
    assert!(!focus.rising(), "it needs no rise, it is there already");
}

#[test]
fn a_frame_with_no_time_does_not_advance_a_rise() {
    let mut focus = sharp(&at(0.0, 0.0));
    for elapsed in [0.0, -16.0, f64::NAN, f64::INFINITY] {
        focus.advance(&at(1.0, 0.0), false, elapsed);
        assert_eq!(
            focus.level(),
            0.0,
            "{elapsed} is not a frame's worth of time"
        );
    }
}

#[test]
fn the_level_shown_settles_on_the_level_aimed_at_without_a_corner() {
    let mut focus = CameraFocus::new(&at(1.0, 0.0));
    let landed = at(0.0, 0.0);
    let frame = 1000.0 / 60.0;
    let mut shown = vec![];
    for _ in 0..60 {
        shown.push(focus.advance(&landed, false, frame));
    }
    assert_eq!(
        focus.aim_level(),
        0.0,
        "it aims at the top the feet reached"
    );
    let steps: Vec<f64> = std::iter::once(1.0)
        .chain(shown.iter().copied())
        .collect::<Vec<_>>()
        .windows(2)
        .map(|pair| pair[0] - pair[1])
        .collect();
    assert!(
        steps[0] < steps[1] && steps[1] < steps[2],
        "it leaves slowly instead of answering at full speed: {steps:?}",
    );
    let fastest = steps.iter().copied().fold(0.0_f64, f64::max);
    assert!(
        steps
            .iter()
            .rev()
            .take(20)
            .all(|step| *step < fastest / 10.0),
        "and arrives slowly too",
    );
    assert!(
        shown.windows(2).all(|pair| pair[1] <= pair[0]),
        "without ever turning back"
    );
    assert_eq!(
        *shown.last().unwrap(),
        0.0,
        "and it settles rather than trailing for ever"
    );
    assert_eq!(focus.level(), 0.0, "which is the level it shows");
}

#[test]
fn a_shorter_step_is_smoothed_over_the_same_time_as_a_longer_one() {
    let settle = |drop: f64| {
        let mut focus = CameraFocus::new(&at(drop, 0.0));
        let landed = at(0.0, 0.0);
        let frame = 1000.0 / 60.0;
        let mut frames: i32 = 0;
        while focus.advance(&landed, false, frame) > 0.0 {
            frames += 1;
            assert!(frames < 600, "a {drop} block step never settled");
        }
        frames
    };
    let (half, whole) = (settle(0.5), settle(1.0));
    assert!(
        (half - whole).abs() <= 2,
        "half a block took {half} frames and a whole one {whole}",
    );
}

#[test]
fn no_smoothing_shows_the_level_itself() {
    for smooth_ms in [0.0, -30.0, f64::NAN] {
        let config = FocusConfig {
            smooth_ms,
            ..FocusConfig::DEFAULT
        };
        let mut focus = CameraFocus::with_config(&at(1.0, 0.0), config);
        let shown = focus.advance(&at(0.0, 0.0), false, 16.0);
        assert_eq!(shown, 0.0, "{smooth_ms} is no spring");
        assert_eq!(focus.level(), focus.aim_level());
    }
}

#[test]
fn a_game_sets_how_fast_it_rises() {
    let config = FocusConfig {
        rise_ms_per_block: 100.0,
        smooth_ms: 0.0,
        ..FocusConfig::default()
    };
    let mut quick = CameraFocus::with_config(&at(0.0, 0.0), config);
    let mut slow = sharp(&at(0.0, 0.0));
    assert_eq!(quick.advance(&at(1.0, 0.0), false, 100.0), 1.0);
    assert!(slow.advance(&at(1.0, 0.0), false, 100.0) < 0.5);
}

#[test]
fn a_frame_with_no_time_does_not_advance_the_smoothing() {
    let mut focus = CameraFocus::new(&at(1.0, 0.0));
    let shown = focus.advance(&at(0.0, 0.0), false, 0.0);
    assert_eq!(
        shown, 0.0,
        "with no frame to smooth over it shows the level it aims at"
    );
}
