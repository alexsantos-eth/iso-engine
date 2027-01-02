# Getting started

## Add the engine

The engine is not on crates.io yet. Point Cargo at the repository, or at a checkout of it:

```toml
[dependencies]
iso-engine = { git = "https://github.com/alexsantos-eth/iso-engine" }
```

On Debian and Ubuntu, Macroquad's audio needs `libasound2-dev`. The toolchain is pinned in `rust-toolchain.toml`.

## The short way

Say what your game does in a step by implementing `Game`, and the engine does the rest: it makes the world around the
player, follows them with the camera and draws everything in order, with its shadows, its lamps, its wind and its water.

```rust
let engine = Engine::new(EngineConfig::DEFAULT, my_world)?;
let (engine, game) = engine.run(my_artwork, my_game).await;
```

The guide of the [`game`](../crates/iso-engine/src/game/mod.md) module goes through it, and the
[game example](../crates/iso-engine/examples/game/main.rs) is a whole game.

The rest of this page builds the same by hand, one system at a time. Read it to know what each one does, or to write a
loop of your own.

## Generate a world

```rust
use iso_engine::prelude::*;

let generator = TerrainGenerator::new(TerrainConfig {
    seed: 42,
    ..TerrainConfig::default()
})?;
let columns = generator.generate_chunk(ChunkCoord { cx: 0, cy: 0 });
```

A chunk is 32 by 32 `TerrainColumn`s. Each one has a coordinate, an elevation and a surface.

Let a `ChunkManager` ask for them as the player moves:

```rust
let mut world = ChunkManager::new(generator);

// Every frame:
world.set_focus(&[to_chunk_coord(player)]);
world.tick();
for chunk in world.terrain().visible_chunks() {
    draw(world.terrain().chunk(chunk));
}
```

To put trees and houses on it, implement `WorldContent`. The guide of the `world` module has an example.

## Put it on screen

Two transforms, kept apart on purpose:

1. **Projection** turns the ground into pixels. It never changes while the game runs.
2. **Camera** scales and moves those pixels. It changes every frame.

```rust
let block = project_block(GridPoint { x: 3.0, y: 5.0 }, elevation, projection);
let view = camera_transform(camera, screen, projection);

let screen_x = block.screen_x * view.scale + view.x;
let screen_y = block.screen_y * view.scale + view.y;
```

## Draw it in the right order

Draw from the back to the front: a larger `x + y` is farther away. For terrain alone, sorting by `x + y` is enough.
Once sprites stand on it, give everything a `DrawKey` from `get_draw_depth` and sort with `compare_draw_keys`.

## Follow the player

```rust
camera = follow_camera(camera, player, elapsed_ms, limits, CAMERA_FOLLOW_HALF_LIFE_MS);
let chunks = visible_chunks(camera, screen, projection, 0.05);
```

`visible_chunks` tells you which chunks are on screen, to draw no others. The last argument is a margin, as a share of the view.

## Run the rules at a fixed step

```rust
for _ in 0..stepper.consume_frame(elapsed_ms) {
    update_the_game();
}
draw_the_game(stepper.interpolation_alpha());
```

## Walk around

Say what the ground is like, and the engine moves the character:

```rust
impl Ground for MyWorld {
    fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn> { /* … */ }
    fn obstacles_at(&self, x: i32, y: i32) -> Vec<Obstacle> { /* … */ }
}

const HERO: WalkerConfig = WalkerConfig { run_speed: 6.0, ..WalkerConfig::DEFAULT };
let mut hero = HERO.spawn(&my_world, GridPoint { x: 0.0, y: 0.0 });

// Every frame:
hero.walk = ScreenDirections { up: true, ..Default::default() }.on_ground();
HERO.step(&mut hero, &my_world, &mut NoMoves, steps);
draw(hero.render_position(stepper.interpolation_alpha()));
```

The [walk example](../crates/iso-engine/examples/walk.rs) is a character you can play with.

The [terrain example](../crates/iso-engine/examples/terrain.rs) puts all of this together in one file.

## Draw it with sprites

Load the atlas and its manifest in a `SpriteAtlas`, queue what there is to see and draw it in one call:

```rust
let (frame, layout) = atlas.standing("/trees/oak.png", ground, tile_width).expect("it is in the atlas");
queue.push(SpriteDraw::whole(scene_key(x, y, elevation, 3, tile_height), ATLAS_TEXTURE, frame, layout));
draw_sorted(&mut atlas, None, &mut queue);
```

The [forest example](../crates/iso-engine/examples/forest.rs) does it with shadows, smoke and trees you can see through.

[Making artwork](ASSETS.md) shows how to get that atlas from models written in a few lines of Python.

## Draw the ground

