use serde::{Deserialize, Serialize};

/// Something a game asks the player to do. An enum of the game.
pub trait GuideStep: Copy + Eq + 'static {
    /// What the game knows of what the player has done.
    type Facts;

    /// Every step, in order.
    const ALL: &'static [Self];

    /// Whether `facts` leave nothing to do in it. What comes later can count for what comes before.
    fn is_done(self, facts: &Self::Facts) -> bool;
}

/// How far the player is in the steps of a guide. It goes on, and never back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GuideProgress<S> {
    /// The step they are on, or `None` once it is over.
    pub step: Option<S>,
}

impl<S: GuideStep> GuideProgress<S> {
    /// At the first step.
    pub fn begin() -> Self {
        Self {
            step: S::ALL.first().copied(),
        }
    }

    /// For who no longer needs it.
    pub const fn over() -> Self {
        Self { step: None }
    }

    /// Moves on past every step that `facts` leave done. Says whether the step changed.
    pub fn follow(&mut self, facts: &S::Facts) -> bool {
        let before = self.step;
        while let Some(step) = self.step.filter(|step| step.is_done(facts)) {
            let index = S::ALL.iter().position(|one| *one == step);
            self.step = index.and_then(|index| S::ALL.get(index + 1)).copied();
        }
        self.step != before
    }

    /// Whether the player still has to get to `step`.
    pub fn is_before(&self, step: S) -> bool {
        let index = |step: S| S::ALL.iter().position(|one| *one == step);
        self.step.is_some_and(|now| index(now) < index(step))
    }
}

#[cfg(test)]
#[path = "steps.test.rs"]
mod tests;
