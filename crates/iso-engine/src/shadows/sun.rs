use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use iso_engine_core::grid::ChunkCoord;
use iso_engine_core::lighting::{
    CasterShapes, GroundBake, HeightField, MapArea, PhaseLight, ShadeGrid, ShadeLatticeSpec,
    ShadowCaster, ShadowMap, ShadowPoint, ShadowReceiver, ShadowStamp, shade_grid, shaded_at,
    volume_stamp,
};

use super::casters::Shapes;
use super::world::level_at;
use super::{BakedShadowConfig, ShadowWorld};

/// The sun and everything that stands in its way: what works out each kind of shadow.
pub(super) struct Sun {
    config: BakedShadowConfig,
    pub(super) shapes: Shapes,
    light: PhaseLight,
    /// The shadow of each volume under this light, laid the first time it is needed.
    stamps: RefCell<HashMap<u32, Rc<ShadowStamp>>>,
}

impl Sun {
    pub(super) fn new(config: BakedShadowConfig, shapes: Shapes, light: PhaseLight) -> Self {
        Self {
            config,
            shapes,
            light,
            stamps: RefCell::new(HashMap::new()),
        }
    }

    pub(super) fn light(&self) -> PhaseLight {
        self.light
    }

    pub(super) fn move_to(&mut self, light: PhaseLight) {
        self.light = light;
        self.stamps.borrow_mut().clear();
    }

    /// What stands in `chunk`, as casters.
    pub(super) fn casters_in<W: ShadowWorld>(
        &self,
        world: &W,
        chunk: ChunkCoord,
    ) -> Vec<ShadowCaster> {
        world
            .standing(chunk)
            .flat_map(|sprite| self.shapes.casters_of(&sprite))
            .collect()
    }

    /// The heights that can shade `area`.
    pub(super) fn heights<W: ShadowWorld>(&self, world: &W, area: MapArea) -> HeightField {
        HeightField::with_config(self.config.rays, area, |x, y| level_at(world, x, y))
    }

    /// A bake of the ground under `map`, with nothing laid yet.
    pub(super) fn ground_bake<W: ShadowWorld>(&self, world: &W, map: &ShadowMap) -> GroundBake {
        GroundBake::with_config(self.config.ground, map, &|x, y| level_at(world, x, y))
    }

    /// Lays one more piece of `bake` in `map`, and says whether there is more.
    pub(super) fn lay(
        &self,
        map: &mut ShadowMap,
        bake: &mut GroundBake,
        casters: &[ShadowCaster],
        ground: &HeightField,
    ) -> bool {
        bake.step(
            map,
            casters,
            Some(ground),
            &self.light.shadow,
            self.shapes.metrics,
            CasterShapes {
                silhouette_of: &|index| self.shapes.masks.silhouette_of(index),
                stamp_of: &|index| self.stamp(index),
            },
        )
    }

    fn stamp(&self, volume: u32) -> Option<Rc<ShadowStamp>> {
        if let Some(stamp) = self.stamps.borrow().get(&volume) {
            return Some(Rc::clone(stamp));
        }
        let stamp = Rc::new(volume_stamp(
            self.shapes.volumes.get(volume)?,
            &self.light.shadow,
            self.shapes.metrics,
            self.config.pixels_per_tile,
        ));
        self.stamps.borrow_mut().insert(volume, Rc::clone(&stamp));
        Some(stamp)
    }

    /// The shadows that fall on `receiver`, divided in `parts`, or `None` if none do.
    pub(super) fn shade(
        &self,
        receiver: &ShadowReceiver,
        casters: &[ShadowCaster],
        ground: &HeightField,
        parts: (u32, u32),
    ) -> Option<ShadeGrid> {
        shade_grid(
            receiver,
            casters,
            &self.light.shadow,
            self.shapes.metrics,
            &|index| self.shapes.masks.silhouette_of(index),
            Some(ground),
            ShadeLatticeSpec {
                opacity: self.light.opacity(),
                columns: parts.0,
                rows: parts.1,
            },
        )
    }

    /// How much of a point of the world is in shadow, from 0 to 1, whatever the strength of the light.
    pub(super) fn cover(
        &self,
        point: ShadowPoint,
        casters: &[ShadowCaster],
        ground: &HeightField,
    ) -> f64 {
        shaded_at(
            point,
            casters,
            &self.light.shadow,
            self.shapes.metrics.tile_width,
            self.shapes.metrics.box_height,
            &|index| self.shapes.masks.silhouette_of(index),
            Some(ground),
        )
    }
}

#[cfg(test)]
#[path = "sun.test.rs"]
mod tests;
