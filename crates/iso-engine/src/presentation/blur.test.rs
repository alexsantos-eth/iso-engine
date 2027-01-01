use super::*;

const BLUR: BlurFade = BlurFade::DEFAULT;

fn after(frames: usize, from: f32, on: bool) -> f32 {
    (0..frames).fold(from, |radius, _| BLUR.step(radius, on, 16.0))
}

#[test]
fn it_grows_to_its_radius_and_back_to_nothing() {
    assert_eq!(after(40, 0.0, true), BLUR.radius);
    assert_eq!(after(40, BLUR.radius, false), 0.0);
    assert_eq!(after(1, 0.0, false), 0.0);
}

#[test]
fn it_arrives_little_by_little() {
    let first = after(1, 0.0, true);
    assert!(first > 0.0 && first < BLUR.radius);
}

#[test]
fn a_game_sets_its_radius_and_its_pace() {
    let slow = BlurFade {
        radius: 20.0,
        fade_ms: 1000.0,
    };
    assert_eq!(slow.step(0.0, true, 500.0), 10.0);
    assert_eq!(BlurFade::default(), BLUR);
}
