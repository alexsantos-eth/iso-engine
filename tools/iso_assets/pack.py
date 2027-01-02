"""Packs a tree of assets in atlas pages, with a manifest that says where everything is.

Each page has the colors on its upper two thirds and their normals, at half the size, under them, so the shader finds
the normal of any pixel without being told where it is. A sheet of poses is a texture of its own, with the normals on
its right half.
"""
import json
import os
import re
from concurrent.futures import ProcessPoolExecutor
from contextlib import nullcontext
from functools import partial
from pathlib import Path

from PIL import Image

from . import pixels, template
from .config import PackConfig
from .lite import pack_lite
from .tree import normal_path, read_grid

PADDING = 1  # empty pixels around every sprite


class Sprite:
    """A piece of artwork at the size of the atlas, cut to what is drawn."""

    def __init__(self, name, source, tiles, color, normals=None, ink=None):
        self.name, self.source, self.tiles = name, source, tiles
        self.color, self.normals, self.ink = color, normals, ink

    @property
    def size(self):
        return self.color.size


def find(root):
    """The images of the sprites under `root`, and those of the sheets."""
    root = Path(root)
    sheets = [path for path in sorted(root.glob("*/*.png"))
              if not path.name.endswith(".normal.png") and path.with_suffix(".json").exists()]
    sprites = [path for path in sorted(root.rglob("*.png")) if path.name in ("sprite.png", "reflection.png")]
    return sprites, sheets


def read_sprite(path, root, config=PackConfig()):
    """Reads `sprite.png` or `reflection.png` from the folder of an asset."""
    path = Path(path)
    asset = path.parent.relative_to(root).as_posix()
    data = path.with_name("data.json")
    tiles = json.loads(data.read_text(encoding="utf-8")).get("tiles") if data.exists() else None
    counts = template.tile_counts(tiles)
    scale = config.pixels_per_tile / template.TILE_WIDTH
    size = tuple(max(1, round(side * scale)) for side in template.canvas_size(counts))
    with Image.open(path) as image:
        color = pixels.shrink(image.convert("RGBA"), size)
    box = color.getchannel("A").getbbox()
    normals = None
    if normal_path(path).exists() and box:
        with Image.open(normal_path(path)) as image:
            normals = pixels.shrink(image.convert("RGBA"), size).crop(box)
    below = path.name == "reflection.png"
    ink = template.ink_box(size, box, counts, below) if box else None
    asset += "-reflection" if below else ""
    source = f"{config.source_prefix}{asset}.png"
    return Sprite(asset.replace("/", "_"), source, tiles, color.crop(box) if box else color, normals, ink)


def white_patch(config):
    """A plain white sprite, which shadows, light and particles are cut from."""
    source = config.white_patch
    name = source.removeprefix(config.source_prefix).strip("/").removesuffix(".png").replace("/", "_")
    return Sprite(name, source, None, Image.new("RGBA", (8, 8), (255, 255, 255, 255)),
                  ink={"x": -0.0125, "y": -0.0125, "width": 0.025, "height": 0.025})


def shelve(sizes):
    """Where each (width, height) goes, along shelves and never across two pages."""
    x = y = PADDING
    shelf, end, places = 0, template.PAGE_ROWS, []
    for width, height in sizes:
        if width + 2 * PADDING > template.PAGE_WIDTH or height + 2 * PADDING > template.PAGE_ROWS:
            raise ValueError(f"a sprite of {width} by {height} pixels does not fit a page")
        if x + width + PADDING > template.PAGE_WIDTH:
            x, y, shelf = PADDING, y + shelf + PADDING, 0
        if y + max(shelf, height) + PADDING > end:
            x, y, shelf = PADDING, end + PADDING, 0
            end += template.PAGE_ROWS
        places.append((x, y))
        x += width + PADDING
        shelf = max(shelf, height)
    return places


def page_path(atlas, page):
    """The file of a page: the atlas itself, and then `-1`, `-2` next to it."""
    atlas = Path(atlas)
    return atlas if page == 0 else atlas.with_name(f"{atlas.stem}-{page}{atlas.suffix}")


def drop_pages(atlas):
    """Deletes the pages after the first that an earlier run left."""
    page = 1
    while page_path(atlas, page).exists():
        page_path(atlas, page).unlink()
        page += 1


def matches(patterns, source):
    """Whether any pattern matches the start of a source."""
    return any(re.match(pattern, source) for pattern in patterns)


