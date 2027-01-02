# Changelog

## 0.30.1

- `creatures`: a creature thrown out of a body no longer shakes while the body stays beside it, and its throw is bounded by
  `WanderConfig::drift`.

## 0.30.0

- `creatures`: what presses on a creature (`Crowd::set_presser`) throws it out the way a wall throws an actor, with the
  `bump` of its `WanderConfig`, instead of making it step aside. It slides clear, stops at water and walls, and settles back
  onto its cell (`settle`). `Creature::shove` is the `Presser`.

## 0.29.3

- A sheet can ask for more pixels per tile with `"density"` in its JSON, so that a figure drawn larger than its artwork stays sharp.

## 0.29.2

- The engine has a license: [MIT](LICENSE).

## 0.29.1

- The documentation stands on its own, and this file tells what each version brings.

## 0.29.0

- `tools/iso_web`: from the `.wasm` of a game to a site that phones can install. Players download only what changes from one version
  to the next, also when the site is in a folder of another. [Publishing a game](docs/DEPLOYMENT.md) is its guide.
- `iso-page.js` makes a page the screen of a game, and `iso-worker.js` keeps its files.
- `tools/iso_ci` and `actions/`: for each pull request of a game, pictures of the scenes for the code it changes and a preview on
  Cloudflare. The pull requests of the engine have the pictures too.

## 0.28.0

- `maker`: `MakerEditor` and `MakerStep` are generic over the entities and the material of a world, and no longer over the world.
  A game whose `EditableWorld` borrows its chunks for a frame can keep its editor between frames.

## 0.27.0

- `maker`: an editor for the worlds of a game. `Maker` raises and paints the ground and puts things up with the mouse, a finger or
  the keyboard over the land of any content that lists its `Blueprints`. A whole drag is taken back at once.
- `maker`: its rules work on any `EditableWorld`, and its menus are the game's. `browse` searches a list of blueprints.
- `Dressing` has the colours and the tops of the ground that were chosen by hand. A `BlockLook` reads them from
  `BlockPlace::dressing` and in `tint_dressed`, and the game saves them.
- `Land::put_back` restores a whole chunk, and `pick_column` finds the cell under a point of the screen.
- The `maker` example is an editor for an island.

## 0.26.0

- `testbed`: a game plays what a JSON file says, step by step and with no one at the keyboard, and leaves pictures and a report.
  A `SceneKind` adds the steps, fields and moments of the day of each game, and a `Scene` that misspells one is refused.
- `testbed`: a game that is `Scripted` plays them with `Engine::run_scene`, as in `--scene evening.json`. Nothing in a scene goes by
  the clock of the machine, so its pictures are the same each time. `SceneEdit` changes the ground and what stands on it.
- `Land::is_made_around` and `GradeTransition::is_settled` say whether there is something left to wait for.
- The water and the lamps of the game loop go by the clock of the engine, and no longer by that of Macroquad.
- Warnings of the engine say what went wrong: they used to print the name of the variable.
- The `game` example takes scenes in place of `ISO_ENGINE_SHOT`.

## 0.25.0

- `tools/iso_assets`: from models written in Python to the atlas a game loads. `render` makes sprites, normal maps, reflections
  and sheets of poses with Blender; `pack` makes the atlas, its manifest and the copy for phones; `volumes` makes the solid
  shapes that throw shadows. [Making artwork](docs/ASSETS.md) is its guide.
- Models look like plain matte paint until the game brings its own `Finish`.
- The `kit` example is a village made with them.

## 0.24.0

- `settlements`: villages of blocks, streets and lots over the land of a world, with the roads from each to the next. A world has
  none until the game makes a `WorldSettlements`, and what stands on the lots is the game's. `Picks` chooses it, always in the
  same order for the same place.
- The `villages` example is a country of them.

## 0.23.0

- `guide`: `Coach` teaches the controls of a game one at a time, each until the player has done it, and `Lessons` keeps in a
  save what they learnt. `GuideProgress` goes through the steps of a goal.
