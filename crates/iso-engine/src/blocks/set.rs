use iso_engine_core::grid::WorldCoord;
use iso_engine_core::terrain::{Material, MaterialKind};

use super::{Blend, BlockArt, BlockLook, BlockPick, BlockPlace, BlockWorld, RoadShape};

/// Artwork for each of the sixteen ways four sides or corners can be taken.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaskArt([Option<BlockArt>; 16]);

impl MaskArt {
    /// None at all.
    pub const EMPTY: Self = Self([None; 16]);

    /// What `art` answers for each mask.
    pub fn new(art: impl Fn(u8) -> Option<BlockArt>) -> Self {
        Self(std::array::from_fn(|mask| art(mask as u8)))
    }

    /// The artwork of `mask`, of which only the low four bits count.
    pub fn get(&self, mask: u8) -> Option<BlockArt> {
        self.0[usize::from(mask & 0b1111)]
    }
}

/// The artwork of a road.
#[derive(Clone, Debug, PartialEq)]
pub struct RoadArt {
    /// Roads one cell wide, by the sides they join.
    pub narrow: MaskArt,
    /// Roads two cells wide, by the sides they join. What it lacks is drawn narrow.
    pub wide: MaskArt,
    tapers: Vec<((u8, u8), BlockArt)>,
}

impl RoadArt {
    /// Roads one cell wide, which also draw the wider ones.
    pub fn new(narrow: MaskArt) -> Self {
        Self {
            narrow,
            wide: MaskArt::EMPTY,
            tapers: Vec::new(),
        }
    }

    /// Adds roads two cells wide.
    pub fn with_wide(mut self, wide: MaskArt) -> Self {
        self.wide = wide;
        self
    }

    /// Adds the cells where a wide road meets a narrow one: `(wide sides, narrow sides)` and their artwork.
    pub fn with_tapers(mut self, tapers: impl IntoIterator<Item = ((u8, u8), BlockArt)>) -> Self {
        self.tapers.extend(tapers);
        self
    }

    /// The artwork of a cell of road, or the nearest there is.
    pub fn pick(&self, shape: RoadShape) -> Option<BlockArt> {
        let sides = shape.sides & 0b1111;
        if !shape.wide {
            return self.narrow.get(sides);
        }
        let joint = (sides & !shape.narrow, shape.narrow);
        self.tapers
            .iter()
            .find(|(of, _)| shape.narrow != 0 && *of == joint)
            .map(|(_, art)| *art)
            .or_else(|| self.wide.get(sides))
            .or_else(|| self.narrow.get(sides))
    }
}

/// The artwork of every block of a game, and the rules to choose it.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockSet<M> {
    plain: Vec<(M, BlockArt)>,
    roads: Option<RoadArt>,
    stairs: Vec<(WorldCoord, BlockArt)>,
    blends: Vec<(M, M, MaskArt)>,
    patches: Option<(M, MaskArt)>,
}

impl<M> Default for BlockSet<M> {
    fn default() -> Self {
        Self {
            plain: Vec::new(),
            roads: None,
            stairs: Vec::new(),
            blends: Vec::new(),
            patches: None,
        }
    }
}

impl<M: Material> BlockSet<M> {
    /// A set that draws nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// The plain block of a material: every one needs it, and it stands in for any other artwork that is missing.
    pub fn with_plain(mut self, material: M, art: BlockArt) -> Self {
        self.plain.retain(|(of, _)| *of != material);
        self.plain.push((material, art));
        self
    }

    /// The artwork of roads, by how they join.
    pub fn with_roads(mut self, roads: RoadArt) -> Self {
        self.roads = Some(roads);
        self
    }

    /// Stairs that climb towards `side`, one step along x or y.
    pub fn with_stairs(mut self, side: WorldCoord, art: BlockArt) -> Self {
        self.stairs.push((side, art));
        self
    }

    /// Blocks of `host` whose corners in the mask give way to `fringe`. The fringe on more corners wins.
    pub fn with_blend(mut self, host: M, fringe: M, art: MaskArt) -> Self {
        self.blends.push((host, fringe, art));
        self
    }

    /// Patches of `material` laid on the corners of a road that touch it.
    pub fn with_road_patches(mut self, material: M, art: MaskArt) -> Self {
        self.patches = Some((material, art));
        self
    }

    /// The plain block of `material`.
    pub fn plain(&self, material: M) -> Option<BlockArt> {
        let (_, art) = self.plain.iter().find(|(of, _)| *of == material)?;
        Some(*art)
    }

    /// The stairs on top of `place`, if they climb a side this set has.
    pub fn stairs<W: BlockWorld<Material = M>>(
        &self,
        place: &BlockPlace<'_, W>,
    ) -> Option<BlockArt> {
        let side = place.climbs()?;
        let (_, art) = self.stairs.iter().find(|(of, _)| *of == side)?;
        Some(*art)
    }

    /// The road on top of `place`.
    pub fn road<W: BlockWorld<Material = M>>(&self, place: &BlockPlace<'_, W>) -> Option<BlockArt> {
        self.roads.as_ref()?.pick(place.road())
    }

    /// The patch laid over the road on top of `place`.
    pub fn road_patch<W: BlockWorld<Material = M>>(
        &self,
        place: &BlockPlace<'_, W>,
    ) -> Option<(BlockArt, M)> {
        let (material, art) = self.patches.as_ref()?;
        let corners = place.corners_touching(*material);
        Some((
            (corners != 0).then(|| art.get(corners)).flatten()?,
            *material,
        ))
    }

    /// The block that blends the top of `place` into the softer material around it, if one touches.
    pub fn blend<W: BlockWorld<Material = M>>(
        &self,
        place: &BlockPlace<'_, W>,
    ) -> Option<BlockPick<M>> {
        let mut widest = 0;
        let mut found = None;
        for (host, fringe, art) in &self.blends {
            if *host != place.material {
                continue;
            }
            let mask = place.corners_touching(*fringe);
            let corners = mask.count_ones();
            if corners > widest {
                widest = corners;
                found = art.get(mask).map(|art| (art, *fringe));
            }
        }
        let (art, fringe) = found?;
        Some(BlockPick {
            art,
            blend: Some(Blend {
                fringe,
                corners: widest,
            }),
            patch: None,
        })
    }
}

impl<M: Material> BlockLook for BlockSet<M> {
    type Material = M;

    fn pick<W: BlockWorld<Material = M>>(&self, place: &BlockPlace<'_, W>) -> Option<BlockPick<M>> {
        let plain = BlockPick::from(self.plain(place.material)?);
        if !place.on_top {
            return Some(plain);
        }
        Some(match place.material.kind() {
            MaterialKind::Stairs => self.stairs(place).map_or(plain, BlockPick::from),
            MaterialKind::Road => BlockPick {
                patch: self.road_patch(place),
                ..self.road(place).map_or(plain, BlockPick::from)
            },
            _ => self.blend(place).unwrap_or(plain),
        })
    }

    fn reach(&self) -> (f64, f64) {
        self.plain
            .iter()
            .fold((0.0f64, 0.0f64), |(up, down), (_, art)| {
                (up.max(-art.ink.y), down.max(art.ink.y + art.ink.height))
            })
    }
}

#[cfg(test)]
#[path = "set.test.rs"]
mod tests;
