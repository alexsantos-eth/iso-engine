/// The language of a tag such as `es-MX` or `en_US.UTF-8`, without its country.
fn primary(tag: &str) -> &str {
    let end = tag.find(['-', '_', '.', '@']).unwrap_or(tag.len());
    tag[..end].trim()
}

/// The first of `ours` the player asks for with `tags`, which go from the one they like most to the least.
pub fn pick_language<'a>(
    ours: &[&'a str],
    tags: impl IntoIterator<Item = impl AsRef<str>>,
) -> Option<&'a str> {
    tags.into_iter().find_map(|tag| {
        let tag = tag.as_ref().trim();
        let exact = ours.iter().find(|name| name.eq_ignore_ascii_case(tag));
        let close = || {
            let asked = primary(tag);
            ours.iter()
                .find(|name| primary(name).eq_ignore_ascii_case(asked))
        };
        exact.or_else(close).copied()
    })
}

#[cfg(test)]
#[path = "choice.test.rs"]
mod tests;
