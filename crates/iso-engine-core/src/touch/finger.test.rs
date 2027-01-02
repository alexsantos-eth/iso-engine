use super::*;

#[test]
fn a_finger_is_found_while_it_is_down() {
    let touch = |id, phase| Touch {
        id,
        phase,
        x: 1.0,
        y: 2.0,
    };
    let touches = [
        touch(1, TouchPhase::Moved),
        touch(2, TouchPhase::Ended),
        touch(3, TouchPhase::Cancelled),
        touch(4, TouchPhase::Stationary),
        touch(5, TouchPhase::Started),
    ];
    let down = [1, 2, 3, 4, 5, 6].map(|id| Touch::find(&touches, id).is_some());
    assert_eq!(down, [true, false, false, true, true, false]);
}
