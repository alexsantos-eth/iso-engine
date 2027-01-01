# Time

The age of a world, and a day made of the phases a game wants.

```rust
use iso_engine_core::time::{DayCycle, DayPhase};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Sky {
    Sun,
    Storm,
    Stars,
}

const PHASES: [DayPhase<Sky>; 3] = [
    DayPhase { phase: Sky::Sun, ticks: 6_000, minutes: 8 * 60 },
    DayPhase { phase: Sky::Storm, ticks: 1_000, minutes: 6 * 60 },
    DayPhase { phase: Sky::Stars, ticks: 3_000, minutes: 10 * 60 },
];

// The sun comes up at tick 0, when the clock shows seven.
let day = DayCycle::new(&PHASES, 0, 7 * 60).expect("the phases add up to 24 hours");

assert_eq!(day.phase_at(6_500), Sky::Storm);
assert_eq!(day.clock_time(6_500).to_string(), "18:00");
assert_eq!(day.at(6_500).to_change, 500);
```

## Two lengths

A phase has a length in ticks, which is how long the player lives it, and a length in minutes, which is how long it
takes on the clock. They need not match: a night can take nine hours of the clock and pass in half the time. The
minutes of a day must add up to 24 hours; the ticks can add up to anything.

## Parts

- `WorldClock` counts ticks and never wraps.
- `DayCycle::at` tells the phase, the minute, how many phases have gone by and how long this one has left. Rules that
  fire when the phase changes can compare `changes` with the last value they saw.
- `DayDial` and `dial_direction` place the time on a round clock, with noon on top.

What a phase looks and sounds like belongs to the game. `lighting::PhaseLight` holds the sun of one phase.

## Configuration

`DayCycle::DEFAULT` has a day and a night, in `DEFAULT_TICKS_PER_DAY` ticks. Build another with `DayCycle::new`, which
also works in a constant and rejects phases that do not make a day.
