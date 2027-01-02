# Blocks

The ground, block by block, with the artwork of your atlas. Roads join, stairs climb, a material blends into the one
beside it, and water gets its waves and its foam.

Describe your land with [`BlockWorld`](crate::blocks::BlockWorld), choose artwork with a
[`BlockSet`](crate::blocks::BlockSet) and queue the columns on screen:

```rust,no_run
use iso_engine::blocks::{BlockArt, BlockSet, BlockWorld, MaskArt, RoadArt, collect_blocks};
use iso_engine::macroquad::prelude::*;
use iso_engine::prelude::*;
use iso_engine::sprites::{SpriteAtlas, SpriteDraw};

struct Land {
    chunks: std::collections::HashMap<ChunkCoord, Vec<TerrainColumn>>,
}

impl BlockWorld for Land {
    type Material = BasicMaterial;

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn> {
        let columns = self.chunks.get(&to_chunk_coord(cell))?;
        columns.get(ChunkGrid::DEFAULT.index_of(cell)).copied()
    }
}

fn blocks(atlas: &SpriteAtlas) -> BlockSet<BasicMaterial> {
    let art = |source: &str| BlockArt::find(atlas, source);
    let each = |folder: &str| MaskArt::new(|mask| art(&format!("/{folder}/{mask}.png")));
    let mut set = BlockSet::new()
        .with_roads(RoadArt::new(each("road")))
        .with_blend(BasicMaterial::Cover, BasicMaterial::Shore, each("grass-to-sand"));
    for (material, source) in [
        (BasicMaterial::Cover, "/grass.png"),
        (BasicMaterial::Shore, "/sand.png"),
        (BasicMaterial::Road, "/road/0.png"),
    ] {
        if let Some(art) = art(source) {
            set = set.with_plain(material, art);
        }
    }
    set
}

/// Each frame, before `draw_sorted`.
fn queue(land: &Land, set: &BlockSet<BasicMaterial>, shown: &[ChunkCoord], view: ProjectionConfig, out: &mut Vec<SpriteDraw>) {
    let screen = (f64::from(screen_width()), f64::from(screen_height()));
    for columns in shown.iter().filter_map(|chunk| land.chunks.get(chunk)) {
        collect_blocks(land, set, columns, view, screen, out);
    }
}
```

The `blocks` example has every kind of block on a small island.

Draw the ground in the same queue as everything else. What stands in front then hides what is behind, shadows included.

## The artwork of a block

One sprite: the top of a cell and its two sides, one block high. Its `ink` says where it goes around the middle of the
cell **at the bottom of the block**, in widths of a tile. A column is drawn from the lowest block that shows, so a cliff is
a stack of these.

Leave the colour of the edges around them with no opacity, instead of black, or smoothing draws a dark line between cells.

## Choosing it

| With | What it is for | Its mask |
| --- | --- | --- |
| `with_plain` | Any block. Every material needs one, or it is not drawn | |
| `with_roads` | Roads one or two cells wide, and where they meet | Sides with road: `1` is +x, `2` +y, `4` −x, `8` −y |
| `with_stairs` | Stairs, by the side they climb towards | |
| `with_blend` | A material that gives way to a softer one at its corners | Corners that touch it: `1` is +x −y, `2` +x +y, `4` −x +y, `8` −x −y |
| `with_road_patches` | A material that spills over the edge of a road | The same corners |

Corners only count neighbours at the same level. If two blends fit, the one on more corners wins, and the first one
on a tie. What the atlas lacks falls back to the plain block.

## A look of your own

Implement [`BlockLook`](crate::blocks::BlockLook) to tint each cell, or to change artwork with the place. Lean on a set
for the rest:

```rust
use iso_engine::blocks::{BlockArt, BlockLook, BlockPick, BlockPlace, BlockSet, BlockWorld};
use iso_engine::macroquad::prelude::{Color, WHITE};
use iso_engine::prelude::*;
use iso_engine::terrain::{CellPicker, TintZones, tint_channels};

struct Meadow {
    set: BlockSet<BasicMaterial>,
    flowers: Option<CellPicker>,
    flower_art: Vec<BlockArt>,
    tints: Option<TintZones>,
}

impl BlockLook for Meadow {
    type Material = BasicMaterial;

    fn pick<W: BlockWorld<Material = BasicMaterial>>(&self, place: &BlockPlace<'_, W>) -> Option<BlockPick<BasicMaterial>> {
        let pick = self.set.pick(place)?;
        if !place.on_top || place.material != BasicMaterial::Cover || pick.blend.is_some() {
            return Some(pick);
        }
        let WorldCoord { x, y } = place.cell();
        let flowers = self.flowers.as_ref().and_then(|flowers| flowers.pick(x, y));
        Some(flowers.and_then(|kind| self.flower_art.get(kind)).map_or(pick, |art| (*art).into()))
    }

    fn tint(&self, material: BasicMaterial, cell: WorldCoord) -> Color {
        match &self.tints {
            Some(tints) if material == BasicMaterial::Cover => {
                let (red, green, blue) = tint_channels(tints.at(cell.x, cell.y));
                Color::new(red, green, blue, 1.0)
            }
            _ => WHITE,
        }
    }

    fn reach(&self) -> (f64, f64) {
        self.set.reach()
    }
}
```

Cells that were dressed by hand in an [editor](crate::maker) have their colour and their top in `place.dressing()`. Read the top in
`pick`, and answer the colour in `tint_dressed`.

A blended block takes part of the tint of the material it gives way to, so that tints meet without a seam.

## Water

Return a [`WaterCell`](crate::water::WaterCell) from `water_at` and the top of that cell is painted by the
[scene shader](crate::scene), with foam near the shore and up the banks behind it. The blocks that the water in front
covers are left out.

## Configuration

`BlockConfig`, given to `collect_blocks_with`, has the layers, how far down a cliff is drawn, the foam and how much of a
tint a blend takes.
