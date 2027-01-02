# Configuration

The engine works with its defaults, and lets a game change them. Each system has a configuration type:

- `DEFAULT` holds the engine's values, usable in constants;
- `Default::default()` returns the same;
- the short functions, such as `HeightField::new`, use the defaults;
- their `with_config` or `_with` versions take yours.

Write only what you change:

```rust
use iso_engine::scene_order::{OcclusionConfig, OcclusionFades};

const OCCLUSION: OcclusionConfig = OcclusionConfig {
    fade_ms: 80.0,
    ..OcclusionConfig::DEFAULT
};
let fades = OcclusionFades::with_config(OCCLUSION);
```

## Defaults

### The whole engine — `game::EngineConfig`

Use: `Engine::new(config, world)`. Most of its fields are the configuration of a system, which has its own table below.

| Field | Default | Meaning |
| --- | ---: | --- |
| `tile` | 64 × 32, 20 | Pixels of a tile and of a block of height, at a zoom of 1 |
| `time` | 50 ms steps | `simulation::StepperOptions` |
| `camera`, `land`, `layers` | | The next three tables |
| `blocks` | | `blocks::BlockConfig` |
| `scene` | | `scene::SceneConfig`; its `lights` are always those of `grade` |
| `water_level` | −1 | Level of the water, in blocks |
| `wake` | | `water::WakeConfig` |
| `reflections` | | `reflections::ReflectionStyle` |
| `wind` | | `wind::WindConfig` |
| `lamps` | | `lights::LampConfig` |
| `hearing` | | `sound::HearingConfig` |
| `shadows` | | `shadows::BakedShadowConfig`; its `grid` is always that of `land.stream` |
| `silhouettes` | | `shadows::SilhouetteStyle` |
| `occlusion` | | `scene_order::OcclusionConfig` |
| `ghosts` | | `game::GhostStyle` |
| `grade` | | `presentation::GradeConfig` |
| `grade_seconds` | 0.6 | Seconds the light takes to change from one moment to the next |
| `depth_of_field` | on | Whether what is far from the player is blurred |
| `background` | dark blue | Colour where there is no world |

### The camera of a game — `game::CameraConfig`

| Field | Default | Meaning |
| --- | ---: | --- |
| `zoom` | 1 | Zoom at the start |
| `limits` | 0.5 to 2, no bounds | `camera::CameraLimits` |
| `follow_half_life_ms` | 90 | Milliseconds to cover half the way to who it follows |
| `focus` | | `camera::FocusConfig` |
| `rise`, `drop` | 10, 4 | Blocks over and under the level 0 that there may be something |

### The world of a game — `game::LandConfig`

| Field | Default | Meaning |
| --- | ---: | --- |
| `stream` | | `world::StreamConfig` |
| `shore` | | `water::ShoreConfig` |
| `entity_reach` | 4 | Cells from its anchor that the largest entity reaches |
| `placing_ms` | 2 | Milliseconds of a frame for placing entities, in a browser |
| `shadow_reach` | 8 | Cells around a change whose shadows are made again |

### What is over what — `game::LayerConfig`

| Field | Default | Meaning |
| --- | ---: | --- |
| `entities`, `actors` | 3, 3 | Layer of their cell they are drawn in |
| `bleed` | 0.5 | Pixels that the parts of a long entity overlap |

### Terrain — `terrain::TerrainConfig`

Use: `TerrainGenerator::new(config)`, which rejects invalid values.

| Field | Default | Meaning |
| --- | ---: | --- |
| `seed` | 937516841 | The landscape |
| `min_elevation`, `max_elevation` | −3, 4 | Range of the top of a column; below 0 is water |
| `height_scale` | 48 | Columns between hills |
| `detail_scale` | 16 | Columns between the small bumps |
| `detail_weight` | 0.24 | Share of the height that comes from the bumps |
| `ground_threshold` | 0.74 | Higher means fewer patches of bare ground |
| `ground_scale` | 12 | Size of those patches, in columns |
| `water_level` | −1 | Elevation of all water |

### Materials — `terrain::LandSurfaces`, `terrain::RoadSurfaces`

Use: `TerrainGenerator::with_surfaces`, `connect_roads_with`, `pave_with`, `place_stairs_with`. Any type that implements
`terrain::Material` will do; the defaults are those of `terrain::BasicMaterial`.

| Field | Default | Meaning |
| --- | --- | --- |
| `water`, `shore` | `Water`, `Shore` | Below and at elevation 0 |
| `bare`, `cover` | `Bare`, `Cover` | Bare patches, and all other land |
| `road`, `stairs` | `Road`, `Stairs` | Level road, and where it climbs |

### Day — `time::DayCycle`

Use: `DayCycle::new(phases, first_tick, first_minute)`, which rejects phases that do not add up to 24 hours.

| Value | Default | Meaning |
| --- | --- | --- |
| `phases` | day, night | Name, ticks and clock minutes of each phase |
| day | 19,500 ticks, 15 hours | From 6:00 to 21:00 |
| night | 4,500 ticks, 9 hours | From 21:00 to 6:00 |
| `first_tick` | 6,000 | Tick of the day the first phase starts at |
| `first_minute` | 360 | What the clock shows then |

`WorldClock::default()` starts at tick 6,000; `WorldClock::new` starts anywhere.

### Surface variants — `terrain::VariantConfig`

Use: `VariantPicker::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `patch_scale` | 6 | Size of a clump, in columns |
| `patch_detail` | 0.35 | Roughness of its edge |
| `kind_scale` | 24 | Size of a zone where clumps are of one kind |
| `patch_fill` | 0.7 | Share of a clump that shows the variant |

### Simulation — `simulation::StepperOptions`

Use: `FixedStepper::new(options)`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `step_ms` | 50 | Length of a step, 20 per second |
| `max_frame_ms` | 250 | Longest frame taken in |
| `time_scale` | 1 | Speed of time |

### Camera

| Value | Default | How to change it |
| --- | ---: | --- |
| Follow half-life | 90 ms | Last argument of `follow_camera` |
| Zoom and ground limits | none | `CameraLimits`, always yours |
| `ChunkViewConfig::rise` | 10 blocks | `visible_chunks_with` |
| `ChunkViewConfig::drop` | 4 blocks | `visible_chunks_with` |
| `ChunkViewConfig::grid` | 32 columns a side | `visible_chunks_with` |

### Camera height — `camera::FocusConfig`

Use: `CameraFocus::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `rise_ms_per_block` | 600 | Time to rise one block onto a higher top |
| `rise_share` | 0.7 | Share of that time it is moving |
| `smooth_ms` | 65 | Time the level shown takes to settle; 0 turns it off |
| `snap`, `snap_speed` | 0.002, 0.05 | Blocks and blocks per second under which it settles |

