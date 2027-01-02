use iso_engine_core::touch::{StickView, TouchConfig};
use macroquad::math::Rect;

/// Milliseconds the gestures are drawn for. Another length stretches them.
const TAP: f64 = 1300.0;
const DRAG: f64 = 3000.0;
const HOLD: f64 = 2200.0;
const LOOK: f64 = 3400.0;
/// When the finger lands and lifts in a tap, and lifts in a quick one.
const TAP_DOWN: (f64, f64) = (260.0, 440.0);
const TAP_UP: (f64, f64) = (560.0, 780.0);
const QUICK_UP: (f64, f64) = (460.0, 600.0);

/// How the hand that shows where to touch moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandConfig {
    /// The stick it takes, which should be the one of the game.
    pub touch: TouchConfig,
    /// Milliseconds of a tap, which is repeated.
    pub tap_ms: f64,
    /// Milliseconds between the two taps of a double one.
    pub again_ms: f64,
    /// Milliseconds of a drag of the stick.
    pub drag_ms: f64,
    /// Milliseconds of a finger that stays down.
    pub hold_ms: f64,
    /// Milliseconds of a look around with two fingers.
    pub look_ms: f64,
    /// Milliseconds the ring where a finger lands takes to open.
    pub ring_ms: f64,
    /// Milliseconds the hand takes to come up.
    pub fade_ms: f64,
    /// Share of its travel the stick is pushed to walk.
    pub stroll: f32,
    /// Pixels left at the foot of the screen, for a note.
    pub note_room: f32,
    /// Side of a hand on a screen 600 pixels high. On others it grows or shrinks with it.
    pub side: f32,
    /// The least and the most it shrinks and grows.
    pub scale: (f32, f32),
    /// Share of the hand beside its fingertip, which decides the side it comes from.
    pub beside: f32,
}

impl HandConfig {
    /// A hand at ease, for the default stick.
    pub const DEFAULT: Self = Self {
        touch: TouchConfig::DEFAULT,
        tap_ms: TAP,
        again_ms: 430.0,
        drag_ms: DRAG,
        hold_ms: HOLD,
        look_ms: LOOK,
        ring_ms: 480.0,
        fade_ms: 260.0,
        stroll: 0.62,
        note_room: 96.0,
        side: 128.0,
        scale: (0.8, 1.15),
        beside: 0.8,
    };
}

impl Default for HandConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Something done with the fingers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture {
    /// Drags the stick around.
    Drag {
        /// Whether up to its rim, to run.
        run: bool,
    },
    /// Taps with a second finger while the first one walks.
    Second {
        /// Whether two times.
        twice: bool,
    },
    /// Rests on the glass.
    Hold,
    /// Spreads two fingers and drags them together.
    Look,
    /// Taps a button.
    Tap(Rect),
    /// Holds a button down.
    Keep(Rect),
}

/// The screen the hand moves on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    /// Its width and its height, in pixels.
    pub size: (f32, f32),
    /// Where the player's own finger holds the stick, if it does.
    pub finger: Option<(f32, f32)>,
}

/// One hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hand {
    /// Where its fingertip touches, or would.
    pub at: (f32, f32),
    /// How far down the finger is: 0 in the air, 1 on the glass.
    pub press: f32,
    /// Whether it is a left hand.
    pub left: bool,
    /// Whether it comes from above, for what is at the foot of the screen.
    pub above: bool,
}

/// A ring opening where a finger landed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchRing {
    /// Its centre.
    pub at: (f32, f32),
    /// How far open it is, from 0 to 1.
    pub open: f32,
}

/// What to draw of a gesture at one moment.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HandShow {
    /// The hands.
    pub hands: Vec<Hand>,
    /// The rings where they landed.
    pub rings: Vec<TouchRing>,
    /// The stick they hold.
    pub stick: Option<StickView>,
    /// The side of a hand, in pixels.
    pub side: f32,
    /// How much of it all is seen, from 0 to 1.
    pub alpha: f32,
}

/// `t` from `from` to `to` as an eased share from 0 to 1.
fn ease(t: f64, (from, to): (f64, f64)) -> f32 {
    let share = ((t - from) / (to - from)).clamp(0.0, 1.0) as f32;
    share * share * (3.0 - 2.0 * share)
}

