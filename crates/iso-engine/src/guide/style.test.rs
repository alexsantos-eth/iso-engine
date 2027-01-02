//! Tests for the plain look of the guide, in a real window.

use super::*;
use crate::gpu::{GpuSuite, check};
use crate::guide::{Gesture, HandConfig, KeyGesture, KeysConfig, Stage};

const STYLE: GuideStyle = GuideStyle::DEFAULT;
const BUTTON: Rect = Rect::new(100.0, 100.0, 60.0, 60.0);

/// The colours of the screen at `points`, once `draw` has drawn over black.
async fn seen<const N: usize>(draw: impl Fn(), points: [(f32, f32); N]) -> [Color; N] {
    next_frame().await;
    clear_background(BLACK);
    draw();
    let shot = get_screen_data();
    points.map(|(x, y)| shot.get_pixel(x as u32, u32::from(shot.height) - 1 - y as u32))
}

fn is_near(one: Color, other: Color) -> bool {
    let far = |one: f32, other: f32| (one - other).abs() > 0.03;
    !far(one.r, other.r) && !far(one.g, other.g) && !far(one.b, other.b)
}

async fn the_cursor_touches_the_button_and_lifts() {
    let stage = Stage {
        size: (screen_width(), screen_height()),
        finger: None,
    };
    let at = |ms| {
        let show = HandConfig::DEFAULT.show(Gesture::Keep(BUTTON), ms, stage);
        show.expect("nobody touches the screen")
    };
    let (down, up) = (at(1000.0), at(2150.0));
    let tip = down.hands[0].at;
    let inside = [(tip.0 + 5.0, tip.1 + 20.0), (tip.0 - 6.0, tip.1 - 6.0)];
    let [touches, before] = seen(|| STYLE.draw_hands(&down), inside).await;
    assert!(is_near(touches, STYLE.cursor), "{touches:?}");
    assert!(!is_near(before, STYLE.cursor), "{before:?}");
    let [lifted] = seen(|| STYLE.draw_hands(&up), [inside[0]]).await;
    assert!(!is_near(lifted, STYLE.cursor), "{lifted:?}");
}

async fn a_cursor_has_the_size_it_is_given() {
    let hand = Hand {
        at: (100.0, 100.0),
        press: 1.0,
        left: false,
        above: false,
    };
    let show = HandShow {
        hands: vec![hand],
        side: 100.0,
        alpha: 1.0,
        ..HandShow::default()
    };
    let large = GuideStyle {
        cursor_size: 1.0,
        ..STYLE
    };
    let low = [(106.0, 155.0)];
    let [small] = seen(|| STYLE.draw_hands(&show), low).await;
    let [big] = seen(|| large.draw_hands(&show), low).await;
    assert!(is_near(small, BLACK) && is_near(big, STYLE.cursor));
}

async fn a_hand_that_drags_brings_the_stick() {
    let stage = Stage {
        size: (screen_width(), screen_height()),
        finger: None,
    };
    let gesture = Gesture::Drag { run: true };
    let show = HandConfig::DEFAULT.show(gesture, 1500.0, stage);
    let show = show.expect("nobody touches the screen");
    let stick = show.stick.expect("the finger is down");
    let far_side = |from: f32, knob: f32| from - (knob - from) * 0.5;
    let base = (
        far_side(stick.center.0, stick.knob.0),
        far_side(stick.center.1, stick.knob.1),
    );
    let [base] = seen(|| STYLE.draw_hands(&show), [base]).await;
    assert!(base.r > 0.05, "{base:?}");
}

async fn a_key_turns_golden_while_it_is_down() {
    let show = |ms| {
        let label = |_| "E".to_owned();
        let gesture = KeyGesture::Tap(());
        KeysConfig::DEFAULT.show(gesture, ms, (200.0, 200.0), label, |()| false)
    };
    let corner = [(185.0, 166.0)];
    let [up] = seen(|| STYLE.draw_keys(&show(1400.0)), corner).await;
    let [down] = seen(|| STYLE.draw_keys(&show(1300.0 + 500.0)), corner).await;
    assert!(is_near(up, STYLE.key), "{up:?}");
    assert!(is_near(down, STYLE.key_down), "{down:?}");
}

async fn the_mouse_shows_what_is_in_use() {
    let show = |ms| {
        let keys = KeysConfig::DEFAULT;
        keys.show(
            KeyGesture::<()>::Look,
            ms,
            (200.0, 200.0),
            |()| String::new(),
            |()| false,
        )
    };
    let (drags, turns) = (show(1100.0), show(2700.0));
    let button = |show: &KeysShow| {
        let middle = show.mouse.expect("a look takes a mouse").0.center();
        [
            (middle.x + 18.0, middle.y - 30.0),
            (middle.x, middle.y - 26.0),
        ]
    };
    let [right, _] = seen(|| STYLE.draw_keys(&drags), button(&drags)).await;
    assert!(is_near(right, STYLE.key_down), "{right:?}");
    let [right, wheel] = seen(|| STYLE.draw_keys(&turns), button(&turns)).await;
    assert!(is_near(right, STYLE.key) && is_near(wheel, STYLE.key_down));
}

async fn a_note_and_a_mark_are_where_they_are_asked_for() {
    next_frame().await;
    let note = STYLE.draw_note("Walk with the stick", (300.0, 200.0));
    assert!((note.center().x - 300.0).abs() < 0.5 && (note.bottom() - 200.0).abs() < 0.5);
    let mark = || STYLE.draw_mark((80.0, 120.0));
    let [pin, under] = seen(mark, [(80.0, 88.0), (80.0, 126.0)]).await;
    assert!(is_near(pin, STYLE.key_down) && is_near(under, BLACK));
}

#[test]
fn the_guide_is_drawn() {
    GpuSuite::DEFAULT.run(
        "guide::style::tests::the_guide_is_drawn",
        &[
            ("a size", || check(a_cursor_has_the_size_it_is_given())),
            ("a cursor", || {
                check(the_cursor_touches_the_button_and_lifts())
            }),
            ("a stick", || check(a_hand_that_drags_brings_the_stick())),
            ("a key", || check(a_key_turns_golden_while_it_is_down())),
            ("the mouse", || check(the_mouse_shows_what_is_in_use())),
            ("a note", || {
                check(a_note_and_a_mark_are_where_they_are_asked_for())
            }),
        ],
    );
}
