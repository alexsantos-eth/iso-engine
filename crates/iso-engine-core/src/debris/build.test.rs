use super::*;
use crate::debris::{EntityParts, Part, blast};

const CONFIG: DebrisConfig = DebrisConfig::DEFAULT;

fn tree() -> EntityParts {
    let part = |at: [f64; 3]| Part {
        piece: "leaf_block".into(),
        at,
        sprite: "debris/p_0123456789".into(),
        shift: [0.0, 0.0],
        collect: true,
    };
    EntityParts {
        tiles: [1, 1, 2],
        parts: vec![part([0.0, 0.0, 0.0]), part([56.0, 0.0, 170.0])],
    }
}

#[test]
fn a_piece_ends_where_it_stood_at_full_size() {
    let fragments = blast(&tree(), 5);
    let end = CONFIG.build_ms(&fragments) + 1.0;
    for fragment in &fragments {
        let pose = CONFIG.build_pose_at(fragment, end).expect("built");
        assert_eq!(pose.scale, 1.0);
        assert_eq!(pose.alpha, 1.0);
        for axis in 0..3 {
            assert!((pose.at[axis] - fragment.start[axis]).abs() < 1e-9);
        }
    }
}

#[test]
fn the_highest_piece_waits_for_the_lowest() {
    let fragments = blast(&tree(), 5);
    assert!(CONFIG.build_pose_at(&fragments[0], 0.0).is_some());
    assert!(CONFIG.build_pose_at(&fragments[1], 0.0).is_none());
}

#[test]
fn a_piece_starts_small_and_clear_where_it_lay() {
    let fragments = blast(&tree(), 5);
    let pose = CONFIG.build_pose_at(&fragments[0], 0.0).expect("starts");
    assert_eq!(pose.alpha, 0.0);
    assert_eq!(pose.scale, CONFIG.min_scale);
}
