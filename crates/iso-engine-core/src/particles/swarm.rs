use super::{Flight, Mote};

/// Everything of one effect that is in the air, up to a limit.
#[derive(Clone, Debug)]
pub struct Swarm<K> {
    motes: Vec<Mote<K>>,
    limit: usize,
}

impl<K> Swarm<K> {
    /// An empty swarm of `limit` motes at most.
    pub fn new(limit: usize) -> Self {
        Self {
            motes: Vec::with_capacity(limit),
            limit,
        }
    }

    /// How many are in the air.
    pub fn len(&self) -> usize {
        self.motes.len()
    }

    /// Whether the air is clear.
    pub fn is_empty(&self) -> bool {
        self.motes.is_empty()
    }

    /// Whether there is no room for another one.
    pub fn is_full(&self) -> bool {
        self.motes.len() >= self.limit
    }

    /// Adds one, unless it is full. Says whether it did.
    pub fn throw(&mut self, mote: Mote<K>) -> bool {
        let room = !self.is_full();
        if room {
            self.motes.push(mote);
        }
        room
    }

    /// Ages them by `elapsed_ms`, moves each one with `step`, given the seconds, and drops the spent ones.
    pub fn advance(&mut self, elapsed_ms: f64, mut step: impl FnMut(&mut Mote<K>, f64)) {
        let elapsed = elapsed_ms.max(0.0);
        let seconds = elapsed / 1000.0;
        for mote in &mut self.motes {
            mote.age_ms += elapsed;
            step(mote, seconds);
        }
        self.motes.retain(|mote| mote.age_ms < mote.life_ms);
    }

    /// The same when all of them move alike.
    pub fn fly(&mut self, elapsed_ms: f64, flight: &Flight) {
        self.advance(elapsed_ms, |mote, seconds| mote.fly(flight, seconds));
    }

    /// Keeps only those that `keep` says yes to, such as the ones near the camera.
    pub fn retain(&mut self, keep: impl FnMut(&Mote<K>) -> bool) {
        self.motes.retain(keep);
    }

    /// Each of them, the oldest first.
    pub fn iter(&self) -> std::slice::Iter<'_, Mote<K>> {
        self.motes.iter()
    }

    /// Clears the air.
    pub fn clear(&mut self) {
        self.motes.clear();
    }
}

impl<'a, K> IntoIterator for &'a Swarm<K> {
    type Item = &'a Mote<K>;
    type IntoIter = std::slice::Iter<'a, Mote<K>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Turns a rate into whole births, and carries what is left over to the next frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Births {
    owed: f64,
}

impl Births {
    /// Adds `count` births, which can be a fraction of one: a rate times the seconds gone by.
    pub fn owe(&mut self, count: f64) {
        self.owed += count;
    }

    /// Takes one birth, if a whole one is owed.
    pub fn take(&mut self) -> bool {
        let due = self.owed >= 1.0;
        if due {
            self.owed -= 1.0;
        }
        due
    }

    /// Forgets what is owed.
    pub fn forget(&mut self) {
        self.owed = 0.0;
    }
}

#[cfg(test)]
#[path = "swarm.test.rs"]
mod tests;
