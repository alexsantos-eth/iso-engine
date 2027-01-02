use macroquad::math::{Rect, vec2};

/// Where the mark of `target` goes: over it, or at the edge of `room` on the way there when it is outside.
pub fn edge_point(room: Rect, target: (f32, f32)) -> (f32, f32) {
    if room.contains(vec2(target.0, target.1)) {
        return target;
    }
    let middle = room.center();
    let way = (target.0 - middle.x, target.1 - middle.y);
    let share = |long: f32, half: f32| {
        if long.abs() < 1e-3 {
            f32::INFINITY
        } else {
            half / long.abs()
        }
    };
    let reach = share(way.0, room.w / 2.0).min(share(way.1, room.h / 2.0));
    (middle.x + way.0 * reach, middle.y + way.1 * reach)
}

#[cfg(test)]
#[path = "mark.test.rs"]
mod tests;