### Occlusion — `scene_order::OcclusionConfig`

Use: `OcclusionFades::with_config`, `CoverMask::from_alpha_with`, `hidden_by_with`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `fade_ms` | 200 | Length of the fade, each way |
| `opacity` | 0.4 | What remains of a sprite that hides the subject |
| `min_cover` | 0.2 | Share of the subject that must be covered |
| `mask_cells` | 24 | Resolution of a cover mask, per side |
| `probes` | (6, 10) | Points of the subject that are tested |

### Shadows of the world — `shadows::BakedShadowConfig`

Use: `BakedShadows::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `grid` | 32 | Tiles along the side of a chunk |
| `pixels_per_tile` | 36 | Detail of the shadows on the ground |
| `margin` | 1 | Tiles a map reaches past its chunk |
| `slots_across` | 3 | Maps along each side of the atlas: 9 chunks on screen |
| `budget_ms` | 2 | Milliseconds of work per frame |
| `steps` | `BakeSteps::DEFAULT` | Work in each piece: 204 rows, 128 columns, 16 sprites, 8 faces |
| `fade_seconds` | 0.6 | How long shadows take to appear when the sun has moved |
| `layer` | 1 | Layer of the cell they are drawn in |
| `ground`, `rays` | their defaults | The two tables below |
| `face_depth`, `face_parts` | 10, 3 | Blocks down the side of a step that are shaded, and its parts |
| `standing_parts`, `moving_parts` | (6, 10), (8, 16) | Parts of a sprite that receives shadows, across and down |
| `fire` | `CastFireConfig::DEFAULT` | The next table |

### Shadows from fires — `shadows::CastFireConfig`

Use: `BakedShadowConfig::fire`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `reach` | its defaults | [`FireShadowConfig`](#fire-shadows--lightingfireshadowconfig) |
| `pixels_per_tile`, `slot_texels` | 24, 256 | Detail of a shadow and its room in the atlas |
| `opacity`, `faintest` | 0.7, 0.02 | The darkest one, and the strength under which none is drawn |
| `fade_seconds` | 0.6 | How long one takes to appear |
| `soften_texels` | 1 | Blur of its edge |
| `kept` | 256 | Shadows kept to be used again |

No shadow of a fire is drawn if the atlas is narrower than `slot_texels`.

### Shadows of who moves — `shadows::SilhouetteStyle`

Use: an argument of `push_silhouette_shadow`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `pieces.ray_step`, `pieces.ray_slack` | 0.25, 0.05 | Tiles between looks towards the sun, and blocks a column must stand over its light |
| `pieces.level_margin` | 3 | Tiles around the shadow where other levels are looked for |
| `strength` | 1.1 | Darkness next to a baked shadow |
| `air_fade`, `high` | 0.5, 3 | Darkness lost at that many blocks over the ground |
| `soften`, `soften_share` | 0.012, 4 | Softness of the edge in tiles, and how faint its copies are |
| `layer` | 1 | Layer of the cell it is drawn in |

`SilhouetteMasks::with_scale` sets the detail of the outlines that cast; `MASK_SCALE` is 4 pixels of the atlas.

### Round shadows — `lighting::RoundShadowConfig`

Use: its `shadow` method.

| Field | Default | Meaning |
| --- | ---: | --- |
| `size`, `shrink` | (0.3, 0.125), (0.1, 0.04) | Width and height in tiles, and what they lose high up |
| `alpha`, `alpha_fade` | 0.28, 0.14 | Darkness on the ground, and what it loses high up |
| `reference` | 0.34 | Opacity of the light that gives exactly `alpha` |
| `high` | 3 | Blocks over the ground that count as high up |
| `stretch` | 0.3 | Share of the stretch of the sun's shadows |

### Baked shadows — `lighting::GroundBakeConfig`

Use: `GroundBake::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `blur_texels` | 1 | Softness of the edge |
| `samples_per_tile` | 3 | Detail of the terrain's own shadow; must divide the texels per tile |
| `horizon_rows`, `terrain_rows` | 8, 4 | Work per step |
| `blur_across_rows`, `blur_down_rows` | 128, 64 | Work per step |

The map has 36 texels per tile (`ShadowMap::new`) and a margin of 1 tile around a chunk of 32
(`chunk_map_area_with`, `patch_of_with`).

### Terrain shadows — `lighting::GroundRayConfig`

