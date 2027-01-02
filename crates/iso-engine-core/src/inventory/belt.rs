/// What a player has apart from the slots, one id per unit, in the order it was gained: tools, for example.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Belt {
    carried: Vec<String>,
}

impl Belt {
    /// A saved belt, and the ids left out because the game no longer has them.
    pub fn restore(saved: Vec<String>, is_known: impl Fn(&str) -> bool) -> (Self, Vec<String>) {
        let (carried, dropped) = saved.into_iter().partition(|id| is_known(id));
        (Self { carried }, dropped)
    }

    /// The ids, once per unit.
    pub fn carried(&self) -> &[String] {
        &self.carried
    }

    /// Units of `id`.
    pub fn count(&self, id: &str) -> u32 {
        self.carried.iter().filter(|carried| *carried == id).count() as u32
    }

    /// Each different id and how many there are of it, in the order each was first gained.
    pub fn owned(&self) -> Vec<(&str, u32)> {
        let mut owned: Vec<(&str, u32)> = Vec::new();
        for id in &self.carried {
            match owned.iter_mut().find(|(have, _)| have == id) {
                Some((_, count)) => *count += 1,
                None => owned.push((id, 1)),
            }
        }
        owned
    }

    /// Adds one unit of `id`.
    pub fn give(&mut self, id: impl Into<String>) {
        self.carried.push(id.into());
    }

    /// Removes one unit of `id`. Returns whether there was one.
    pub fn take(&mut self, id: &str) -> bool {
        let found = self.carried.iter().position(|carried| carried == id);
        found.map(|index| self.carried.remove(index)).is_some()
    }

    /// The one with the highest `worth`, or the first gained among equals. Those worth `None` do not count.
    pub fn best<T: PartialOrd>(&self, worth: impl Fn(&str) -> Option<T>) -> Option<&str> {
        let worths = self
            .carried
            .iter()
            .filter_map(|id| Some((id.as_str(), worth(id)?)));
        worths
            .reduce(|best, next| if next.1 > best.1 { next } else { best })
            .map(|(id, _)| id)
    }
}

impl<S: Into<String>> FromIterator<S> for Belt {
    fn from_iter<I: IntoIterator<Item = S>>(ids: I) -> Self {
        Self {
            carried: ids.into_iter().map(Into::into).collect(),
        }
    }
}

#[cfg(test)]
#[path = "belt.test.rs"]
mod tests;
