use super::super::step::tests::{Beast, ground_from};
use super::*;
use crate::grid::to_chunk_coord;
use crate::projection::GridPoint;

const A: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };
const B: ChunkCoord = ChunkCoord { cx: 1, cy: 0 };

fn born_in(chunk: ChunkCoord) -> Vec<Creature<Beast>> {
    let x = chunk.cx * crate::grid::CHUNK_SIZE;
    vec![
        Creature::new(
            Beast::Crab,
            u64::from(x.unsigned_abs()) + 2,
            WorldCoord { x: x + 1, y: 1 },
            0,
        ),
        Creature::new(
            Beast::Crab,
            u64::from(x.unsigned_abs()) + 1,
            WorldCoord { x: x + 3, y: 3 },
            0,
        ),
    ]
}

#[test]
fn chunks_bring_and_take_their_characters() {
    let mut crowd = Crowd::default();
    assert!(crowd.is_empty());
    assert!(crowd.sync(&[A, B], born_in));
    assert_eq!(crowd.len(), 4);
    let ids: Vec<u64> = crowd.iter().map(|creature| creature.id).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted);

    assert!(!crowd.sync(&[A, B], |_| panic!("a live chunk is not born twice")));
    assert!(crowd.sync(&[B], born_in));
    assert_eq!(crowd.len(), 2);
    assert!(
        crowd
            .iter()
            .all(|creature| to_chunk_coord(creature.home) == B)
    );
}

#[test]
fn nobody_shares_a_cell_nor_walks_onto_the_player() {
    let ground = ground_from(&["0000", "0000", "0000", "0000"]);
    let player = WorldCoord { x: 2, y: 2 };
    let mut crowd = Crowd::default();
    crowd.sync(&[A], |_| {
        (0..4)
            .map(|index| {
                Creature::new(
                    Beast::Crab,
                    index + 1,
                    WorldCoord {
                        x: index as i32,
                        y: 0,
                    },
                    0,
                )
            })
            .collect()
    });
    for _ in 0..5_000 {
        crowd.step(&ground, |cell| cell == player, 1);
        let all: Vec<&Creature<Beast>> = crowd.iter().collect();
        for (index, creature) in all.iter().enumerate() {
            assert!(!creature.claims(player));
            for other in &all[index + 1..] {
                assert!(!other.claims(creature.cell));
                assert!(creature.target().is_none_or(|target| !other.claims(target)));
            }
        }
    }
    assert!(crowd.iter().any(|creature| creature.cell != creature.home));
}

#[test]
fn a_running_player_scares_only_the_skittish_who_are_near() {
    let ground = ground_from(&["0000000000", "0000000000", "0000000000"]);
    let near = Creature::new(Beast::Chicken, 1, WorldCoord { x: 4, y: 1 }, 0);
    let far = Creature::new(Beast::Chicken, 2, WorldCoord { x: 9, y: 1 }, 0);
    let crab = Creature::new(Beast::Crab, 3, WorldCoord { x: 3, y: 1 }, 0);
    let mut crowd = Crowd::default();
    crowd.sync(&[A], |_| vec![near, far, crab]);
    let player = WorldCoord { x: 2, y: 1 };
    crowd.step(&ground, |cell| cell == player, 1);
    assert!(crowd.iter().all(|creature| creature.fright.is_none()));
    crowd.set_threat(Some(player));
    crowd.step(&ground, |cell| cell == player, 1);
    let frights: Vec<(u64, bool)> = crowd.iter().map(|n| (n.id, n.fright.is_some())).collect();
    assert_eq!(frights, vec![(1, true), (2, false), (3, false)]);
    crowd.set_threat(None);
    crowd.step(&ground, |cell| cell == player, 1);
    assert!(crowd.iter().all(|creature| creature.fright.is_none()));
}

#[test]
fn only_the_characters_the_player_presses_on_are_shoved() {
    let ground = ground_from(&["......", "......", "......"]);
    let mut crowd = Crowd::default();
    crowd.sync(&[ChunkCoord { cx: 0, cy: 0 }], |_| {
        vec![
            Creature::new(Beast::Crab, 1, WorldCoord { x: 1, y: 1 }, 0),
            Creature::new(Beast::Crab, 2, WorldCoord { x: 4, y: 1 }, 0),
        ]
    });
    let at = GridPoint { x: 1.1, y: 1.0 };
    crowd.set_presser(Some(Presser {
        at,
        feet: 0.0,
        radius: 0.2,
    }));
    crowd.step(&ground, |_| false, 1);
    let shoved: Vec<bool> = crowd
        .iter()
        .map(|creature| creature.shove.is_some())
        .collect();
    assert_eq!(shoved, vec![true, false]);
    crowd.set_presser(None);
    crowd.step(&ground, |_| false, 1);
    assert!(crowd.iter().all(|creature| creature.shove.is_none()));
}

#[test]
fn a_crowd_follows_chunks_of_any_size() {
    let grid = ChunkGrid::new(8).expect("a chunk of 8 columns");
    let mut crowd = Crowd::with_grid(grid);
    let home = WorldCoord { x: 9, y: 1 };
    assert!(crowd.sync(&[B], |_| vec![Creature::new(Beast::Crab, 1, home, 0)]));
    assert!(!crowd.sync(&[B], |_| Vec::new()), "it is at home in B");
    assert!(crowd.sync(&[A], |_| Vec::new()));
    assert!(crowd.is_empty());
}

#[test]
fn a_creature_is_a_solid_body_on_the_cells_it_covers() {
    let mut crowd = Crowd::default();
    crowd.sync(&[A], |_| {
        vec![Creature::new(Beast::Crab, 1, WorldCoord { x: 3, y: 3 }, 0)]
    });
    let here = crowd.bodies_on(3, 3);
    assert_eq!(here.len(), 1);
    assert!(!here[0].walkable);
    assert_eq!(here[0].centre, Some(GridPoint { x: 3.0, y: 3.0 }));
    assert!(here[0].side.is_some_and(|side| side > 0.0));
    assert!(
        crowd.bodies_on(0, 0).is_empty(),
        "nothing where none stands"
    );
}