Use: `HeightField::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `reach` | 12 | Tiles searched towards the sun |
| `surface_bias` | 0.04 | Blocks under the horizon before a surface is shaded |
| `edge_width` | 0.1 | Softness next to the occluder, in blocks |
| `edge_growth` | 0.02 | Extra softness per tile of distance |

### Fire shadows — `lighting::FireShadowConfig`

Use: its `projection` and `strength` methods.

| Field | Default | Meaning |
| --- | ---: | --- |
| `reach` | 3.6 | Tiles the light reaches |
| `min_distance` | 0.7 | Closest a caster counts as, in tiles |
| `length`, `softening` | 2.2, 0.6 | Shadow length is `length / (distance + softening)` |
| `min_stretch`, `max_stretch` | 0.35, 1.5 | Limits of that length |
| `angle_step`, `stretch_step` | 0.052, 0.1 | Rounding, so that shadows can be reused |
| `falloff` | 1.8 | Higher keeps it dark for longer |

### Received shadows — `lighting::ShadeLatticeSpec`

An argument of `shade_grid`. `SHADE_COLUMNS` (8) and `SHADE_ROWS` (16) are good values for its resolution.

### Reflections — `water::ReflectionConfig`

Use: its `cells`, `piece`, `blur_radius` and `blur_taps` methods.

| Field | Default | Meaning |
| --- | ---: | --- |
| `max_cells` | 24 | Cells a reflection is followed |
| `min_piece_area` | 0.01 | Smallest piece drawn, in square pixels |
| `blur_at_surface` | 2.5 | Smear at the waterline, in pixels |
| `blur_per_pixel` | 0.11 | How much it grows with depth |
| `max_blur` | 22 | Widest smear, in pixels |
| `blur_spacing` | 4 | Distance between copies, in pixels |

### Reflections on screen — `reflections::ReflectionStyle`

Use: `push_reflection`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `smear` | `ReflectionConfig` | The table above |
| `tint` | pale blue | What it multiplies the artwork by; its alpha is how strong the reflection is |
| `layer` | 1 | Layer of a cell it is drawn in, under the foam |
| `reach` | 4 | Blocks under a sprite at which the water still shows it |

### Flight of particles — `particles::Flight`

Use: `Swarm::fly` or `Mote::fly`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `gravity` | 0 | Blocks per second squared they fall at; below zero, they rise |
| `drag` | 0 | Share of their speed the air takes in a second |
| `waver` | 0, 0 | How hard they waver along x and y, in columns per second |
| `waver_ms` | 500 | Milliseconds a waver takes to turn one radian |

### Wind — `wind::WindConfig`

Use: its `sway`, `push_at` and `gust_at` methods.

| Field | Default | Meaning |
| --- | ---: | --- |
| `strength` | 1.5 | Strength where nothing else says |
| `direction` | 0.74, 0.67 | Where it blows to, in columns |
| `gust` | 0.72, 0.28 | The middle of its force and how far gusts take it from there |
| `gust_ms` | 1800, 460 | Milliseconds a radian of the slow swell and of the quick chop take |
| `sway_gust`, `sway_gust_rate` | 0.3, 2.3 | Share of a sway in its second wave, and how much faster that wave is |

### Shore — `water::ShoreConfig`

Use: `ShoreField::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `reach` | 6 | Longest distance measured, in cells |
| `edge_cost`, `corner_cost` | 1, 1.414 | Cost of a straight and of a diagonal step |

### Biomes — `biomes::BiomeConfig`

Use: `WorldBiomes::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `region_scale` | 200 | About the width of a region, in columns |
| `region_detail` | 0 | Share of fine noise, which roughens the borders |
| `clusters` | `VariantConfig::DEFAULT` | How the species of a biome gather |

### Patches — `biomes::PatchConfig`

An argument of `Patches::new`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `scale` | 10 | About the width of a patch, in columns |
| `detail` | 0.35 | Share of fine noise, which roughens the edges |
| `share` | 0.16 | Share of the columns they cover |

### Settlements — `settlements::SettlementConfig`

Use: `WorldSettlements::new`. A world has none until you make one.

| Field | Default | Meaning |
| --- | ---: | --- |
| `spacing` | 46 | Side of a site in columns. Each has one settlement at most |
| `chance` | 0.9 | Share of the sites with one |
| `zones` | Six | The kinds of place in them: one for each role, with three blocks of buildings for each park |
| `musts` | None | What each of them has on a lot of its own |
| `start_rings` | 6 | How many sites away from the origin one to begin in is looked for |
| `start_inward` | 4 | Columns from the end of the road to where the player begins |

`layout` is a `SettlementLayout`:

| Field | Default | Meaning |
| --- | ---: | --- |
| `blocks` | 3 to 5 | Blocks to a side |
| `block`, `street` | 5, 1 | Side of a block and width of a street, in columns |
| `edge`, `exit` | 3, 6 | Width of the band around it, and how far its roads run out |
| `trim` | 0.35 | Share of its corner blocks that are missing |
| `front_park` | 0.5 | Share of the blocks nearest to the viewer that are parks |
| `lot`, `lots` | 2, 2 to 4 | Side of a lot, and how many a block has |
| `inner_lots` | `true` | Whether residential blocks have lots away from the street |
| `shapes` | 0.2, 0.1, 0.15, 0.12 | Share of the blocks with a corner less, with a side less, joined and cut in two |

`roads` is a `RoadNetwork`:

| Field | Default | Meaning |
| --- | ---: | --- |
| `joined` | `true` | Whether there are roads from each settlement to the next |
| `inset` | 10 | Columns a crossing keeps from the edges of a site without a settlement |
| `straight` | 2 | Columns a road goes straight on before it can turn |

### Wave function collapse — `wfc::WfcConfig`

Use: the `config` field of `WfcInput`. What grows, and how often, is in `WfcRules`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `same_kind_gap` | 1 | Cells kept free between two things of the same kind |
| `cluster_edge` | 0.12 | How softly a clump ends, in units of noise |
| `cells_per_step` | 16 | Cells decided in each `advance` |

### World — `world::StreamConfig`

Use: `ChunkManager::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `grid` | 32 | Columns along each side of a chunk, from `ChunkGrid::new` |
| `radii.load` | 1 | Chunks shown around each focus |
| `radii.prefetch` | 2 | Chunks made ahead of them |
| `radii.keep` | 3 | Chunks that are neither hidden nor offered for unloading |
| `discovered_per_tick` | 1 | Chunks made per tick |
| `shown_per_tick`, `hidden_per_tick` | 1, 1 | Chunks that appear and disappear per tick |

Entities are placed on threads. `ChunkManager::set_placement_budget` takes a `PlacementBudget`, with your clock and the
milliseconds of each tick, to place them on the caller's thread.

### Saves — `world::SaveFormat`

Use: its `save` and `parse` methods, and `ChunkArchive::snapshot_with`.

| Field | Default | Meaning |
| --- | --- | --- |
| `name` | `iso-engine-2` | Tells the saves of your game from any other file |
| `version` | 1 | Raise it when old saves can no longer be read |
| `grid` | 32 columns a side | The chunks of the world |

### Actors — `actors::WalkerConfig`

