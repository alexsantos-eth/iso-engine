use iso_engine_core::camera::ScreenRect;
use iso_engine_core::touch::{Touch, TouchPhase};
use macroquad::prelude::{
    MouseButton, Rect, is_mouse_button_down, is_mouse_button_pressed, is_mouse_button_released,
    mouse_position, touches,
};

/// The finger the mouse stands for; no real one gets this number.
const MOUSE: u64 = u64::MAX;

/// The engine's name for what a finger does.
const fn phase_of(phase: macroquad::prelude::TouchPhase) -> TouchPhase {
    use macroquad::prelude::TouchPhase as Theirs;
    match phase {
        Theirs::Started => TouchPhase::Started,
        Theirs::Stationary => TouchPhase::Stationary,
        Theirs::Moved => TouchPhase::Moved,
        Theirs::Ended => TouchPhase::Ended,
        Theirs::Cancelled => TouchPhase::Cancelled,
    }
}

/// The fingers on the screen this frame.
pub fn read_touches() -> Vec<Touch> {
    touches()
        .iter()
        .map(|touch| Touch {
            id: touch.id,
            phase: phase_of(touch.phase),
            x: touch.position.x,
            y: touch.position.y,
        })
        .collect()
}

/// The mouse as if it were a finger while its left button is down, to try a game for phones on a computer.
pub fn mouse_as_touch() -> Option<Touch> {
    let left = MouseButton::Left;
    let phase = mouse_phase([
        is_mouse_button_pressed(left),
        is_mouse_button_released(left),
        is_mouse_button_down(left),
    ])?;
    let (x, y) = mouse_position();
    Some(Touch {
        id: MOUSE,
        phase,
        x,
        y,
    })
}

/// What the finger of a button that was pressed, was released or is down is doing.
const fn mouse_phase([pressed, released, down]: [bool; 3]) -> Option<TouchPhase> {
    if pressed {
        Some(TouchPhase::Started)
    } else if released {
        Some(TouchPhase::Ended)
    } else if down {
        Some(TouchPhase::Moved)
    } else {
        None
    }
}

/// A rectangle of Macroquad as one of the engine, for the areas the interface keeps from the fingers.
pub fn screen_rect(rect: Rect) -> ScreenRect {
    ScreenRect {
        x: f64::from(rect.x),
        y: f64::from(rect.y),
        width: f64::from(rect.w),
        height: f64::from(rect.h),
    }
}

#[cfg(test)]
#[path = "touches.test.rs"]
mod tests;
