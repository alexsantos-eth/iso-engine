"""Chooses the scenes that show what a change touches."""
import subprocess
from dataclasses import dataclass, field
from fnmatch import fnmatchcase
from pathlib import Path


@dataclass
class SceneMap:
    """Which scenes go with which files. `*` in a path also goes through folders."""

    scenes: str = "scenes"
    watch: list = field(default_factory=list)
    ignore: list = field(default_factory=list)
    default: list = field(default_factory=list)
    rules: list = field(default_factory=list)


def read_map(path):
    """The `SceneMap` in a text file with a rule per line: `<files> | <scenes>`."""
    scene_map = SceneMap()
    for number, line in enumerate(Path(path).read_text(encoding="utf-8").splitlines(), 1):
        line = line.split("#")[0].strip()
        if not line:
            continue
        key, bar, value = (part.strip() for part in line.partition("|"))
        if not (key and bar and value):
            raise ValueError(f"{path}:{number}: expected `<files> | <scenes>`")
        if key == "scenes":
            scene_map.scenes = value.rstrip("/")
        elif key in ("watch", "ignore"):
            getattr(scene_map, key).append(value)
        elif key == "default":
            scene_map.default += value.split()
        else:
            scene_map.rules.append((key, value.split()))
    return scene_map


def matches(file, patterns):
    return any(fnmatchcase(file, pattern) for pattern in patterns)


def pick(scene_map, changed, scenes):
    """The scenes, out of all of `scenes`, for the files that changed."""
    by_name = {Path(scene).stem: scene for scene in scenes}
    names = set()
    for file in changed:
        if file in scenes:
            names.add(Path(file).stem)
        elif Path(file).parent.as_posix() == scene_map.scenes or matches(file, scene_map.ignore):
            continue
        elif not scene_map.watch or matches(file, scene_map.watch):
            wanted = [wanted for pattern, wanted in scene_map.rules if fnmatchcase(file, pattern)] or [scene_map.default]
            names.update(name for name in by_name for patterns in wanted if matches(name, patterns))
    return sorted(by_name[name] for name in names)


def changed_files(base, repo="."):
    """What changed since a branch left `base`."""
    command = ["git", "-C", str(repo), "diff", "--name-only", "--no-renames", "-z", f"{base}...HEAD"]
    return [file for file in subprocess.run(command, check=True, stdout=subprocess.PIPE, encoding="utf-8").stdout.split("\0") if file]


def all_scenes(scene_map, repo="."):
    return [path.relative_to(repo).as_posix() for path in sorted((Path(repo) / scene_map.scenes).glob("*.json"))]