Use: its `spawn`, `jump` and `step` methods; `step_walker` uses the defaults. `grip` belongs to each material, or to
`Ground::grip_on`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `walk_speed`, `run_speed` | 3, 4 | Columns per second |
| `ground_accel`, `ground_brake` | 0.05, 0.03 | Columns per tick gained and lost each tick on the ground |
| `air_accel`, `air_brake` | 0.04, 0.025 | The same in the air |
| `corner_nudge` | 0.04 | Widest sideways step to clear a small corner |
| `body.radius`, `body.height` | 0.2, 0.6 | Half its side, in columns, and its height, in blocks |
| `body.max_climb` | 1 | Most blocks it goes up or down between two columns |
| `body.step_height` | 0.25 | Blocks it goes up without climbing |
| `body.climbs_ledges` | no | Whether it pulls itself up ledges; if not, it needs stairs or a jump |
| `body.wades` | no | Whether it walks into liquids; if not, the shore is a wall |
| `jump.height`, `jump.ticks` | 0.85, 10 | Blocks and ticks of a jump; they set the gravity too |
| `jump.cut` | 0.6 | Share of the take-off speed kept once the key is released |
| `jump.air_jumps` | 1 | Jumps in the air |
| `jump.buffer_ticks`, `jump.coyote_ticks` | 2, 2 | How early before landing and how late after an edge a press works |
| `jump.max_fall_speed` | 0.6 | Blocks per tick |
| `jump.takeoff_ticks`, `jump.landing_ticks` | 2, 3 | Length of those poses |
| `stairs.ticks`, `stairs.steps` | 16, 4 | Ticks of a flight and its treads |
| `stairs.reach`, `stairs.descent_share` | 0.95, 0.2 | How much of the block the way up crosses, and where the way down starts |
| `stairs.lift_share`, `stairs.hop` | 0.6, 0.08 | How each tread is taken |
| `stairs.align_share` | 0.4 | Share of the flight in which it moves to the middle |
| `ledge.ticks`, `ledge.rise_share`, `ledge.reach` | 12, 0.7, 0.25 | Ticks of a climb, the share that goes up and how far past the edge it ends |
| `bump.restitution` | 0.9 | Share of its speed it is thrown back with; 0 turns bumps off |
| `bump.min_impact`, `bump.max_push` | 0.06, 0.3 | Slowest bump and hardest push, in columns per tick |
| `bump.decay`, `bump.rest` | 0.5, 0.01 | How the push dies |
| `bump.cooldown_ticks` | 12 | Ticks before the next one |
| `rescue.drop` | 2 | Blocks under the last ground at which a fall ends there |
| `rescue.boxed_ticks` | 30 | Ticks trapped before it returns to where it jumped |

### Creatures — `creatures::WanderConfig`

Use: the `wander` method of your `Species`. A single creature can have another with `Creature::with_wander`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `speed` | 1.2 | Columns per second |
| `leash` | 6 | Columns it strays from its home, along either axis |
| `rest_ticks` | 40 to 160 | Rest between two strolls |
| `stroll_cells` | 1 to 4 | Cells of a stroll |
| `climbs` | no | Whether it climbs blocks one higher and takes stairs |
| `drops` | yes | Whether it walks off a block onto ground one lower |
| `sideways` | no | Whether it faces across its way, like a crab |
| `turns_back` | yes | Whether it turns back when its way is closed |
| `hop` | none | `HopConfig`: a `chance` of 0.3 for each step, 0.2 blocks of `height`, 2 hops `per_step` |
| `bump` | `BumpConfig::DEFAULT` | How it is thrown out of the body that presses on it, as an actor is (see above) |
| `settle` | 0.9 | Share of its offset from the cell it keeps each tick once nothing throws it |
| `drift` | 0.8 | Farthest it is thrown from its cell, in columns |
| `flee` | none | `FleeConfig`: threats within a `radius` of 3 cells, a `speed` of 2.2 and bolts of 3 `cells` |

`hop` and `flee` are off; the values are those of their `DEFAULT`.

### Steps of a creature — `creatures::StepConfig`

Use: the `steps` method of your `Species`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `blocked_rest_ticks` | 20 | Rest when every way out is closed |
| `climb_speed` | 1.2 | Columns per second of the walked parts of a climb |
| `climb_approach`, `climb_settle` | 0.3, 0.25 | Share of the cell walked before and after the pull |
| `drop_edge` | 0.6 | Share of the step at which it falls off a block |
| `gravity` | 0.068 | Blocks per tick squared, as in `JumpConfig` |
| `stairs`, `ledge` | as `WalkerConfig` | How it takes stairs and pulls itself up |

`Species::body` is 0.2 blocks wide and 0.4 high, and `Species::looks` leaves the artwork as drawn.

### Births — `creatures::BirthRule`, `creatures::Cover`

Use: `BirthRule::births` and `Cover::stands_around`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `label` | `creatures` | Name of the stream; give each species its own |
| `tries`, `chance` | 48, 0.1 | Cells tried in each chunk, and the share that get one |
| `per_chunk` | 2 | Most of them in a chunk |
| `id_bits` | 0 | Bits set on the ids; give each species its own, from bit 42 up |
| `grid` | 32 columns a side | The chunks of the world; `Crowd::with_grid` takes it too |
| `Cover::cells`, `Cover::reach` | 4, 3 | Cells with something tall a home needs, and how far they count |
| `Cover::height` | 1.5 | Blocks from which something is tall |

### Last pass — `presentation::GradeConfig`

Use: `GradeMaterial::load`. Distances are shares of the height of the screen.

| Field | Default | Meaning |
| --- | ---: | --- |
| `saturation` | 0.93 | Share of the saturation of each phase that reaches the screen |
| `depth.focal_half_height` | 0.2 | Half the height of the sharp band |
| `depth.transition` | 0.34 | How far past it the blur takes to be complete |
| `depth.max_blur`, `depth.min_blur_px` | 0.009, 4 | Radius of the complete blur, and its floor in pixels |
| `depth.map_scale` | 0.5 | Size of the depth map, next to the scene's: `DepthMap::with_config` |
| `depth.cover_tiles` | 0.2 | How much nearer something must be to cover a light, in tiles: `DepthFrame::with_config` |
| `lens.taps` | 24 | Samples of the blur |
| `lens.highlight` | 2 | How much more bright points weigh in it |
| `lens.saturation`, `lens.focus_saturation` | 0, 0.02 | Saturation added everywhere, and in focus |
| `lens.vignette_start`, `lens.vignette` | 0.55, 0.14 | Where the corners start to darken, and how much |
| `haze.start`, `haze.ramp` | 0.1, 0.5 | Where the haze starts behind the subject, and how long it takes to thicken |
| `moon.shade`, `moon.lit` | blue, pale blue | Colours that dark and lit parts turn to at night |
| `moon.strength` | 0.4 | How much they turn |
| `fire.warm`, `fire.bloom`, `fire.cold` | orange, yellow, blue | Colours of a lamp, of its bloom and of a cold one |
| `fire.pool_gain`, `fire.halo_gain` | 1.5, 0.11 | Strength of the pool on the ground and of the halo |
| `fire.bloom_gain`, `fire.ember_gain` | 0.2, 0.1 | Strength of the bloom, and of warm things near a lamp |
| `lights` | `LightMapConfig::DEFAULT` | The one your `LightMap` has |

