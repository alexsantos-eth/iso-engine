use super::ink::InkBox;

/// A frame rectangle inside the atlas, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SpriteFrame {
    /// Left edge, in pixels.
    #[serde(default)]
    pub x: u32,
    /// Top edge, in pixels.
    #[serde(default)]
    pub y: u32,
    /// Width, in pixels.
    pub width: u32,
    /// Height, in pixels.
    pub height: u32,
}

/// Anchor point of a sprite, as a fraction of its frame (0..1).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SpriteAnchor {
    /// Share of the width, from the left.
    pub x: f64,
    /// Share of the height, from the top.
    pub y: f64,
}

/// How the wind sways a sprite.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SwayParams {
    /// Height of the artwork's bend, as a fraction from its top.
    pub cut: f64,
    /// How far the top leans at most to each side, in pixels, for a wind of strength 1.
    pub amplitude: f64,
    /// How long one sway takes, in milliseconds.
    pub period: f64,
}

/// Kind of asset entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetKind {
    /// A block of the ground.
    Block,
    /// Something that stands on the ground.
    Entity,
    /// A sheet of a playable character.
    Player,
    /// A decoration of the ground itself.
    Terrain,
    /// A piece of interface.
    Ui,
}

/// The grid of a sprite sheet packed into a texture of its own: one row per facing, one column per pose.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SheetLayout {
    /// Poses per facing.
    pub columns: u32,
    /// Facings in the sheet.
    pub rows: u32,
    /// The facings, in the order their rows appear: counter-clockwise on screen from east.
    pub facings: Vec<String>,
    /// The names of the columns, where the artwork names them (a jump's phases).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub poses: Vec<String>,
}

/// One entry in the asset manifest.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AssetEntry {
    /// Unique name the artwork is looked up by.
    pub id: String,
    /// What the artwork is of.
    pub kind: AssetKind,
    /// Path of the image it was packed from.
    pub source: String,
    /// Footprint of the artwork, `"3x1x5"`: cells along x, cells along y and blocks tall.
    #[serde(default, rename = "dataTiles")]
    pub data_tiles: Option<String>,
    /// Single frame (blocks/entities with one frame).
    #[serde(default)]
    pub frame: Option<SpriteFrame>,
    /// Multiple frames (animations): one per cell of [`sheet`](Self::sheet), row by row.
    #[serde(default)]
    pub frames: Option<Vec<SpriteFrame>>,
    /// The texture this entry's frames are cut from, when it is not the shared atlas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture: Option<String>,
    /// The size of that texture, so that frames can be validated and sampled without opening it.
    #[serde(
        default,
        rename = "textureSize",
        skip_serializing_if = "Option::is_none"
    )]
    pub texture_size: Option<SpriteFrame>,
    /// How this entry's frames are laid out, for a sprite sheet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<SheetLayout>,
    /// Where the frame is held from.
    pub anchor: SpriteAnchor,
    /// Where the artwork in the frame belongs in the world: its bounding box in tile widths, relative.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ink: Option<InkBox>,
    /// How many recoloured copies of the artwork exist.
    #[serde(default, rename = "colorVariants")]
    pub color_variants: u32,
    /// How the artwork sways in the wind, when it does.
    #[serde(default)]
    pub sway: Option<SwayParams>,
}

impl AssetEntry {
    /// Returns the first available frame (single or first of multiple).
    pub fn primary_frame(&self) -> Option<SpriteFrame> {
        self.frame
            .or_else(|| self.frames.as_ref().and_then(|f| f.first().copied()))
    }

    /// The frame of the pose in `column` of `facing`'s row, for a sheet entry.
    pub fn sheet_frame(&self, facing: usize, column: usize) -> Option<SpriteFrame> {
        let sheet = self.sheet.as_ref()?;
        let columns = sheet.columns as usize;
        if facing >= sheet.rows as usize || column >= columns {
            return None;
        }
        self.frames
            .as_ref()?
            .get(facing * columns + column)
            .copied()
    }

