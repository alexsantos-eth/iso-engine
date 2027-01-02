# Particles

Sparks, smoke, rain, dust: many small things that are thrown, fly for a while and go. This is how they live; what they
look like is in the `particles` module of `iso-engine`, and what each effect is belongs to your game.

```rust
use iso_engine_core::particles::{AirPoint, Births, Flight, Mote, Scatter, Swarm};

/// The sparks of a chimney.
struct Sparks {
    swarm: Swarm<()>,
    births: Births,
    scatter: Scatter,
}

const RISE: Flight = Flight { gravity: 0.4, waver: (0.1, 0.1), waver_ms: 90.0, ..Flight::DEFAULT };

impl Sparks {
    fn update(&mut self, elapsed_ms: f64, from: AirPoint) {
        self.swarm.fly(elapsed_ms, &RISE);
        // Five sparks a second, whatever the length of a frame.
        self.births.owe(5.0 * elapsed_ms / 1000.0);
        while self.births.take() {
            let speed = [self.scatter.range(-0.2, 0.2), self.scatter.range(-0.2, 0.2), 1.0];
            let (life_ms, phase) = (self.scatter.range(600.0, 1_200.0), self.scatter.unit());
            self.swarm.throw(Mote { kind: (), at: from, speed, age_ms: 0.0, life_ms, phase });
        }
    }
}

let mut sparks = Sparks { swarm: Swarm::new(100), births: Births::default(), scatter: Scatter::new(7) };
for _ in 0..60 {
    sparks.update(16.0, AirPoint { x: 3.0, y: 4.0, height: 2.0 });
}
assert!((3..=5).contains(&sparks.swarm.len()));
assert!(sparks.swarm.iter().all(|spark| spark.at.height >= 2.0));
```

Places are in columns and heights in blocks, as in the rest of the engine. Time is the time of the screen: particles
change nothing in the world and are never saved.

## Parts

- `Mote` is one particle. Its `kind` is a type of yours: nothing, an enum, or a struct with what its look needs.
- `Swarm` holds them up to a limit, so that an effect can never fill the screen. `fly` moves all of them alike; with
  `advance` each kind moves its own way.
- `Flight` is gravity, the brake of the air and a waver. Add the push of the [wind](crate::wind) to the speed of what floats.
- `Births` turns a rate into whole births at any frame rate.
- `Scatter` is quick chance for where things start and how fast. For chance that the rules of the game depend on, use
  [`RandomStream`](crate::random::RandomStream).
- `Mote::fade` makes one appear and go softly.