/// How far down the finger is `t` milliseconds into a tap that lands and lifts then.
fn dip(t: f64, down: (f64, f64), up: (f64, f64)) -> f32 {
    ease(t, down) * (1.0 - ease(t, up))
}

/// `t` milliseconds into something that takes `length`, over and over, as if it took `drawn`.
fn beat(t: f64, length: f64, drawn: f64) -> f64 {
    t % length * (drawn / length)
}

impl HandConfig {
    /// What to draw of `gesture` after `age_ms`. Nothing while the finger of the player already does it.
    pub fn show(&self, gesture: Gesture, age_ms: f64, stage: Stage) -> Option<HandShow> {
        let busy = stage.finger.is_some();
        let show = match gesture {
            Gesture::Drag { .. } | Gesture::Hold | Gesture::Look if busy => return None,
            Gesture::Drag { run } => self.drag(run, age_ms, stage),
            Gesture::Second { twice } => self.second(twice, age_ms, stage),
            Gesture::Hold => self.hold(age_ms, stage),
            Gesture::Look => self.look(age_ms, stage),
            Gesture::Tap(button) => self.tap(button, false, age_ms, stage),
            Gesture::Keep(button) => self.tap(button, true, age_ms, stage),
        };
        Some(HandShow {
            side: self.side_on(stage.size.1),
            alpha: ease(age_ms, (0.0, self.fade_ms)),
            ..show
        })
    }

    /// The ring of a finger that landed `since` milliseconds ago, while it opens.
    fn ring(&self, at: (f32, f32), since: f64) -> Option<TouchRing> {
        (0.0..self.ring_ms).contains(&since).then(|| TouchRing {
            at,
            open: (since / self.ring_ms) as f32,
        })
    }

    /// The side of a hand on a screen `height` high.
    fn side_on(&self, height: f32) -> f32 {
        self.side * (height / 600.0).clamp(self.scale.0, self.scale.1)
    }

    /// Where the stick is shown: low and to the right, with room for the hand and the note under it.
    fn spot(&self, (width, height): (f32, f32)) -> (f32, f32) {
        let reach = self.touch.layout.at(width, height).radius;
        let right = width - reach - self.side_on(height) * self.beside;
        (
            right.min(width * 0.66).max(reach),
            height - self.note_room - reach - self.side_on(height) * 0.3,
        )
    }

    /// The stick at `center` pushed `far` of its reach towards `angle`.
    fn stick_at(&self, center: (f32, f32), far: f32, angle: f32, size: (f32, f32)) -> StickView {
        let layout = self.touch.layout.at(size.0, size.1);
        let reach = layout.radius * far;
        StickView {
            center,
            knob: (
                center.0 + reach * angle.cos(),
                center.1 + reach * angle.sin(),
            ),
            radius: layout.radius,
            knob_radius: layout.knob_radius,
            active: true,
            run: far >= self.touch.stick.run_at as f32,
            resting: false,
        }
    }

    /// A finger that lands on the stick, takes it round and lets it go.
    fn drag(&self, run: bool, t: f64, stage: Stage) -> HandShow {
        let t = beat(t, self.drag_ms, DRAG);
        let press = dip(t, (200.0, 380.0), (2560.0, 2760.0));
        let far = if run { 1.0 } else { self.stroll } * ease(t, (460.0, 860.0));
        let angle = -0.3 - 2.4 * ease(t, (900.0, 2300.0));
        let stick = self.stick_at(self.spot(stage.size), far, angle, stage.size);
        let held = (380.0..2600.0).contains(&t);
        HandShow {
            hands: vec![Hand {
                at: stick.knob,
                press,
                left: false,
                above: false,
            }],
            rings: self.ring(stick.center, t - 340.0).into_iter().collect(),
            stick: held.then_some(stick),
            ..HandShow::default()
        }
    }