- `guide`: a hand that shows where to touch (`HandConfig`, `Gesture`) and the keys to press (`KeysConfig`, `KeyGesture`), as
  places and states that a game draws with its own art (`HandSheet`), or with the plain `GuideStyle`, which shows a cursor.
  `edge_point` keeps a mark on the screen.
- The `guide` example plays every gesture, and the `game` example teaches its keys.

## 0.22.0

- `building`: `Placing`, something in hand that goes where the player stands, and up once they are walked off it, alone or
  in a line; `BuildCatalog`, what can be built and its price, by shelves; `level_ground`, `is_near` and `share_of`.
- `game`: `Game::ghosts` shows things see-through where they would go, as `GhostStyle` says, and `Land::room_for` says
  whether there is room.
- **Changed:** `EngineConfig` has one more field, `ghosts`.
- In the `game` example the player fells trees and builds lamps.

## 0.21.0

- `inventory`: `Inventory`, slots with a stack each, that take and give back everything or nothing; `Belt`, for the tools
  that take no slot; `ItemAmount`, for prices and rewards, and `CarriedFormat`, which keeps it all in a save.
- `minimap`: `Minimap`, the world around the player as a small round map with signs of your own, and `Bearing`, the way to
  something far. `MinimapStyle` and `CompassStyle` draw both for a game without art for them.
- `game`: `Land::entities_around`.
- The guide asks for a page with a black background: through a see-through panel, a white one shows.
- The `game` example has a map, a compass and a bag that is kept in its save.

## 0.20.0

- `game`: the loop has lamps. An entity or an actor gives light with a `Shine`, things throw a shadow next to it at night,
  and light queued by the game is hidden by what stands in front.
- `game`: the water shows who moves and what stands by it, as `Scenery::mirrored` says, and the wind sways the artwork that
  has a `sway` in the manifest.
- `game`: `Engine::loudness` and `Engine::loudness_of` say how loud something is for the player, and `Land::nearest` how
  far something is.
- `game`: the night comes little by little, as the colours do.
- `sprites`: `SpriteAsset::sway`.
- **Changed:** `Actor` has two more fields, `mirrored` and `shine`; make it with `Actor::new`.
- The `game` example has lamps, an evening, wind and sounds.

## 0.19.0

- `game`: `Game`, a trait with the rules of a game, and `Engine`, which plays them: it reads the player, runs the steps
  that are due, makes the world around who the camera follows and draws it with its shadows, its light and its water.
- `game`: `EngineConfig` gathers the configuration of every system, with the engine's defaults. `Scenery` says how the
  entities of a world look and what they block, `Actor` is someone who moves and `Sky` is the light of a moment.
- `game`: `Land` is the world in play. It remembers the chunks the player changed, and saves and loads them.
- All of it is optional: a game that writes its own loop goes on as before.
- The `game` example, which is a game from its first frame to its end.

## 0.18.0

- `i18n`: `Texts`, the texts of a game in each of its languages, with blanks to fill and `gaps` to test that no translation
  lacks any. `pick_language` chooses one from what the player's device asks for.
- `device`: `Storage`, saves and settings in a folder or in the browser; `device_languages` and `is_touch_first`.
- `loading`: `draw_while`, `Progress` and `TipsConfig`, what a loading screen needs.
- **Changed:** the script of the page is now `web/iso-engine.js`, with `miniquad_add_plugin(isoEngine)`, instead of
  `iso-engine-audio.js`.
- The `start` example.

## 0.17.0

- `audio`: `Mixer`, the sounds of a game under names of its own. Some play once, also at higher notes, one repeats and the
  beds of the world play all at once, each at its own level. `SoundFiles` lists the files and `AudioConfig` has every
  value.
- `audio`: `ask_for_tap` and `tap_arrived`, the "Tap to start" browsers ask for, with `web/iso-engine-audio.js` for the page.
  It wakes the sound with the first touch, also in Safari on iOS, with its silent switch on and after a call.
- `sound`: `HearingConfig`, how loud a source is from a distance; `RareCall`, something that calls now and then; `Wav`,
  sounds read, written and raised by semitones.
