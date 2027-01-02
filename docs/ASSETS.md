# Making artwork

`tools/iso_assets` turns models written in Python into the atlas your game loads. Blender renders each model on the
canvas of its tiles, with a normal map, so that the scene shader can light it at any hour.

![A village of small houses at dusk, with the lamps lit](images/kit-example.png)

`cargo run --example kit` is made this way from start to end. Its
[models](../crates/iso-engine/examples/kit/models.py) are about a hundred lines.

```text
models.py ── render ──> assets/<category>/<name>/sprite.png, normal.png ── pack ──> content/atlas.png, assets.json
          └─ volumes ─────────────────────────────────────────────────────────────> content/volumes.bin
```

Each step works alone. If you draw your sprites, or render them with something else, start at `pack`.

## Install

You need Python 3.13. Blender comes as a package, and only `render` uses it.

```sh
pip install -r tools/requirements.txt
export PYTHONPATH=path/to/iso-engine/tools
```

## Write a model

A model is a list of shapes:

```python
from iso_assets.models import Model
from iso_assets.shapes import ball, box, pole, turned

MODELS = {
    "plant/tree": Model([pole(0, 0, 0, 9, 60, "#7d5539"), ball(0, 0, 44, 92, 92, 74, "#5c9c50")], tiles=(1, 1, 2)),
    "thing/crate": Model([turned(box(0, 0, 0, 40, 40, 36, "#a87a55"), yaw=20)]),
}
```

- Lengths are voxels: **a tile is 128 by 128, and a block of height is 85**.
- A model stands on `z = 0`, with the middle of its tile at the origin. On the screen, `x` goes down and right, and `y`
  down and left.
- `tiles` is its footprint: tiles along x, tiles along y and blocks of height. What is outside is cut off. In a model of
  several tiles, the origin is the middle of the first one.
- With `reflection=True` it also gets what water shows of it, seen from below. With `shadow=False` it has no volume.
- Instead of a list you can give a function that makes it.

`iso_assets.shapes` has boxes, balls and poles, and `turned` and `moved` to place them. For more than that,
`iso_assets.mesh` cuts solids and traces outlines, and `iso_assets.blender` fuses, carves, paints and melts objects.

### Ground

A block of the ground fills its tile: `box(0, 0, 0, 128, 128, 85, color, round=0)`. Name its folder in `flush` when you
pack, or there will be a line of light between two blocks.

### Someone who walks

```python
from iso_assets.models import Sheet

SHEETS = {"walker/walk": Sheet([pose(n / 6) for n in range(6)], cell=(372, 322, 280, 310))}
```

Each pose is a list of shapes that looks along `x`. It is rendered in the sixteen facings of `actors::FACINGS`, in the
same order, so `facing_of` gives the row to draw. `cell` is the part of the canvas that is kept, as left, top, width and
height; the feet are at (512, 597) of a canvas of 1024 by 853. A sheet whose sidecar JSON has `"density": 2` is packed with twice the
pixels per tile, for a figure that is drawn at twice its size; it needs a render that has them.

## Render

```sh
python3 -m iso_assets render models.py                 # what has no artwork yet
python3 -m iso_assets render models.py plant/tree      # only this, again
python3 -m iso_assets render models.py --all
```

A sprite is its color and nothing else: there is no sun, only a white sky that leaves the joints a little darker. The
game adds the light.

### Your own style

The engine has no style: models look like plain matte paint. Yours is a `Finish`, and the file with the models says
which one it uses:

```python
from iso_assets.finish import Finish

class Wax(Finish):
    roughness = 0.5
    specular = 0.3
    glow = {"#ffd27a": 1.0}

    def surface(self, material, shader, color):
        shader.inputs["Subsurface Weight"].default_value = 0.2

    def form(self, obj):
        bend = obj.modifiers.new("soft", "SMOOTH")
        bend.iterations = 4

FINISH = Wax()
```

`surface` gets the Blender material of each color, to add textures, grain or anything else. `form` gets each object, for
modifiers that change its shape. `glow` makes a color give light in the render.

## Pack

Run it from the folder where your game loads its files, because the manifest keeps the paths as you give them:

```sh
python3 -m iso_assets pack --assets assets --out content --config pack.json
python3 -m iso_assets volumes models.py --out content/volumes.bin
```

It writes:

| File | What it is | Read with |
| --- | --- | --- |
| `atlas.png`, `atlas-1.png`… | Every sprite, in pages of 4096 by 4095 | `SpriteAtlas`, or `Artwork` with one page |
| `<who>_<sheet>.png` | A sheet of poses, with its normals on the right half | `SpriteAtlas::add_sheets` |
| `assets.json` | Where everything is | `AssetManifest`, then `validate_manifest` |
| `lite/`, `lite.json` | All of it at half the size, for phones | `LiteAtlas`, then `lighten_manifest` |
| `volumes.bin` | The solid shape of each model | `ShadowVolumes::read` |

A page has colors on its upper two thirds and their normals, at half the size, under them: the shader knows where to
look. Artwork without a normal map is drawn as it is.

The game asks for a sprite by its source: `assets/plant/tree/sprite.png` is `/assets/plant/tree.png`. Shadows and
particles need a plain white sprite, and `pack` paints one if you do not bring it.

`pack.json` has the settings you change, and [Configuration](CONFIGURATION.md#asset-tools--packconfig) lists them all:

```json
{ "pixels_per_tile": 256, "flush": ["/assets/ground/"], "lite_flush": ["/assets/ground/"] }
```

## Load it

```rust,ignore
let manifest: AssetManifest = serde_json::from_str(&load_string("content/assets.json").await?)?;
validate_manifest(&manifest)?;
let page = load_image("content/atlas.png").await?;
let mut artwork = Artwork::new(&page, &manifest, |atlas| my_blocks(atlas));
let walk = load_texture("content/walker_walk.png").await?;
artwork.atlas.add_sheets(vec![("content/walker_walk.png".to_owned(), walk)], &manifest);
let artwork = artwork.with_volumes(ShadowVolumes::read(&load_file("content/volumes.bin").await?)?);
```

`Artwork`, which the game loop takes, has room for one page. If your atlas needs more, lower `pixels_per_tile` or load the
lite copy; a loop of your own can give `SpriteAtlas` as many as you like.

## From Python

The command is a thin layer over functions you can call: `blender.render`, `blender.render_sheet`, `pack.pack` and
`volumes.volume`. A game whose models are not in one file can write its own script with them.

## Test the tools

```sh
ISO_ASSETS_BLENDER_REQUIRED=1 python3 -m unittest discover -s tools -t tools
```

Without the variable, the tests that render are skipped where there is no Blender.
