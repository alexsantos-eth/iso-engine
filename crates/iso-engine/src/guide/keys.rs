use macroquad::math::Rect;

/// Something done with keys or with the mouse, in the actions of a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyGesture<A> {
    /// Presses a key.
    Tap(A),
    /// Presses it two times.
    Twice(A),
    /// Holds it down.
    Hold(A),
    /// Presses one after another the keys that walk up, left, down and right.
    Walk([A; 4]),
    /// Holds the one that walks right together with the one that runs.
    Run {
        /// The keys that walk up, left, down and right.
        walk: [A; 4],
        /// The one that runs.
        run: A,
    },
    /// Drags with the right button of the mouse and turns its wheel.
    Look,
}

impl<A: Copy> KeyGesture<A> {
    /// Its keys.
    pub fn actions(&self) -> Vec<A> {
        match *self {
            Self::Tap(action) | Self::Twice(action) | Self::Hold(action) => vec![action],
            Self::Walk(walk) => walk.to_vec(),
            Self::Run { walk, run } => walk.into_iter().chain([run]).collect(),
            Self::Look => Vec::new(),
        }
    }

    /// Whether the player has a key for all of it. `label` says what is printed on each, or nothing.
    pub fn has_keys(&self, label: impl Fn(A) -> String) -> bool {
        let mut actions = self.actions().into_iter();
        actions.all(|action| !label(action).is_empty())
    }
}

/// How the keys that show what to press look and move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeysConfig {
    /// Side of a key with one letter, in pixels.
    pub side: f32,
    /// Pixels between two keys.
    pub gap: f32,
    /// Pixels each letter of a word adds to its key.
    pub letter: f32,
    /// Pixels around a word.
    pub around: f32,
    /// Pixels of the widest key.
    pub widest: f32,
    /// Side of the mouse, in pixels.
    pub mouse: f32,
    /// Pixels the mouse goes to each side.
    pub slide: f32,
    /// Milliseconds of a press, which is repeated.
    pub tap_ms: f64,
    /// When the key is down in it.
    pub tap_down: (f64, f64),
    /// Milliseconds between two presses in a row.
    pub again_ms: f64,
    /// Milliseconds of a key that is held, which is repeated.
    pub hold_ms: f64,
    /// When the key is down in it.
    pub hold_down: (f64, f64),
    /// Milliseconds of each of the keys that walk, one after another.
    pub step_ms: f64,
    /// Milliseconds the mouse drags.
    pub drag_ms: f64,
    /// Milliseconds it drags and turns its wheel.
    pub look_ms: f64,
    /// Milliseconds the keys take to come up.
    pub fade_ms: f64,
}

impl KeysConfig {
    /// Keys as big as a fingertip.
    pub const DEFAULT: Self = Self {
        side: 46.0,
        gap: 6.0,
        letter: 9.0,
        around: 28.0,
        widest: 104.0,
        mouse: 84.0,
        slide: 34.0,
        tap_ms: 1300.0,
        tap_down: (420.0, 700.0),
        again_ms: 430.0,
        hold_ms: 2200.0,
        hold_down: (380.0, 1800.0),
        step_ms: 550.0,
        drag_ms: 2200.0,
        look_ms: 3600.0,
        fade_ms: 260.0,
    };

    /// What to draw of `gesture` after `age_ms`, standing on `foot`. Once the player holds a key, they follow them.
    pub fn show<A: Copy>(
        &self,
        gesture: KeyGesture<A>,
        age_ms: f64,
        foot: (f32, f32),
        label: impl Fn(A) -> String,
        is_down: impl Fn(A) -> bool,
    ) -> KeysShow {
        let (actions, labels) = (gesture.actions(), gesture.actions().into_iter().map(label));
        let labels: Vec<String> = labels.collect();
        let rects = match gesture {
            KeyGesture::Walk(_) | KeyGesture::Run { .. } => self.walk_rects(&labels, foot),
            _ => labels
                .iter()
                .map(|label| self.cap_rect(label, foot))
                .collect(),
        };
        let follows = actions.iter().any(|&action| is_down(action));
        let caps = actions.into_iter().zip(labels).zip(rects).enumerate();
        let caps = caps.map(|(index, ((action, label), rect))| Cap {
            rect,
            label,
            pressed: if follows {
                is_down(action)
            } else {
                self.plays(gesture, index, age_ms)
            },
        });
        KeysShow {
            caps: caps.collect(),
            mouse: matches!(gesture, KeyGesture::Look).then(|| self.mouse_at(age_ms, foot)),
            alpha: (age_ms / self.fade_ms).clamp(0.0, 1.0) as f32,
        }
    }

