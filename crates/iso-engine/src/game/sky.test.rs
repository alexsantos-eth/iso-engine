use super::*;

#[test]
fn a_game_that_says_nothing_has_a_clear_midday() {
    let sky = Sky::default();
    assert_eq!(sky.night, 0.0);
    assert!(sky.grade.sun.z > 0.5, "the sun is high");
    assert!(sky.shadows.shadow.alpha > 0.0 && sky.shadows.shadow_strength > 0.0);
}
