use super::super::step::tests::Beast;
use super::*;

const HOME: WorldCoord = WorldCoord { x: 2, y: 3 };

fn crab() -> Creature<Beast> {
    Creature::new(Beast::Crab, 7, HOME, 1)
}

#[test]
fn it_is_born_standing_at_home() {
    let crab = crab();
    assert_eq!(crab.motion(), CreatureMotion::Idle);
    assert_eq!(crab.position(), GridPoint { x: 2.0, y: 3.0 });
    assert_eq!(crab.pose().elevation, 1.0);
    assert_eq!(crab.target(), None);
    assert!(crab.claims(HOME) && !crab.claims(WorldCoord { x: 3, y: 3 }));
    assert!((crab.direction.x.hypot(crab.direction.y) - 1.0).abs() < 1e-12);
    assert!(crab.rest_ticks <= crab.wander.rest_ticks.1);
}

#[test]
fn it_is_drawn_where_it_is_when_the_share_of_the_tick_is_no_number() {
    assert_eq!(crab().render_pose(f64::NAN), crab().pose());
}

#[test]
fn only_the_shy_fear_a_threat_that_is_near() {
    let near = WorldCoord { x: 5, y: 3 };
    assert!(!crab().fears(near));
    let chicken = Creature::new(Beast::Chicken, 7, HOME, 0);
    assert!(chicken.fears(near));
    assert!(!chicken.fears(WorldCoord { x: 6, y: 3 }));
}

#[test]
fn it_can_wander_in_another_way_than_its_species() {
    let slow = WanderConfig {
        speed: 0.2,
        ..WanderConfig::DEFAULT
    };
    assert_eq!(crab().with_wander(slow).speed(), slow.step());
}