- `loading`: `load_together` and `load_both`, files fetched at the same time.
- The `sounds` example.

## 0.16.0

- `input`: `Bindings`, the keys of the actions a game lists by implementing `Action`. The player can change them, and they
  are saved as text. `read_touches` and `mouse_as_touch` read the fingers, `StickStyle` draws a plain stick and
  `PointerLook` reads the mouse to look around.
- `touch`: `TouchControls`, a stick that appears under the thumb, taps with another finger and two fingers that hold the
  view. `TouchConfig` has every value.
- `camera`: `CameraLook`, a view the player drags and zooms for a moment, that springs back and sways when nobody plays.
  `ScreenRect::contains`.
- The `controls` example.

## 0.15.0

- `particles`: how small things in the air live and look. `Swarm` holds them up to a limit, `Flight` moves them with
  gravity, drag and a waver, `Births` makes them come at a steady rate and `Scatter` is their chance. `SparkStyle`,
  `BallStyle`, `ShineStyle` and `cube_draw` draw sparks, flames, lamps, dust and smoke, and `GlowShapes` cuts shapes of
  light for looks of your own. The engine brings no effects: those belong to the game.
- The `sparks` example.

## 0.14.0

- `reflections`: `push_reflection`, what the water shows of a sprite, cut to each cell of water and blurred the deeper it
  hangs. `ReflectionStyle` has its colour, its layer and its reach.
- `wind`: `WindConfig`, one wind for what sways and for what floats, with its direction, its strength and its gusts.
  `sway_phase` gives each thing its own start.
- The boat of the `lake` example is reflected, and the trees of the `forest` example sway.

## 0.13.0

- `blocks`: `collect_blocks`, the ground drawn with the artwork of an atlas. A `BlockSet` chooses each block: roads that
  join, stairs, materials that blend at their corners and patches over a road. `BlockLook` lets a game dress them its own
  way, and `BlockWorld` describes its land. Water gets its waves, and foam up its banks. `BlockConfig` has every value.
- `terrain`: `CellPicker` and `look_of`, variants picked one cell at a time.
- `water`: `WaterCell`, the water on one cell.
- `lighting`: `ShadeGrid::even`.
- The `blocks` example.

## 0.12.0

- `shadows`: `BakedShadows`, the shadows of all that stands, baked chunk by chunk within the time a frame can spare. They
  fall on the ground, its steps and stairs, on other sprites and on who moves. Fires throw them too, and
  `push_silhouette_shadow` lays the outline of a moving body on uneven ground. A game describes its land with
  `ShadowWorld`. `BakedShadowConfig` and `SilhouetteStyle` have every value.
- `lighting`: `ShadowVolumes`, volumes by the name of their artwork; `silhouette_pieces`, a drawing laid on the ground;
  `round_shadow`, the soft spot under a body at any height.
- `gpu`: `AlphaTexture`, a texture of alpha alone.
- The `shadows` example.

## 0.11.0

- **Breaking.** `terrain::TerrainMaterial` is now `BasicMaterial`, and its materials are named after what they do: `Water`,
  `Shore`, `Bare`, `Cover`, `Road` and `Stairs`. Ice is gone: a game gives its own material a `grip`.
- **Breaking.** `biomes::BiomeConfig::groves` is now `clusters`.
- CI checks that the engine names no content of a game, such as its plants, animals or items.

## 0.10.0

- `scene`: `SceneMaterial`, the shader of the world. It lights sprites with their normal maps, by the sun, the moon and
  the lamps; lays shadows in the colour of the hour; and paints water with foam, glints and wakes. `SceneConfig` has every
  value. `CloudShadows` lays drifting shadows over it.
- `water`: `Wake`, the trail of a swimmer or a boat.
- The `lake` example.

## 0.9.0

- `sprites`: `SpriteAtlas`, the textures of an atlas and the lookup of its sprites and sheets; `SpriteDraw` and
  `draw_sorted`, the queue for sprites, shadows, water, particles and light; `draw_depth`, the same queue as depths.
  `SpriteConfig` has every value and `sprites::marks` what each vertex tells a scene shader.
