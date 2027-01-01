use std::collections::HashSet;

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::grid::{ChunkCoord, ChunkGrid, WorldCoord, chunk_key};
use crate::terrain::{TerrainColumn, TerrainMaterial};

/// One saved terrain block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SavedBlock<M = TerrainMaterial> {
    /// Its height.
    pub elevation: i32,
    /// What it is made of.
    pub material: M,
}

/// One saved terrain column.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SavedColumn<M = TerrainMaterial> {
    /// World `x`.
    pub x: i32,
    /// World `y`.
    pub y: i32,
    /// Whether characters can walk on it.
    pub walkable: bool,
    /// Its blocks: the top one is enough, because what is below follows from it.
    pub blocks: Vec<SavedBlock<M>>,
}

/// One saved entity.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SavedEntity {
    /// Name of this one among all of them.
    #[serde(rename = "instanceId")]
    pub instance_id: String,
    /// Name of what it is.
    #[serde(rename = "blueprintId")]
    pub blueprint_id: String,
    /// World `x` of the column it is anchored to.
    pub x: i32,
    /// World `y` of the column it is anchored to.
    pub y: i32,
    /// Height it stands at.
    pub elevation: i32,
    /// Whatever else the game keeps about it, in an object.
    pub state: Value,
}

/// One saved chunk.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SavedChunk<M = TerrainMaterial> {
    /// Position in chunks along world `x`.
    pub cx: i32,
    /// Position in chunks along world `y`.
    pub cy: i32,
    /// Its columns, in the order of [`ChunkGrid::columns`].
    pub columns: Vec<SavedColumn<M>>,
    /// What stands on it.
    pub entities: Vec<SavedEntity>,
    /// Whatever else the game keeps about the chunk, in an object.
    pub changes: Value,
}

/// A saved game: its world, its player and its systems.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct WorldSave<M = TerrainMaterial> {
    /// Name of the format.
    pub format: String,
    /// Version of the format.
    #[serde(rename = "schemaVersion")]
    pub schema_version: u32,
    /// The chunks discovered so far.
    pub chunks: Vec<SavedChunk<M>>,
    /// What the game keeps about the player, in an object.
    pub player: Value,
    /// What each system of the game keeps, in an object.
    pub systems: Value,
}

/// Name of the save format, unless the game has its own.
pub const SAVE_FORMAT: &str = "iso-engine-2";
/// Version of the save format, unless the game has its own.
pub const SAVE_SCHEMA_VERSION: u32 = 1;

/// The saves a game writes, and the only ones it reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveFormat {
    /// Name that tells the saves of this game from any other file.
    pub name: &'static str,
    /// Version to raise when old saves can no longer be read.
    pub version: u32,
    /// The chunks of the world.
    pub grid: ChunkGrid,
}

/// Why a save cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveError {
    /// It is not a JSON object.
    NotAnObject,
    /// It is from another game.
    UnsupportedFormat {
        /// Name of its format.
        found: String,
        /// Name of the format that can be read.
        expected: String,
    },
    /// It is from another version.
    UnsupportedVersion {
        /// Its version.
        found: u32,
        /// The version that can be read.
        expected: u32,
    },
    /// Something outside the columns and the entities is missing or of the wrong type.
    InvalidStructure {
        /// What is wrong, and where.
        detail: String,
    },
    /// The same chunk is there twice.
    DuplicateChunk {
        /// Position in chunks along world `x`.
        cx: i32,
        /// Position in chunks along world `y`.
        cy: i32,
    },
    /// A column cannot be read, or is not where its chunk is.
    InvalidColumn {
        /// What is wrong, and where.
        detail: String,
    },
    /// An entity cannot be read.
    InvalidEntity {
        /// What is wrong, and where.
        detail: String,
    },
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAnObject => write!(f, "save must be an object"),
            Self::UnsupportedFormat { found, expected } => {
                write!(f, "unsupported save format {found}, expected {expected}")
            }
            Self::UnsupportedVersion { found, expected } => {
                write!(
                    f,
                    "unsupported save schema version {found}, expected {expected}"
                )
            }
            Self::InvalidStructure { detail } => write!(f, "invalid save structure: {detail}"),
            Self::DuplicateChunk { cx, cy } => write!(f, "duplicate chunk ({cx}, {cy})"),
            Self::InvalidColumn { detail } => write!(f, "invalid terrain column: {detail}"),
            Self::InvalidEntity { detail } => write!(f, "invalid entity instance: {detail}"),
        }
    }
}

impl std::error::Error for SaveError {}