def lay_out(sprites, atlas, config=PackConfig()):
    """Writes the pages; returns the entries of the manifest and the height of all pages on top of each other."""
    sprites = sorted(sprites, key=lambda sprite: (-sprite.size[1], sprite.name))
    places = shelve(sprite.size for sprite in sprites)
    height = max((y + sprite.size[1] + PADDING for (_, y), sprite in zip(places, sprites)), default=1)
    size = (template.PAGE_WIDTH, template.PAGE_HEIGHT)
    pages = [Image.new("RGBA", size) for _ in range(-(-height // template.PAGE_ROWS))]
    for (x, y), sprite in zip(places, sprites):
        pages[y // template.PAGE_ROWS].paste(sprite.color, (x, y % template.PAGE_ROWS))
    for number, page in enumerate(pages):
        used = height - number * template.PAGE_ROWS + config.edge_rings
        pixels.bleed_rows(page, min(used, template.PAGE_ROWS), config.edge_rings)
    entries = []
    for (x, y), sprite in zip(places, sprites):
        frame = {"x": x, "y": y, "width": sprite.size[0], "height": sprite.size[1]}
        entries.append(_entry(sprite.name, "entity", sprite.source, sprite.tiles, frame=frame, ink=sprite.ink))
        if sprite.normals:
            normals = sprite.normals
            if matches(config.flush, sprite.source):
                normals = pixels.settle_columns(normals, config.flush_columns)
                normals = pixels.settle_ridge(normals, config.flush_ridge)
            normals = pixels.shrink(normals, tuple(-(-side // 2) for side in normals.size))
            normals = pixels.bleed_image(normals, config.normal_rings)
            normals.putalpha(255)
            row = template.PAGE_ROWS + y % template.PAGE_ROWS // 2
            pages[y // template.PAGE_ROWS].paste(normals, (x // 2, row))
    drop_pages(atlas)
    for number, page in enumerate(pages):
        page.save(page_path(atlas, number), optimize=True)
    return entries, height


def pack_sheet(path, folder, root, config=PackConfig()):
    """Writes the texture of a sheet; returns its entry, or `None` if its JSON is not a grid."""
    path = Path(path)
    grid = read_grid(path.with_suffix(".json"))
    if grid is None:
        return None
    rows, columns = len(grid["facings"]), int(grid["frames"])
    scale = config.pixels_per_tile * float(grid.get("density", 1.0)) / template.TILE_WIDTH
    cell = tuple(max(1, round(side * scale)) for side in grid["cell"][2:])
    size = (columns * cell[0], rows * cell[1])
    relief = normal_path(path)
    texture = Image.new("RGBA", (size[0] * (2 if relief.exists() else 1), size[1]))
    for file, side in ((path, 0), (relief, size[0])):
        if not file.exists():
            continue
        with Image.open(file) as sheet:
            sheet = sheet.convert("RGBA")
        across, down = sheet.width / columns, sheet.height / rows
        for row in range(rows):
            for column in range(columns):
                box = (round(column * across), round(row * down), round((column + 1) * across), round((row + 1) * down))
                pose = pixels.shrink(sheet.crop(box), cell)
                if side:
                    pose = pixels.covered(pose, config.normal_rings)
                texture.paste(pose, (side + column * cell[0], row * cell[1]))
    name = path.relative_to(root).with_suffix("").as_posix()
    target = Path(folder) / (name.replace("/", "_") + ".png")
    texture.save(target, optimize=True)
    frames = [{"x": column * cell[0], "y": row * cell[1], "width": cell[0], "height": cell[1]}
              for row in range(rows) for column in range(columns)]
    layout = {"columns": columns, "rows": rows, "facings": grid["facings"]}
    if grid.get("poses"):
        layout["poses"] = grid["poses"]
    return _entry(target.stem, "player", f"{config.source_prefix}{name}.json", None, frames=frames,
                  texture=target.as_posix(), textureSize={"x": 0, "y": 0, "width": size[0], "height": size[1]},
                  sheet=layout, ink=template.sheet_box(grid["cell"]))


def _entry(name, kind, source, tiles, frame=None, frames=None, ink=None, **sheet):
    entry = {"id": name, "kind": kind, "source": source, "dataTiles": tiles, "frame": frame, "frames": frames, **sheet,
             "anchor": {"x": 0.5, "y": 1.0}}
    if ink:
        entry["ink"] = ink
    return {**entry, "colorVariants": 1, "sway": None}


def pack(root, atlas, manifest, lite_atlas=None, lite_manifest=None, config=PackConfig(), workers=None):
    """Packs the assets under `root`, and a copy for phones if it has where to go; returns the manifest.

    Paths are written as they are given, so run it from where the game loads its files. With one worker, everything
    is done in this process.
    """
    atlas, manifest, root = Path(atlas), Path(manifest), Path(root)
    found, sheets = find(root)
    if not found and not sheets:
        raise ValueError(f"there are no assets in {root}")
    for path in (atlas, manifest):
        path.parent.mkdir(parents=True, exist_ok=True)
    workers = workers or os.cpu_count()
    with ProcessPoolExecutor(workers) if workers > 1 else nullcontext() as pool:
        each = partial(pool.map, chunksize=4) if pool else map
        sprites = list(each(partial(read_sprite, root=root, config=config), found))
        packed = list(each(partial(pack_sheet, folder=atlas.parent, root=root, config=config), sheets))
        names = [sprite.name for sprite in sprites] + [entry["id"] for entry in packed if entry]
        repeated = sorted({name for name in names if names.count(name) > 1})
        if repeated:
            raise ValueError(f"two assets would have the same name: {', '.join(repeated)}")
        if config.white_patch and all(sprite.source != config.white_patch for sprite in sprites):
            sprites.append(white_patch(config))
        entries, height = lay_out(sprites, atlas, config)
        entries += [entry for entry in packed if entry]
        document = {
            "schemaVersion": template.SCHEMA_VERSION,
            "atlas": atlas.as_posix(),
            "atlasSize": {"x": 0, "y": 0, "width": template.PAGE_WIDTH, "height": height},
            "entries": sorted(entries, key=lambda entry: entry["id"]),
        }
        manifest.write_text(json.dumps(document, indent=2, ensure_ascii=False), encoding="utf-8")
        if lite_atlas and lite_manifest:
            pack_lite(document, atlas, lite_atlas, lite_manifest, each, config)
    return document
