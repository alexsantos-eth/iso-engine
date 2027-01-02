use super::*;

const PROJECTION: ProjectionConfig = ProjectionConfig {
    tile_width: 40.0,
    tile_height: 20.0,
    elevation_step: None,
    origin_x: 0.0,
    origin_y: 0.0,
};
const VIEWPORT: ScreenSize = ScreenSize {
    width: 800.0,
    height: 600.0,
};

fn chunk(cx: i32, cy: i32) -> ChunkCoord {
    ChunkCoord { cx, cy }
}

#[test]
fn culling_margin_and_movement_follow_screen_axes() {
    assert_eq!(
        cull_rect(VIEWPORT, 0.25),
        ScreenRect {
            x: -200.0,
            y: -150.0,
            width: 1200.0,
            height: 900.0
        }
    );
    let start = Camera {
        x: 0.0,
        y: 0.0,
        zoom: 2.0,
    };
    assert!(needs_cull(None, start, VIEWPORT, PROJECTION, 0.25));
    assert!(!needs_cull(
        Some(start),
        Camera {
            x: 2.5,
            y: -2.5,
            zoom: 2.0
        },
        VIEWPORT,
        PROJECTION,
        0.25
    ));
    assert!(needs_cull(
        Some(start),
        Camera {
            x: 2.6,
            y: -2.6,
            zoom: 2.0
        },
        VIEWPORT,
        PROJECTION,
        0.25
    ));
}

#[test]
fn visible_chunks_match_documented_camera_examples() {
    assert_eq!(
        visible_chunks(
            Camera {
                x: 15.5,
                y: 15.5,
                zoom: 4.0
            },
            VIEWPORT,
            PROJECTION,
            0.1
        ),
        vec![chunk(0, 0)]
    );
    assert_eq!(
        visible_chunks(
            Camera {
                x: 31.5,
                y: 31.5,
                zoom: 4.0
            },
            VIEWPORT,
            PROJECTION,
            0.0
        ),
        vec![chunk(0, 0), chunk(1, 0), chunk(0, 1), chunk(1, 1)]
    );
    assert_eq!(
        visible_chunks(
            Camera {
                x: 15.5,
                y: 15.5,
                zoom: 1.0
            },
            VIEWPORT,
            PROJECTION,
            0.1
        ),
        vec![
            chunk(0, 0),
            chunk(0, -1),
            chunk(-1, 0),
            chunk(1, 0),
            chunk(0, 1),
            chunk(-1, -1),
            chunk(1, 1)
        ]
    );
}

#[test]
fn a_taller_world_keeps_chunks_below_the_view() {
    let camera = Camera {
        x: 0.0,
        y: 0.0,
        zoom: 2.0,
    };
    let towers = ChunkViewConfig {
        rise: 200.0,
        ..ChunkViewConfig::DEFAULT
    };

    let default = visible_chunks(camera, VIEWPORT, PROJECTION, 0.0);
    let taller = visible_chunks_with(&towers, camera, VIEWPORT, PROJECTION, 0.0);

    assert!(taller.len() > default.len());
    assert!(default.iter().all(|chunk| taller.contains(chunk)));
}

#[test]
fn smaller_chunks_cover_the_same_view_in_more_of_them() {
    let camera = Camera {
        x: 0.0,
        y: 0.0,
        zoom: 1.0,
    };
    let small = ChunkViewConfig {
        grid: crate::grid::ChunkGrid::new(8).expect("eight columns"),
        ..ChunkViewConfig::DEFAULT
    };
    let default = visible_chunks(camera, VIEWPORT, PROJECTION, 0.0);
    let more = visible_chunks_with(&small, camera, VIEWPORT, PROJECTION, 0.0);
    assert!(more.len() > default.len());
}

#[test]
fn a_rectangle_has_its_left_and_top_edges_but_not_the_others() {
    let rect = ScreenRect {
        x: 10.0,
        y: 20.0,
        width: 30.0,
        height: 40.0,
    };
    assert!(rect.contains((10.0, 20.0)) && rect.contains((39.9, 59.9)));
    for out in [(9.9, 30.0), (40.0, 30.0), (20.0, 19.9), (20.0, 60.0)] {
        assert!(!rect.contains(out), "{out:?}");
    }
}
