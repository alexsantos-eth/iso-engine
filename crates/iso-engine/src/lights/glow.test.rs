use super::*;
use crate::presentation::Focus;
use iso_engine_core::projection::{GridPoint, ProjectionConfig};

fn stamp_of(focus: Focus) -> DepthStamp {
    let projection = ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: Some(16.0),
        origin_x: 0.0,
        origin_y: 200.0,
    };
    let frame = DepthFrame::new(projection, 0.0, 400.0, GridPoint { x: 0.5, y: 0.5 });
    frame.stamp(
        iso_engine_core::scene_order::DrawKey {
            depth: 40.0,
            layer: 0,
        },
        focus,
    )
}

#[test]
fn light_on_a_wall_keeps_the_depth_of_its_draw() {
    let stamp = stamp_of(Focus::Standing);
    let span = depth_span(stamp, false);
    assert_eq!(span.x, stamp.least);
    assert_eq!(span.y, stamp.most);
}

#[test]
fn light_on_the_ground_reads_the_depth_of_each_pixel() {
    let stamp = stamp_of(Focus::Surface { top: 0.0 });
    let span = depth_span(stamp, true);
    assert_eq!((span.x, span.y), (DEPTH_MIN, DEPTH_MIN + DEPTH_SPAN));
    assert_eq!(span.z, stamp.lift);
}
