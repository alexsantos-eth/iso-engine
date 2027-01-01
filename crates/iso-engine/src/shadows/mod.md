# Shadows

The shadows of everything that stands: on the ground, down its steps, on the stairs and on each other. They are baked
once for each chunk and kept, so a full forest costs a frame little more than an empty field. What moves gets
shadows too, worked out as it goes.

```rust,no_run
use iso_engine::lighting::{BoxMetrics, PhaseLight, ShadowVolumes};
use iso_engine::macroquad::prelude::*;
use iso_engine::prelude::*;
use iso_engine::scene::{SceneConfig, SceneMaterial};
use iso_engine::shadows::{BakedShadows, ShadowWorld, SilhouetteMasks, StandingSprite};
use iso_engine::sprites::SpriteDraw;

struct Tree {
    cell: WorldCoord,
    level: f64,
}

struct Forest {
    chunks: std::collections::HashMap<ChunkCoord, (Vec<TerrainColumn>, Vec<Tree>)>,
}

impl ShadowWorld for Forest {
    type Material = BasicMaterial;

    fn columns(&self, chunk: ChunkCoord) -> Option<&[TerrainColumn]> {
        Some(&self.chunks.get(&chunk)?.0)
    }

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn> {
        let (columns, _) = self.chunks.get(&to_chunk_coord(cell))?;
        columns.get(ChunkGrid::DEFAULT.index_of(cell)).copied()
    }

    fn standing(&self, chunk: ChunkCoord) -> impl Iterator<Item = StandingSprite<'_>> {
        let trees = self.chunks.get(&chunk).map(|(_, trees)| trees);
        trees.into_iter().flatten().map(|tree| StandingSprite {
            source: "/tree.png",
            cell: tree.cell,
            footprint: Footprint::default(),
            elevation: tree.level,
        })
    }
}

fn load(masks: SilhouetteMasks, volumes: ShadowVolumes, sun: PhaseLight) -> (BakedShadows, Option<SceneMaterial>) {
    let metrics = BoxMetrics { tile_width: 64.0, box_height: 32.0 };
    let shadows = BakedShadows::new(masks, volumes, metrics, sun);
    let scene = SceneMaterial::load(SceneConfig::DEFAULT, shadows.texture()).ok();
    (shadows, scene)
}

/// Each frame, before `draw_sorted`.
fn queue(shadows: &mut BakedShadows, forest: &Forest, shown: &[ChunkCoord], view: ProjectionConfig, out: &mut Vec<SpriteDraw>) {
    shadows.update(forest, shown, get_frame_time());
    for &chunk in shown {
        shadows.collect_ground(chunk, forest.columns(chunk).unwrap_or_default(), view, out);
        shadows.collect_faces(chunk, view, out);
    }
}
```

The `shadows` example has all of this, with a sun that moves and trees that can be felled.

## What casts

`SilhouetteMasks` reads the outline of every sprite from the first page of your atlas. With that alone, each
[`StandingSprite`](crate::shadows::StandingSprite) lays its own drawing on the ground.

A `ShadowVolume` does better, because it knows the sprite's back: give [`ShadowVolumes`](crate::lighting::ShadowVolumes)
one for each artwork that has it.

The `BoxMetrics` are those of the sprites as they are drawn without zoom. Zooming does not change a bake.

## Where shadows fall

| On | Draw with |
| --- | --- |
| The ground of a chunk | `collect_ground` |
| The exposed sides of its steps | `collect_faces` |
| What stands in it | `shade_on`, given to [`SpriteDraw::shaded`](crate::sprites::SpriteDraw::shaded) |
| Its stairs, if `ShadowWorld::stairs_source` names their artwork | `shade_on_stairs` |
| Something that moves | `shade_moving`, with what `receiver_of` returns |

Shadows measure a cell from its corner: column 3 spans 3 to 4, and the feet of who stands in its middle are at 3.5. If
you draw it centred on 3, give these methods a projection half a tile lower, as the example does.

Queue the ground too, with [`ground_key`](crate::scene_order::ground_key) and a lower layer than the shadows. If you
paint all of it first, the shadows on the low ground behind a rise show through the rise.

The shadows on the ground need the [scene shader](crate::scene), which reads them from `texture`.

## Keeping them true

- **Every frame**, call `update` with the chunks on screen. It bakes for two milliseconds at most and goes on in the
  next frame. `settled` says when nothing is left, which is when a loading screen may go.
- **The sun moves**: `set_light` bakes everything again, and the new shadows ease in. Move it in steps, such as the phases
  of a [day](crate::time), and not in every frame.
- **Something leaves**: `erase` with the cells it could shade. Only those are baked again.
- **Something is added**: `forget` its chunk.
- **A chunk loads or unloads**: nothing to do. Its neighbours notice.

The atlas has room for nine chunks. Only as many of those you pass get shadows, so raise `slots_across` if your
camera sees more.

## Who moves

`push_silhouette_shadow` lays the drawing of a body on the ground, cell by cell, over steps and behind walls. Inside a
baked shadow it only adds the darkness that is missing, so two shadows never make a darker one.
[`round_shadow`](crate::lighting::round_shadow) is the cheaper choice: a soft spot under the feet.

## Fires

`plan_fires` takes the fires and what stands near them, and chooses the shadows worth drawing; `collect_fires` queues
them. Casters need a volume, which `volume_of` finds.

## Configuration

`BakedShadowConfig`, given to `BakedShadows::with_config`, has the size and detail of the maps, the budget of a frame
and how shadows ease in. `ground` and `rays` are the look of the [bake](crate::lighting), `steps` how the work is cut
and `fire` the shadows of fires. `SilhouetteStyle` is the shadow of who moves.

```rust
use iso_engine::shadows::BakedShadowConfig;

const SOFT_AND_LIGHT: BakedShadowConfig = BakedShadowConfig {
    pixels_per_tile: 24,
    budget_ms: 1.0,
    slots_across: 4,
    ..BakedShadowConfig::DEFAULT
};
assert_eq!(SOFT_AND_LIGHT.chunks(), 16);
```

Keep the atlas at 4096 texels or less, the most that every phone and browser takes. It measures
`slots_across * (chunk size + 2 * margin) * pixels_per_tile`, and `fire.slot_texels` more down.
