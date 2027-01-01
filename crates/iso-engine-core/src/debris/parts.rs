use std::collections::HashMap;

use serde::Deserialize;

use super::config::ModelUnits;
use crate::projection::GridPoint;

/// One piece of a model.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// What kind of piece it is, such as `trunk`.
    pub piece: String,
    /// Where it stands, in model units from the foot of the anchor tile: the middle of its base.
    pub at: [f64; 3],
    /// The sprite it is drawn with, whose origin is the foot of the anchor tile.
    pub sprite: String,
    /// Model units a piece too wide for a tile was moved off that foot to be rendered.
    pub shift: [f64; 2],
    /// Whether the game may leave it behind for a character to pick up.
    pub collect: bool,
}

/// A model as the pieces it is made of, in the order they were put together.
#[derive(Clone, Debug, PartialEq)]
pub struct EntityParts {
    /// Tiles along the model's x and y, and blocks of height, of the volume it fills.
    pub tiles: [u32; 3],
    /// Its pieces.
    pub parts: Vec<Part>,
}

/// The sprite that stands for something on the ground when it came off no model.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct PieceLook {
    /// The sprite, drawn like the one of a [`Part`].
    pub sprite: String,
    /// Model units it was moved off the foot of the tile to be rendered.
    #[serde(default)]
    pub shift: [f64; 2],
}

/// Why a catalog of parts could not be read.
#[derive(Debug)]
pub enum PartsError {
    /// It is not the JSON this module reads.
    Json(serde_json::Error),
    /// It was measured in other units than the ones asked for.
    Units,
}

impl std::fmt::Display for PartsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(error) => write!(f, "entity parts: {error}"),
            Self::Units => write!(f, "entity parts: voxels per tile or block do not match"),
        }
    }
}

impl std::error::Error for PartsError {}

#[derive(Deserialize)]
struct RawPart {
    piece: String,
    at: [f64; 3],
    sprite: String,
    #[serde(default)]
    shift: [f64; 2],
    #[serde(default)]
    collect: bool,
}

#[derive(Deserialize)]
struct RawEntity {
    tiles: [u32; 3],
    parts: Vec<RawPart>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCatalog {
    voxels_per_tile: f64,
    voxels_per_block: f64,
    entities: HashMap<String, RawEntity>,
    #[serde(default)]
    looks: HashMap<String, PieceLook>,
}

/// The parts of every model that can come apart, by the key of its sprite.
#[derive(Clone, Debug, Default)]
pub struct PartsCatalog {
    /// The models.
    pub entities: HashMap<String, EntityParts>,
    /// The sprites of what lies on the ground on its own.
    pub looks: HashMap<String, PieceLook>,
}

impl PartsCatalog {
    /// Reads a catalog from JSON and checks that it was measured in `units`.
    pub fn parse(json: &str, units: ModelUnits) -> Result<Self, PartsError> {
        let raw: RawCatalog = serde_json::from_str(json).map_err(PartsError::Json)?;
        if raw.voxels_per_tile != units.per_tile || raw.voxels_per_block != units.per_block {
            return Err(PartsError::Units);
        }
        let entities = raw
            .entities
            .into_iter()
            .map(|(key, entity)| {
                let parts = entity
                    .parts
                    .into_iter()
                    .map(|part| Part {
                        piece: part.piece,
                        at: part.at,
                        sprite: part.sprite,
                        shift: part.shift,
                        collect: part.collect,
                    })
                    .collect();
                let tiles = entity.tiles;
                (key, EntityParts { tiles, parts })
            })
            .collect();
        Ok(Self {
            entities,
            looks: raw.looks,
        })
    }
}

/// How far the far corner of a volume of `tiles` is from its anchor, in columns: a model is drawn from there.
pub fn volume_offset(tiles: [u32; 3]) -> GridPoint {
    GridPoint {
        x: f64::from(tiles[1].saturating_sub(1)),
        y: f64::from(tiles[0].saturating_sub(1)),
    }
}

impl ModelUnits {
    /// Where a point of the model lies on the ground, in columns; its axes run the other way to the grid's.
    pub fn to_grid(self, x: f64, y: f64) -> GridPoint {
        GridPoint {
            x: -y / self.per_tile,
            y: -x / self.per_tile,
        }
    }

    /// The columns to take a sprite back by when its piece was rendered off the foot of its tile.
    pub fn shift_to_grid(self, shift: [f64; 2]) -> GridPoint {
        if shift == [0.0, 0.0] {
            return GridPoint { x: 0.0, y: 0.0 };
        }
        let moved = self.to_grid(shift[0], shift[1]);
        let canvas = volume_offset([2, 2, 1]);
        GridPoint {
            x: moved.x + canvas.x,
            y: moved.y + canvas.y,
        }
    }
}

#[cfg(test)]
#[path = "parts.test.rs"]
mod tests;
