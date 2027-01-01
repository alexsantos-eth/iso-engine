use super::*;
use crate::actors::ground::tests::*;
use crate::projection::GridPoint;

/// A raft: it floats at the top of the liquid and paddles slowly.
#[derive(Default)]
struct Raft {
    afloat: bool,
    ticks: u32,
}

impl Moves for Raft {
    fn carries(&self) -> bool {
        self.afloat
    }

    fn gait(&self, _: &Walker) -> Option<Gait> {
        self.afloat.then_some(Gait {
            step: 0.05,
            accel: 0.05,
            brake: 0.01,
        })
    }

    fn reach(&self) -> Option<f64> {
        Some(0.0)
    }

    fn floats(&self) -> bool {
        true
    }

    fn float(&mut self, walker: &mut Walker, level: f64) {
        self.afloat = true;
        walker.elevation = level;
        walker.height = 0.0;
        walker.vertical_speed = None;
    }

    fn let_go(&mut self) {
        self.afloat = false;
    }

    fn ticked(&mut self, _: &Walker) {
        self.ticks += 1;
    }
}

/// A balloon: it goes up while it is in the air.
struct Balloon;

impl Moves for Balloon {
    fn jumps_in_air(&self) -> bool {
        false
    }

    fn lift(&mut self, walker: &Walker) -> Option<Lift> {
        walker.is_airborne().then_some(Lift {
            thrust: 0.05,
            speed: 0.1,
            max_height: 3.0,
        })
    }
}

#[test]
fn a_move_of_the_game_takes_over_in_the_water() {
    let row = "00~~~~~~~~1";
    let ground = ground_from(&[row, row, row]);
    let mut raft = Raft::default();
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    C.step(&mut walker, &ground, &mut raft, 60);
    assert!(raft.afloat && raft.ticks == 60);
    assert!((walker.velocity.x - 0.05).abs() < 1e-9, "at its own pace");
    C.jump(&mut walker);
    C.step(&mut walker, &ground, &mut raft, 200);
    assert_eq!(walker.feedback.jumps, 0, "a raft does not jump");
    assert!(walker.x < 9.5, "nor climb out: {}", walker.x);
    assert_eq!(walker.last_safe.x, walker.x);
    walker.walk.x = -1.0;
    C.step(&mut walker, &ground, &mut raft, 400);
    assert!(!raft.afloat && walker.x < 1.5, "but it lands on a beach");
}

#[test]
fn a_lift_rises_to_its_ceiling() {
    let ground = ground_from(&["000", "000", "000"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    C.jump(&mut walker);
    C.step(&mut walker, &ground, &mut Balloon, 5);
    C.jump(&mut walker);
    C.step(&mut walker, &ground, &mut Balloon, 200);
    assert!((walker.feet() - 3.0).abs() < 0.1, "{}", walker.feet());
    assert_eq!(walker.feedback.jumps, 1, "the second press is its own");
}

#[test]
fn without_a_move_that_floats_water_is_a_hole() {
    let row = "00~~~~";
    let ground = ground_from(&[row, row, row]);
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    let mut deepest: f64 = 0.0;
    for _ in 0..40 {
        C.step(&mut walker, &ground, &mut NoMoves, 1);
        deepest = deepest.min(walker.feet());
    }
    assert!(deepest < -1.0 && walker.x < 3.0);
}
