use super::*;

#[test]
fn a_jump_rises_its_height_in_half_its_ticks() {
    let jump = JumpConfig::DEFAULT;
    let half = f64::from(jump.ticks) / 2.0;
    let apex = jump.take_off_speed() * half - jump.gravity() * half * half / 2.0;
    assert!((apex - jump.height).abs() < 1e-12);
    assert!(jump.cut_speed() < jump.take_off_speed());
}

#[test]
fn speeds_are_told_in_seconds_and_used_in_ticks() {
    let config = WalkerConfig {
        walk_speed: 5.0,
        run_speed: 8.0,
        ..WalkerConfig::DEFAULT
    };
    assert_eq!((config.walk_step(), config.run_step()), (0.25, 0.4));
}

#[test]
fn every_part_has_its_default() {
    let config = WalkerConfig {
        body: BodyConfig::default(),
        jump: JumpConfig::default(),
        stairs: StairsConfig::default(),
        ledge: LedgeConfig::default(),
        bump: BumpConfig::default(),
        rescue: RescueConfig::default(),
        ..WalkerConfig::default()
    };
    assert_eq!(config, WalkerConfig::DEFAULT);
}
