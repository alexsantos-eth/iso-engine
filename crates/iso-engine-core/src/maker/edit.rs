use super::{EditableWorld, MakerBrush, MakerConfig, MakerTool};
use crate::grid::WorldCoord;
use crate::terrain::{Material, MaterialKind, TerrainColumn};

/// What a stroke changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MakerStroke {
    /// Nothing: the world is not made there, it was like that already or there is no room.
    Nothing,
    /// The level of the ground, or what it is made of.
    Terrain,
    /// The colour or the top of the cell.
    Dressing,
    /// What stands on the cell.
    Entities,
}

/// What ground made of `asked` is at the level `elevation`, where under the shore there is only water.
fn surface_at<M: Material>(config: &MakerConfig<M>, elevation: i32, asked: M) -> M {
    let is_liquid = asked.kind() == MaterialKind::Liquid;
    match (elevation < 0, is_liquid) {
        (true, false) => config.water,
        (false, true) => config.shore,
        _ => asked,
    }
}

/// The level ground at `elevation` goes to when it becomes `surface`.
fn level_for<M: Material>(elevation: i32, surface: M) -> i32 {
    if surface.kind() == MaterialKind::Liquid {
        elevation.min(-1)
    } else {
        elevation.max(0)
    }
}

/// Takes the ground of `column` to `elevation`, made of `asked` if it can be.
fn change_ground<W: EditableWorld>(
    world: &mut W,
    config: &MakerConfig<W::Material>,
    column: TerrainColumn<W::Material>,
    (elevation, asked): (i32, W::Material),
) -> MakerStroke {
    let surface = surface_at(config, elevation, asked);
    let is_same = elevation == column.elevation && surface == column.surface;
    if !is_same && world.edit_column(column.coord, elevation, surface) {
        MakerStroke::Terrain
    } else {
        MakerStroke::Nothing
    }
}

/// Does to `cell` what the tool of `brush` does, and says what changed.
pub fn apply_brush<W: EditableWorld>(
    world: &mut W,
    config: &MakerConfig<W::Material>,
    brush: &MakerBrush<W::Material>,
    cell: WorldCoord,
) -> MakerStroke {
    let Some(column) = world.column_at(cell) else {
        return MakerStroke::Nothing;
    };
    let level = column.elevation;
    let done = |changed: bool, what: MakerStroke| {
        if changed { what } else { MakerStroke::Nothing }
    };
    match brush.tool {
        MakerTool::Raise => {
            let raised = level.saturating_add(1).min(config.highest.max(level));
            change_ground(world, config, column, (raised, column.surface))
        }
        MakerTool::Lower => {
            let lowered = level.saturating_sub(1).max(config.lowest.min(level));
            change_ground(world, config, column, (lowered, column.surface))
        }
        MakerTool::Surface => {
            let to = (level_for(level, brush.surface), brush.surface);
            change_ground(world, config, column, to)
        }
        MakerTool::Tint => {
            let is_new = world.dressing().tint(cell) != Some(brush.tint);
            world.dressing_mut().set_tint(cell, Some(brush.tint));
            done(is_new, MakerStroke::Dressing)
        }
        MakerTool::Top => {
            let is_new = world.dressing().top(cell) != Some(brush.top);
            world.dressing_mut().set_top(cell, Some(brush.top));
            done(is_new, MakerStroke::Dressing)
        }
        MakerTool::Place => done(world.place(brush.blueprint, cell), MakerStroke::Entities),
        MakerTool::Erase => match world.anchor_at(cell) {
            Some(anchor) => done(world.erase(anchor), MakerStroke::Entities),
            None => done(world.dressing_mut().clear(cell), MakerStroke::Dressing),
        },
    }
}

#[cfg(test)]
#[path = "edit.test.rs"]
mod tests;
