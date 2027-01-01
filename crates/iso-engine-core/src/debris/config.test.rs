use super::*;

#[test]
fn the_defaults_are_the_engines_values() {
    assert_eq!(DebrisConfig::default(), DebrisConfig::DEFAULT);
    assert_eq!(ModelUnits::default(), ModelUnits::DEFAULT);
}
