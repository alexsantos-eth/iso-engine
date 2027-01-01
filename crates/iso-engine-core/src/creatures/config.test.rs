use super::*;

#[test]
fn defaults_are_the_same_either_way() {
    assert_eq!(WanderConfig::default(), WanderConfig::DEFAULT);
    assert_eq!(StepConfig::default(), StepConfig::DEFAULT);
    assert_eq!(HopConfig::default(), HopConfig::DEFAULT);
    assert_eq!(FleeConfig::default(), FleeConfig::DEFAULT);
}

#[test]
fn speeds_are_per_second_and_steps_per_tick() {
    assert!((WanderConfig::DEFAULT.step() - 0.06).abs() < 1e-12);
    assert!((FleeConfig::DEFAULT.step() - 0.11).abs() < 1e-12);
}

#[test]
fn a_climb_walks_pulls_and_walks_on() {
    let steps = StepConfig::DEFAULT;
    assert_eq!(steps.climb_at(0.1).pull, None);
    assert_eq!(steps.climb_at(0.1).rise, 0.0);
    assert!(steps.climb_at(0.5).pull.is_some());
    assert_eq!(steps.climb_at(0.99).rise, 1.0);
}

#[test]
fn a_game_sets_how_long_a_climb_lasts_and_how_hard_a_fall_is() {
    let steps = StepConfig {
        climb_speed: 2.4,
        gravity: 1.0,
        ..StepConfig::DEFAULT
    };
    assert!(steps.climb_ticks() < StepConfig::DEFAULT.climb_ticks());
    assert!(steps.fall_at(1.0) > StepConfig::DEFAULT.fall_at(1.0));
}
