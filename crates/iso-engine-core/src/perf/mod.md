# Performance

Where the time of each frame goes. Measure the parts of your loop, push a `FrameSample` per frame and read the last few
seconds: percentiles, the worst frame and how many were dropped.

```rust
use iso_engine_core::perf::{FrameSample, PerfLog};

let mut log = PerfLog::default();
for _ in 0..59 {
    log.push(FrameSample { frame_ms: 16.7, draw_ms: 2.0, ..FrameSample::default() });
}
log.push(FrameSample { frame_ms: 50.0, simulation_ms: 40.0, ..FrameSample::default() });

assert_eq!(log.dropped(), 1);
assert_eq!(log.cpu_dropped(), 1, "the loop itself was busy");
assert_eq!(log.worst().simulation_ms, 40.0);
println!("{}", log.summary());
```

`dropped` counts every long frame, and `cpu_dropped` only those in which your own loop worked for too long. When the
first grows and the second does not, the time went to the GPU, the display or the browser.

An average hides stutters, so look at `frame_ms`, which gives the middle, the 95th percentile and the longest frame.

## Configuration

`PerfConfig` sets the length of the window and what a dropped frame is: `PerfLog::with_config`.