`GradeTransition::with_seconds` sets how long a change of phase takes (0.6 seconds), and `BlurFade` the blur behind a menu:
a `radius` of 7 pixels in a `fade_ms` of 180. `PhaseGrade::NEUTRAL` leaves the scene as it was painted, without haze.

### Lamps — `lights::LampConfig`

Use: its `response`, `flicker` and `lamps` methods.

| Field | Default | Meaning |
| --- | ---: | --- |
| `max` | 8 | Most lamps at once |
| `radius` | 3.2 | Tiles a campfire lights |
| `height` | 0.28 | Blocks above the ground the light is at |
| `day`, `gain` | 0.12, 1.7 | What a lamp gives by day, and how fast it grows as the day darkens |
| `strength` | 0.3 | Strength of all of it |
| `margin`, `fade` | 9, 4 | Tiles off the screen a lamp counts, and in which it fades in |
| `flicker` | 0.12, 0.08 | Slow and fast swing of a flame |

### Light maps — `lights::LightMapConfig`

Use: `LightMap::with_config`, and the same value in `GradeConfig::lights`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `side` | 96 | Side of the maps, in texels |
| `height` | 0.4 | Tiles over the ground the light comes from |
| `halo_falloff`, `bloom_falloff` | 14, 9 | How fast the halo and the bloom die |
| `ember_reach` | 8 | How soon warm things keep their colour at night |
| `pane_top` | 0.5 | Light of a window that falls from above |
| `aim_range`, `wash_range`, `bloom_range` | 0.6, 0.5, 1.5 | The strongest light that fits in the maps |

### Scene shader — `scene::SceneConfig`

Use: `SceneMaterial::load`. Its `lights` and `ripple` are those of your `LightMapConfig` and `SpriteConfig`.

| Field of `light`, a `ShadingConfig` | Default | Meaning |
| --- | ---: | --- |
| `ambient` | 0.375 | Light of a face in shade, below 1 |
| `sun_floor` | 0.6 | Height of the lowest sun that still lights the ground fully |
| `moon_direction`, `moon_colour` | from the left, pale blue | Where the moon is, and its light |
| `moon_rim`, `moon_rim_ground` | 0.18, 0.05 | Strength of its rim on what stands and on the ground |
| `fire_shaping` | 2 | How much a lamp brightens what faces it and darkens what does not |
| `fire_colour`, `cold_colour` | orange, blue | Colour a lamp gives to what faces it |
| `fire_tint` | 10 | How soon a face takes that colour |
| `fire_heat`, `fire_heat_sheet` | 0.32, 0.05 | How much of it a sprite and a sheet of poses take at most |

| Field of `water`, a `WaterLook` | Default | Meaning |
| --- | ---: | --- |
| `shallow`, `middle`, `deep` | turquoise to blue | Colours from the shore outwards |
| `deep_reach` | 5 | Cells from the shore to the deepest colour |
| `lines` | pale cyan | Light the net of waves adds |
| `foam`, `foam_shade` | white, pale blue | Colours of the foam, and of its thin parts on a bank |
| `foam_reach` | 0.5 | Cells the foam reaches from the shore |
| `tilt`, `glint`, `glint_colour` | 3.2, 0.5, warm white | How steep the swell is, and the glints of the sun on it |

### Blocks — `blocks::BlockConfig`

Use: `collect_blocks_with`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `layer`, `foam_layer` | 0, 2 | Layers of a cell the blocks and the foam are drawn in |
| `deepest` | 10 | Blocks of a cliff that are drawn at most |
| `foam_reach` | 1 | Cells from the shore with foam |
| `wall_foam_height` | 0.55 | How high foam climbs a bank, in blocks |
| `fringe_cover` | 0, 0.3, 0.6, 0.85, 1 | How much of the tint of the softer material a blend takes, by corners |

### Clouds — `scene::CloudConfig`

Use: `CloudShadows::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `period` | 12 | Tiles the pattern repeats over |
| `opacity` | 0.18 | How dark the shadows are |
| `drift` | (0.05, 0.025) | Tiles per second they move across and down the screen |

### Wakes — `water::WakeConfig`

Use: `Wake::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `life_ms` | 3200 | How long a stretch of wake lasts |
| `spacing` | 0.42 | Columns between its points |
| `full_speed` | 3.5 | Columns per second at which it is fullest |
| `still` | 0.35 | Strength of the ring around who floats still |
| `fade_ms` | 400 | How long that ring takes to fade out of the water |
| `near`, `behind`, `across` | 0.15, 0.2, 0.4 | How far towards the camera and behind it starts, and the share of it kept across the screen |

### Sprites — `sprites::SpriteConfig`