- `lighting`: `cast_pieces` and `ground_diamonds`, the soft round shadow under a moving body.
- `projection`: `VoxelFaces` and `voxel_faces`, a small block on the screen.
- The `forest` example.

## 0.8.0

- `presentation`: the scene on a texture and one last pass over it. `PhaseGrade` is the colour of a phase, and
  `GradeTransition` fades between them; depth of field and haze read a `DepthMap`; `ScreenEffect` runs GLSL of the game
  inside the pass; `BlurFade` blurs what is behind a menu. `GradeConfig` has every value.
- `lights`: lamps that flicker and fade in, the small maps their light is painted on, and windows whose light is covered
  by what stands in front.
- `gpu`: `load_glsl`, and `GpuSuite` to test what shaders draw.
- `perf`: `PerfLog`, percentiles and dropped frames of the last seconds.
- `scene_order`: `scene_key` and `ground_key`, the draw keys of a cell.
- The `night` example.

## 0.7.0

- `creatures`: animals that wander near their home, rest, hop, climb, flee and make way. A `Species` of the game says how
  with `WanderConfig`; `BirthRule` decides where they are born and `Crowd` keeps those of the live chunks.
- `camera`: `CameraFocus`, the level a camera looks at as it follows someone up and down the land.
- The `walk` example has hens.

## 0.6.0

- `actors`: `Walker`, an actor that walks, runs, jumps, takes stairs, climbs ledges, bumps into things and never gets
  lost. `WalkerConfig` has every value, `Ground` is the world under its feet and `Moves` is for the game's own moves,
  such as swimming or flying.
- `terrain`: `Material::grip`, for slippery ground. Ice has a fifth of the grip of anything else.
- The `walk` example.

## 0.5.0

- `world`: `ChunkManager` makes, fills, shows and lets go of the chunks around the player, on threads or within a time
  budget; `WorldContent` says what the world is made of. `ChunkArchive`, `WorldSave` and `SaveFormat` keep it between games.
- `grid`: `ChunkGrid`, for chunks of any size. `TerrainGenerator::generate_chunk_with`, `flat_chunk_with` and
  `ChunkViewConfig::grid` take it.

To update: the `scene_order::CHUNK_*` constants are now `world::StreamConfig::DEFAULT`; `chunk_map_area_with` and
`patch_of_with` take the `ChunkGrid` first; a `ChunkViewConfig` written in full needs its `grid`.

## 0.4.0

- `biomes`: regions of the world from the game's own biomes, with the groves of each one, and `Patches` such as lakes.
- `wfc`: wave function collapse that fills a chunk with the game's own things, by weights, caps, families and clumps,
  at once or in steps.

## 0.3.0

- `footprint`: things that cover several cells, how much of each they block, and the strips their drawing is cut in.
- `debris`: models that come apart into their pieces, fall over the terrain and go together again, with
  `DebrisConfig` for every value and `ModelUnits` for the scale of the modelling tool.
- `random`: `RandomStream`, numbers in order from a seed.

## 0.2.0

- `time`: a day cycle with any number of phases, each with its length in ticks and on the clock; the world clock; a
  round dial. `lighting::PhaseLight` holds the sun of a phase.
- `terrain`: a game can declare its own materials with the `Material` trait. `TerrainColumn`, `TerrainBlock`,
  `TerrainGenerator`, `TerrainFace`, the masks and the roads take any of them, and `TerrainMaterial` is the default.
- `paths`: `connect_roads_with`, `pave_with` and `place_stairs_with` take the materials of the road.
- The terrain example has dawns and nights.

Nothing that used `TerrainMaterial` has to change.

## 0.1.0

First version.

- `iso-engine-core`: grid, projection, camera, terrain, paths, lighting, water, scene order, assets, simulation and
  deterministic math, with a configuration type for the defaults of each system.
- `iso-engine`: prelude, Macroquad re-export and the terrain example.
