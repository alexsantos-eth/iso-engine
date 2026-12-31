use crate::projection::{
    GridPoint, ProjectionConfig, ScreenPoint, project_grid_point, unproject_screen_delta,
};

/// Default time the camera takes to cover half the way to its target, in milliseconds.
pub const CAMERA_FOLLOW_HALF_LIFE_MS: f64 = 90.0;
const FOLLOW_SNAP_DISTANCE: f64 = 1e-3;

/// Where the camera looks and how close it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// Ground point at the centre of the view, world `x`.
    pub x: f64,
    /// Ground point at the centre of the view, world `y`.
    pub y: f64,
    /// Scale of the view; `1.0` draws the artwork at its own size.
    pub zoom: f64,
}

/// The ground the camera may look at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraBounds {
    /// Lowest world `x`.
    pub min_x: f64,
    /// Lowest world `y`.
    pub min_y: f64,
    /// Highest world `x`.
    pub max_x: f64,
    /// Highest world `y`.
    pub max_y: f64,
}

/// How far the camera may go and zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraLimits {
    /// Farthest zoom.
    pub min_zoom: f64,
    /// Closest zoom.
    pub max_zoom: f64,
    /// Where the camera may stand.
    pub bounds: CameraBounds,
}

/// Size of the view, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenSize {
    /// Width, in pixels.
    pub width: f64,
    /// Height, in pixels.
    pub height: f64,
}

/// How projected points are placed on the screen: scaled, then moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraTransform {
    /// Pixels to move right.
    pub x: f64,
    /// Pixels to move down.
    pub y: f64,
    /// Factor to scale by first.
    pub scale: f64,
}

fn clamp_camera(camera: Camera, limits: CameraLimits) -> Camera {
    Camera {
        x: camera.x.clamp(limits.bounds.min_x, limits.bounds.max_x),
        y: camera.y.clamp(limits.bounds.min_y, limits.bounds.max_y),
        zoom: camera.zoom.clamp(limits.min_zoom, limits.max_zoom),
    }
}

fn offset_on_ground(camera: Camera, delta: ScreenPoint, projection: ProjectionConfig) -> GridPoint {
    let point = unproject_screen_delta(
        ScreenPoint {
            x: delta.x / camera.zoom,
            y: delta.y / camera.zoom,
        },
        projection,
    );
    GridPoint {
        x: camera.x + point.x,
        y: camera.y + point.y,
    }
}

/// The ground point under `point` of the screen, at elevation zero.
pub fn screen_to_ground(
    camera: Camera,
    viewport: ScreenSize,
    point: ScreenPoint,
    projection: ProjectionConfig,
) -> GridPoint {
    offset_on_ground(
        camera,
        ScreenPoint {
            x: point.x - viewport.width / 2.0,
            y: point.y - viewport.height / 2.0,
        },
        projection,
    )
}

/// The transform that puts the camera's ground point at the centre of the view.
pub fn camera_transform(
    camera: Camera,
    viewport: ScreenSize,
    projection: ProjectionConfig,
) -> CameraTransform {
    let centre = project_grid_point(
        GridPoint {
            x: camera.x,
            y: camera.y,
        },
        projection,
    );
    CameraTransform {
        x: viewport.width / 2.0 - centre.x * camera.zoom,
        y: viewport.height / 2.0 - centre.y * camera.zoom,
        scale: camera.zoom,
    }
}

/// Ground point shown at the same screen height as a point raised above elevation zero.
pub fn ground_point_below(
    point: GridPoint,
    elevation: f64,
    projection: ProjectionConfig,
) -> GridPoint {
    let lift = elevation
        * projection
            .elevation_step
            .unwrap_or(projection.tile_height / 2.0)
        / projection.tile_height;
    GridPoint {
        x: point.x + lift,
        y: point.y + lift,
    }
}

/// The camera after `elapsed_ms` of easing towards `target`, kept within `limits`.
pub fn follow_camera(
    camera: Camera,
    target: GridPoint,
    elapsed_ms: f64,
    limits: CameraLimits,
    half_life_ms: f64,
) -> Camera {
    if !elapsed_ms.is_finite()
        || elapsed_ms <= 0.0
        || !half_life_ms.is_finite()
        || half_life_ms <= 0.0
    {
        return camera;
    }
    let t = 1.0 - 2.0_f64.powf(-elapsed_ms / half_life_ms);
    let distance = (target.x - camera.x).hypot(target.y - camera.y) * (1.0 - t);
    let (x, y) = if distance < FOLLOW_SNAP_DISTANCE {
        (target.x, target.y)
    } else {
        (
            camera.x + (target.x - camera.x) * t,
            camera.y + (target.y - camera.y) * t,
        )
    };
    clamp_camera(
        Camera {
            x,
            y,
            zoom: camera.zoom,
        },
        limits,
    )
}

#[cfg(test)]
#[path = "geometry.test.rs"]
mod tests;
