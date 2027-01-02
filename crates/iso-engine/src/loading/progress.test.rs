use super::*;

/// How full a bar is after `frames` at 60 a second.
fn run(bar: &mut Progress, loaded: f32, frames: u32) -> f32 {
    for _ in 0..frames {
        bar.advance(loaded, 1.0 / 60.0);
    }
    bar.shown()
}

#[test]
fn it_never_stands_still_nor_fills_before_time() {
    let mut bar = Progress::default();
    let mut last = 0.0;
    for _ in 0..600 {
        let shown = bar.advance(0.2, 1.0 / 60.0);
        assert!(shown > last && shown < ProgressConfig::DEFAULT.cap);
        last = shown;
    }
}

#[test]
fn it_reaches_what_has_loaded_and_fills_at_the_end() {
    let mut bar = Progress::default();
    assert!(run(&mut bar, 0.8, 30) > 0.7);
    assert!(run(&mut bar, 0.9, 600) < 1.0);
    assert!(run(&mut bar, 1.0, 600) > 0.999);
}

#[test]
fn it_does_not_move_without_time() {
    let mut bar = Progress::default();
    run(&mut bar, 0.5, 60);
    let shown = bar.shown();
    assert_eq!(bar.advance(0.9, 0.0), shown);
    assert_eq!(bar.advance(0.9, -1.0), shown);
}

#[test]
fn its_pace_is_configurable() {
    let still = ProgressConfig {
        creep: 0.0,
        ..ProgressConfig::DEFAULT
    };
    let mut bar = Progress::with_config(still);
    assert_eq!(run(&mut bar, 0.0, 600), 0.0);
}
