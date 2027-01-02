"""The command: `python3 -m iso_assets render | pack | volumes`. See docs/ASSETS.md."""
import argparse
import json
import sys
from dataclasses import fields
from pathlib import Path

from .config import PackConfig
from .models import Kit
from .tree import folder, normal_path, write_data, write_grid


def render(args):
    """Renders what has no artwork yet, or everything that is named."""
    kit = Kit(args.models)
    unknown = sorted(set(args.names) - set(kit.models) - set(kit.sheets))
    if unknown:
        raise ValueError(f"{args.models} has no {', '.join(unknown)}")
    jobs = []
    for name, model in kit.models.items():
        for file in ("sprite.png", "reflection.png")[:1 + model.reflection]:
            jobs.append((name, folder(args.assets, name) / file))
    jobs += [(name, folder(args.assets, name).with_suffix(".png")) for name in kit.sheets]
    jobs = [(name, path) for name, path in jobs
            if (name in args.names if args.names else args.all or not (path.exists() and normal_path(path).exists()))]
    if jobs:
        from . import blender
    for name, path in jobs:
        if name in kit.sheets:
            sheet = kit.sheets[name]
            poses = sheet.build()
            write_grid(args.assets, name, len(poses), sheet.cell, sheet.facings, sheet.names)
            blender.render_sheet(poses, sheet.cell, path, sheet.facings, kit.finish, kit.render)
        else:
            model = kit.models[name]
            write_data(args.assets, name, model.tiles)
            blender.render(model.build(), model.tiles, path, kit.finish, kit.render, below=path.name == "reflection.png")
        print(f"rendered {path}", flush=True)
    print(f"{len(jobs)} rendered")


def pack(args):
    """Packs the tree of assets."""
    from .pack import pack as pack_all
    out = Path(args.out)
    lite = (None, None) if args.no_lite else (out / "lite" / "atlas.png", out / "lite.json")
    document = pack_all(args.assets, out / "atlas.png", out / "assets.json", *lite, pack_config(args.config))
    sheets = sum("sheet" in entry for entry in document["entries"])
    print(f"{out / 'atlas.png'}: {len(document['entries']) - sheets} sprites and {sheets} sheets")


def pack_config(path):
    """The `PackConfig` in a JSON file, which has only what changes."""
    if not path:
        return PackConfig()
    values = json.loads(Path(path).read_text(encoding="utf-8"))
    unknown = sorted(set(values) - {field.name for field in fields(PackConfig)})
    if unknown:
        raise ValueError(f"{path} has unknown settings: {', '.join(unknown)}")
    return PackConfig(**values)


def volumes(args):
    """Writes the solid shape of every model that throws a shadow."""
    from .volumes import encode, volume
    kit = Kit(args.models)
    solid = {f"{args.prefix}{name}.png": (model.tiles, volume(model.build(), model.tiles))
             for name, model in sorted(kit.models.items()) if model.shadow}
    path = Path(args.out)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(encode(solid))
    print(f"{path}: {len(solid)} volumes")


def main(argv=None):
    parser = argparse.ArgumentParser(prog="iso_assets", description="From models written in code to an atlas.")
    commands = parser.add_subparsers(required=True)

    command = commands.add_parser("render", help="models to sprites with normal maps; needs bpy")
    command.add_argument("models", help="Python file with MODELS, SHEETS and FINISH")
    command.add_argument("names", nargs="*", help="only these, even if they are rendered already")
    command.add_argument("--assets", default="assets", help="root of the assets (%(default)s)")
    command.add_argument("--all", action="store_true", help="everything, also what is rendered already")
    command.set_defaults(run=render)

    command = commands.add_parser("pack", help="sprites to an atlas")
    command.add_argument("--assets", default="assets", help="root of the assets (%(default)s)")
    command.add_argument("--out", default="content", help="folder of the atlas (%(default)s)")
    command.add_argument("--config", help="JSON file with settings of PackConfig")
    command.add_argument("--no-lite", action="store_true", help="without the half-size copy for phones")
    command.set_defaults(run=pack)

    command = commands.add_parser("volumes", help="models to shadow volumes")
    command.add_argument("models", help="Python file with MODELS")
    command.add_argument("--out", default="content/volumes.bin", help="file to write (%(default)s)")
    command.add_argument("--prefix", default=PackConfig.source_prefix, help="what the game calls the root (%(default)s)")
    command.set_defaults(run=volumes)

    args = parser.parse_args(argv)
    try:
        args.run(args)
    except (ValueError, OSError) as error:
        sys.exit(f"iso_assets: {error}")


if __name__ == "__main__":
    main()
