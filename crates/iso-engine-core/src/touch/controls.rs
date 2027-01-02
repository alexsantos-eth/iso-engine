use super::finger::{Touch, TouchPhase};
use super::layout::{StickLayout, StickLayoutConfig};
use super::stick::{StickConfig, StickReading, clamp_offset};
use crate::camera::ScreenRect;
use crate::projection::GridPoint;

/// How the fingers drive the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchConfig {
    /// How the push becomes a walk.
    pub stick: StickConfig,
    /// How big the stick is and where it rests.
    pub layout: StickLayoutConfig,
    /// Milliseconds the finger has to be still on the stick to count as resting.
    pub rest_ms: f64,
}

impl TouchConfig {
    /// The default stick.
    pub const DEFAULT: Self = Self {
        stick: StickConfig::DEFAULT,
        layout: StickLayoutConfig::DEFAULT,
        rest_ms: 300.0,
    };
}

impl Default for TouchConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// What the fingers ask for this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TouchFrame {
    /// Where to walk on the ground, as a share of the speed it walks or runs at.
    pub walk: GridPoint,
    /// How far the stick is pushed, from 0 to 1.
    pub magnitude: f64,
    /// Whether the stick asks to run.
    pub run: bool,
    /// Whether another finger touched the screen while the stick was pushed; good for a jump.
    pub tapped: bool,
    /// Whether that finger is still down, this frame included.
    pub tap_held: bool,
    /// Whether the finger on the stick has been still for a while; good for an action that is held.
    pub resting: bool,
}

/// What to draw of the stick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StickView {
    /// Centre of its base.
    pub center: (f32, f32),
    /// Centre of its knob.
    pub knob: (f32, f32),
    /// Radius of its base.
    pub radius: f32,
    /// Radius of its knob.
    pub knob_radius: f32,
    /// Whether a finger is on it.
    pub active: bool,
    /// Whether it asks to run.
    pub run: bool,
    /// Whether its finger has been still for a while.
    pub resting: bool,
}

/// What two fingers ask of the camera this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraGesture {
    /// Whether two fingers hold the view.
    pub active: bool,
    /// How far the point between them moved, in pixels.
    pub pan: (f32, f32),
    /// How many times farther apart they are than a frame ago.
    pub pinch: f32,
}

impl Default for CameraGesture {
    fn default() -> Self {
        Self {
            active: false,
            pan: (0.0, 0.0),
            pinch: 1.0,
        }
    }
}

/// The two fingers that hold the view.
#[derive(Clone, Copy, Debug)]
struct Pinch {
    ids: (u64, u64),
    mid: (f32, f32),
    dist: f32,
}

impl Pinch {
    /// Two fingers as they are now.
    fn of(a: &Touch, b: &Touch) -> Self {
        Self {
            ids: (a.id, b.id),
            mid: ((a.x + b.x) / 2.0, (a.y + b.y) / 2.0),
            dist: (a.x - b.x).hypot(a.y - b.y).max(1.0),
        }
    }
}

/// The finger that drives the stick.
#[derive(Clone, Copy, Debug)]
struct Stick {
    id: u64,
    center: (f32, f32),
    finger: (f32, f32),
    still_since_ms: f64,
}

impl Stick {
    /// How far its finger is from its centre.
    fn push(&self) -> (f64, f64) {
        (
            f64::from(self.finger.0 - self.center.0),
            f64::from(self.finger.1 - self.center.1),
        )
    }
}

/// A stick that appears under the thumb, taps with another finger, and two fingers that hold the view.
#[derive(Clone, Debug)]
pub struct TouchControls {
    config: TouchConfig,
    visible: bool,
    stick: Option<Stick>,
    running: bool,
    resting: bool,
    /// The finger of the last tap.
    tap: Option<u64>,
    /// What belongs to the interface.
    blocks: Vec<ScreenRect>,
    pinch: Option<Pinch>,
    camera: CameraGesture,
}

impl TouchControls {
    /// The default controls; `visible` from the start on a device made for fingers, or else since the first touch.
    pub fn new(visible: bool) -> Self {
        Self::with_config(visible, TouchConfig::DEFAULT)
    }

    /// The same with a config of your own.
    pub fn with_config(visible: bool, config: TouchConfig) -> Self {
        Self {
            config,
            visible,
            stick: None,
            running: false,
            resting: false,
            tap: None,
            blocks: Vec::new(),
            pinch: None,
            camera: CameraGesture::default(),
        }
    }

    /// Whether this device has been touched, or is made for fingers.
    pub const fn visible(&self) -> bool {
        self.visible
    }

    /// What two fingers asked of the camera in the last update.
    pub const fn camera_gesture(&self) -> CameraGesture {
        self.camera
    }

    /// The areas of the screen the interface keeps: a finger that lands there neither taps nor moves the stick.
    pub fn set_blocks(&mut self, blocks: Vec<ScreenRect>) {
        self.blocks = blocks;
    }

