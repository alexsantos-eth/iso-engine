# Lighting

Shadows computed as plain data: coverage maps, horizons and lattices that a renderer uploads or tints with. Nothing
here touches the GPU, so all of it is tested without a window.

```rust
use iso_engine_core::lighting::{BoxMetrics, HeightField, ShadowProjection};

let sun = ShadowProjection { dir_x: -1.0, dir_y: 0.0, stretch: 1.5, alpha: 0.35 };
let metrics = BoxMetrics { tile_width: 64.0, box_height: 32.0 };
let ground = HeightField::new(0, 0, 10, 2, |x, _| Some(if x == 5 { 4.0 } else { 0.0 }));

let shaded = |x: f64| ground.horizon(x, 1.5, &sun, metrics.box_height, metrics.tile_width).coverage(0.0);
assert!(shaded(4.5) > 0.0, "behind the wall");
assert_eq!(shaded(8.5), 0.0, "on its sunny side");
```

## Kinds of shadow

- **Ground bake.** `GroundBake` lays the shadows of casters and of the terrain itself on a `ShadowMap` for one chunk.
  It works in small pieces: call `step` until your time budget for the frame runs out. `bake_ground_shadows` does it
  in one go.
- **Patches.** When something is removed, `patch_of` and `copy_patch` rebake only the columns it could shade.
- **Volumes.** `ShadowVolume` gives an entity a solid shape. `volume_stamp` turns it into a shadow once per light, which
  every chunk then copies.
- **Received shadows.** `shade_grid` says how dark each corner of a lattice over an upright sprite is.
- **Faces.** `terrain_faces` lists the sides of the blocks that show over a lower neighbour, each a `TerrainFace` with its
  material, for `shade_grid` to shade.
- **Soft spots.** `cast_pieces` is the round shadow under a moving body: an ellipse, sheared away from the light and cut
  to the tops of the cells at its level, which `ground_diamonds` finds.
- **Phases.** `PhaseLight` is the sun of one phase of the [day](crate::time) and how strongly its shadows read.
- **Fires.** `fire_projection` and `fire_shadow_strength` do for a point light what `ShadowProjection` does for the sun.

## Configuration

| Type | Sets | Used by |
| --- | --- | --- |
| `GroundBakeConfig` | Softness of the shadow edge, sampling and work per step | `GroundBake::with_config` |
| `GroundRayConfig` | How far terrain casts shadows and how their edge softens | `HeightField::with_config` |
| `FireShadowConfig` | Reach, length and falloff of the shadows of a fire | its own `projection` and `strength` |
| `ShadeLatticeSpec` | Resolution and darkness of received shadows | `shade_grid` |
| `ShadowProjection` | Direction, length and darkness of the sun | everything |

The map's resolution is an argument of `ShadowMap::new`. Its margin defaults to `SHADOW_MAP_MARGIN`; use
`chunk_map_area_with` and `patch_of_with` for another one, or for chunks of another size. Keep the margin at least as
wide as the blur.
