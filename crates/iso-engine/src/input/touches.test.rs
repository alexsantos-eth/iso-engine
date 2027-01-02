use super::*;

#[test]
fn every_phase_has_its_twin() {
    use macroquad::prelude::TouchPhase as Theirs;
    let twins = [
        (Theirs::Started, TouchPhase::Started),
        (Theirs::Stationary, TouchPhase::Stationary),
        (Theirs::Moved, TouchPhase::Moved),
        (Theirs::Ended, TouchPhase::Ended),
        (Theirs::Cancelled, TouchPhase::Cancelled),
    ];
    for (theirs, ours) in twins {
        assert_eq!(phase_of(theirs), ours);
    }
}

#[test]
fn the_mouse_is_a_finger_while_its_button_is_down() {
    assert_eq!(mouse_phase([true, false, true]), Some(TouchPhase::Started));
    assert_eq!(mouse_phase([false, false, true]), Some(TouchPhase::Moved));
    assert_eq!(mouse_phase([false, true, false]), Some(TouchPhase::Ended));
    assert_eq!(mouse_phase([false; 3]), None);
}

#[test]
fn a_rectangle_keeps_its_place_and_size() {
    let rect = screen_rect(Rect::new(1.0, 2.0, 3.0, 4.0));
    assert_eq!(
        (rect.x, rect.y, rect.width, rect.height),
        (1.0, 2.0, 3.0, 4.0)
    );
}
