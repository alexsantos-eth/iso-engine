use super::turned_id;

/// Something in a list to search: its name, and other words it is found by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrowseEntry<'a> {
    /// Its name, with a `_` between words.
    pub id: &'a str,
    /// What else finds it, such as the name of its category in the language of the player.
    pub label: &'a str,
}

/// A name as it is read: `old_bench` is `Old bench`.
pub fn display_name(id: &str) -> String {
    let spaced = id.replace('_', " ");
    let mut letters = spaced.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// The place of the first of the two ways `id` can face, if it is the second.
fn first_way<'a>(mut ids: impl Iterator<Item = &'a str>, id: &str) -> Option<usize> {
    let axis = id.split('_').find(|part| matches!(*part, "x" | "y"))?;
    let twin = turned_id(id).filter(|_| axis == "y")?;
    ids.position(|other| other == twin)
}

/// Where a list shows the one at `index`: what comes facing two ways is listed once, as `bench_x`.
pub fn listed_index(entries: &[BrowseEntry<'_>], index: usize) -> usize {
    let ids = entries.iter().map(|entry| entry.id);
    entries
        .get(index)
        .and_then(|entry| first_way(ids, entry.id))
        .unwrap_or(index)
}

/// The places of the entries that have every word of `query`, in their order and without the second way of any.
pub fn browse(entries: &[BrowseEntry<'_>], query: &str) -> Vec<usize> {
    let query = query.to_lowercase();
    let words: Vec<&str> = query
        .split(|letter: char| letter.is_whitespace() || letter == '_')
        .filter(|word| !word.is_empty())
        .collect();
    let found = entries.iter().enumerate().filter(|(index, entry)| {
        let (id, label) = (entry.id.to_lowercase(), entry.label.to_lowercase());
        let has = |word: &&str| id.contains(word) || label.contains(word);
        words.iter().all(has) && listed_index(entries, *index) == *index
    });
    found.map(|(index, _)| index).collect()
}

#[cfg(test)]
#[path = "browse.test.rs"]
mod tests;
