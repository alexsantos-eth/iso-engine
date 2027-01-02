# Sound

What is heard from where, without playing anything. `iso_engine::audio` plays what this module decides.

```rust
use iso_engine_core::projection::GridPoint;
use iso_engine_core::sound::{HearingConfig, heard_together};

let campfire = HearingConfig { near: 1.0, far: 8.0 };
let player = GridPoint { x: 0.0, y: 0.0 };
let heard = |x| campfire.gain_between(GridPoint { x, y: 0.0 }, player);

assert_eq!(heard(0.5), 1.0, "right beside it");
assert_eq!(heard(9.0), 0.0, "too far away");
assert!(heard_together([heard(4.0), heard(4.0)]) > heard(4.0), "two fires are louder than one");
```

## Distance

`HearingConfig::gain` is 1 up to `near` columns and 0 from `far`. In between it falls fast at first and then slowly.
`heard_together` adds up sources of one kind without ever passing 1, so a forest is not louder than your speakers.

`ease_level` brings a level to another little by little. Without it, a source that appears or goes would click.

## Calls now and then

`RareCall` decides when something calls, such as a bird. Give it a roll from 0 to 1 each frame. It never calls before
`gap_ms` have passed since the last time, and its rate does not depend on how many frames there are in a second.

```rust
use iso_engine_core::sound::RareCall;

let bird = RareCall { gap_ms: 10_000.0, per_minute: 6.0 };
assert!(!bird.is_due(1.0, 16.0, 9_000.0, 0.0), "too soon");
assert!(bird.is_due(1.0, 16.0, 11_000.0, 0.0));
assert!(!bird.is_due(0.0, 16.0, 11_000.0, 0.0), "there are no birds here");
```

## Higher notes

`Wav` reads and writes WAV files of 16 bits. `raised` gives the same sound some semitones higher, which a game can use
for a streak: each coin a little higher than the last. Like a tape that runs faster, it also gets shorter.

```rust
use iso_engine_core::sound::Wav;

let note = Wav { channels: 1, rate: 44_100, samples: vec![0; 4_410] };
assert_eq!(note.raised(12).samples.len(), 2_205, "an octave higher lasts half as long");
assert_eq!(Wav::parse(&note.to_bytes()), Some(note));
```

`samples` holds whole instants: with two channels, its length is even.