Use: `SpriteAtlas::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `white_patch` | `/assets/shadow/white.png` | The sprite of plain white that shadows, light and particles are cut from |
| `inset` | 0.5 | Texels each frame is pulled in by, so that its neighbours never show |
| `ripple` | 3.5 | Texels the waves shake a reflection by at most |
| `standing_layer` | 3 | The layer of what can hide a light |
| `ellipse_segments` | 20 | Corners round the rim of a soft shadow |
| `clumps` | see below | The shape of the particles |

### Particles — `sprites::ClumpConfig`

The `clumps` of `SpriteConfig`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `segments`, `cloud_segments` | 10, 18 | Corners round the rim of a blob and of a cloud |
| `clouds` | 32 | Different clouds the seeds choose from |
| `inner` | 0.55 | Radius of the inner ring, as a share of the rim |
| `cloud_body` | 0.84 | Where a cloud starts to fade out |
| `highlight` | (−0.18, −0.3) | Where the lit point is, as a share of the radius; negative is left and up |

### Sparks — `particles::SparkStyle`

Use: its `push`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `halo` | 4.5 | Radius of the halo, as a multiple of the spark's |
| `halo_tone` | orange, 0.32 | Its tone; the alpha is how strong it is |
| `streak` | 4, 0.85 | Length of the streak, as a multiple of the radius, and its share of the light |
| `point` | 0.8 | Radius of the bright point, as a share of the spark's |
| `least` | 0.8 | Smallest radius, in pixels |
| `shapes` | `GlowShapes` | The table below |

### Balls of light — `particles::BallStyle`

Use: its `push`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `crown` | 0.68, 0.6 | Width and height of the crown, as shares of the ball's |
| `crown_lift` | 0.28 | How far over the middle it is, as a share of half the height |
| `shapes` | `GlowShapes` | The table below |

### What shines — `particles::ShineStyle`

Use: its `push` and `push_halo`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `halo` | 3.5 | Radius of the halo, as a multiple of what shines |
| `halo_tone` | orange, 0.4 | Its tone; the alpha is how strong it is |
| `tall` | 1.1 | Height of what shines against its width |
| `shapes` | `GlowShapes` | The table below |

### Shapes of light — `particles::GlowShapes`

Use: its `dot`, `spot`, `star` and `flake`, or the `shapes` of a style.

| Field | Default | Meaning |
| --- | ---: | --- |
| `corners` | 8, 22 | Fewest and most corners round a dot |
| `slack` | 0.15 | Pixels its edges may fall inside the true circle |
| `rim` | 1.25 | Where its soft rim ends, as a multiple of the radius |
| `spot_corners` | 10 | Corners round a spot |
| `spot_rings` | (0.5, 0.3), (1, 0) | Share of the radius and of the light at each ring of a spot |
| `star_waist` | 0.16, 0.8 | Thickness of a star at its waist, as a share of its reach, and the light there |
| `flake_width` | 0.3, 0.12 | Width of a flake, as a share of its length, and the least of it seen on edge |

### Keys — `input::Action`

| Item | Default | Meaning |
| --- | --- | --- |
| `LISTED`, `id`, `defaults` | Yours | What the player can change, how it is saved and its first keys |
| `KEYS` | `input::BINDABLE_KEYS`, 90 keys | The keys that can be chosen |

### Fingers — `touch::TouchConfig`

Use: `TouchControls::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `rest_ms` | 300 | Milliseconds a finger has to be still on the stick to be resting |
| `stick.deadzone` | 0.18 | Share of its travel under which the stick is at rest |
| `stick.run_at`, `stick.walk_under` | 0.8, 0.65 | Share of its travel from which it runs, and under which it walks again |
| `stick.walk_speed`, `stick.run_speed` | Those of `WalkerConfig` | Columns per second of whoever it moves |
| `layout.screen_height`, `layout.scale` | 600, 0.75 to 1.4 | Height the sizes are for, and how much they change with the screen |
| `layout.margin` | 96 | Pixels from the stick at rest to the right and bottom edges |
| `layout.radius`, `layout.knob_radius` | 60, 28 | Pixels of its base and of its knob |

### Plain stick — `input::StickStyle`

| Field | Default | Meaning |
| --- | --- | --- |
| `base`, `ring`, `knob` | White at 11, 43 and 67 % | Its colours |
| `knob_running` | Orange | The knob while it runs |
| `ring_width` | 2 | Pixels of the edge |

### Looking around — `camera::LookConfig`

Use: `CameraLook::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `zoom` | 0.6 to 2.2 | How far the view goes out and in |
| `reach` | 0.3 | How far it can be dragged, as a share of the screen |
| `spring`, `damping` | 13, 0.62 for both | How hard it comes back, and how little it bounces |
| `fling`, `zoom_fling` | 900, 1.2 | The fastest a release throws it, per second |
| `drift.after_ms` | 4000 | Calm before it sways; `drift: None` keeps it still |
| `drift.fade` | 4, 0.5 | Seconds the sway takes to come and to go |
| `drift.reach`, `drift.period` | 0.015 and 0.010, 11 and 15 | Share of the screen and seconds of the sway on each axis |
| `drift.zoom`, `drift.zoom_period` | 0.018, 9 | The same for the zoom |

### Mouse — `input::PointerConfig`

Use: `PointerLook::with_config`.

| Field | Default | Meaning |
| --- | --- | --- |
| `drag` | Right and middle | Buttons that drag the view |
| `wheel` | 0.09 | How much closer a notch of the wheel brings it |
| `wheel_hold_ms` | 350 | Milliseconds the zoom is held after the last notch |

### Inventory — `inventory::Inventory`

| Item | Default | Meaning |
| --- | --- | --- |
| `Inventory::new` | `DEFAULT_SLOTS`, 12 | Slots |
| `StackLimits` | Yours | Units of each item that share a slot |
| `CarriedFormat::part`, `version` | `inventory`, 1 | Where a save keeps what is carried |

### Building — `building::PlacingConfig`

Use: `Placing::new(&config, …)`, and the same one in `follow` and `confirm`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `body_radius` | The one of `BodyConfig` | Half the width of the player, who has to be off what goes up |
| `holds` | 0.2 | Cells past the edge the player walks before what is in hand goes with them |
| `climb_cost` | 2 | Cells of walking that a block up or down is worth when the way out is chosen |
| `near_viewer` | 0.15 | How much a way out towards the viewer is preferred |
| `leave_ms` | 2500 | Milliseconds the player has to get out |

### What is about to be built — `game::GhostStyle`

Use: `EngineConfig::ghosts`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `tint`, `taken_tint` | White and red, half transparent | The colour its artwork is multiplied by where it fits and where it does not |
| `outline`, `taken_outline` | White and red | The edge of its cells |
| `outline_width` | 2 | Pixels of that edge |
| `ahead` | 0.45 | Cells towards the viewer it is drawn ahead, so that the grass in front does not hide it |

### Lessons — `guide::CoachConfig`

Use: `Coach::new`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `breath_ms` | 700 | Milliseconds without any lesson after one is learnt |
| `Lesson::practice_ms` | 0 | Milliseconds the player has to keep doing it, which each lesson of yours says |

### The hand of the guide — `guide::HandConfig`

Use: `HandConfig { … }.show(gesture, age_ms, stage)`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `touch` | `TouchConfig::DEFAULT` | The stick it takes. Give it that of your game |
| `tap_ms`, `again_ms` | 1300, 430 | Milliseconds of a tap, and between the two of a double one |
| `drag_ms`, `hold_ms`, `look_ms` | 3000, 2200, 3400 | Milliseconds of the other gestures |
| `ring_ms` | 480 | Milliseconds the ring where a finger lands takes to open |
| `fade_ms` | 260 | Milliseconds the hand takes to come up |
| `stroll` | 0.62 | Share of its travel the stick is pushed to walk |
| `note_room` | 96 | Pixels left at the foot of the screen for a note |
| `side`, `scale` | 128, 0.8 to 1.15 | Side of the hand on a screen 600 pixels high, and how much it shrinks and grows |
| `beside` | 0.8 | Share of the hand beside its fingertip, which decides the side it comes from |

### The keys of the guide — `guide::KeysConfig`

Use: `KeysConfig { … }.show(gesture, age_ms, foot, label, is_down)`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `side`, `gap` | 46, 6 | Pixels of a key and between two |
| `letter`, `around`, `widest` | 9, 28, 104 | How a key grows with the word on it |
| `mouse`, `slide` | 84, 34 | Pixels of the mouse and of its way to each side |
| `tap_ms`, `tap_down`, `again_ms` | 1300, 420 to 700, 430 | Milliseconds of a press, when the key is down in it, and between two in a row |
| `hold_ms`, `hold_down` | 2200, 380 to 1800 | The same for a key that is held |
| `step_ms` | 550 | Milliseconds of each of the keys that walk |
| `drag_ms`, `look_ms` | 2200, 3600 | Milliseconds the mouse drags, and drags and turns its wheel |
| `fade_ms` | 260 | Milliseconds the keys take to come up |

### Plain guide — `guide::GuideStyle`

| Field | Default | Meaning |
| --- | ---: | --- |
| `cursor_size` | 0.5 | Height of the cursor, as a share of the side of a hand |
| `cursor`, `edge`, `ring` | White, dark, white | The cursor that shows where to touch, the edge of everything and the ring where it lands |
| `stick` | `StickStyle::DEFAULT` | The stick the cursor takes |
| `key`, `key_down` | Pale, golden | A key, and one that is down |
| `ink`, `letters` | Dark, 22 | Colour and size of the words |
| `note` | Pale | What is behind a note |

### Minimap — `minimap::MinimapConfig`

Use: `Minimap::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `radius` | 20 | Columns from the middle to the edge |
| `refresh_ms` | 600 | Milliseconds until it is made again while the player stays on a column |
| `shade_step` | 0.05 | How much lighter each block of height is |
| `shade_range` | 0.7 to 1.3 | The darkest and the lightest it gets |
| `unseen` | Dark blue | Colour of what was not discovered |

