use iso_engine_core::sound::Wav;
use macroquad::audio::load_sound_from_bytes;
use macroquad::window::next_frame;

use super::*;
use crate::gpu::{GpuSuite, check};

/// The sounds of a small game that play once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Shot {
    Jump,
    Land,
}

/// The ones that repeat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Steps {
    Walk,
    Run,
}

/// The beds of its world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bed {
    Wind,
    Surf,
}

type Small = Mixer<Shot, Steps, Bed>;

#[test]
fn it_remembers_what_it_is_asked_for() {
    let mut mixer = Small::default();
    mixer.play(Shot::Jump);
    mixer.play_at(Shot::Land, 0.5);
    mixer.play_raised(Shot::Jump, 3, 1.0);
    assert_eq!(mixer.played(), [Shot::Jump, Shot::Land, Shot::Jump]);
}

#[test]
fn its_memory_has_a_limit() {
    let remembering = |remembered| {
        let mut mixer = Small::silent(AudioConfig {
            remembered,
            ..AudioConfig::DEFAULT
        });
        (0..20).for_each(|_| mixer.play(Shot::Jump));
        mixer.play(Shot::Land);
        mixer.played().to_vec()
    };
    let some = remembering(6);
    assert!(some.len() <= 6 && some.last() == Some(&Shot::Land));
    assert_eq!(remembering(1), [Shot::Land]);
    assert_eq!(remembering(0), []);
}

#[test]
fn one_loop_takes_the_place_of_another() {
    let mut mixer = Small::default();
    mixer.play_loop(Some(Steps::Walk));
    mixer.play_loop(Some(Steps::Walk));
    assert_eq!(mixer.current_loop(), Some(Steps::Walk));
    mixer.play_loop(Some(Steps::Run));
    assert_eq!(mixer.current_loop(), Some(Steps::Run));
    mixer.play_loop(None);
    assert_eq!(mixer.current_loop(), None);
}

#[test]
fn each_bed_keeps_its_level_and_stops_when_nobody_would_hear_it() {
    let mut mixer = Small::default();
    mixer.set_bed(Bed::Wind, 0.4);
    assert_eq!(mixer.bed_level(Bed::Wind), 0.4);
    assert_eq!(mixer.bed_level(Bed::Surf), 0.0);
    mixer.set_bed(Bed::Wind, 3.0);
    assert_eq!(mixer.bed_level(Bed::Wind), 1.0, "levels are clamped");
    mixer.set_bed(Bed::Wind, AudioConfig::DEFAULT.silence / 2.0);
    assert_eq!(mixer.bed_level(Bed::Wind), 0.0);
}

#[test]
fn a_bed_eases_to_its_level() {
    let mut mixer = Small::default();
    mixer.ease_bed(Bed::Surf, 1.0, AudioConfig::DEFAULT.ease_half_life_ms);
    assert!((mixer.bed_level(Bed::Surf) - 0.5).abs() < 1e-9);
    mixer.ease_bed(Bed::Surf, 0.0, 10_000.0);
    assert_eq!(mixer.bed_level(Bed::Surf), 0.0);
}

#[test]
fn the_volume_scales_everything() {
    let mut mixer = Small::default();
    assert_eq!(mixer.loudness(0.5), 0.5);
    mixer.set_volume(0.5);
    assert_eq!(mixer.loudness(0.5), 0.25);
    assert_eq!(mixer.loudness(7.0), 0.5);
    mixer.set_volume(-1.0);
    assert_eq!(mixer.volume(), 0.0);
    mixer.set_volume(2.0);
    assert_eq!(mixer.volume(), 1.0);
}

/// A short silence.
async fn hush() -> Sound {
    let wav = Wav {
        channels: 1,
        rate: 44_100,
        samples: vec![0; 64],
    };
    load_sound_from_bytes(&wav.to_bytes())
        .await
        .expect("it is a sound")
}

async fn sounds_of_your_own_play() {
    let mut mixer = Small::default();
    mixer.set_bed(Bed::Wind, 0.5);
    mixer.add_bed(Bed::Wind, hush().await);
    mixer.add_bed(Bed::Surf, hush().await);
    mixer.add_shot(Shot::Jump, hush().await);
    mixer.add_raised(Shot::Jump, 2, hush().await);
    mixer.add_loop(Steps::Walk, hush().await);
    mixer.play(Shot::Jump);
    mixer.play_raised(Shot::Jump, 2, 0.5);
    mixer.play_loop(Some(Steps::Walk));
    mixer.set_bed(Bed::Surf, 0.3);
    mixer.set_volume(0.5);
    mixer.set_bed(Bed::Surf, 0.2);
    mixer.set_bed(Bed::Surf, 0.0);
    mixer.play_loop(None);
    assert_eq!(mixer.bed_level(Bed::Wind), 0.5);
}

async fn files_that_are_missing_are_silent() {
    let files = SoundFiles {
        shots: &[(Shot::Jump, "nowhere.wav")],
        raised: &[(Shot::Jump, 2), (Shot::Land, 2)],
        loops: &[(Steps::Walk, "nowhere.wav")],
        beds: &[(Bed::Wind, "nowhere.wav")],
        path: |file| format!("target/{file}"),
    };
    let mut mixer = Small::load(files, AudioConfig::DEFAULT).await;
    while mixer.late_beds.is_some() {
        mixer.poll();
        next_frame().await;
    }
    mixer.poll();
    mixer.play_raised(Shot::Jump, 1, 1.0);
    assert!(mixer.shots.is_empty() && mixer.raised.is_empty() && mixer.beds.is_empty());
    assert_eq!(mixer.played(), [Shot::Jump]);
}

#[test]
fn a_mixer_plays() {
    GpuSuite::DEFAULT.run(
        "audio::mixer::tests::a_mixer_plays",
        &[
            ("sounds of your own play", || {
                check(sounds_of_your_own_play())
            }),
            ("files that are missing are silent", || {
                check(files_that_are_missing_are_silent())
            }),
        ],
    );
}
