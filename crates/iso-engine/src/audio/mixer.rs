use std::collections::HashMap;

use iso_engine_core::sound::ease_level;
use macroquad::audio::{PlaySoundParams, Sound, play_sound, set_sound_volume, stop_sound};
use macroquad::experimental::coroutines::{Coroutine, start_coroutine};

use super::config::AudioConfig;
use super::files::{SoundFiles, SoundKey, load_all, load_raised};
use super::permission::can_sound;
use crate::loading::load_both;

/// Plays the sounds of a game: some once, one that repeats and the beds of the world, all at once.
pub struct Mixer<S, L = (), B = ()> {
    config: AudioConfig,
    shots: HashMap<S, Sound>,
    /// The higher copies, by how many semitones.
    raised: HashMap<(S, i32), Sound>,
    loops: HashMap<L, Sound>,
    beds: HashMap<B, Sound>,
    /// The beds that are still on their way.
    late_beds: Option<Coroutine<HashMap<B, Sound>>>,
    current: Option<L>,
    /// The level of each bed that is heard.
    levels: HashMap<B, f64>,
    /// The last sounds asked for, the newest at the end.
    played: Vec<S>,
}

impl<S: SoundKey, L: SoundKey, B: SoundKey> Default for Mixer<S, L, B> {
    fn default() -> Self {
        Self::silent(AudioConfig::DEFAULT)
    }
}

impl<S: SoundKey, L: SoundKey, B: SoundKey> Mixer<S, L, B> {
    /// A mixer without sounds: it remembers what it is asked for and plays nothing. Add yours, or test with it.
    pub fn silent(config: AudioConfig) -> Self {
        Self {
            config,
            shots: HashMap::new(),
            raised: HashMap::new(),
            loops: HashMap::new(),
            beds: HashMap::new(),
            late_beds: None,
            current: None,
            levels: HashMap::new(),
            played: Vec::new(),
        }
    }

    /// Loads the sounds of a game. The beds, which tend to be big, arrive later: see [`poll`](Self::poll).
    pub async fn load(files: SoundFiles<S, L, B>, config: AudioConfig) -> Self {
        let (path, at_once) = (files.path, config.at_once);
        let shots = load_all(files.shots, path, at_once);
        let loops = load_all(files.loops, path, at_once);
        let (shots, loops) = load_both(shots, loops).await;
        Self {
            shots,
            loops,
            raised: load_raised(&files).await,
            late_beds: Some(start_coroutine(load_all(files.beds, path, at_once))),
            ..Self::silent(config)
        }
    }

    /// Adds a sound that plays once.
    pub fn add_shot(&mut self, key: S, sound: Sound) {
        self.shots.insert(key, sound);
    }

    /// Adds a copy of a sound `semitones` higher.
    pub fn add_raised(&mut self, key: S, semitones: i32, sound: Sound) {
        self.raised.insert((key, semitones), sound);
    }

    /// Adds a sound that repeats.
    pub fn add_loop(&mut self, key: L, sound: Sound) {
        self.loops.insert(key, sound);
    }

    /// Adds a bed, and starts it if it should be heard already.
    pub fn add_bed(&mut self, key: B, sound: Sound) {
        if let Some(level) = self.levels.get(&key) {
            self.start(&sound, *level, true);
        }
        self.beds.insert(key, sound);
    }

    /// Takes in the beds that have arrived. Call it once a frame.
    pub fn poll(&mut self) {
        let Some(beds) = self.late_beds.as_ref().and_then(Coroutine::retrieve) else {
            return;
        };
        self.late_beds = None;
        for (key, sound) in beds {
            self.add_bed(key, sound);
        }
    }

    /// How loud something of `gain` is under the volume of everything.
    fn loudness(&self, gain: f64) -> f32 {
        (self.config.volume.clamp(0.0, 1.0) * gain.clamp(0.0, 1.0)) as f32
    }

