use macroquad::prelude::*;

use super::{Cap, Hand, HandShow, KeysShow, MouseFace};
use crate::input::StickStyle;

/// A plain look for the guide, for a game without art of its own for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuideStyle {
    /// The hand.
    pub hand: Color,
    /// Its edge.
    pub edge: Color,
    /// The ring where a finger lands.
    pub ring: Color,
    /// The stick the hand takes.
    pub stick: StickStyle,
    /// A key.
    pub key: Color,
    /// A key that is down.
    pub key_down: Color,
    /// What is printed on a key, and the words of a note.
    pub ink: Color,
    /// Size of those letters, in pixels.
    pub letters: f32,
    /// What is behind a note.
    pub note: Color,
}

impl GuideStyle {
    /// A white hand, and pale keys that turn golden.
    pub const DEFAULT: Self = Self {
        hand: Color::from_rgba(250, 248, 242, 255),
        edge: Color::from_rgba(44, 40, 52, 255),
        ring: Color::from_rgba(255, 255, 255, 230),
        stick: StickStyle::DEFAULT,
        key: Color::from_rgba(244, 238, 226, 255),
        key_down: Color::from_rgba(246, 190, 74, 255),
        ink: Color::from_rgba(44, 40, 52, 255),
        letters: 22.0,
        note: Color::from_rgba(244, 238, 226, 236),
    };

    /// Draws the hands, with the stick and the rings they leave.
    pub fn draw_hands(&self, show: &HandShow) {
        if let Some(stick) = &show.stick {
            self.stick.draw(stick);
        }
        for ring in &show.rings {
            let radius = show.side * (0.11 + 0.25 * ring.open.sqrt());
            let ink = faded(self.ring, show.alpha * (1.0 - ring.open));
            draw_circle_lines(ring.at.0, ring.at.1, radius, 4.0, ink);
        }
        for hand in &show.hands {
            self.draw_hand(hand, show.side, show.alpha);
        }
    }

    /// Draws one hand: a finger that points at where it touches, and the others closed.
    fn draw_hand(&self, hand: &Hand, side: f32, alpha: f32) {
        let across = if hand.left { -1.0 } else { 1.0 };
        let down = if hand.above { -1.0 } else { 1.0 };
        let way = vec2(0.55 * across, 0.84 * down);
        let lift = (1.0 - hand.press) * 0.14 * side;
        let tip = Vec2::from(hand.at) + way * lift;
        let (knuckle, fist) = (tip + way * 0.42 * side, tip + way * 0.56 * side);
        for (extra, ink) in [(3.0, self.edge), (0.0, self.hand)] {
            let ink = faded(ink, alpha);
            let thick = side * 0.085 + extra;
            draw_circle(tip.x, tip.y, thick, ink);
            draw_line(tip.x, tip.y, knuckle.x, knuckle.y, 2.0 * thick, ink);
            draw_circle(fist.x, fist.y, side * 0.2 + extra, ink);
            let aside = way.perp() * across * down * side;
            for (along, out) in [(0.47, -0.13), (0.55, -0.2), (0.46, 0.17)] {
                let knob = tip + way * along * side + aside * out;
                draw_circle(knob.x, knob.y, side * 0.075 + extra, ink);
            }
        }
    }

    /// Draws the keys and the mouse.
    pub fn draw_keys(&self, show: &KeysShow) {
        for cap in &show.caps {
            self.draw_cap(cap, show.alpha);
        }
        if let Some((rect, face)) = show.mouse {
            self.draw_mouse(rect, face, show.alpha);
        }
    }

    /// Draws one key, which sinks when it is down.
    fn draw_cap(&self, cap: &Cap, alpha: f32) {
        let depth = if cap.pressed { 1.0 } else { 5.0 };
        let Rect { x, y, w, h } = cap.rect;
        let (top, face) = (
            y + 5.0 - depth,
            if cap.pressed { self.key_down } else { self.key },
        );
        draw_rectangle(x, top, w, h + depth - 5.0, faded(self.edge, alpha));
        let (wide, high) = (w - 4.0, h - 9.0);
        draw_rectangle(x + 2.0, top + 2.0, wide, high, faded(face, alpha));
        let middle = vec2(x + w / 2.0, top + 2.0 + high / 2.0);
        self.write(&cap.label, middle, alpha);
    }

    /// Draws the mouse with the button or the wheel that is in use in the colour of a key that is down.
    fn draw_mouse(&self, rect: Rect, face: MouseFace, alpha: f32) {
        let edge = faded(self.edge, alpha);
        let (wide, high) = (rect.w * 0.58, rect.h * 0.94);
        let (left, top) = (rect.center().x - wide / 2.0, rect.center().y - high / 2.0);
        draw_rectangle(left - 3.0, top - 3.0, wide + 6.0, high + 6.0, edge);
        draw_rectangle(left, top, wide, high, faded(self.key, alpha));
        let button = high * 0.4;
        if face == MouseFace::Right {
            let ink = faded(self.key_down, alpha);
            draw_rectangle(left + wide / 2.0, top, wide / 2.0, button, ink);
        }
        draw_line(left, top + button, left + wide, top + button, 3.0, edge);
        let middle = left + wide / 2.0;
        draw_line(middle, top, middle, top + button, 3.0, edge);
        let turns = face == MouseFace::Wheel;
        let wheel = if turns { self.key_down } else { self.key };
        let (w, h) = (wide * 0.2, button * 0.6);
        let (x, y) = (middle - w / 2.0, top + button * 0.2);
        draw_rectangle(x - 3.0, y - 3.0, w + 6.0, h + 6.0, edge);
        draw_rectangle(x, y, w, h, faded(wheel, alpha));
    }

    /// Draws `text` on a note that stands on `foot`, and returns where it is, for a button that closes it.
    pub fn draw_note(&self, text: &str, foot: (f32, f32)) -> Rect {
        let wide = measure_text(text, None, self.letters as u16, 1.0).width + 2.0 * self.letters;
        let high = 2.0 * self.letters;
        let note = Rect::new(foot.0 - wide / 2.0, foot.1 - high, wide, high);
        draw_rectangle(note.x, note.y, note.w, note.h, self.note);
        draw_rectangle_lines(note.x, note.y, note.w, note.h, 4.0, self.edge);
        self.write(text, note.center(), 1.0);
        note
    }

    /// Draws a pin that points at `at`, as [`edge_point`](super::edge_point) gives it.
    pub fn draw_mark(&self, at: (f32, f32)) {
        let (at, reach) = (Vec2::from(at), self.letters);
        for (extra, ink) in [(3.0, self.edge), (0.0, self.key_down)] {
            let head = at - vec2(0.0, 1.5 * reach);
            let half = vec2(0.52 * reach + extra, 0.0);
            draw_triangle(at + vec2(0.0, extra), head - half, head + half, ink);
            draw_circle(head.x, head.y, 0.6 * reach + extra, ink);
        }
    }

    /// Writes `text` with its middle on `at`.
    fn write(&self, text: &str, at: Vec2, alpha: f32) {
        let size = measure_text(text, None, self.letters as u16, 1.0);
        let (x, y) = (at.x - size.width / 2.0, at.y + self.letters * 0.3);
        draw_text(text, x, y, self.letters, faded(self.ink, alpha));
    }
}

impl Default for GuideStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// `colour`, of which only a share `alpha` is seen.
fn faded(colour: Color, alpha: f32) -> Color {
    colour.with_alpha(colour.a * alpha)
}

#[cfg(test)]
#[path = "style.test.rs"]
mod tests;
