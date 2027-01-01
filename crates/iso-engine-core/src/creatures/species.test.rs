use super::*;
use std::collections::HashSet;

const COATS: LookRule = LookRule {
    tints: &[0xff_ff_ff, 0xff_e4_cc, 0xe4_b4_ac],
    scale: (0.8, 1.15),
};

#[derive(Clone, Copy)]
struct Plain;

impl Species for Plain {}

#[test]
fn a_species_needs_no_values_of_its_own() {
    assert_eq!(Plain.wander(), WanderConfig::DEFAULT);
    assert_eq!(Plain.steps(), StepConfig::DEFAULT);
    assert_eq!(Plain.body(), (0.2, 0.4));
    assert_eq!(Plain.looks(), LookRule::default());
    let as_drawn = Look {
        tint: 0xff_ff_ff,
        scale: 1.0,
    };
    assert_eq!(Plain.looks().look_of(9), as_drawn);
}

#[test]
fn a_creature_always_looks_the_same() {
    assert_eq!(COATS.look_of(42), COATS.look_of(42));
}

#[test]
fn a_crowd_wears_every_tint_at_sizes_within_the_range() {
    let looks: Vec<Look> = (0..400).map(|id| COATS.look_of(id)).collect();
    assert!(
        looks
            .iter()
            .all(|look| (0.8..=1.15).contains(&look.scale) && COATS.tints.contains(&look.tint))
    );
    let worn: HashSet<u32> = looks.iter().map(|look| look.tint).collect();
    assert_eq!(worn.len(), COATS.tints.len());
    assert!(looks.iter().any(|look| look.scale < 0.85));
    assert!(looks.iter().any(|look| look.scale > 1.1));
}

#[test]
fn without_tints_it_is_left_as_drawn() {
    let bare = LookRule {
        tints: &[],
        ..COATS
    };
    assert_eq!(bare.look_of(3).tint, 0xff_ff_ff);
}
