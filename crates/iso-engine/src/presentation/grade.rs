use macroquad::prelude::*;

/// The colour of one phase of the day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseGrade {
    /// Multiplied into every pixel; white leaves them as they are.
    pub tint: Color,
    /// Saturation around the Rec. 601 luma; `1.0` keeps the source, `0.0` is greyscale.
    pub saturation: f32,
    /// Additive floor added to every channel, keeping the night from reading as a void.
    pub lift: Color,
    /// Unit vector towards the sun in the sprites' normal-map axes (x right-down on screen, −y left-down, z up).
    pub sun: Vec3,
    /// How much of its bumps' shading the top of a block of terrain keeps; `1.0` all of it.
    pub relief: f32,
    /// The air the far land fades into, after the tint; its alpha is the farthest land's share.
    pub haze: Color,
    /// The colour cast shadows sink towards instead of black (rgb), and how much.
    pub shade: Color,
}

impl PhaseGrade {
    /// Midday: the colours as they were painted, with the sun high.
    pub const NEUTRAL: Self = Self {
        tint: WHITE,
        saturation: 1.0,
        lift: BLACK,
        sun: Vec3::new(0.6049, 0.1562, 0.7809),
        relief: 1.0,
        haze: BLANK,
        shade: BLANK,
    };

    /// How bright its tint is, from 0 to 1.
    pub fn luma(&self) -> f32 {
        0.299 * self.tint.r + 0.587 * self.tint.g + 0.114 * self.tint.b
    }

    /// The grade `t` of the way to `next`, channel by channel.
    pub fn blend(self, next: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            tint: lerp_colour(self.tint, next.tint, t),
            saturation: lerp_channel(self.saturation, next.saturation, t),
            lift: lerp_colour(self.lift, next.lift, t),
            sun: self.sun * (1.0 - t) + next.sun * t,
            relief: lerp_channel(self.relief, next.relief, t),
            haze: lerp_colour(self.haze, next.haze, t),
            shade: lerp_colour(self.shade, next.shade, t),
        }
    }
}

impl Default for PhaseGrade {
    fn default() -> Self {
        Self::NEUTRAL
    }
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn lerp_channel(from: f32, to: f32, t: f32) -> f32 {
    from * (1.0 - t) + to * t
}

fn lerp_colour(from: Color, to: Color, t: f32) -> Color {
    Color::new(
        lerp_channel(from.r, to.r, t),
        lerp_channel(from.g, to.g, t),
        lerp_channel(from.b, to.b, t),
        lerp_channel(from.a, to.a, t),
    )
}

/// The crossfade between the presented grade and the one the world wants now.
#[derive(Clone, Copy, Debug)]
pub struct GradeTransition {
    current: PhaseGrade,
    from: PhaseGrade,
    to: PhaseGrade,
    elapsed: f32,
    seconds: f32,
}

impl GradeTransition {
    /// Seconds a change of phase takes unless told otherwise.
    pub const SECONDS: f32 = 0.6;

    /// A settled transition showing `grade`.
    pub fn new(grade: PhaseGrade) -> Self {
        Self::with_seconds(grade, Self::SECONDS)
    }

    /// A settled transition showing `grade`, whose changes take `seconds`.
    pub fn with_seconds(grade: PhaseGrade, seconds: f32) -> Self {
        Self {
            current: grade,
            from: grade,
            to: grade,
            elapsed: seconds,
            seconds,
        }
    }

    /// Points the transition at `grade`; re-selecting the grade it already wants changes nothing.
    pub fn set_target(&mut self, grade: PhaseGrade) {
        if grade == self.to {
            return;
        }
        self.from = self.current;
        self.to = grade;
        self.elapsed = 0.0;
    }

    /// Whether it has got to the grade it was pointed at.
    pub fn is_settled(&self) -> bool {
        self.current == self.to
    }

    /// Advances the crossfade by `dt` seconds and returns the grade to present.
    pub fn advance(&mut self, dt: f32) -> PhaseGrade {
        self.elapsed = (self.elapsed + dt.max(0.0)).min(self.seconds);
        if self.elapsed >= self.seconds {
            self.current = self.to;
            return self.current;
        }
        let t = ease(self.elapsed / self.seconds);
        self.current = self.from.blend(self.to, t);
        self.current
    }
}

#[cfg(test)]
#[path = "grade.test.rs"]
mod tests;
