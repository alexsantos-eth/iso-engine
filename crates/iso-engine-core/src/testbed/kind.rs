use std::fmt::Debug;
use std::marker::PhantomData;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::{Scene, SceneEdit};
use crate::terrain::BasicMaterial;

/// What a game adds to the scenes it can play.
pub trait SceneKind: Clone + Debug + PartialEq + 'static {
    /// The fields of its own at the top of a scene. Refuse the ones you do not know, to catch what is misspelt.
    type Extras: Clone + Debug + PartialEq + DeserializeOwned;
    /// Its own steps.
    type Action: SceneAction;
    /// A change to the world, such as [`SceneEdit`].
    type Edit: Clone + Debug + PartialEq + DeserializeOwned;
    /// The name of a moment of its day.
    type Phase: Clone + Debug + PartialEq + DeserializeOwned;

    /// Says what is wrong with a scene that could be read, if anything is.
    fn check(_scene: &Scene<Self>) -> Result<(), String> {
        Ok(())
    }
}

/// Something a game can be told to do in a scene.
pub trait SceneAction: Clone + Debug + PartialEq + DeserializeOwned {
    /// How many frames it is held for, or `None` if it takes no time and the next step goes on in the same frame.
    fn frames(&self) -> Option<u32> {
        None
    }

    /// Whether a shot right after it still shows it going on.
    fn lasts_through_shots(&self) -> bool {
        false
    }
}

/// The scenes of a game that adds nothing: its phases are names, and its edits are [`SceneEdit`]s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlainScene<M = BasicMaterial>(PhantomData<M>);

impl<M: Clone + Debug + PartialEq + DeserializeOwned + 'static> SceneKind for PlainScene<M> {
    type Extras = NoExtras;
    type Action = NoActions;
    type Edit = SceneEdit<M>;
    type Phase = String;
}

/// No fields of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoExtras {}

/// No steps of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum NoActions {}

impl SceneAction for NoActions {}

#[cfg(test)]
#[path = "kind.test.rs"]
pub(super) mod tests;
