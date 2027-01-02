use super::super::artwork::tests::artwork;
use super::*;
use crate::gpu::{GpuSuite, check};

const AT: RenderPosition = RenderPosition {
    x: 2.0,
    y: 3.0,
    elevation: 1.0,
    height: 0.5,
};

#[test]
fn an_actor_is_one_more_until_the_camera_follows_it() {
    let actor = Actor::new(ActorArt::Sprite("/hero.png"), AT);
    assert!(actor.shadow && !actor.followed && !actor.climbing);
    assert_eq!(
        actor.followed(),
        Actor {
            followed: true,
            ..actor
        }
    );
    assert_eq!(actor.feet(), 1.5);
    assert!(actor.mirrored && actor.shine.is_none());
    assert_eq!(actor.shining(Shine::FIRE).shine, Some(Shine::FIRE));
}

async fn artwork_is_found_by_its_name() {
    let atlas = artwork().atlas;
    let found = |art| Actor::new(art, AT).find(&atlas);
    let pose = |sheet, pose| ActorArt::Pose {
        sheet,
        facing: 0,
        pose,
    };
    let (_, frame, ink) = found(ActorArt::Sprite("/hero.png")).expect("it is there");
    assert_eq!((frame.x, ink.width), (104, 0.25));
    let (_, frame, ink) = found(pose("/walk.png", 1)).expect("it is there");
    assert_eq!((frame.x, ink.width), (112, 0.125));
    assert!(found(ActorArt::Sprite("/none.png")).is_none());
    assert!(found(pose("/none.png", 0)).is_none());
}

#[test]
fn actors_are_drawn_from_the_atlas() {
    GpuSuite::DEFAULT.run(
        "game::actor::tests::actors_are_drawn_from_the_atlas",
        &[("names", || check(artwork_is_found_by_its_name()))],
    );
}
