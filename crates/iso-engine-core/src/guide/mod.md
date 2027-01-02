# Guide

Teaching the player without stopping the game: the steps of a goal, and the controls, one at a time. What is taught, in
which order and with which words belongs to your game. `iso-engine` shows the hand and the keys that go with it.

## Lessons: the controls

A lesson is learnt by doing it. Whoever already knows never sees it, because the coach also looks at what was not taught
yet.

```rust
use iso_engine_core::guide::{Coach, Lesson, Lessons};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Control {
    Walk,
    Jump,
}

impl Lesson for Control {
    const ALL: &'static [Self] = &[Self::Walk, Self::Jump];

    fn practice_ms(self) -> f64 {
        if self == Self::Walk { 700.0 } else { 0.0 }
    }
}

let mut coach = Coach::default();
let mut learnt = Lessons::none();
let (is_walking, is_by_a_ledge) = (true, false);

// Every frame.
for _ in 0..60 {
    let does = |control| control == Control::Walk && is_walking;
    let can_teach = |control| control != Control::Jump || is_by_a_ledge;
    let frame = coach.update(&mut learnt, 16.0, does, can_teach);
    if frame.was_shown { /* play a sound */ }
}
assert!(learnt.knows(Control::Walk));
assert_eq!(coach.shown(), None); // there is no ledge to jump from
```

- `Coach::shown` is the lesson on the screen and for how long, which is what an animation needs.
- `Coach::skip` is for a button that closes it, and `Coach::rest` for when nothing should be taught.
- `Lessons` is saved as a list of names, if your enum is `Serialize` and `Deserialize`.

## Steps: what to do next

```rust
use iso_engine_core::guide::{GuideProgress, GuideStep};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Task {
    FindWood,
    LightFire,
}

struct Camp {
    wood: u32,
    has_fire: bool,
}

impl GuideStep for Task {
    type Facts = Camp;
    const ALL: &'static [Self] = &[Self::FindWood, Self::LightFire];

    fn is_done(self, camp: &Camp) -> bool {
        match self {
            Self::FindWood => camp.wood >= 3 || camp.has_fire,
            Self::LightFire => camp.has_fire,
        }
    }
}

let mut guide = GuideProgress::<Task>::begin();
guide.follow(&Camp { wood: 3, has_fire: false });
assert_eq!(guide.step, Some(Task::LightFire));
```

The facts are what the game sees, not what the guide remembers, so a player who does things in another order is not
stopped. Let a later fact count for an earlier step, as the fire does for the wood. It never goes back: who spends the
wood is not asked for it again. `is_before` is for what should wait for the guide, such as the first enemies.

## Configuration

`CoachConfig::breath_ms` is the rest between two lessons. `Lesson::practice_ms` is for how long each has to be done.