### Plain map — `minimap::MinimapStyle`

| Field | Default | Meaning |
| --- | --- | --- |
| `land_share` | 0.92 | Share of the width for the land; the rest is the ring |
| `mark_share`, `pin_share` | 0.05, 0.07 | Width of a sign and of the player, as a share of the whole |
| `ring`, `outline`, `pin` | Dark, dark, white | Colours of the ring, the edge of the dots and the player |

### Plain compass — `minimap::CompassStyle`

| Field | Default | Meaning |
| --- | --- | --- |
| `face`, `ring`, `needle`, `tail` | Pale, dark, red, grey | Its colours |
| `ring_share` | 0.08 | Width of the edge, as a share of the whole |
| `length_share`, `width_share` | 0.7, 0.18 | Size of the needle, as a share of the whole |

### Hearing — `sound::HearingConfig`

| Field | Default | Meaning |
| --- | ---: | --- |
| `near` | 1.5 | Columns within which a source is heard in full |
| `far` | 12 | Columns from which it is not heard |

### Calls now and then — `sound::RareCall`

| Field | Default | Meaning |
| --- | ---: | --- |
| `gap_ms` | 120000 | Least milliseconds between two calls |
| `per_minute` | 1 | Calls a minute to expect after that |

### Sounds — `audio::AudioConfig`

Use: `Mixer::load` or `Mixer::silent`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `volume` | 1 | Volume of everything; `Mixer::set_volume` changes it later |
| `silence` | 0.005 | Level under which a bed stops |
| `ease_half_life_ms` | 180 | Milliseconds a bed takes to cover half the way to another level |
| `remembered` | 4096 | How many of the last sounds `Mixer::played` remembers |
| `at_once` | `loading::DEFAULT_GROUP`, 24 | Files asked for at once |

### Loading bar — `loading::ProgressConfig`

Use: `Progress::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `cap` | 0.97 | How full it gets before everything has loaded |
| `chase` | 6 | How fast it reaches what has loaded |
| `creep` | 0.08 | How fast it moves when nothing new has |

### Loading lines — `loading::TipsConfig`

| Field | Default | Meaning |
| --- | ---: | --- |
| `seconds` | 4 | Seconds each line stays |
| `stride` | 7 | Lines it jumps each time; it goes up by itself when it would skip some |

### Performance log — `perf::PerfConfig`

Use: `PerfLog::with_config`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `window` | 300 | Frames kept |
| `dropped_ms` | 33.4 | Milliseconds over which a frame was dropped |
| `cpu_dropped_ms` | 16.7 | Milliseconds of its own work that put the blame on the loop |

### Tests that draw — `gpu::GpuSuite`

| Field | Default | Meaning |
| --- | --- | --- |
| `child`, `required` | `ISO_ENGINE_GPU_SUITE`, `ISO_ENGINE_GPU_REQUIRED` | Names of its environment variables |
| `window` | 320 × 200 | Size of the window, in pixels |

### Pieces and debris — `debris::DebrisConfig`

Use: its `blast`, `settle`, `pose_at` and `build_pose_at` methods. Lengths are columns and heights are blocks.

| Field | Default | Meaning |
| --- | ---: | --- |
| `duration_ms`, `fade_at_ms` | 1900, 1300 | When the last piece is gone, and when they start to fade |
| `min_scale` | 0.55 | Share of its size a piece shrinks to |
| `gravity` | 22 | Blocks per second squared |
| `bounce`, `slide` | 0.3, 0.4 | Share of its falling and of its sideways speed kept in a bounce |
| `speed` | 0.8 to 2.2 | Columns per second the pieces fly out at |
| `throw`, `throw_per_block` | 2.4 to 4.4, 0.35 | Blocks per second they are thrown up at, and more for each block of height |
| `scatter` | 0.7 | Widest turn away from straight out, in radians |
| `fall_step`, `fall_limit` | 1/120, 4 | Seconds of a step over terrain, and of the longest fall |
| `rest_speed` | 0.9 | Slower than this, a piece stays down |
| `wall_bounce`, `water_drag` | 0.35, 0.15 | Share of its sideways speed kept against a wall and in water |
| `build_delay_ms` | 320 | Wait for each block of height when it goes together |
| `build_fade_in` | 0.35 | Share of its flight a piece takes to appear |

### Units of a model — `debris::ModelUnits`

An argument of `PartsCatalog::parse` and `DebrisConfig::blast`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `per_tile` | 128 | Units along the side of a tile |
| `per_block` | 85 | Units in a block of height |

### Site — `SiteConfig`

Use: `python3 -m iso_web build site.json`, a file with these fields. Paths start at its folder. [Publishing a
game](DEPLOYMENT.md) explains the tool.

| Field | Default | Meaning |
| --- | ---: | --- |
| `wasm` | | The game, built for `wasm32-unknown-unknown`. It is the only one that has to be there |
| `title` | `Game` | The name in the tab and under the icon |
| `lang` | `en` | The language of the page |
| `background` | `#000000` | The color around the game and while it loads. What is drawn half transparent lets it through |
| `routes` | none | More addresses that open the game: `"editor"` is `/editor` |
| `files` | none | What else is served: `"content": "web/content"` serves that folder as `/content` |
| `icons` | none | Square PNGs by their side in pixels: `"512": "icon.png"` |
| `page`, `bundle` | the engine's, Macroquad's | A page and a `mq_js_bundle.js` of your own |
| `manifest_path` | `Cargo.toml` | The one of the game, to find its Macroquad |
| `worker` | on | Whether browsers keep the files |

