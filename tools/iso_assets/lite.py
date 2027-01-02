"""The same artwork at half the size, for phones, which draw a tile smaller than the full one is.

It has pages of the same kind, filled more tightly so that everything fits in one if it can: one page is one texture on
any GPU. `iso_engine::assets::lighten_manifest` joins it with the manifest.
"""
import json
import re
import sys
from functools import partial
from pathlib import Path

from PIL import Image

from . import pixels, template

PADDING = 1


def half(size):
    """Half of a size, rounded up."""
    return -(-size // template.LITE_SCALE)


def half_of(frame):
    """The size of a frame in the lite atlas."""
    return half(frame["width"]), half(frame["height"])


class Skyline:
    """A page that is being filled: the outline of what is in it, as [x, y, width] runs."""

    def __init__(self):
        self.runs = [[0, 0, template.PAGE_WIDTH]]

    def place(self, width, height):
        """The lowest, then leftmost, place a `width` by `height` box fits at, or None."""
        best = None
        for first, (x, _, _) in enumerate(self.runs):
            if x + width > template.PAGE_WIDTH:
                break
            top, room, at = 0, width, first
            while room > 0:
                top = max(top, self.runs[at][1])
                room -= self.runs[at][2]
                at += 1
            if top + height <= template.PAGE_ROWS and (best is None or top < best[1]):
                best = (x, top)
        if best is None:
            return None
        self.raise_to(best[0], width, best[1] + height)
        return best

    def raise_to(self, x, width, top):
        """Lifts the outline between `x` and `x + width` to `top`."""
        kept = []
        for left, y, run in self.runs:
            right = left + run
            if left < x:
                kept.append([left, y, min(right, x) - left])
            if right > x + width:
                start = max(left, x + width)
                kept.append([start, y, right - start])
        kept.append([x, top, width])
        kept.sort()
        self.runs = []
        for run in kept:
            if self.runs and self.runs[-1][1] == run[1]:
                self.runs[-1][2] += run[2]
            else:
                self.runs.append(run)

    def height(self):
        """The rows in use."""
        return max(run[1] for run in self.runs)


def place_all(boxes):
    """Where each (width, height) goes, as (page, x, y), and the pages. Boxes take an even number of pixels, so that
    the normals of each start on a whole one."""
    pages, places = [Skyline()], []
    for width, height in boxes:
        width, height = (side + PADDING + (side + PADDING) % 2 for side in (width, height))
        if width > template.PAGE_WIDTH or height > template.PAGE_ROWS:
            raise ValueError(f"a sprite of {width} by {height} pixels does not fit a page")
        number = 0
        while (place := pages[number].place(width, height)) is None:
            number += 1
            if number == len(pages):
                pages.append(Skyline())
        places.append((number, *place))
    return places, pages


def arrange(entries, last=()):
    """The entries in the order they are packed, their places and the pages. What matches `last` goes last if there is
    more than one page."""
    def tallest(entry):
        return -half_of(entry["frame"])[1], entry["id"]

    def drawn_least(entry):
        return any(re.match(pattern, entry["source"]) for pattern in last), tallest(entry)

    ordered = sorted(entries, key=tallest)
    places, pages = place_all(half_of(entry["frame"]) for entry in ordered)
    if len(pages) > 1 and last:
        ordered.sort(key=drawn_least)
        places, pages = place_all(half_of(entry["frame"]) for entry in ordered)
    return ordered, places, pages


def lite_pages(manifest, atlas, target, config):
    """Writes the pages; returns the frames by id and the height of all pages on top of each other."""
    from .pack import drop_pages, matches, page_path
    rows = template.PAGE_ROWS
    count = -(-manifest["atlasSize"]["height"] // rows)
    full = [Image.open(page_path(atlas, page)).convert("RGBA") for page in range(count)]
    entries = [entry for entry in manifest["entries"] if "texture" not in entry]
    ordered, places, outlines = arrange(entries, config.lite_last)
    pages = [Image.new("RGBA", (template.PAGE_WIDTH, template.PAGE_HEIGHT)) for _ in outlines]
    frames = {}
    for entry, (number, x, y) in zip(ordered, places):
        frame, (width, height) = entry["frame"], half_of(entry["frame"])
        source, top = full[frame["y"] // rows], frame["y"] % rows
        color = source.crop((frame["x"], top, frame["x"] + frame["width"], top + frame["height"]))
        left, under = frame["x"] // 2, rows + top // 2
        normals = source.crop((left, under, left + half(frame["width"]), under + half(frame["height"])))
        color = pixels.shrink(color, (width, height))
        normals = pixels.shrink_normals(normals, (half(width), half(height)))
        if matches(config.lite_flush, entry["source"]):
            color, normals = pixels.close_outline(color, normals)
        pages[number].paste(color, (x, y))
        pages[number].paste(normals, (x // 2, rows + y // 2))
        frames[entry["id"]] = [x, number * rows + y, width, height]
    drop_pages(target)
    for number, page in enumerate(pages):
        pixels.bleed_rows(page, min(outlines[number].height() + config.edge_rings, rows), config.edge_rings)
        page.save(page_path(target, number), optimize=True)
    used = outlines[-1].height()
    print(f"lite atlas: {len(frames)} sprites in {len(pages)} page(s), the last one {used / rows:.0%} full")
    if len(pages) == 1 and used > config.nearly_full * rows:
        print("warning: the lite atlas is about to need a second page", file=sys.stderr)
    return frames, (len(pages) - 1) * rows + used


def lite_sheet(entry, folder, config):
    """Writes the texture of a sheet, pose by pose; returns its id and where it is."""
    columns, rows = entry["sheet"]["columns"], entry["sheet"]["rows"]
    with Image.open(entry["texture"]) as texture:
        texture = texture.convert("RGBA")
    width = entry["textureSize"]["width"]
    cell = (width // columns, entry["textureSize"]["height"] // rows)
    small = (half(cell[0]), half(cell[1]))
    across = columns * (texture.width // width)
    lite = Image.new("RGBA", (small[0] * across, small[1] * rows))
    for row in range(rows):
        for column in range(across):
            left, top = column * cell[0], row * cell[1]
            pose = texture.crop((left, top, left + cell[0], top + cell[1]))
            pose = pixels.shrink(pose, small) if column < columns else pixels.shrink_normals(pose, small)
            lite.paste(pose, (column * small[0], row * small[1]))
    color = lite.crop((0, 0, small[0] * columns, lite.height))
    lite.paste(pixels.bleed_image(color, config.edge_rings), (0, 0))
    target = Path(folder) / Path(entry["texture"]).name
    lite.save(target, optimize=True)
    return entry["id"], {"texture": target.as_posix(), "cell": list(small)}


def pack_lite(manifest, atlas, lite_atlas, lite_manifest, each, config):
    """Writes the lite atlas and the JSON that says where each sprite is in it."""
    lite_atlas, lite_manifest = Path(lite_atlas), Path(lite_manifest)
    if lite_atlas.parent.resolve() == Path(atlas).parent.resolve():
        raise ValueError("the lite atlas needs a folder of its own: its sheets have the same names as the full ones")
    for path in (lite_atlas, lite_manifest):
        path.parent.mkdir(parents=True, exist_ok=True)
    frames, height = lite_pages(manifest, atlas, lite_atlas, config)
    sheets = [entry for entry in manifest["entries"] if "texture" in entry]
    sheets = dict(each(partial(lite_sheet, folder=lite_atlas.parent, config=config), sheets))
    lite = {"atlas": lite_atlas.as_posix(), "height": height, "frames": dict(sorted(frames.items())), "sheets": sheets}
    lite_manifest.write_text(json.dumps(lite, separators=(",", ":")), encoding="utf-8")