    /// Starts `sound` at `gain`. One that plays once is dropped while the browser keeps the page silent.
    fn start(&self, sound: &Sound, gain: f64, looped: bool) {
        if !looped && !can_sound() {
            return;
        }
        let volume = self.loudness(gain);
        play_sound(sound, PlaySoundParams { looped, volume });
    }

    /// Remembers that `key` was asked for; once the memory is full, the oldest half goes.
    fn remember(&mut self, key: S) {
        if self.played.len() >= self.config.remembered {
            self.played.drain(..self.played.len().div_ceil(2));
        }
        if self.config.remembered > 0 {
            self.played.push(key);
        }
    }

    /// Plays a sound once.
    pub fn play(&mut self, key: S) {
        self.play_at(key, 1.0);
    }

    /// Plays a sound once at a `gain` from 0 to 1, such as what [`HearingConfig`](crate::sound::HearingConfig) says.
    pub fn play_at(&mut self, key: S, gain: f64) {
        self.remember(key);
        if let Some(sound) = self.shots.get(&key) {
            self.start(sound, gain, false);
        }
    }

    /// Plays a sound once at a `gain`, `semitones` higher; as it is if there is no such copy.
    pub fn play_raised(&mut self, key: S, semitones: i32, gain: f64) {
        self.remember(key);
        let copy = self.raised.get(&(key, semitones));
        if let Some(sound) = copy.or_else(|| self.shots.get(&key)) {
            self.start(sound, gain, false);
        }
    }

    /// Repeats a sound in place of the current one, or none; asking again for the same one changes nothing.
    pub fn play_loop(&mut self, key: Option<L>) {
        if self.current == key {
            return;
        }
        if let Some(sound) = self.current.and_then(|current| self.loops.get(&current)) {
            stop_sound(sound);
        }
        self.current = key;
        if let Some(sound) = key.and_then(|key| self.loops.get(&key)) {
            self.start(sound, 1.0, true);
        }
    }

    /// The sound that repeats now.
    pub const fn current_loop(&self) -> Option<L> {
        self.current
    }

    /// Keeps a bed at a `level` from 0 to 1.
    pub fn set_bed(&mut self, key: B, level: f64) {
        let level = level.clamp(0.0, 1.0);
        let was_heard = self.levels.contains_key(&key);
        let is_heard = level > 0.0 && level >= self.config.silence;
        if let Some(sound) = self.beds.get(&key) {
            match (was_heard, is_heard) {
                (false, true) => self.start(sound, level, true),
                (true, true) => set_sound_volume(sound, self.loudness(level)),
                (true, false) => stop_sound(sound),
                (false, false) => {}
            }
        }
        if is_heard {
            self.levels.insert(key, level);
        } else {
            self.levels.remove(&key);
        }
    }

    /// Brings a bed closer to the level `target`, as far as it goes in `elapsed_ms`.
    pub fn ease_bed(&mut self, key: B, target: f64, elapsed_ms: f64) {
        let half_life = self.config.ease_half_life_ms;
        let level = ease_level(self.bed_level(key), target, elapsed_ms, half_life);
        self.set_bed(key, level);
    }

    /// The level of a bed now; 0 when it is not heard.
    pub fn bed_level(&self, key: B) -> f64 {
        self.levels.get(&key).copied().unwrap_or(0.0)
    }

    /// The volume of everything, from 0 to 1.
    pub const fn volume(&self) -> f64 {
        self.config.volume
    }

    /// Changes the volume of everything, also of what is already playing on repeat.
    pub fn set_volume(&mut self, volume: f64) {
        self.config.volume = volume.clamp(0.0, 1.0);
        if let Some(sound) = self.current.and_then(|key| self.loops.get(&key)) {
            set_sound_volume(sound, self.loudness(1.0));
        }
        for (key, level) in &self.levels {
            if let Some(sound) = self.beds.get(key) {
                set_sound_volume(sound, self.loudness(*level));
            }
        }
    }

    /// The last sounds it was asked to play once, the newest at the end.
    pub fn played(&self) -> &[S] {
        &self.played
    }
}

#[cfg(test)]
#[path = "mixer.test.rs"]
mod tests;
