use super::{Lesson, Lessons};

/// The pace at which lessons are taught.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoachConfig {
    /// Milliseconds without any lesson after one is learnt.
    pub breath_ms: f64,
}

impl CoachConfig {
    /// A short rest between two lessons.
    pub const DEFAULT: Self = Self { breath_ms: 700.0 };
}

impl Default for CoachConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Who teaches the controls, one at a time. The player learns each by doing it, also before it is taught.
#[derive(Clone, Debug, PartialEq)]
pub struct Coach<L> {
    /// How it goes about it.
    pub config: CoachConfig,
    lesson: Option<L>,
    age_ms: f64,
    breath_ms: f64,
    practised: Vec<(L, f64)>,
}

/// What came of a frame of lessons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Learnt<L> {
    /// The lessons learnt in it, for the game to save.
    pub lessons: Vec<L>,
    /// Whether the one on the screen is among them, which is worth a sound.
    pub was_shown: bool,
}

impl<L: Lesson> Coach<L> {
    /// A coach who has not begun.
    pub const fn new(config: CoachConfig) -> Self {
        Self {
            config,
            lesson: None,
            age_ms: 0.0,
            breath_ms: 0.0,
            practised: Vec::new(),
        }
    }

    /// The lesson on the screen and the milliseconds it has been there.
    pub fn shown(&self) -> Option<(L, f64)> {
        Some((self.lesson?, self.age_ms))
    }

    /// One frame. `does` says what the player is doing, and `can_teach` what can be taught where they are.
    pub fn update(
        &mut self,
        lessons: &mut Lessons<L>,
        frame_ms: f64,
        does: impl Fn(L) -> bool,
        can_teach: impl Fn(L) -> bool,
    ) -> Learnt<L> {
        let mut learnt = self.practise(frame_ms, does);
        learnt.retain(|&lesson| lessons.learn(lesson));
        let was_shown = self.lesson.is_some_and(|lesson| learnt.contains(&lesson));
        if was_shown {
            self.breath_ms = self.config.breath_ms;
        }
        self.teach(lessons.next(can_teach), frame_ms);
        Learnt {
            lessons: learnt,
            was_shown,
        }
    }

    /// One frame in which nothing is taught, as in a cutscene.
    pub fn rest(&mut self, frame_ms: f64) {
        self.teach(None, frame_ms);
    }

    /// Takes the lesson on the screen as learnt, for who does not want it, and says which it was.
    pub fn skip(&mut self, lessons: &mut Lessons<L>) -> Option<L> {
        let lesson = self.lesson.take()?;
        lessons.learn(lesson);
        self.breath_ms = self.config.breath_ms;
        Some(lesson)
    }

    /// Adds a frame to what the player is doing. Returns what they have done for long enough.
    fn practise(&mut self, frame_ms: f64, does: impl Fn(L) -> bool) -> Vec<L> {
        let mut enough = Vec::new();
        for &lesson in L::ALL.iter().filter(|lesson| does(**lesson)) {
            let known = self.practised.iter().position(|(one, _)| *one == lesson);
            let index = known.unwrap_or_else(|| {
                self.practised.push((lesson, 0.0));
                self.practised.len() - 1
            });
            let done = &mut self.practised[index].1;
            *done += frame_ms;
            if *done >= lesson.practice_ms() {
                enough.push(lesson);
            }
        }
        enough
    }

    /// Shows `next`, once the rest after the last one is over.
    fn teach(&mut self, next: Option<L>, frame_ms: f64) {
        self.breath_ms = (self.breath_ms - frame_ms).max(0.0);
        let next = next.filter(|_| self.breath_ms <= 0.0);
        if self.lesson == next {
            self.age_ms += frame_ms;
        } else {
            self.lesson = next;
            self.age_ms = 0.0;
        }
    }
}

impl<L: Lesson> Default for Coach<L> {
    fn default() -> Self {
        Self::new(CoachConfig::DEFAULT)
    }
}

#[cfg(test)]
#[path = "coach.test.rs"]
mod tests;