    /// The size of the texture this entry's frames are cut.
    pub fn texture_size(&self, atlas: SpriteFrame) -> SpriteFrame {
        self.texture_size.unwrap_or(atlas)
    }

    /// Number of animation frames.
    pub fn frame_count(&self) -> usize {
        self.frames
            .as_ref()
            .map(|f| f.len())
            .unwrap_or(if self.frame.is_some() { 1 } else { 0 })
    }
}

/// Top-level asset manifest.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AssetManifest {
    /// Version of the format, checked against [`MANIFEST_SCHEMA_VERSION`].
    #[serde(rename = "schemaVersion")]
    pub schema_version: u32,
    /// File of the first atlas page.
    pub atlas: String,
    /// Size of the atlas with its pages stacked end to end.
    #[serde(rename = "atlasSize")]
    pub atlas_size: SpriteFrame,
    /// Every piece of artwork.
    pub entries: Vec<AssetEntry>,
}

/// Manifest schema version this crate understands.
pub const MANIFEST_SCHEMA_VERSION: u32 = 2;

/// Width of every atlas page, in pixels.
pub const ATLAS_PAGE_WIDTH: u32 = 4096;

/// Rows of colour a full atlas page holds; its normal maps take the half-size rows under them.
pub const ATLAS_PAGE_ROWS: u32 = 2730;

/// Height of every atlas page: the colour rows and, under them, their normals at half size.
pub const ATLAS_PAGE_HEIGHT: u32 = ATLAS_PAGE_ROWS + ATLAS_PAGE_ROWS / 2;

/// How many pages an atlas `height` rows tall (the pages stacked end to end) is cut into.
pub fn atlas_page_count(height: u32) -> u32 {
    height.div_ceil(ATLAS_PAGE_ROWS).max(1)
}

/// How many colour rows of page `page` an atlas `height` rows tall actually uses.
pub fn atlas_page_used_rows(height: u32, page: u32) -> u32 {
    height
        .saturating_sub(page * ATLAS_PAGE_ROWS)
        .min(ATLAS_PAGE_ROWS)
}

/// The `(columns, rows)` of pages a texture of `limit` px a side can hold side by side, if `count` fit in one.
pub fn atlas_grid(count: u32, limit: u32) -> Option<(u32, u32)> {
    if count < 2 {
        return None;
    }
    (1..=count)
        .map(|columns| (columns, count.div_ceil(columns)))
        .find(|&(columns, rows)| {
            columns * ATLAS_PAGE_WIDTH <= limit && rows * ATLAS_PAGE_HEIGHT <= limit
        })
}

/// Where page `page` sits, in pixels, in a texture that lays its pages out `columns` to a row.
pub fn atlas_page_origin(page: u32, columns: u32) -> (u32, u32) {
    (
        page % columns * ATLAS_PAGE_WIDTH,
        page / columns * ATLAS_PAGE_HEIGHT,
    )
}

/// The file page `page` of the atlas at `atlas` lives in: the atlas itself, then `-1`, `-2`... beside it.
pub fn atlas_page_path(atlas: &str, page: u32) -> String {
    if page == 0 {
        return atlas.to_owned();
    }
    match atlas.rfind('.') {
        Some(dot) => format!("{}-{page}{}", &atlas[..dot], &atlas[dot..]),
        None => format!("{atlas}-{page}"),
    }
}

/// Errors validating a manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManifestError {
    /// The file was written for another version of the format.
    UnsupportedSchema {
        /// The version in the file.
        found: u32,
        /// The version this engine reads.
        expected: u32,
    },
    /// An entry has no name.
    EmptyId,
    /// Two entries share a name.
    DuplicateId {
        /// The repeated name.
        id: String,
    },
    /// An entry has nowhere to be read from.
    MissingFrame {
        /// The entry's name.
        id: String,
    },
    /// A frame does not fit its texture or its page.
    InvalidFrame {
        /// The entry's name.
        id: String,
        /// What is wrong with it.
        reason: String,
    },
    /// The manifest names no atlas file.
    EmptyAtlas,
}