Give each material its artwork in a `BlockSet`, implement `BlockWorld` for your land and queue the columns on screen, in
the same queue as the sprites:

```rust
let blocks = BlockSet::new()
    .with_plain(BasicMaterial::Cover, grass)
    .with_plain(BasicMaterial::Shore, sand)
    .with_blend(BasicMaterial::Cover, BasicMaterial::Shore, grass_to_sand);
collect_blocks(&world, &blocks, columns, view, screen, &mut queue);
```

The [blocks example](../crates/iso-engine/examples/blocks.rs) has roads, stairs and water too.

## Light it

Load a `SceneMaterial`, tell it the light and the water of the frame, and draw the queue with it:

```rust
scene.set_light(&light, (screen_width(), screen_height()));
scene.set_water(&water);
draw_sorted(&mut atlas, Some(scene.material()), &mut queue);
```

To see something in the water, queue its reflection too:

```rust
push_reflection(&ReflectionStyle::DEFAULT, water_at, (&sprite, Reflected::Standing), view, &mut queue);
```

The [lake example](../crates/iso-engine/examples/lake.rs) has water, foam, a wake and a sprite with normals.

## Give it shadows

Tell the engine what stands in each chunk by implementing `ShadowWorld`. `BakedShadows` bakes a little each frame, and
its texture goes to the scene shader:

```rust
let mut shadows = BakedShadows::new(masks, volumes, metrics, sun);
let scene = SceneMaterial::load(SceneConfig::DEFAULT, shadows.texture())?;

shadows.update(&world, &shown, get_frame_time());
shadows.collect_ground(chunk, columns, view, &mut queue);
```

The [shadows example](../crates/iso-engine/examples/shadows.rs) also shades the trees and who walks between them.

## Fill the air

Keep what flies in a `Swarm`, move it each frame and queue it with the sprites:

```rust
sparks.fly(elapsed_ms, &Flight { gravity: 1.3, ..Flight::DEFAULT });
for spark in &sparks {
    SparkStyle::DEFAULT.push(key, (spark.at, 0.03), tones, spark.fade(300.0) as f32, view, &mut queue);
}
```

The [sparks example](../crates/iso-engine/examples/sparks.rs) makes a fire, its smoke and snow.

## Let them play

List what a player can ask for by implementing `Action`. `Bindings` reads the keys, and `TouchControls` the fingers:

```rust
let asked = fingers.update(screen_width(), screen_height(), &read_touches(), get_time() * 1000.0);
let keys = bindings.directions([Do::Up, Do::Down, Do::Left, Do::Right]);
walker.walk = add_walks(keys.on_ground(), asked.walk);
walker.running = bindings.down(Do::Run) || asked.run;
```

The [controls example](../crates/iso-engine/examples/controls.rs) also lets the player change the keys and look around.

## Let them hear it

Name your sounds with types of your own and give `Mixer` the file of each. Some play once, and the beds of the world
repeat, as loud as they are close:

```rust
let mut mixer = Mixer::load(FILES, AudioConfig::DEFAULT).await;
mixer.play(Shot::Jump);
mixer.ease_bed(Bed::Waves, HearingConfig::DEFAULT.gain(columns_to_the_shore), elapsed_ms);
```

The [sounds example](../crates/iso-engine/examples/sounds.rs) makes its own sounds, so it needs no files.

## Start, save and speak their language

Load behind a bar, in the language of the player, and open where they left it:

```rust
let storage = Storage::new("saves");
let mut texts = Texts::parse("en", &[("en", ENGLISH), ("es", SPANISH)])?;
if let Some(language) = pick_language(&["en", "es"], device_languages()) {
    texts.set_language(language);
}
draw_while(load_everything(), || draw_my_bar(bar.advance(loaded, get_frame_time()), texts.text("load.wait"))).await;
let place = storage.read_json("place.json").unwrap_or(START);
// … and now and then, while they play:
storage.write_json("place.json", &place)?;
```

The [start example](../crates/iso-engine/examples/start.rs) has all of it.

## What they carry, and where they are

```rust
let left_over = bag.add("wood", 5, &|item: &str| (item == "wood").then_some(50));
let is_paid = bag.pay(&[ItemAmount::new("wood", 3)]);

map.update(column_of(hero.point()), elapsed_ms, |cell| land.column_at(cell), colour_of_the_ground);
MinimapStyle::DEFAULT.draw(&map, (90.0, 90.0), 150.0, |_| ORANGE);
```

See [`inventory`](../crates/iso-engine-core/src/inventory/mod.md) and
[`minimap`](../crates/iso-engine/src/minimap/mod.md), which also has a compass.

## Let them build

