use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// One of the controls of a game that is taught by showing it. An enum of the game.
pub trait Lesson: Copy + Ord + 'static {
    /// Every lesson, the first to be taught first.
    const ALL: &'static [Self];

    /// Milliseconds the player has to keep doing it to have learnt it.
    fn practice_ms(self) -> f64 {
        0.0
    }
}

/// The lessons a player has already learnt. A save keeps them by their names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent, bound(deserialize = "L: Ord + Deserialize<'de>"))]
pub struct Lessons<L>(BTreeSet<L>);

impl<L: Lesson> Lessons<L> {
    /// The lessons of who has learnt none.
    pub const fn none() -> Self {
        Self(BTreeSet::new())
    }

    /// The lessons of who has learnt them all.
    pub fn all() -> Self {
        L::ALL.iter().copied().collect()
    }

    /// Whether `lesson` is among them.
    pub fn knows(&self, lesson: L) -> bool {
        self.0.contains(&lesson)
    }

    /// Whether there is nothing left to learn.
    pub fn is_complete(&self) -> bool {
        L::ALL.iter().all(|&lesson| self.knows(lesson))
    }

    /// Adds `lesson`. Says whether it was new.
    pub fn learn(&mut self, lesson: L) -> bool {
        self.0.insert(lesson)
    }

    /// Takes `lesson` away, for it to be taught again. Says whether it was there.
    pub fn forget(&mut self, lesson: L) -> bool {
        self.0.remove(&lesson)
    }

    /// The first one left to learn among those that `can_teach` lets through.
    pub fn next(&self, can_teach: impl Fn(L) -> bool) -> Option<L> {
        let left = |lesson: &L| !self.knows(*lesson) && can_teach(*lesson);
        L::ALL.iter().copied().find(left)
    }
}

impl<L: Lesson> Default for Lessons<L> {
    fn default() -> Self {
        Self::none()
    }
}

impl<L: Ord> FromIterator<L> for Lessons<L> {
    fn from_iter<I: IntoIterator<Item = L>>(learnt: I) -> Self {
        Self(learnt.into_iter().collect())
    }
}

#[cfg(test)]
#[path = "lessons.test.rs"]
pub(super) mod tests;
