use std::collections::HashMap;

use super::{ShadowVolume, parse_shadow_volumes};
use crate::assets::artwork_key;

/// The solid shapes of a game's sprites, found by the name of their artwork.
#[derive(Clone, Debug, Default)]
pub struct ShadowVolumes {
    list: Vec<ShadowVolume>,
    by_artwork: HashMap<String, u32>,
}

impl ShadowVolumes {
    /// Reads a file of volumes, as [`parse_shadow_volumes`] does.
    pub fn read(bytes: &[u8]) -> Result<Self, String> {
        Ok(Self::new(parse_shadow_volumes(bytes)?))
    }

    /// The volumes of `entries`, each with the name of its artwork.
    pub fn new(entries: impl IntoIterator<Item = (String, ShadowVolume)>) -> Self {
        let mut volumes = Self::default();
        for (source, volume) in entries {
            let index = volumes.list.len() as u32;
            volumes
                .by_artwork
                .insert(artwork_key(&source).to_owned(), index);
            volumes.list.push(volume);
        }
        volumes
    }

    /// The index of the volume of the artwork called `source`.
    pub fn index_of(&self, source: &str) -> Option<u32> {
        self.by_artwork.get(artwork_key(source)).copied()
    }

    /// A volume by its index.
    pub fn get(&self, index: u32) -> Option<&ShadowVolume> {
        self.list.get(index as usize)
    }
}

#[cfg(test)]
#[path = "volume_set.test.rs"]
mod tests;