    /// A finger that taps while another one walks; only the tap when the player already walks.
    fn second(&self, twice: bool, t: f64, stage: Stage) -> HandShow {
        let (width, height) = stage.size;
        let low = self.spot(stage.size).1;
        let left = stage.finger.is_none_or(|finger| finger.0 > width / 2.0);
        let across = if left { 0.3 } else { 0.62 };
        let at = (width * across, low - self.side_on(height) * 0.55);
        let again = self.again_ms * TAP / self.tap_ms;
        let shift = |(from, to): (f64, f64)| (from + again, to + again);
        let t = if twice {
            beat(t, self.tap_ms + self.again_ms, TAP + again)
        } else {
            beat(t, self.tap_ms, TAP)
        };
        let press = if twice {
            dip(t, TAP_DOWN, QUICK_UP).max(dip(t, shift(TAP_DOWN), shift(TAP_UP)))
        } else {
            dip(t, TAP_DOWN, TAP_UP)
        };
        let landed = TAP_DOWN.1 - 40.0;
        let mut rings: Vec<TouchRing> = self.ring(at, t - landed).into_iter().collect();
        if twice {
            rings.extend(self.ring(at, t - landed - again));
        }
        let mut hands = vec![Hand {
            at,
            press,
            left,
            above: false,
        }];
        let stick = stage
            .finger
            .is_none()
            .then(|| self.stick_at(self.spot(stage.size), self.stroll, -0.5, stage.size));
        if let Some(stick) = stick {
            hands.push(Hand {
                at: stick.knob,
                press: 1.0,
                left: false,
                above: false,
            });
        }
        HandShow {
            hands,
            rings,
            stick,
            ..HandShow::default()
        }
    }

    /// A finger that lands and stays where it is.
    fn hold(&self, t: f64, stage: Stage) -> HandShow {
        let t = beat(t, self.hold_ms, HOLD);
        let stick = self.stick_at(self.spot(stage.size), 0.0, 0.0, stage.size);
        let down = (380.0..1840.0).contains(&t);
        let beat = (t - 340.0).rem_euclid(self.ring_ms);
        HandShow {
            hands: vec![Hand {
                at: stick.center,
                press: dip(t, (200.0, 380.0), (1800.0, 2000.0)),
                left: false,
                above: false,
            }],
            rings: self
                .ring(stick.center, beat)
                .filter(|_| down)
                .into_iter()
                .collect(),
            stick: down.then_some(stick),
            ..HandShow::default()
        }
    }

    /// Two fingers that spread apart, come back and drag together.
    fn look(&self, t: f64, stage: Stage) -> HandShow {
        let t = beat(t, self.look_ms, LOOK);
        let (width, height) = stage.size;
        let press = dip(t, (200.0, 380.0), (2960.0, 3160.0));
        let open = ease(t, (480.0, 1000.0)) * (1.0 - ease(t, (1160.0, 1640.0)));
        let slide = ease(t, (1800.0, 2300.0)) - ease(t, (2380.0, 2860.0));
        let reach = width.min(height);
        let half = reach * (0.09 + 0.12 * open);
        let middle = (width / 2.0 + reach * 0.13 * slide, self.spot(stage.size).1);
        let at = [
            (middle.0 - half, middle.1 + half * 0.4),
            (middle.0 + half, middle.1 - half * 0.4),
        ];
        HandShow {
            hands: vec![
                Hand {
                    at: at[0],
                    press,
                    left: true,
                    above: false,
                },
                Hand {
                    at: at[1],
                    press,
                    left: false,
                    above: false,
                },
            ],
            rings: at
                .into_iter()
                .filter_map(|at| self.ring(at, t - 340.0))
                .collect(),
            ..HandShow::default()
        }
    }

    /// A finger that taps `button`, or `keeps` it down, with its hand towards the middle of the screen.
    fn tap(&self, button: Rect, keeps: bool, t: f64, stage: Stage) -> HandShow {
        let t = if keeps {
            beat(t, self.hold_ms, HOLD)
        } else {
            beat(t, self.tap_ms, TAP)
        };
        let middle = button.center();
        let at = (middle.x, middle.y + button.h * 0.12);
        let beside = self.side_on(stage.size.1) * self.beside;
        HandShow {
            hands: vec![Hand {
                at,
                press: if keeps {
                    dip(t, (200.0, 380.0), (1800.0, 2000.0))
                } else {
                    dip(t, TAP_DOWN, TAP_UP)
                },
                left: at.0 + beside > stage.size.0,
                above: at.1 + beside > stage.size.1,
            }],
            rings: self.ring(at, t - TAP_DOWN.1 + 40.0).into_iter().collect(),
            ..HandShow::default()
        }
    }
}

#[cfg(test)]
#[path = "hand.test.rs"]
mod tests;
