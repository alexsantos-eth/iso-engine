use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde_json::Value;

/// The texts of one language, by key.
type Catalog = BTreeMap<String, String>;

/// Every text of a game in each of its languages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Texts {
    fallback: String,
    language: String,
    catalogs: BTreeMap<String, Catalog>,
}

/// Why a catalog cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextsError {
    /// It is not JSON.
    NotJson {
        /// The language of the catalog.
        language: String,
        /// What is wrong, and where.
        detail: String,
    },
    /// Something in it is neither a text nor a group of them.
    NotText {
        /// The language of the catalog.
        language: String,
        /// The key of what is wrong.
        key: String,
    },
    /// The fallback language has no catalog.
    NoFallback {
        /// The language that is missing.
        language: String,
    },
}

impl fmt::Display for TextsError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotJson { language, detail } => {
                write!(out, "the texts in {language} are not JSON: {detail}")
            }
            Self::NotText { language, key } => write!(out, "{key} is not a text in {language}"),
            Self::NoFallback { language } => write!(out, "there are no texts in {language}"),
        }
    }
}

impl std::error::Error for TextsError {}

/// A text one language has wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextGap {
    /// The language.
    pub language: String,
    /// The key of the text.
    pub key: String,
    /// What is wrong with it.
    pub problem: GapProblem,
}

/// What can be wrong with a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GapProblem {
    /// Another language has it and this one does not.
    Missing,
    /// It says nothing.
    Empty,
    /// Its blanks are not those of the fallback language.
    Blanks,
}

/// Puts the texts under `value` into `catalog`, with the names on the way joined by dots.
fn flatten(key: &str, value: &Value, catalog: &mut Catalog) -> Result<(), String> {
    match value {
        Value::String(text) => {
            catalog.insert(key.to_owned(), text.clone());
            Ok(())
        }
        Value::Object(group) => group.iter().try_for_each(|(name, inner)| {
            let key = match key {
                "" => name.clone(),
                _ => format!("{key}.{name}"),
            };
            flatten(&key, inner, catalog)
        }),
        _ => Err(key.to_owned()),
    }
}

/// The names of the blanks of `text`, such as `name` in `Hello, %{name}`.
fn blanks(text: &str) -> BTreeSet<&str> {
    text.split("%{")
        .skip(1)
        .filter_map(|rest| rest.split_once('}'))
        .map(|(name, _)| name)
        .collect()
}

/// `text` with each blank `%{name}` filled with its value.
pub fn fill(text: &str, values: &[(&str, &str)]) -> String {
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("%{") {
        let (before, blank) = rest.split_at(start);
        filled.push_str(before);
        let Some(end) = blank.find('}') else {
            rest = blank;
            break;
        };
        let name = &blank[2..end];
        let value = values.iter().find(|(known, _)| *known == name);
        filled.push_str(value.map_or(&blank[..=end], |(_, value)| value));
        rest = &blank[end + 1..];
    }
    filled.push_str(rest);
    filled
}

impl Texts {
    /// Reads `catalogs`, each a language and its JSON. The game starts in `fallback`, which fills in for the others.
    pub fn parse(fallback: &str, catalogs: &[(&str, &str)]) -> Result<Self, TextsError> {
        let mut read = BTreeMap::new();
        for (language, json) in catalogs {
            let value: Value = serde_json::from_str(json).map_err(|error| TextsError::NotJson {
                language: (*language).to_owned(),
                detail: error.to_string(),
            })?;
            let mut catalog = Catalog::new();
            flatten("", &value, &mut catalog).map_err(|key| TextsError::NotText {
                language: (*language).to_owned(),
                key,
            })?;
            read.insert((*language).to_owned(), catalog);
        }
        if !read.contains_key(fallback) {
            return Err(TextsError::NoFallback {
                language: fallback.to_owned(),
            });
        }
        Ok(Self {
            fallback: fallback.to_owned(),
            language: fallback.to_owned(),
            catalogs: read,
        })
    }

    /// The languages there are, in alphabetical order.
    pub fn languages(&self) -> Vec<&str> {
        self.catalogs.keys().map(String::as_str).collect()
    }

    /// The language texts come in now.
    pub fn language(&self) -> &str {
        &self.language
    }

    /// Changes the language; false, and nothing changes, when there are no texts in it.
    pub fn set_language(&mut self, language: &str) -> bool {
        let known = self.catalogs.contains_key(language);
        if known {
            language.clone_into(&mut self.language);
        }
        known
    }

    /// The text of `key` in `language`, or else in the fallback language.
    pub fn find(&self, language: &str, key: &str) -> Option<&str> {
        [language, &self.fallback]
            .into_iter()
            .find_map(|language| self.catalogs.get(language)?.get(key))
            .map(String::as_str)
    }

    /// The text of `key`, or the key itself when no language has it.
    pub fn text<'a>(&'a self, key: &'a str) -> &'a str {
        self.find(&self.language, key).unwrap_or(key)
    }

    /// The text of `key` with its blanks filled.
    pub fn text_with(&self, key: &str, values: &[(&str, &str)]) -> String {
        fill(self.text(key), values)
    }

    /// Every text some language lacks or has wrong. A test that wants none keeps the translations whole.
    pub fn gaps(&self) -> Vec<TextGap> {
        let keys: BTreeSet<&String> = self.catalogs.values().flat_map(Catalog::keys).collect();
        let mut gaps = Vec::new();
        for (language, catalog) in &self.catalogs {
            for key in &keys {
                let model = self.catalogs[&self.fallback].get(*key);
                let problem = match catalog.get(*key) {
                    None => GapProblem::Missing,
                    Some(text) if text.trim().is_empty() => GapProblem::Empty,
                    Some(text) if model.is_some_and(|model| blanks(model) != blanks(text)) => {
                        GapProblem::Blanks
                    }
                    Some(_) => continue,
                };
                gaps.push(TextGap {
                    language: language.clone(),
                    key: (*key).clone(),
                    problem,
                });
            }
        }
        gaps
    }
}

#[cfg(test)]
#[path = "catalog.test.rs"]
mod tests;
