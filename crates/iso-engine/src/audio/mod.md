# Audio

Plays the sounds of a game. A game names its sounds with types of its own, and `Mixer` knows the file of each.

There are three kinds:

| Kind | How it plays | For example |
| --- | --- | --- |
| Shot | Once, as many times as you ask | A jump, a coin |
| Loop | Repeats, one at a time | Steps, an engine |
| Bed | Repeats, all at once, each at its own level | Wind, waves, a fire nearby |

```rust,no_run
use iso_engine::audio::{AudioConfig, Mixer, SoundFiles};
use iso_engine::sound::HearingConfig;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Shot { Jump, Coin }
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Steps { Grass }
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Bed { Waves }

const FILES: SoundFiles<Shot, Steps, Bed> = SoundFiles {
    shots: &[(Shot::Jump, "jump.wav"), (Shot::Coin, "coin.wav")],
    raised: &[(Shot::Coin, 12)],
    loops: &[(Steps::Grass, "grass.wav")],
    beds: &[(Bed::Waves, "waves.wav")],
    path: |file| format!("sounds/{file}"),
};

async fn play(elapsed_ms: f64, columns_to_the_shore: f64) {
    let mut mixer = Mixer::load(FILES, AudioConfig::DEFAULT).await;
    // Each frame:
    mixer.poll();
    mixer.play(Shot::Jump);
    mixer.play_raised(Shot::Coin, 3, 1.0);
    mixer.play_loop(Some(Steps::Grass));
    mixer.ease_bed(Bed::Waves, HearingConfig::DEFAULT.gain(columns_to_the_shore), elapsed_ms);
}
```

## Loading

`Mixer::load` waits for the shots and the loops, and leaves the beds on their way, since they tend to be the big files.
`poll` takes them in when they arrive. A bed that should already be heard starts right then.

A file that is missing is a warning in the log. The game goes on without that sound.

Sounds can also be made in code: start from `Mixer::silent` and add them with `add_shot`, `add_loop`, `add_bed` and
`add_raised`.

## The first tap

A browser keeps a page silent until the player touches it. **Ask for a tap before the game starts**, once it has loaded:

```rust,no_run
use iso_engine::audio::{ask_for_tap, tap_arrived};
use iso_engine::macroquad::prelude::*;

async fn press_to_start() {
    ask_for_tap();
    while !tap_arrived() {
        draw_text("Tap to start", 40.0, 40.0, 32.0, WHITE);
        next_frame().await;
    }
}
```

Only a tap after `ask_for_tap` counts, so one made while the game was loading does not skip the screen. Outside a browser
`tap_arrived` is always true and the screen never shows.

This needs [`web/iso-engine-audio.js`](https://github.com/alexsantos-eth/iso-engine/blob/main/crates/iso-engine/web/iso-engine-audio.js)
in the page, before Macroquad's bundle, and one line after it:

```html
<script src="iso-engine-audio.js"></script>
<script src="mq_js_bundle.js"></script>
<script>miniquad_add_plugin(isoEngineAudio);</script>
<script>load("game.wasm");</script>
```

Without the file the game runs, but it does not wait for the tap and may stay silent on a phone.

Safari on iOS is the strictest, and the file takes care of what it asks for:

| Safari on iOS | What the file does |
| --- | --- |
| Only the end of a touch or a click counts, not its start | Listens for both, and for the keyboard |
| The sound must be woken inside that touch | Wakes every `AudioContext` of the page right there |
| The silent switch mutes web audio | Says that the page is playback; before Safari 17, plays a silent track |
| A call or another app interrupts the sound | Keeps listening, so the next touch brings it back |
| Now and then the sound does not wake at all | Waits a second after the tap, and the game starts without it |

`can_sound` says whether the browser lets the game sound right now. While it does not, `Mixer` drops the shots, which would
otherwise all sound at once with the first touch. Loops and beds are heard as soon as it does.

## Higher notes

`raised` makes copies of a shot, one for each semitone up to the number you give. `play_raised` plays the one you ask for, or the
sound as it is if there is none. The copies need a WAV of 16 bits.

## Beds

`set_bed` changes the level of a bed at once, and `ease_bed` little by little. A bed below `silence` stops, and starts
again from the beginning when it is heard. What is heard from where is up to [`sound`](iso_engine_core::sound).

## In tests

A `Mixer::silent` has no sounds but remembers what it was asked for, so a test can check it without a speaker:

```rust
use iso_engine::audio::{AudioConfig, Mixer};

let mut mixer: Mixer<&str, &str, &str> = Mixer::silent(AudioConfig::DEFAULT);
mixer.play("jump");
mixer.play_loop(Some("steps"));
mixer.set_bed("waves", 0.4);

assert_eq!(mixer.played(), ["jump"]);
assert_eq!(mixer.current_loop(), Some("steps"));
assert_eq!(mixer.bed_level("waves"), 0.4);
```

## Configuration

`AudioConfig` has the volume of everything, which `set_volume` changes later, the level taken as silence, how fast a bed
changes and how many files are asked for at once.
