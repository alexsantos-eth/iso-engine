use super::*;
use crate::testbed::Step;

/// The scenes of a small game: a bell that can be rung or held, and a day with two halves.
#[derive(Clone, Debug, PartialEq)]
pub struct Bells;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Half {
    Light,
    Dark,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Tower {
    pub how_many: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bell {
    Ring,
    Pull { frames: u32 },
}

impl SceneAction for Bell {
    fn frames(&self) -> Option<u32> {
        match self {
            Self::Ring => None,
            Self::Pull { frames } => Some(*frames),
        }
    }

    fn lasts_through_shots(&self) -> bool {
        true
    }
}

impl SceneKind for Bells {
    type Extras = Tower;
    type Action = Bell;
    type Edit = SceneEdit;
    type Phase = Half;

    fn check(scene: &Scene<Self>) -> Result<(), String> {
        if scene.extras.how_many > 9 {
            return Err("howMany: the tower holds nine".to_owned());
        }
        Ok(())
    }
}

#[test]
fn a_game_says_what_its_scenes_may_have() {
    let scene: Scene<Bells> = Scene::parse(
        r#"{ "howMany": 3, "phase": "dark", "steps": ["ring", { "pull": { "frames": 2 } }] }"#,
    )
    .expect("a valid scene");
    assert_eq!(scene.extras, Tower { how_many: 3 });
    assert_eq!(scene.phase, Some(Half::Dark));
    let steps = [Step::Act(Bell::Ring), Step::Act(Bell::Pull { frames: 2 })];
    assert_eq!(scene.steps, steps);
}

#[test]
fn a_game_can_refuse_a_scene_that_reads_well() {
    let error = Scene::<Bells>::parse(r#"{ "howMany": 10 }"#).expect_err("too many");
    assert_eq!(error, "howMany: the tower holds nine");
}

#[test]
fn an_action_takes_no_time_unless_it_says_so() {
    #[derive(Clone, Debug, PartialEq, Deserialize)]
    struct Nod;
    impl SceneAction for Nod {}
    assert_eq!(Nod.frames(), None);
    assert!(!Nod.lasts_through_shots());
}