```rust
let mut hut = Placing::new(&config, "hut", ((2, 2), false), hero.point(), has_room);

// When they press the button that builds.
hut.confirm(&config, hero.point(), climb);

// Every frame. The player is walked off it, and then it goes up.
match hut.follow(&config, player, elapsed_ms, has_room) {
    PlacingStep::Walks(way) => hero.walk = way,
    PlacingStep::Raises => raise(hut.plan, hut.cell),
    PlacingStep::Waits | PlacingStep::Stuck => {}
}
```

See [`building`](../crates/iso-engine-core/src/building/mod.md), and `Game::ghosts` to show what is in hand.

## Teach them

```rust
// Every frame: what the player does, and what can be taught where they are.
let frame = coach.update(&mut learnt, elapsed_ms, |control| does(control), |control| can_teach(control));

if let Some((control, age_ms)) = coach.shown() {
    let show = KeysConfig::DEFAULT.show(keys_of(control), age_ms, foot, label, is_key_down);
    GuideStyle::DEFAULT.draw_keys(&show);
}
```

See [`guide`](../crates/iso-engine/src/guide/mod.md), which also has a cursor for who plays with their fingers.

## Add villages

A world has none until you ask for them:

```rust
let villages = WorldSettlements::new(seed, SettlementConfig::default())?.on_land(how_high);

// In `WorldContent::place`, before anything else grows.
villages.pave(RoadSurfaces::DEFAULT, &mut columns);
for lot in villages.lots_in(rect_of_the_chunk) {
    raise_something_on(lot);
}
```

See [`settlements`](../crates/iso-engine-core/src/settlements/mod.md) and the
[villages example](../crates/iso-engine/examples/villages.rs).

## Give it its final look

Draw the world on a `SceneTarget` and present it. The last pass colours it by the hour, blurs what is far and adds the
light of your lamps:

```rust
scene.begin();
draw_the_world();
scene.present(last_pass.as_ref(), &FrameLook { grade, lamps: Some(&lights), ..FrameLook::default() });
draw_the_interface();
```

The [night example](../crates/iso-engine/examples/night.rs) has all of it.

## Edit its worlds from inside

List what can be put up, and your game has an editor:

```rust
impl Blueprints for MyWorld {
    fn blueprint_id(&self, index: usize) -> Option<&str> {
        ["bench_x", "bench_y", "lamp"].get(index).copied()
    }
}

let mut maker = Maker::new(MakerConfig::DEFAULT, MakerChoices { surfaces, tints: 3, tops: 2 });
maker.play(engine, on_interface); // In `Game::input`.
maker.draw(engine);               // In `Game::interface`.
```

See [`maker`](../crates/iso-engine/src/maker/mod.md) and the [maker example](../crates/iso-engine/examples/maker.rs).

## See it without playing

Write what happens in a file, and let the game play it and keep the pictures:

```json
{
  "player": [7, 0],
  "phase": "evening",
  "steps": ["settle", { "shot": "before.png" }, { "walk": { "dir": [1, 0], "frames": 20 } }, { "shot": "after.png" }]
}
```

```rust
if let Some(file) = SceneFile::from_args()? {
    engine.run_scene(my_artwork, my_game, &file).await;
    return;
}
```

Say in `Scripted` how your game moves its player, and add steps of its own. See
[`testbed`](../crates/iso-engine/src/testbed/mod.md) and the [scenes of the game example](../crates/iso-engine/examples/game/scene.rs).

## Ship it to the web

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown --example terrain
```

Serve the `.wasm` from a page with Macroquad's
[`mq_js_bundle.js`](https://github.com/not-fl3/macroquad/blob/master/js/mq_js_bundle.js) and the engine's
[`iso-engine.js`](../crates/iso-engine/web/iso-engine.js):

```html
<!doctype html>
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>html, body, canvas { margin: 0; width: 100%; height: 100%; overflow: hidden; touch-action: none; background: #000; }</style>
<canvas id="glcanvas" tabindex="1"></canvas>
<script src="iso-engine.js"></script>
<script src="mq_js_bundle.js"></script>
<script>miniquad_add_plugin(isoEngine);</script>
<script>load("terrain.wasm");</script>
```

The order matters. The engine's file has to be there before the bundle makes its sound. It also keeps the saves.

**Keep the background black.** What you draw half transparent lets a little of the page through, so a white page would make
your dark panels pale.

**Ask for a tap before you start.** Browsers, and Safari on iOS above all, keep a page silent until the player touches it.
Show a "Tap to start" once the game has loaded:

```rust
ask_for_tap();
while !tap_arrived() {
    draw_text("Tap to start", 40.0, 40.0, 32.0, WHITE);
    next_frame().await;
}
```

On a computer, outside the browser, it goes straight on. The [audio guide](../crates/iso-engine/src/audio/mod.md#the-first-tap)
says what Safari asks for and how the engine deals with it.