impl std::fmt::Display for ManifestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ManifestError::UnsupportedSchema { found, expected } => {
                write!(
                    f,
                    "unsupported manifest schema version {found}, expected {expected}"
                )
            }
            ManifestError::EmptyId => write!(f, "asset id must not be empty"),
            ManifestError::DuplicateId { id } => write!(f, "duplicate asset id: {id}"),
            ManifestError::MissingFrame { id } => write!(f, "asset {id} has no frame"),
            ManifestError::InvalidFrame { id, reason } => {
                write!(f, "invalid frame for asset {id}: {reason}")
            }
            ManifestError::EmptyAtlas => write!(f, "atlas path must not be empty"),
        }
    }
}

impl std::error::Error for ManifestError {}

/// An asset's identity, independent of which file its artwork was drawn in: its source path.
pub fn artwork_key(source: &str) -> &str {
    let name_at = source.rfind('/').map_or(0, |slash| slash + 1);
    match source[name_at..].rfind('.') {
        Some(dot) if dot > 0 => &source[..name_at + dot],
        _ => source,
    }
}

/// Validates a manifest: schema version, unique ids, frames inside the atlas.
pub fn validate_manifest(manifest: &AssetManifest) -> Result<(), ManifestError> {
    if manifest.schema_version != MANIFEST_SCHEMA_VERSION {
        return Err(ManifestError::UnsupportedSchema {
            found: manifest.schema_version,
            expected: MANIFEST_SCHEMA_VERSION,
        });
    }
    if manifest.atlas.is_empty() {
        return Err(ManifestError::EmptyAtlas);
    }
    let mut seen = std::collections::HashSet::new();
    for entry in &manifest.entries {
        if entry.id.is_empty() {
            return Err(ManifestError::EmptyId);
        }
        if !seen.insert(entry.id.clone()) {
            return Err(ManifestError::DuplicateId {
                id: entry.id.clone(),
            });
        }
        let frame = entry
            .primary_frame()
            .ok_or_else(|| ManifestError::MissingFrame {
                id: entry.id.clone(),
            })?;
        if frame.width == 0 || frame.height == 0 {
            return Err(ManifestError::InvalidFrame {
                id: entry.id.clone(),
                reason: "frame must have positive width and height".to_owned(),
            });
        }
        let texture = entry.texture_size(manifest.atlas_size);
        for frame in entry
            .frames
            .as_deref()
            .unwrap_or(std::slice::from_ref(&frame))
        {
            if frame.x + frame.width > texture.width || frame.y + frame.height > texture.height {
                return Err(ManifestError::InvalidFrame {
                    id: entry.id.clone(),
                    reason: "frame exceeds atlas bounds".to_owned(),
                });
            }
            if entry.texture.is_none()
                && frame.y / ATLAS_PAGE_ROWS != (frame.y + frame.height - 1) / ATLAS_PAGE_ROWS
            {
                return Err(ManifestError::InvalidFrame {
                    id: entry.id.clone(),
                    reason: "frame crosses two atlas pages".to_owned(),
                });
            }
        }
        if let Some(sheet) = &entry.sheet {
            let cells = (sheet.columns * sheet.rows) as usize;
            let frames = entry.frames.as_ref().map_or(0, Vec::len);
            if cells == 0 || frames != cells {
                return Err(ManifestError::InvalidFrame {
                    id: entry.id.clone(),
                    reason: format!(
                        "a {}x{} sheet needs {cells} frames, not {frames}",
                        sheet.columns, sheet.rows
                    ),
                });
            }
            if sheet.facings.len() != sheet.rows as usize {
                return Err(ManifestError::InvalidFrame {
                    id: entry.id.clone(),
                    reason: "one facing per row".to_owned(),
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "manifest.test.rs"]
mod tests;
