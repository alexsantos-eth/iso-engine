use super::*;

#[test]
fn a_fire_is_as_high_as_the_flames_of_its_lamps() {
    let lamps = LampConfig::DEFAULT;
    let at = GridPoint { x: 2.5, y: 3.5 };
    let fire = Shine::FIRE.spot(at, 1.0, &lamps);
    assert_eq!((fire.x, fire.y, fire.ground), (2.5, 3.5, 1.0));
    assert!(!fire.steady && !fire.cold);
}

#[test]
fn a_light_can_be_higher_and_stronger() {
    let shine = Shine {
        steady: true,
        ..Shine::FIRE.at_height(3.0).with_light(2.0)
    };
    let lamps = LampConfig::DEFAULT;
    let spot = shine.spot(GridPoint { x: 0.0, y: 0.0 }, 0.0, &lamps);
    assert_eq!(spot.ground + lamps.height, 3.0);
    assert_eq!((spot.light, spot.steady), (2.0, true));
}
