use iso_engine_core::grid::WorldCoord;
use iso_engine_core::maker::turned_id;
use iso_engine_core::world::{SavedEntity, WorldEntity};
use serde_json::{Map, Value};

use crate::game::{Land, Scenery};

/// A world that lists what can be put up in it.
pub trait Blueprints: Scenery {
    /// What a save calls the blueprint at `index`, counted from 0; `None` after the last one.
    fn blueprint_id(&self, index: usize) -> Option<&str>;

    /// The blueprint that is the one at `index` turned a quarter turn. Here `bench_x` turns to `bench_y`.
    fn turned(&self, index: usize) -> Option<usize> {
        let twin = turned_id(self.blueprint_id(index)?)?;
        (0..)
            .map_while(|index| self.blueprint_id(index))
            .position(|id| id == twin)
    }
}

/// Puts up what a save calls `blueprint` with its lowest corner on `cell`, or says why it could not.
pub(crate) fn put_blueprint<W: Scenery>(
    land: &mut Land<W>,
    cell: WorldCoord,
    blueprint: &str,
) -> Result<(), String> {
    let ground = land.column_at(cell).ok_or("the world is not made there")?;
    let saved = SavedEntity {
        instance_id: format!("made:{},{}", cell.x, cell.y),
        blueprint_id: blueprint.to_owned(),
        x: cell.x,
        y: cell.y,
        elevation: ground.elevation,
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

#[cfg(test)]
#[path = "blueprints.test.rs"]
pub(super) mod tests;
