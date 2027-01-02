"""Where the files of an asset are.

An asset is a folder, `<root>/<category>/<name>/`:

    sprite.png              the colour, without light      normal.png              its normal map
    reflection.png          what water shows of it         reflection.normal.png   and its normal map
    data.json               id, name and footprint

A sheet of poses is `<root>/<who>/<sheet>.png`, with `<sheet>.normal.png` and its grid, `<sheet>.json`, next to it.
"""
import json
from pathlib import Path


def folder(root, asset):
    """The folder of `plant/round`."""
    return Path(root, *asset.split("/"))


def normal_path(sprite):
    """The normal map of an image: `normal.png` for `sprite.png`, and `<name>.normal.png` for any other."""
    sprite = Path(sprite)
    if sprite.name == "sprite.png":
        return sprite.with_name("normal.png")
    return sprite.with_suffix(".normal.png")


def write_data(root, asset, tiles, **extra):
    """Writes `data.json`. Whatever else the file says already is kept, its name included."""
    path = folder(root, asset) / "data.json"
    old = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
    name = asset.split("/")[-1].replace("_", " ").replace("-", " ").capitalize()
    new = {"id": asset.replace("/", "_"), "name": old.get("name", name), "tiles": "x".join(map(str, tiles))}
    data = {**new, **{key: value for key, value in old.items() if key not in new}, **extra}
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_grid(root, sheet, frames, cell, facings, poses=()):
    """Writes the grid of a sheet such as `walker/walk`."""
    path = folder(root, sheet).with_suffix(".json")
    data = {"frames": frames, "gap": 0.0, "cell": [float(side) for side in cell], "facings": list(facings)}
    if poses:
        data["poses"] = list(poses)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def read_grid(path):
    """The grid in a JSON file, or `None` if it does not hold one."""
    data = json.loads(Path(path).read_text(encoding="utf-8"))
    if not (isinstance(data, dict) and data.get("cell") and data.get("frames") and data.get("facings")):
        return None
    return data
