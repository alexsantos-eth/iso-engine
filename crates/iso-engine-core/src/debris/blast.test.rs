use super::*;
use crate::debris::Part;

const CONFIG: DebrisConfig = DebrisConfig::DEFAULT;

fn part(at: [f64; 3]) -> Part {
    Part {
        piece: "leaf_block".into(),
        at,
        sprite: "debris/p_0123456789".into(),
        shift: [0.0, 0.0],
        collect: true,
    }
}

fn tree() -> EntityParts {
    EntityParts {
        tiles: [1, 1, 2],
        parts: vec![
            part([0.0, 0.0, 0.0]),
            part([-56.0, 0.0, 85.0]),
            part([56.0, 0.0, 85.0]),
            part([0.0, 56.0, 112.0]),
        ],
    }
}

#[test]
fn every_piece_is_thrown_and_the_same_blast_breaks_the_same_way() {
    let fragments = blast(&tree(), 7);
    assert_eq!(fragments.len(), 4);
    assert_eq!(fragments, blast(&tree(), 7));
    assert_ne!(fragments, blast(&tree(), 8));
    for (index, fragment) in fragments.iter().enumerate() {
        assert_eq!(fragment.part, index);
        assert!(fragment.velocity[2] >= CONFIG.throw.0);
    }
}

#[test]
fn pieces_fly_out_from_the_middle_of_the_entity() {
    let parts = tree();
    for seed in 0..20 {
        let fragments = blast(&parts, seed);
        // The model's y is the grid's -x, so the piece at y = +56 lies towards -x.
        let off = &fragments[3];
        assert!(off.start[0] < 0.0 && off.velocity[0] < 0.0, "seed {seed}");
        // The model's x is the grid's -y.
        assert!(fragments[1].velocity[1] > 0.0, "seed {seed}");
        assert!(fragments[2].velocity[1] < 0.0, "seed {seed}");
    }
}

#[test]
fn a_piece_standing_in_the_middle_goes_somewhere_too() {
    let fragments = blast(&tree(), 3);
    let speed = fragments[0].velocity[0].hypot(fragments[0].velocity[1]);
    assert!(speed >= CONFIG.speed.0 - 1e-9);
}

#[test]
fn the_middle_of_a_long_entity_is_the_middle_of_its_volume() {
    let long = EntityParts {
        tiles: [2, 1, 2],
        parts: vec![part([64.0, 0.0, 0.0])],
    };
    // Its piece stands at the middle of the two tiles, so it goes any way instead of outwards.
    let fragment = blast(&long, 1)[0];
    assert!(fragment.velocity[0].hypot(fragment.velocity[1]) >= CONFIG.speed.0 - 1e-9);
}

#[test]
fn a_piece_starts_where_it_stood_and_is_gone_at_the_end() {
    let fragment = blast(&tree(), 5)[1];
    let start = CONFIG.pose_at(&fragment, 0.0).unwrap();
    for axis in 0..3 {
        assert!((start.at[axis] - fragment.start[axis]).abs() < 1e-9);
    }
    assert_eq!((start.scale, start.alpha), (1.0, 1.0));
    assert!(CONFIG.pose_at(&fragment, -1.0).is_none());
    assert!(CONFIG.pose_at(&fragment, CONFIG.duration_ms).is_none());
}

#[test]
fn a_piece_rises_falls_and_never_sinks_under_the_ground() {
    for seed in 0..20 {
        for fragment in blast(&tree(), seed) {
            let mut peak: f64 = 0.0;
            let mut ms = 0.0;
            while ms < CONFIG.duration_ms {
                let pose = CONFIG.pose_at(&fragment, ms).unwrap();
                assert!(
                    pose.at[2] >= -1e-9,
                    "seed {seed} at {ms} ms: {}",
                    pose.at[2]
                );
                peak = peak.max(pose.at[2]);
                ms += 5.0;
            }
            assert!(peak > fragment.start[2], "it was thrown up");
            let (first, second) = CONFIG.flights(&fragment);
            assert!(
                first + second < CONFIG.fade_at_ms / 1000.0,
                "it has landed before it fades"
            );
            let resting = CONFIG.pose_at(&fragment, CONFIG.fade_at_ms).unwrap();
            assert!(resting.at[2].abs() < 1e-9);
        }
    }
}

#[test]
fn a_piece_lies_still_after_it_lands_and_fades_away() {
    let fragment = blast(&tree(), 2)[2];
    let a = CONFIG
        .pose_at(&fragment, CONFIG.fade_at_ms + 100.0)
        .unwrap();
    let b = CONFIG
        .pose_at(&fragment, CONFIG.duration_ms - 100.0)
        .unwrap();
    assert_eq!(a.at, b.at);
    assert!(b.alpha < a.alpha && b.scale < a.scale);
    assert!(b.scale >= CONFIG.min_scale);
}

#[test]
fn a_long_entity_blasts_from_where_its_volume_stands_not_from_its_anchor() {
    let long = EntityParts {
        tiles: [2, 2, 2],
        parts: vec![part([64.0, 64.0, 0.0])],
    };
    // The middle of a 2x2 volume lies half a column towards +x and +y of the anchor's centre.
    let start = blast(&long, 1)[0].start;
    assert!((start[0] - 0.5).abs() < 1e-9 && (start[1] - 0.5).abs() < 1e-9);
    // A 1x1 entity is unchanged.
    let tree = blast(&tree(), 1)[0].start;
    assert_eq!((tree[0], tree[1]), (0.0, 0.0));
}

#[test]
fn a_fragment_comes_to_rest_where_its_pose_ends() {
    let fragment = Fragment {
        part: 0,
        start: [1.0, 2.0, 1.5],
        velocity: [0.8, -0.4, 2.0],
    };
    let rest = CONFIG.rest_of(&fragment);
    let late = CONFIG
        .pose_at(&fragment, CONFIG.duration_ms - 1.0)
        .expect("still alive near the end");
    assert!((late.at[0] - rest[0]).abs() < 1e-6);
    assert!((late.at[1] - rest[1]).abs() < 1e-6);
    assert_eq!(late.at[2], 0.0, "lying on the ground");
    assert!(CONFIG.pose_at(&fragment, CONFIG.duration_ms).is_none());
    assert!(CONFIG.pose_at(&fragment, -1.0).is_none());
}

#[test]
fn a_piece_that_starts_under_the_ground_always_has_a_place() {
    // The buried plate of a mine: a weak throw never brings it up to the ground.
    let mine = EntityParts {
        tiles: [1, 1, 1],
        parts: vec![part([0.0, 0.0, -16.0])],
    };
    for seed in 0..200 {
        let fragment = blast(&mine, seed)[0];
        for ms in [0.0, 100.0, 400.0, CONFIG.duration_ms - 1.0] {
            let at = CONFIG.pose_at(&fragment, ms).unwrap().at;
            assert!(at.iter().all(|v| v.is_finite()), "seed {seed}: {at:?}");
        }
        assert!(CONFIG.rest_of(&fragment).iter().all(|v| v.is_finite()));
    }
}

#[test]
fn a_game_throws_as_hard_as_it_wants() {
    let strong = DebrisConfig {
        speed: (6.0, 6.0),
        throw: (9.0, 9.0),
        throw_per_block: 0.0,
        ..CONFIG
    };
    for fragment in strong.blast(ModelUnits::DEFAULT, &tree(), 4) {
        let speed = fragment.velocity[0].hypot(fragment.velocity[1]);
        assert!((speed - 6.0).abs() < 1e-9);
        assert_eq!(fragment.velocity[2], 9.0);
    }
}
