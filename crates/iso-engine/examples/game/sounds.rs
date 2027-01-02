//! The sounds of the game, made here so that it needs no files. A real one lists its files in a `SoundFiles`.

use std::f64::consts::TAU;

use iso_engine::audio::{AudioConfig, Mixer};
use iso_engine::macroquad::audio::load_sound_from_bytes;
use iso_engine::particles::Scatter;
use iso_engine::sound::Wav;

/// The sound of finding something. It gets higher with each one.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Found;

/// The water on the shore, as loud as it is close.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Waves;

pub type Sounds = Mixer<Found, (), Waves>;

const RATE: u32 = 22_050;

fn sound(seconds: f64, mut wave: impl FnMut(f64) -> f64) -> Wav {
    let length = (seconds * f64::from(RATE)) as u32;
    let samples = (0..length)
        .map(|i| (wave(f64::from(i) / f64::from(RATE)) * 20_000.0) as i16)
        .collect();
    Wav {
        channels: 1,
        rate: RATE,
        samples,
    }
}

/// No sounds at all, for a run that nobody listens to.
pub fn silence() -> Sounds {
    Mixer::silent(AudioConfig::DEFAULT)
}

pub async fn load(goal: u32) -> Sounds {
    let mut sounds = silence();
    let bell = sound(0.9, |t| {
        0.5 * (TAU * 440.0 * t).sin() * (-5.0 * t).exp()
            + 0.2 * (TAU * 1_214.0 * t).sin() * (-9.0 * t).exp()
    });
    for semitones in 1..=goal as i32 {
        if let Ok(copy) = load_sound_from_bytes(&bell.raised(semitones).to_bytes()).await {
            sounds.add_raised(Found, semitones, copy);
        }
    }
    let (mut chance, mut soft) = (Scatter::new(7), 0.0);
    let waves = sound(4.0, |t| {
        soft += (chance.range(-1.0, 1.0) - soft) * 0.12;
        soft * 1.4 * (TAU * t / 8.0).sin().abs()
    });
    if let Ok(waves) = load_sound_from_bytes(&waves.to_bytes()).await {
        sounds.add_bed(Waves, waves);
    }
    sounds
}