    /// Whether the key number `index` of `gesture` is shown down `t` milliseconds into it.
    fn plays<A>(&self, gesture: KeyGesture<A>, index: usize, t: f64) -> bool {
        let within = |t: f64, span: (f64, f64)| (span.0..span.1).contains(&t);
        match gesture {
            KeyGesture::Tap(_) => within(t % self.tap_ms, self.tap_down),
            KeyGesture::Twice(_) => {
                let t = t % (self.tap_ms + self.again_ms);
                let first = (self.tap_down.0, self.tap_down.0 + self.again_ms / 2.0);
                within(t, first) || within(t - self.again_ms, self.tap_down)
            }
            KeyGesture::Hold(_) => within(t % self.hold_ms, self.hold_down),
            KeyGesture::Walk(_) => {
                let turn = (t / self.step_ms) as usize % 4;
                index == turn && t % self.step_ms < self.step_ms * 0.75
            }
            KeyGesture::Run { .. } => index >= 3 && within(t % self.hold_ms, self.hold_down),
            KeyGesture::Look => false,
        }
    }

    /// How wide the key with `label` on it is.
    fn wide(&self, label: &str) -> f32 {
        match label.chars().count() {
            0 | 1 => self.side,
            letters => (self.around + self.letter * letters as f32).clamp(self.side, self.widest),
        }
    }

    /// The key with `label` on it, alone.
    fn cap_rect(&self, label: &str, foot: (f32, f32)) -> Rect {
        let long = self.wide(label);
        Rect::new(foot.0 - long / 2.0, foot.1 - self.side, long, self.side)
    }

    /// The keys that walk, three in a row and one over them, and the one that runs to their left, if there is one.
    fn walk_rects(&self, labels: &[String], foot: (f32, f32)) -> Vec<Rect> {
        let wides: Vec<f32> = labels.iter().map(|label| self.wide(label)).collect();
        let (walk, run) = wides.split_at(4);
        let side = walk.iter().copied().fold(self.side, f32::max);
        let shift = run.first().map_or(0.0, |run| (run + self.gap) / 2.0);
        let (middle, low) = (foot.0 + shift, foot.1 - self.side);
        let at = |column: f32, top: f32| {
            let left = middle - side / 2.0 + column * (side + self.gap);
            Rect::new(left, top, side, self.side)
        };
        let left = at(-1.0, low);
        let mut rects = vec![
            at(0.0, low - self.gap - self.side),
            left,
            at(0.0, low),
            at(1.0, low),
        ];
        let run = run.iter();
        rects.extend(run.map(|run| Rect::new(left.x - self.gap - run, low, *run, self.side)));
        rects
    }

    /// The mouse `t` milliseconds into a look: it drags with its right button and then turns its wheel.
    fn mouse_at(&self, t: f64, foot: (f32, f32)) -> (Rect, MouseFace) {
        let t = t % self.look_ms;
        let share = (t / self.drag_ms).min(1.0);
        let slide = (share * std::f64::consts::TAU).sin() as f32 * self.slide;
        let face = if t < self.drag_ms {
            MouseFace::Right
        } else if (t - self.drag_ms) % 400.0 < 260.0 {
            MouseFace::Wheel
        } else {
            MouseFace::Rest
        };
        let left = foot.0 - self.mouse / 2.0 + slide;
        (
            Rect::new(left, foot.1 - self.mouse, self.mouse, self.mouse),
            face,
        )
    }
}

impl Default for KeysConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// One key of the keyboard.
#[derive(Clone, Debug, PartialEq)]
pub struct Cap {
    /// Where it is.
    pub rect: Rect,
    /// What is printed on it.
    pub label: String,
    /// Whether it is down.
    pub pressed: bool,
}

/// What the mouse is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseFace {
    /// Nothing.
    Rest,
    /// Dragging with its right button.
    Right,
    /// Turning its wheel.
    Wheel,
}

/// What to draw of the keyboard and the mouse at one moment.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeysShow {
    /// The keys.
    pub caps: Vec<Cap>,
    /// The mouse, where it is and what it does.
    pub mouse: Option<(Rect, MouseFace)>,
    /// How much of it all is seen, from 0 to 1.
    pub alpha: f32,
}

#[cfg(test)]
#[path = "keys.test.rs"]
mod tests;