    /// Whether `touch` has just landed out of the interface.
    fn lands(&self, touch: &Touch) -> bool {
        let at = (f64::from(touch.x), f64::from(touch.y));
        touch.phase == TouchPhase::Started && !self.blocks.iter().any(|block| block.contains(at))
    }

    /// Follows the two fingers that hold the view; false once either is gone.
    fn follow_pinch(&mut self, touches: &[Touch]) -> bool {
        let Some(last) = self.pinch else {
            return false;
        };
        let find = |id| Touch::find(touches, id);
        let (Some(a), Some(b)) = (find(last.ids.0), find(last.ids.1)) else {
            self.pinch = None;
            return false;
        };
        let now = Pinch::of(a, b);
        self.camera = CameraGesture {
            active: true,
            pan: (now.mid.0 - last.mid.0, now.mid.1 - last.mid.1),
            pinch: now.dist / last.dist,
        };
        self.pinch = Some(now);
        true
    }

    /// Gives the view the finger of a stick at rest and another one that has just landed.
    fn begin_pinch(&mut self, layout: &StickLayout, touches: &[Touch]) {
        let Some(mut stick) = self.stick else {
            return;
        };
        let Some(first) = touches.iter().find(|touch| touch.id == stick.id) else {
            return;
        };
        stick.finger = (first.x, first.y);
        let second = touches
            .iter()
            .find(|touch| touch.id != stick.id && self.lands(touch));
        let pushed = self.read(&stick, layout, false).magnitude > 0.0;
        if let (false, Some(second)) = (pushed, second) {
            self.release();
            self.pinch = Some(Pinch::of(first, second));
        }
    }

    /// What the push of `stick` asks for.
    fn read(&self, stick: &Stick, layout: &StickLayout, was_running: bool) -> StickReading {
        let radius = f64::from(layout.radius);
        self.config.stick.read(stick.push(), radius, was_running)
    }

    /// Leaves the stick without a finger.
    fn release(&mut self) {
        self.stick = None;
        self.running = false;
        self.resting = false;
    }

    /// Reads the fingers of this frame on a screen of `width` by `height` pixels at `now_ms`.
    pub fn update(
        &mut self,
        width: f32,
        height: f32,
        touches: &[Touch],
        now_ms: f64,
    ) -> TouchFrame {
        let layout = self.config.layout.at(width, height);
        self.visible |= !touches.is_empty();
        self.camera = CameraGesture::default();
        if self.follow_pinch(touches) {
            self.release();
            return TouchFrame::default();
        }
        if self.stick.is_none()
            && let Some(touch) = touches
                .iter()
                .find(|touch| touch.phase == TouchPhase::Started)
            && self.lands(touch)
        {
            self.stick = Some(Stick {
                id: touch.id,
                center: (touch.x, touch.y),
                finger: (touch.x, touch.y),
                still_since_ms: now_ms,
            });
        }
        self.begin_pinch(&layout, touches);
        let held = self
            .stick
            .and_then(|stick| Some((stick, Touch::find(touches, stick.id)?)));
        let Some((mut stick, touch)) = held else {
            self.release();
            return TouchFrame {
                tap_held: self.tap_held(touches),
                ..TouchFrame::default()
            };
        };

        stick.finger = (touch.x, touch.y);
        let pushed = self.read(&stick, &layout, self.running);
        let mut tapped = false;
        if pushed.magnitude > 0.0 {
            stick.still_since_ms = now_ms;
            let tap = touches
                .iter()
                .find(|touch| touch.id != stick.id && self.lands(touch));
            if let Some(tap) = tap {
                self.tap = Some(tap.id);
                tapped = true;
            }
        }
        self.stick = Some(stick);
        self.running = pushed.run;
        self.resting = now_ms - stick.still_since_ms >= self.config.rest_ms;
        TouchFrame {
            walk: pushed.walk,
            magnitude: pushed.magnitude,
            run: pushed.run,
            tapped,
            tap_held: self.tap_held(touches),
            resting: self.resting,
        }
    }

    /// Whether the finger of the last tap is still down.
    fn tap_held(&self, touches: &[Touch]) -> bool {
        self.tap
            .is_some_and(|id| Touch::find(touches, id).is_some())
    }

    /// The stick of a screen of `width` by `height` pixels: under the finger, or at rest in its corner.
    pub fn view(&self, width: f32, height: f32) -> StickView {
        let layout = self.config.layout.at(width, height);
        let (center, knob) = match self.stick {
            Some(stick) => {
                let (dx, dy) = stick.push();
                let (x, y) = clamp_offset(dx, dy, f64::from(layout.radius));
                let center = stick.center;
                (center, (center.0 + x as f32, center.1 + y as f32))
            }
            None => (layout.rest, layout.rest),
        };
        StickView {
            center,
            knob,
            radius: layout.radius,
            knob_radius: layout.knob_radius,
            active: self.stick.is_some(),
            run: self.running,
            resting: self.resting,
        }
    }
}

#[cfg(test)]
#[path = "controls.test.rs"]
mod tests;