impl<M: Copy> From<&TerrainColumn<M>> for SavedColumn<M> {
    fn from(column: &TerrainColumn<M>) -> Self {
        Self {
            x: column.coord.x,
            y: column.coord.y,
            walkable: column.walkable,
            blocks: vec![SavedBlock {
                elevation: column.elevation,
                material: column.surface,
            }],
        }
    }
}

impl<M: Copy> SavedColumn<M> {
    /// The terrain column it describes, by its highest block; `None` when it has no blocks.
    pub fn top(&self) -> Option<TerrainColumn<M>> {
        let top = self.blocks.iter().max_by_key(|block| block.elevation)?;
        Some(TerrainColumn {
            coord: WorldCoord {
                x: self.x,
                y: self.y,
            },
            elevation: top.elevation,
            surface: top.material,
            walkable: self.walkable,
        })
    }
}

impl<M> SavedChunk<M> {
    /// Which chunk it is.
    pub fn coord(&self) -> ChunkCoord {
        ChunkCoord {
            cx: self.cx,
            cy: self.cy,
        }
    }
}

impl SaveFormat {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        name: SAVE_FORMAT,
        version: SAVE_SCHEMA_VERSION,
        grid: ChunkGrid::DEFAULT,
    };

    /// A save of this format.
    pub fn save<M>(
        self,
        chunks: Vec<SavedChunk<M>>,
        player: Value,
        systems: Value,
    ) -> WorldSave<M> {
        WorldSave {
            format: self.name.to_owned(),
            schema_version: self.version,
            chunks,
            player,
            systems,
        }
    }

    /// Reads a save, and checks everything in it that the world relies on.
    pub fn parse<M: DeserializeOwned>(self, value: &Value) -> Result<WorldSave<M>, SaveError> {
        let save = value.as_object().ok_or(SaveError::NotAnObject)?;
        self.check_header(save)?;
        let chunks = list(save, "chunks").ok_or_else(|| structure("chunks must be an array"))?;
        let player =
            object_or_empty(save, "player").ok_or_else(|| structure("player must be an object"))?;
        let systems = object_or_empty(save, "systems")
            .ok_or_else(|| structure("systems must be an object"))?;

        let mut seen = HashSet::new();
        let mut parsed = Vec::with_capacity(chunks.len());
        for (index, value) in chunks.iter().enumerate() {
            let chunk: SavedChunk<M> = self.parse_chunk(value, index)?;
            if !seen.insert(chunk.coord()) {
                let SavedChunk { cx, cy, .. } = chunk;
                return Err(SaveError::DuplicateChunk { cx, cy });
            }
            parsed.push(chunk);
        }
        Ok(self.save(parsed, player, systems))
    }

    /// Checks the name and the version.
    fn check_header(self, save: &Map<String, Value>) -> Result<(), SaveError> {
        let format = save.get("format").and_then(Value::as_str).unwrap_or("");
        if format != self.name {
            return Err(SaveError::UnsupportedFormat {
                found: format.to_owned(),
                expected: self.name.to_owned(),
            });
        }
        let version = save.get("schemaVersion").and_then(Value::as_u64);
        let version = version.and_then(|v| u32::try_from(v).ok()).unwrap_or(0);
        if version != self.version {
            return Err(SaveError::UnsupportedVersion {
                found: version,
                expected: self.version,
            });
        }
        Ok(())
    }

    /// Reads the chunk at `index` of the save.
    fn parse_chunk<M: DeserializeOwned>(
        self,
        value: &Value,
        index: usize,
    ) -> Result<SavedChunk<M>, SaveError> {
        let bad = |what: &str| structure(&format!("chunk {index} {what}"));
        let chunk = value.as_object().ok_or_else(|| bad("must be an object"))?;
        let cx = integer(chunk, "cx").ok_or_else(|| bad("cx must be an integer"))?;
        let cy = integer(chunk, "cy").ok_or_else(|| bad("cy must be an integer"))?;
        let coord = ChunkCoord { cx, cy };
        chunk_key(coord).map_err(|_| SaveError::InvalidColumn {
            detail: format!("chunk ({cx}, {cy}) out of grid range"),
        })?;

        let bad = |what: &str| structure(&format!("chunk ({cx},{cy}) {what}"));
        let columns = list(chunk, "columns").ok_or_else(|| bad("columns must be an array"))?;
        let entities = list(chunk, "entities").ok_or_else(|| bad("entities must be an array"))?;
        Ok(SavedChunk {
            cx,
            cy,
            columns: read_each(columns, |column| self.parse_column(column, coord)).map_err(
                |(at, what)| SaveError::InvalidColumn {
                    detail: format!("chunk ({cx},{cy}) column {at} {what}"),
                },
            )?,
            entities: read_each(entities, parse_entity).map_err(|(at, what)| {
                SaveError::InvalidEntity {
                    detail: format!("chunk ({cx},{cy}) entity {at} {what}"),
                }
            })?,
            changes: object_or_empty(chunk, "changes")
                .ok_or_else(|| bad("changes must be an object"))?,
        })
    }

    /// Reads a column of `chunk`, or says what is wrong with it.
    fn parse_column<M: DeserializeOwned>(
        self,
        value: &Value,
        chunk: ChunkCoord,
    ) -> Result<SavedColumn<M>, String> {
        let column = value.as_object().ok_or("must be an object")?;
        let x = integer(column, "x").ok_or("x must be an integer")?;
        let y = integer(column, "y").ok_or("y must be an integer")?;
        if self.grid.chunk_of(WorldCoord { x, y }) != chunk {
            return Err(format!("at ({x},{y}) does not belong to that chunk"));
        }
        let walkable = column.get("walkable").and_then(Value::as_bool);
        let blocks = list(column, "blocks").ok_or("blocks must be an array")?;
        if blocks.is_empty() {
            return Err("blocks must not be empty".to_owned());
        }
        Ok(SavedColumn {
            x,
            y,
            walkable: walkable.ok_or("walkable must be a boolean")?,
            blocks: read_each(blocks, parse_block)
                .map_err(|(at, what)| format!("block {at} {what}"))?,
        })
    }
}

