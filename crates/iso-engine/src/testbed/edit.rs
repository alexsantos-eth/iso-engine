use iso_engine_core::terrain::TerrainColumn;
use iso_engine_core::testbed::SceneEdit;
use iso_engine_core::world::{SavedEntity, WorldEntity};
use serde_json::{Map, Value};

use crate::game::{Land, Scenery};

/// A change that a scene can make to the world of a game.
pub trait LandEdit<W: Scenery> {
    /// Changes `land`, or says why it could not.
    fn apply(&self, land: &mut Land<W>) -> Result<(), String>;
}

/// Changes the ground at the cell of `edit` to what `change` makes of its level and its material.
fn edit_ground<W: Scenery>(
    land: &mut Land<W>,
    column: TerrainColumn<W::Material>,
    change: impl FnOnce(i32, W::Material) -> Option<(i32, W::Material)>,
) -> Result<(), String> {
    let (level, material) =
        change(column.elevation, column.surface).ok_or("that is too many blocks")?;
    land.edit(column.coord, level, material)
        .map_err(|error| error.to_string())
}

/// Puts up what a save calls `blueprint` on the ground of `column`.
fn place<W: Scenery>(
    land: &mut Land<W>,
    column: TerrainColumn<W::Material>,
    blueprint: &str,
) -> Result<(), String> {
    let cell = column.coord;
    let saved = SavedEntity {
        instance_id: format!("scene:{},{}", cell.x, cell.y),
        blueprint_id: blueprint.to_owned(),
        x: cell.x,
        y: cell.y,
        elevation: column.elevation,
        state: Value::Object(Map::new()),
    };
    let entity = land
        .content()
        .restore_entity(&saved)
        .ok_or_else(|| format!("the game has nothing called {blueprint}"))?;
    let cells = land.content().footprint(&entity).cells(entity.cell());
    if land.room_for(&cells).is_none() {
        let standing = cells.iter().find_map(|&cell| land.entity_at(cell));
        return Err(match standing {
            Some(there) => format!("{} is in the way", land.content().source(there)),
            None => format!("{blueprint} needs dry and level ground"),
        });
    }
    land.put(entity);
    Ok(())
}

impl<W: Scenery> LandEdit<W> for SceneEdit<W::Material> {
    fn apply(&self, land: &mut Land<W>) -> Result<(), String> {
        let cell = self.cell();
        let done = match (land.column_at(cell), self) {
            (None, _) => Err("the world is not made there".to_owned()),
            (Some(column), Self::Raise { times, .. }) => {
                edit_ground(land, column, |level, material| {
                    Some((level.checked_add_unsigned(times.get())?, material))
                })
            }
            (Some(column), Self::Lower { times, .. }) => {
                edit_ground(land, column, |level, material| {
                    Some((level.checked_sub_unsigned(times.get())?, material))
                })
            }
            (Some(column), Self::Surface { material, .. }) => {
                edit_ground(land, column, |level, _| Some((level, *material)))
            }
            (Some(column), Self::Place { blueprint, .. }) => place(land, column, blueprint),
            (Some(_), Self::Erase { .. }) => match land.take(cell) {
                Some(_) => Ok(()),
                None => Err("nothing stands there".to_owned()),
            },
        };
        done.map_err(|reason| format!("the edit at [{}, {}]: {reason}", cell.x, cell.y))
    }
}

#[cfg(test)]
#[path = "edit.test.rs"]
mod tests;
