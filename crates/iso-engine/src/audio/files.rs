use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;

use iso_engine_core::sound::Wav;
use macroquad::audio::{Sound, load_sound, load_sound_from_bytes};
use macroquad::file::load_file;

use crate::loading::load_together;

/// The name a game gives a sound, such as a variant of an enum of its own.
pub trait SoundKey: Copy + Eq + Hash + Send + Sync + 'static {}

impl<K: Copy + Eq + Hash + Send + Sync + 'static> SoundKey for K {}

/// The sounds of a game and the file of each.
#[derive(Clone, Copy, Debug)]
pub struct SoundFiles<S: 'static, L: 'static, B: 'static> {
    /// The ones that play once.
    pub shots: &'static [(S, &'static str)],
    /// Out of those, the ones that also play higher, and up to how many semitones.
    pub raised: &'static [(S, i32)],
    /// The ones that repeat, one at a time.
    pub loops: &'static [(L, &'static str)],
    /// The ones that repeat all at once, each at its own level.
    pub beds: &'static [(B, &'static str)],
    /// Where a file is fetched from.
    pub path: fn(&str) -> String,
}

/// Says that `file` is missing; the game goes on without it.
fn warn(file: &str, error: impl Display) {
    macroquad::logging::warn!("{} not loaded: {}", file, error);
}

/// The sound called `key`, if its `file` can be loaded.
async fn load_one<K: SoundKey>(
    (key, file): (K, &'static str),
    path: fn(&str) -> String,
) -> Option<(K, Sound)> {
    match load_sound(&path(file)).await {
        Ok(sound) => Some((key, sound)),
        Err(error) => {
            warn(file, error);
            None
        }
    }
}

/// The sounds of `files`, without those that could not be loaded.
pub(super) async fn load_all<K: SoundKey>(
    files: &'static [(K, &'static str)],
    path: fn(&str) -> String,
    at_once: usize,
) -> HashMap<K, Sound> {
    let mut loading = Vec::with_capacity(files.len());
    for file in files {
        loading.push(load_one(*file, path));
    }
    let loaded = load_together(loading, at_once).await;
    loaded.into_iter().flatten().collect()
}

/// The higher copies of the sounds `files` asks for, made from their files.
pub(super) async fn load_raised<S: SoundKey, L, B>(
    files: &SoundFiles<S, L, B>,
) -> HashMap<(S, i32), Sound> {
    let mut copies = HashMap::new();
    for (key, most) in files.raised {
        let named = files.shots.iter().find(|(shot, _)| shot == key);
        let Some((_, file)) = named else {
            continue;
        };
        let wav = match load_file(&(files.path)(file)).await {
            Ok(bytes) => Wav::parse(&bytes),
            Err(_) => None,
        };
        let Some(wav) = wav else {
            warn(file, "its higher copies need a WAV of 16 bits");
            continue;
        };
        for semitones in 1..=*most {
            if let Ok(copy) = load_sound_from_bytes(&wav.raised(semitones).to_bytes()).await {
                copies.insert((*key, semitones), copy);
            }
        }
    }
    copies
}

#[cfg(test)]
#[path = "files.test.rs"]
mod tests;
