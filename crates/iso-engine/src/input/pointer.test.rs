use super::*;

const NONE: CameraGesture = CameraGesture {
    active: false,
    pan: (0.0, 0.0),
    pinch: 1.0,
};

#[test]
fn notches_scale_the_zoom() {
    let config = PointerConfig::DEFAULT;
    assert!(config.zoom_factor(1.0) > 1.0);
    assert!(config.zoom_factor(-1.0) < 1.0);
    assert_eq!(config.zoom_factor(0.0), 1.0);
    assert_eq!(config.zoom_factor(50.0), config.zoom_factor(1.0));
}

#[test]
fn a_drag_moves_from_where_it_was_and_starts_without_a_jump() {
    let mut look = PointerLook::default();
    let first = look.settle(Some((100.0, 50.0)), 0.0, NONE, 16.0);
    assert!(first.pan_held);
    assert_eq!(first.pan, (0.0, 0.0));
    assert_eq!(
        look.settle(Some((110.0, 45.0)), 0.0, NONE, 16.0).pan,
        (10.0, -5.0)
    );
    assert_eq!(look.settle(None, 0.0, NONE, 16.0), LookInput::default());
    let again = look.settle(Some((400.0, 400.0)), 0.0, NONE, 16.0);
    assert_eq!(again.pan, (0.0, 0.0));
}

#[test]
fn the_wheel_holds_the_zoom_for_a_while() {
    let mut look = PointerLook::with_config(PointerConfig {
        wheel_hold_ms: 100.0,
        ..PointerConfig::DEFAULT
    });
    let notch = look.settle(None, 1.0, NONE, 16.0);
    assert!(notch.zoom_held && notch.zoom_factor > 1.0);
    let held = look.settle(None, 0.0, NONE, 100.0);
    assert!(held.zoom_held);
    assert_eq!(held.zoom_factor, 1.0);
    assert!(!look.settle(None, 0.0, NONE, 1.0).zoom_held);
}

#[test]
fn two_fingers_add_to_the_mouse() {
    let mut look = PointerLook::default();
    let gesture = CameraGesture {
        active: true,
        pan: (3.0, 4.0),
        pinch: 1.5,
    };
    let input = look.settle(None, 0.0, gesture, 16.0);
    assert!(input.pan_held && input.zoom_held);
    assert_eq!((input.pan, input.zoom_factor), ((3.0, 4.0), 1.5));
}
