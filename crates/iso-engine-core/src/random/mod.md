# Random

Chance that can be repeated: `RandomStream` gives the same numbers for the same seed, on every platform.

```rust
use iso_engine_core::random::RandomStream;

let mut dice = RandomStream::new(42);
let side = (dice.roll() * 6.0) as u32 + 1;
assert!((1..=6).contains(&side));
assert_eq!(RandomStream::new(42).roll(), RandomStream::new(42).roll());
```

Take a stream for things that happen in order, such as the pieces of one blast. For things that depend on a place, use
the noise in `terrain`, which does not care about the order. `terrain::derive_seed` gives each system its own seed.
