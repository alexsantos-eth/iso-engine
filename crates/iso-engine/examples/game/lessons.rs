//! What the game teaches: its keys, one at a time, each until the player has done it.

use iso_engine::guide::{Coach, GuideStyle, KeyGesture, KeysConfig, Lesson, Lessons};
use iso_engine::macroquad::prelude as mq;
use iso_engine::macroquad::prelude::KeyCode;
use serde::{Deserialize, Serialize};

const WALK: [KeyCode; 4] = [KeyCode::W, KeyCode::A, KeyCode::S, KeyCode::D];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Control {
    Walk,
    Run,
    Jump,
    Fell,
    Build,
}

impl Lesson for Control {
    const ALL: &'static [Self] = &[Self::Walk, Self::Run, Self::Jump, Self::Fell, Self::Build];

    fn practice_ms(self) -> f64 {
        match self {
            Self::Walk => 700.0,
            Self::Run => 500.0,
            _ => 0.0,
        }
    }
}

/// What can be done where the player is.
pub struct Chances {
    pub can_fell: bool,
    pub can_build: bool,
}

/// The coach and what the player has learnt, which goes in the save.
#[derive(Default)]
pub struct School {
    coach: Coach<Control>,
    pub learnt: Lessons<Control>,
}

impl School {
    /// One frame of lessons.
    pub fn play(&mut self, is_walking: bool, chances: &Chances) {
        let does = |control| match control {
            Control::Walk => is_walking,
            Control::Run => is_walking && mq::is_key_down(KeyCode::LeftShift),
            Control::Jump => mq::is_key_pressed(KeyCode::Space),
            Control::Fell => chances.can_fell && mq::is_key_pressed(KeyCode::E),
            Control::Build => chances.can_build && mq::is_key_pressed(KeyCode::B),
        };
        let can_teach = |control| match control {
            Control::Fell => chances.can_fell,
            Control::Build => chances.can_build,
            _ => true,
        };
        let frame_ms = f64::from(mq::get_frame_time()) * 1000.0;
        let _ = self
            .coach
            .update(&mut self.learnt, frame_ms, does, can_teach);
    }

    /// Draws the keys of the lesson on the screen, over the bag.
    pub fn draw(&self) {
        let Some((control, age_ms)) = self.coach.shown() else {
            return;
        };
        let (gesture, words) = match control {
            Control::Walk => (KeyGesture::Walk(WALK), "Walk"),
            Control::Run => {
                let run = KeyCode::LeftShift;
                (KeyGesture::Run { walk: WALK, run }, "Run")
            }
            Control::Jump => (KeyGesture::Tap(KeyCode::Space), "Jump"),
            Control::Fell => (KeyGesture::Tap(KeyCode::E), "Fell the tree"),
            Control::Build => (KeyGesture::Tap(KeyCode::B), "Build a lamp"),
        };
        let label = |key| match key {
            KeyCode::LeftShift => "Shift".to_owned(),
            key => format!("{key:?}"),
        };
        let style = GuideStyle::DEFAULT;
        let foot = (mq::screen_width() / 2.0, mq::screen_height() - 76.0);
        let note = style.draw_note(words, foot);
        let foot = (foot.0, note.y - 12.0);
        let show = KeysConfig::DEFAULT.show(gesture, age_ms, foot, label, mq::is_key_down);
        style.draw_keys(&show);
    }
}
