//! Tests for the steps of a guide.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Task {
    FindWood,
    LightFire,
    Sleep,
}

#[derive(Default)]
struct Camp {
    wood: u32,
    has_fire: bool,
    slept: bool,
}

impl GuideStep for Task {
    type Facts = Camp;
    const ALL: &'static [Self] = &[Self::FindWood, Self::LightFire, Self::Sleep];

    fn is_done(self, camp: &Camp) -> bool {
        match self {
            Self::FindWood => camp.wood >= 3 || camp.has_fire,
            Self::LightFire => camp.has_fire,
            Self::Sleep => camp.slept,
        }
    }
}

#[test]
fn it_goes_on_as_things_are_done_and_never_back() {
    let mut guide = GuideProgress::<Task>::begin();
    assert!(!guide.follow(&Camp::default()));
    let found = Camp {
        wood: 3,
        ..Camp::default()
    };
    assert!(guide.follow(&found));
    assert_eq!(guide.step, Some(Task::LightFire));
    assert!(!guide.follow(&Camp::default()), "the wood was spent");
    assert!(guide.is_before(Task::Sleep));
    assert!(!guide.is_before(Task::LightFire));
}

#[test]
fn several_steps_are_passed_at_once() {
    let mut guide = GuideProgress::<Task>::begin();
    let mut camp = Camp {
        has_fire: true,
        ..Camp::default()
    };
    assert!(guide.follow(&camp));
    assert_eq!(guide.step, Some(Task::Sleep));
    camp.slept = true;
    assert!(guide.follow(&camp));
    assert_eq!(guide, GuideProgress::over());
    assert!(!guide.follow(&camp) && !guide.is_before(Task::Sleep));
}

#[test]
fn a_save_keeps_the_step_by_name() {
    let guide = GuideProgress::<Task>::begin();
    let saved = serde_json::to_value(guide).unwrap();
    assert_eq!(saved, "find_wood");
    let read: GuideProgress<Task> = serde_json::from_value(serde_json::Value::Null).unwrap();
    assert_eq!(read, GuideProgress::over());
}
