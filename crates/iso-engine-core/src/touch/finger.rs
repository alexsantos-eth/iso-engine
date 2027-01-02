/// What a finger is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchPhase {
    /// It touched the screen this frame.
    Started,
    /// It is down and did not move.
    Stationary,
    /// It is down and moved.
    Moved,
    /// It left the screen.
    Ended,
    /// The system took it away.
    Cancelled,
}

/// A finger on the screen, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    /// What tells it from the others while it is down.
    pub id: u64,
    /// What it is doing.
    pub phase: TouchPhase,
    /// From the left edge.
    pub x: f32,
    /// From the top edge.
    pub y: f32,
}

impl Touch {
    /// Whether it is still on the screen.
    pub const fn is_down(&self) -> bool {
        !matches!(self.phase, TouchPhase::Ended | TouchPhase::Cancelled)
    }

    /// The finger `id` of `touches`, while it is down.
    pub fn find(touches: &[Self], id: u64) -> Option<&Self> {
        touches
            .iter()
            .find(|touch| touch.id == id && touch.is_down())
    }
}

#[cfg(test)]
#[path = "finger.test.rs"]
mod tests;
