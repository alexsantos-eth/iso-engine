use iso_engine_core::camera::LookInput;
use iso_engine_core::touch::CameraGesture;
use macroquad::prelude::{MouseButton, is_mouse_button_down, mouse_position, mouse_wheel};

/// How the mouse moves the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerConfig {
    /// The buttons that drag it.
    pub drag: &'static [MouseButton],
    /// How much closer a notch of the wheel brings it, as the exponent of a power of e.
    pub wheel: f32,
    /// Milliseconds the zoom stays held after the last notch.
    pub wheel_hold_ms: f64,
}

impl PointerConfig {
    /// The right and the middle buttons drag, and the wheel zooms.
    pub const DEFAULT: Self = Self {
        drag: &[MouseButton::Right, MouseButton::Middle],
        wheel: 0.09,
        wheel_hold_ms: 350.0,
    };

    /// How many times closer `notches` of the wheel bring the view in a frame, one at most.
    pub fn zoom_factor(&self, notches: f32) -> f32 {
        (notches.clamp(-1.0, 1.0) * self.wheel).exp()
    }
}

impl Default for PointerConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Reads the mouse and the fingers to look around with a [`CameraLook`](iso_engine_core::camera::CameraLook).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointerLook {
    config: PointerConfig,
    /// Where the mouse was, while it drags.
    mouse: Option<(f32, f32)>,
    /// Milliseconds since the last notch of the wheel, while the zoom is held.
    wheel_ms: Option<f64>,
}

impl PointerLook {
    /// A reader with a config of your own.
    pub const fn with_config(config: PointerConfig) -> Self {
        Self {
            config,
            mouse: None,
            wheel_ms: None,
        }
    }

    /// What the mouse and a `gesture` of two fingers ask of the view this frame.
    pub fn read(&mut self, gesture: CameraGesture, frame_ms: f64) -> LookInput {
        let dragging = self.config.drag.iter().any(|b| is_mouse_button_down(*b));
        let drag = dragging.then(mouse_position);
        self.settle(drag, mouse_wheel().1, gesture, frame_ms)
    }

    /// What a mouse that drags at `drag` and turned its wheel asks for, along with a `gesture`.
    fn settle(
        &mut self,
        drag: Option<(f32, f32)>,
        wheel: f32,
        gesture: CameraGesture,
        frame_ms: f64,
    ) -> LookInput {
        let mut input = LookInput {
            pan_held: drag.is_some(),
            ..LookInput::default()
        };
        if let (Some(from), Some(to)) = (self.mouse, drag) {
            input.pan = (to.0 - from.0, to.1 - from.1);
        }
        self.mouse = drag;
        if wheel != 0.0 {
            input.zoom_factor = self.config.zoom_factor(wheel);
            self.wheel_ms = Some(0.0);
        } else {
            self.wheel_ms = self
                .wheel_ms
                .map(|since| since + frame_ms)
                .filter(|since| *since <= self.config.wheel_hold_ms);
        }
        input.zoom_held = self.wheel_ms.is_some();
        if gesture.active {
            input.pan = (input.pan.0 + gesture.pan.0, input.pan.1 + gesture.pan.1);
            input.pan_held = true;
            input.zoom_factor *= gesture.pinch;
            input.zoom_held = true;
        }
        input
    }
}

#[cfg(test)]
#[path = "pointer.test.rs"]
mod tests;
