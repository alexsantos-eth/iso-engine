# Deterministic math

Trigonometry with the same bits on every platform. `f64::sin` calls the platform's own library, which differs
between native builds and WebAssembly; these functions only use operations that IEEE 754 fixes to the last bit.

Use them for anything the simulation decides from an angle: movement, steering, world generation. Drawing code is
free to use the standard ones.

```rust
use iso_engine_core::det_math::{atan2, cos, sin};

let angle = atan2(1.0, 1.0);
assert!((angle - std::f64::consts::FRAC_PI_4).abs() < 1e-12);
assert!((sin(angle) - cos(angle)).abs() < 1e-12);
```

Results stay within `1e-12` of the standard library.
