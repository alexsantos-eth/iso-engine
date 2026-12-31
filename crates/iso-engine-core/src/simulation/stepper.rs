/// Fixed ticks the simulation runs per second.
pub const TICKS_PER_SECOND: u64 = 20;

/// Default length of a step, in milliseconds.
pub const STEP_MS: f64 = 1000.0 / TICKS_PER_SECOND as f64;
/// Default longest frame the stepper takes in, in milliseconds.
pub const DEFAULT_MAX_FRAME_MS: f64 = 250.0;

/// How time is cut into steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepperOptions {
    /// Length of a step, in milliseconds.
    pub step_ms: f64,
    /// Longest frame taken in: a longer one slows the game down instead of skipping ahead.
    pub max_frame_ms: f64,
    /// Speed of the game's time; `1.0` is real time.
    pub time_scale: f64,
}

impl Default for StepperOptions {
    fn default() -> Self {
        Self {
            step_ms: STEP_MS,
            max_frame_ms: DEFAULT_MAX_FRAME_MS,
            time_scale: 1.0,
        }
    }
}

/// Options with a length that is not positive or a scale that is negative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidStepperOptions;

/// Turns frames of any length into whole steps of the same length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedStepper {
    /// Length of a step, in milliseconds.
    pub step_ms: f64,
    /// Longest frame taken in, in milliseconds.
    pub max_frame_ms: f64,
    /// Speed of the game's time.
    pub time_scale: f64,
    /// Whether time stands still.
    pub paused: bool,
    accumulator_ms: f64,
}

impl FixedStepper {
    /// A stepper with nothing accumulated.
    pub fn new(options: StepperOptions) -> Result<Self, InvalidStepperOptions> {
        if !options.step_ms.is_finite()
            || options.step_ms <= 0.0
            || !options.max_frame_ms.is_finite()
            || options.max_frame_ms <= 0.0
            || !options.time_scale.is_finite()
            || options.time_scale < 0.0
        {
            return Err(InvalidStepperOptions);
        }
        Ok(Self {
            step_ms: options.step_ms,
            max_frame_ms: options.max_frame_ms,
            time_scale: options.time_scale,
            paused: false,
            accumulator_ms: 0.0,
        })
    }

    /// Takes in a frame and returns how many steps to run for it.
    pub fn consume_frame(&mut self, elapsed_ms: f64) -> u64 {
        if self.paused || !elapsed_ms.is_finite() || elapsed_ms <= 0.0 {
            return 0;
        }
        let added = elapsed_ms.min(self.max_frame_ms) * self.time_scale;
        if !added.is_finite() {
            return 0;
        }
        let total = self.accumulator_ms + added;
        if !total.is_finite() || total / self.step_ms >= u64::MAX as f64 {
            return 0;
        }
        let steps = (total / self.step_ms).max(0.0).floor() as u64;
        self.accumulator_ms = total - steps as f64 * self.step_ms;
        steps
    }

    /// Like [`consume_frame`](Self::consume_frame), but a frame that falls short.
    pub fn consume_frame_early(&mut self, elapsed_ms: f64) -> u64 {
        let steps = self.consume_frame(elapsed_ms);
        if steps > 0 || self.paused || self.accumulator_ms < 0.0 || !elapsed_ms.is_finite() {
            return steps;
        }
        self.accumulator_ms -= self.step_ms;
        1
    }

    /// How far into the current tick the frame is, from 0 to 1 (0 while a borrowed tick is repaid).
    pub fn interpolation_alpha(&self) -> f64 {
        (self.accumulator_ms / self.step_ms).max(0.0)
    }

    /// Changes the speed of the game's time.
    pub fn set_time_scale(&mut self, scale: f64) -> Result<(), InvalidStepperOptions> {
        if !scale.is_finite() || scale < 0.0 {
            return Err(InvalidStepperOptions);
        }
        self.time_scale = scale;
        Ok(())
    }
}

impl Default for FixedStepper {
    fn default() -> Self {
        Self::new(StepperOptions::default()).expect("default stepper options are valid")
    }
}

#[cfg(test)]
#[path = "stepper.test.rs"]
mod tests;
