/// A point of the ground, in columns; fractions are positions within a column.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GridPoint {
    /// Position along world `x`.
    pub x: f64,
    /// Position along world `y`.
    pub y: f64,
}

/// A point of the screen, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenPoint {
    /// Pixels from the left.
    pub x: f64,
    /// Pixels from the top.
    pub y: f64,
}

/// How the world is laid on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectionConfig {
    /// Width of a tile on screen, in pixels.
    pub tile_width: f64,
    /// Height of a tile on screen, in pixels.
    pub tile_height: f64,
    /// Pixels one block of elevation rises; half a tile height when `None`.
    pub elevation_step: Option<f64>,
    /// Screen `x` of the world's origin.
    pub origin_x: f64,
    /// Screen `y` of the world's origin.
    pub origin_y: f64,
}

/// Where a point lands on the screen, with and without its elevation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectedBlock {
    /// Pixels from the left.
    pub screen_x: f64,
    /// Pixels from the top at elevation zero, which draw order is read from.
    pub base_screen_y: f64,
    /// Pixels from the top at its own elevation.
    pub screen_y: f64,
}

/// Projects a point raised `elevation` blocks above the ground.
pub fn project_block(point: GridPoint, elevation: f64, config: ProjectionConfig) -> ProjectedBlock {
    let base_screen_y = config.origin_y - (point.x + point.y) * (config.tile_height / 2.0);
    ProjectedBlock {
        screen_x: config.origin_x + (point.x - point.y) * (config.tile_width / 2.0),
        base_screen_y,
        screen_y: base_screen_y
            - elevation * config.elevation_step.unwrap_or(config.tile_height / 2.0),
    }
}

/// Projects a point of the ground at elevation zero.
pub fn project_grid_point(point: GridPoint, config: ProjectionConfig) -> ScreenPoint {
    ScreenPoint {
        x: config.origin_x + (point.x - point.y) * (config.tile_width / 2.0),
        y: config.origin_y - (point.x + point.y) * (config.tile_height / 2.0),
    }
}

/// The step over the ground that moves the screen by `delta`.
pub fn unproject_screen_delta(delta: ScreenPoint, config: ProjectionConfig) -> GridPoint {
    let across = delta.x / config.tile_width;
    let up = delta.y / config.tile_height;
    GridPoint {
        x: across - up,
        y: -across - up,
    }
}

#[cfg(test)]
#[path = "geometry.test.rs"]
mod tests;
