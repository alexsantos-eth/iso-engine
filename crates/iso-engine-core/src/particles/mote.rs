use super::{AirPoint, Flight};

/// Something small in the air. `K` is what the game wants to know of it, such as its kind.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mote<K> {
    /// What the game wants to know of it.
    pub kind: K,
    /// Where it is.
    pub at: AirPoint,
    /// Columns a second along x and y, and blocks a second up.
    pub speed: [f64; 3],
    /// Milliseconds since it came to be. It can start below zero, to come later.
    pub age_ms: f64,
    /// Milliseconds it lasts.
    pub life_ms: f64,
    /// A number of its own from 0 to 1, so that no two waver alike.
    pub phase: f64,
}

impl<K> Mote<K> {
    /// The share of its life that has gone, from 0 to 1.
    pub fn spent(&self) -> f64 {
        (self.age_ms / self.life_ms).clamp(0.0, 1.0)
    }

    /// How much of it shows, from 0 to 1: it appears and goes in `edge_ms` at each end of its life.
    pub fn fade(&self, edge_ms: f64) -> f64 {
        fade(self.age_ms, self.life_ms, edge_ms)
    }

    /// Moves it for `seconds` the way `flight` says.
    pub fn fly(&mut self, flight: &Flight, seconds: f64) {
        let (x, y) = flight.waver(self.age_ms, self.phase);
        self.at.x += (self.speed[0] + x) * seconds;
        self.at.y += (self.speed[1] + y) * seconds;
        self.at.height += self.speed[2] * seconds;
        if flight.drag != 0.0 {
            let kept = (1.0 - flight.drag * seconds).max(0.0);
            self.speed = self.speed.map(|speed| speed * kept);
        }
        self.speed[2] -= flight.gravity * seconds;
    }
}

/// From 0 up to 1 in the first `edge_ms` of a life and back to 0 in the last ones, without corners.
pub fn fade(age_ms: f64, life_ms: f64, edge_ms: f64) -> f64 {
    let edge = edge_ms.min(life_ms / 2.0);
    let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
    let coming = smooth((age_ms / edge).clamp(0.0, 1.0));
    let going = smooth(((life_ms - age_ms) / edge).clamp(0.0, 1.0));
    coming.min(going)
}

#[cfg(test)]
#[path = "mote.test.rs"]
mod tests;