impl Default for SaveFormat {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Reads a save of the engine's own format.
pub fn parse_world_save<M: DeserializeOwned>(value: &Value) -> Result<WorldSave<M>, SaveError> {
    SaveFormat::DEFAULT.parse(value)
}

/// Reads a block, or says what is wrong with it.
fn parse_block<M: DeserializeOwned>(value: &Value) -> Result<SavedBlock<M>, String> {
    let block = value.as_object().ok_or("must be an object")?;
    let material = block.get("material").ok_or("has no material")?;
    Ok(SavedBlock {
        elevation: integer(block, "elevation").ok_or("elevation must be an integer")?,
        material: M::deserialize(material).map_err(|_| format!("unknown material {material}"))?,
    })
}

/// Reads an entity, or says what is wrong with it.
fn parse_entity(value: &Value) -> Result<SavedEntity, String> {
    let entity = value.as_object().ok_or("must be an object")?;
    let name = |key: &str| {
        let name = entity.get(key).and_then(Value::as_str);
        name.filter(|name| !name.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| format!("{key} must be a non-empty string"))
    };
    let number = |key: &str| {
        let number = entity.get(key).and_then(Value::as_f64);
        number
            .filter(|number| number.is_finite())
            .map(|number| number as i32)
            .ok_or_else(|| format!("{key} must be finite"))
    };
    Ok(SavedEntity {
        instance_id: name("instanceId")?,
        blueprint_id: name("blueprintId")?,
        x: number("x")?,
        y: number("y")?,
        elevation: number("elevation")?,
        state: object_or_empty(entity, "state").ok_or("state must be an object")?,
    })
}

/// Reads each value with `read`; a failure comes with its place in the list.
fn read_each<T, E>(
    values: &[Value],
    read: impl Fn(&Value) -> Result<T, E>,
) -> Result<Vec<T>, (usize, E)> {
    values
        .iter()
        .enumerate()
        .map(|(at, value)| read(value).map_err(|error| (at, error)))
        .collect()
}

/// An error in the structure of a save.
fn structure(detail: &str) -> SaveError {
    SaveError::InvalidStructure {
        detail: detail.to_owned(),
    }
}

/// The array at `key`.
fn list<'a>(object: &'a Map<String, Value>, key: &str) -> Option<&'a [Value]> {
    object.get(key)?.as_array().map(Vec::as_slice)
}

/// The whole number at `key`.
fn integer(object: &Map<String, Value>, key: &str) -> Option<i32> {
    i32::try_from(object.get(key)?.as_i64()?).ok()
}

/// The object at `key`, empty when it is missing; `None` when there is something else.
fn object_or_empty(object: &Map<String, Value>, key: &str) -> Option<Value> {
    match object.get(key) {
        None => Some(Value::Object(Map::new())),
        Some(value) => value.is_object().then(|| value.clone()),
    }
}

#[cfg(test)]
#[path = "save.test.rs"]
mod tests;
