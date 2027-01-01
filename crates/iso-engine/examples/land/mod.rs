use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;

/// Size of a block on screen.
pub const TILE: ProjectionConfig = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 0.0,
    origin_y: 0.0,
};

/// How far the camera goes.
pub const LIMITS: CameraLimits = CameraLimits {
    min_zoom: 0.4,
    max_zoom: 2.0,
    bounds: CameraBounds {
        min_x: -4096.0,
        min_y: -4096.0,
        max_x: 4096.0,
        max_y: 4096.0,
    },
};

/// The colour of a material.
pub fn color(material: BasicMaterial) -> mq::Color {
    match material {
        BasicMaterial::Water => mq::Color::from_rgba(74, 157, 196, 255),
        BasicMaterial::Shore => mq::Color::from_rgba(235, 213, 151, 255),
        BasicMaterial::Bare => mq::Color::from_rgba(176, 131, 93, 255),
        BasicMaterial::Cover => mq::Color::from_rgba(134, 185, 88, 255),
        _ => mq::Color::from_rgba(204, 196, 180, 255),
    }
}

/// `color` with a share of its light.
pub fn darker(color: mq::Color, by: f32) -> mq::Color {
    mq::Color::new(color.r * by, color.g * by, color.b * by, 1.0)
}

/// A flat shape between four points, in order around it.
pub fn quad(corners: [mq::Vec2; 4], color: mq::Color) {
    mq::draw_triangle(corners[0], corners[1], corners[2], color);
    mq::draw_triangle(corners[0], corners[2], corners[3], color);
}

/// Draws the top of a column and the two sides the camera sees, down to its lower neighbours.
pub fn draw_column(column: TerrainColumn, view: CameraTransform, light: mq::Color, drop: [i32; 2]) {
    let (x, y) = (f64::from(column.coord.x), f64::from(column.coord.y));
    let corner = |dx: f64, dy: f64, level: i32| {
        let at = project_block(
            GridPoint {
                x: x + dx,
                y: y + dy,
            },
            f64::from(level),
            TILE,
        );
        mq::vec2(
            (at.screen_x * view.scale + view.x) as f32,
            (at.screen_y * view.scale + view.y) as f32,
        )
    };
    let top = column.elevation;
    let own = color(column.surface);
    let tint = mq::Color::new(own.r * light.r, own.g * light.g, own.b * light.b, 1.0);
    let [near, left, right, far] = [
        corner(-0.5, -0.5, top),
        corner(-0.5, 0.5, top),
        corner(0.5, -0.5, top),
        corner(0.5, 0.5, top),
    ];
    if drop[0] > 0 {
        let low = top - drop[0];
        quad(
            [left, near, corner(-0.5, -0.5, low), corner(-0.5, 0.5, low)],
            darker(tint, 0.68),
        );
    }
    if drop[1] > 0 {
        let low = top - drop[1];
        quad(
            [near, right, corner(0.5, -0.5, low), corner(-0.5, -0.5, low)],
            darker(tint, 0.82),
        );
    }
    let height = 0.88 + 0.03 * top as f32;
    let tile = 0.03 * ((column.coord.x + column.coord.y) & 1) as f32;
    quad(
        [near, right, far, left],
        darker(tint, height.min(1.1) - tile),
    );
}
