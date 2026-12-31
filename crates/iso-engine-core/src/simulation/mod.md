# Simulation

A fixed-step clock: frames of any length go in, whole steps of the same length come out. Game rules run per step, so
they do not depend on the frame rate, and drawing blends the last two steps with `interpolation_alpha`.

```rust
use iso_engine_core::simulation::{FixedStepper, StepperOptions};

let mut stepper = FixedStepper::new(StepperOptions::default()).expect("the defaults are valid");

assert_eq!(stepper.consume_frame(30.0), 0, "a step is 50 ms by default");
assert_eq!(stepper.consume_frame(30.0), 1);
assert!((stepper.interpolation_alpha() - 0.2).abs() < 1e-9, "10 ms are left over");
```

## Configuration

`StepperOptions` sets the length of a step, the longest frame taken in and the speed of time. A frame longer than
`max_frame_ms` slows the game down for a moment instead of making it jump ahead.
