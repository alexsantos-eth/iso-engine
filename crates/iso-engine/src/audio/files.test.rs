use super::*;
use crate::gpu::{GpuSuite, check};

/// Where the test leaves its sound.
fn place(file: &str) -> String {
    std::env::temp_dir()
        .join(format!("iso-engine-{}-{file}", std::process::id()))
        .display()
        .to_string()
}

async fn higher_copies_are_made_from_the_file() {
    let wav = Wav {
        channels: 1,
        rate: 44_100,
        samples: vec![0; 64],
    };
    std::fs::write(place("note.wav"), wav.to_bytes()).expect("it is written");
    std::fs::write(place("text.wav"), "not a sound").expect("it is written");
    let files = SoundFiles::<_, (), ()> {
        shots: &[("note", "note.wav"), ("text", "text.wav")],
        raised: &[("note", 3), ("text", 2)],
        loops: &[],
        beds: &[],
        path: place,
    };
    let only_note = &files.shots[..1];
    assert_eq!(load_all(only_note, files.path, 2).await.len(), 1);
    let mut copies: Vec<_> = load_raised(&files).await.into_keys().collect();
    copies.sort_unstable();
    assert_eq!(copies, [("note", 1), ("note", 2), ("note", 3)]);
    for file in ["note.wav", "text.wav"] {
        std::fs::remove_file(place(file)).expect("it is removed");
    }
}

#[test]
fn sounds_load() {
    GpuSuite::DEFAULT.run(
        "audio::files::tests::sounds_load",
        &[("higher copies are made from the file", || {
            check(higher_copies_are_made_from_the_file())
        })],
    );
}