The screenshots of a pull request take `timeout` (300 s for each scene), `screen` (`1600x1000`) and `branch`
(`pr-screenshots`), in their action or in `python3 -m iso_ci`.

### Asset tools — `PackConfig`

Use: `python3 -m iso_assets pack --config pack.json`, a file with the fields you change, or `iso_assets.config` from
Python. Patterns are regular expressions that match sources from their start. [Making artwork](ASSETS.md) explains the
tools.

| Field | Default | Meaning |
| --- | ---: | --- |
| `pixels_per_tile` | 320 | Pixels across a tile in the atlas |
| `source_prefix` | `/assets/` | What the game calls the root of the assets |
| `white_patch` | `/assets/shadow/white.png` | The plain white sprite, as in `SpriteConfig`; empty for none |
| `edge_rings`, `normal_rings` | 2, 3 | Pixels that colors and normals are spread around a sprite |
| `flush` | none | Blocks that are drawn side by side, whose edges get the normals of the faces next to them |
| `flush_columns`, `flush_ridge` | 2, 3 | Pixels of that at the sides, and around the front edge of the top |
| `lite_flush` | none | Blocks whose outline is closed in the copy for phones |
| `lite_last` | none | What goes to a second page of that copy first |
| `nearly_full` | 0.95 | Share of its only page that prints a warning |

### Maker — `MakerConfig`, `MakerStyle`

Use: `Maker::new(MakerConfig::new(water, shore), choices)`, or `MakerConfig::DEFAULT` with the plain materials. The style and
the keys are fields of `Maker`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `lowest`, `highest` | −3, 8 | The levels that a stroke takes the ground to |
| `water`, `shore` | `Water`, `Shore` | What ground that sinks under the shore turns into, and water that comes out of it |
| `undo_steps` | 40 | Strokes that can be taken back |
| `outline`, `outline_width` | gold, 2 | The edge of the cell about to be changed, in pixels |
| `keys` | see the guide | The keys of its commands, as in `Bindings` |

### Testbed — `Scene`

These are fields of the file with the scene.

| Field | Default | Meaning |
| --- | ---: | --- |
| `out` | `shots` | The folder for its shots and its report, from that of the scene |
| `maxFrames` | 600 | Frames after which it gives up |
| `seed`, `window`, `zoom`, `phase`, `player` | those of the game | Where and how it starts |

### Asset tools

Use: `RENDER = RenderConfig(samples=64)` in the file with the models.

| Field | Default | Meaning |
| --- | ---: | --- |
| `samples`, `normal_samples` | 32, 8 | Rays per pixel, of colors and of normals |
| `denoise` | on | Whether the colors are cleaned of noise |
| `bounces` | 3 | Times that light bounces |
| `sky` | 1 | Light from all around. With 1, a face in the open shows its own color |
| `sheet_scale` | 50 | Percent of the canvas that poses are rendered at |
| `front`, `front_middle` | off, 28 | Looks from the front, for icons, at this height in voxels |

### Asset tools — `Finish`

Use: `FINISH = Finish(roughness=0.5)` in the file with the models, or a subclass.

| Field | Default | Meaning |
| --- | ---: | --- |
| `roughness`, `specular` | 1, 0 | Matte paint without highlights |
| `facet` | 4 | Voxels of the longest straight side in the outline of something round |
| `glow` | none | Strength of the light that a color gives |
| `surface`, `form` | nothing | Methods that change the material of a color and the form of an object |

### Asset tools — `VolumeConfig`

An argument of `volumes.volume` and `volumes.encode`.

| Field | Default | Meaning |
| --- | ---: | --- |
| `column` | 4 | Voxels along each side of a column of a volume |

## Not configurable

These are compile-time constants, because sizes, keys or files depend on them.

| Constant | Value | Why |
| --- | ---: | --- |
| `grid::MAX_GRID_COORD` | 2²⁰ − 1 | Coordinates are packed in 64 bits |
| `assets::TEMPLATE_*` | 1024 px wide | The canvas artwork is drawn on |
| `assets::ATLAS_PAGE_*` | 4096 × 4095 | Shared with `tools/iso_assets`, which packs the atlas |
| `assets::MANIFEST_SCHEMA_VERSION` | 2 | File format |
| `lighting::MAX_SHADOW_STRETCH` | 4 | `shadow_reach_with` already takes another |
| `presentation::DEPTH_MIN`, `DEPTH_SPAN` | −1, 3 | How depths are packed in two bytes of the map |
| `water::BLUR_TAPS` | 5 | Length of an array |
| `water::WAKE_POINTS` | 6 | Length of an array, in the shader too |
