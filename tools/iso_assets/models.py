"""What the command reads from the file where a game builds its models."""
import importlib.util
import sys
from dataclasses import dataclass
from pathlib import Path

from .config import RenderConfig
from .finish import Finish
from .template import FACINGS


@dataclass(frozen=True)
class Model:
    """Something that stands still: a list of shapes, or a function that makes it."""

    shapes: object
    tiles: tuple = (1, 1, 1)  # tiles along x, tiles along y and blocks of height
    reflection: bool = False  # whether to render what water shows of it
    shadow: bool = True  # whether it has a volume to throw its shadow from

    def build(self):
        return self.shapes() if callable(self.shapes) else self.shapes


@dataclass(frozen=True)
class Sheet:
    """Someone who moves: a list of shapes for each pose."""

    poses: object
    cell: tuple  # the part of the canvas that is kept: left, top, width and height
    facings: tuple = FACINGS
    names: tuple = ()  # the name of each pose, if they have one

    def build(self):
        return self.poses() if callable(self.poses) else self.poses


class Kit:
    """The `MODELS`, `SHEETS`, `FINISH` and `RENDER` of a Python file; only what it has to say is needed."""

    def __init__(self, path):
        path = Path(path).resolve()
        sys.path.insert(0, str(path.parent))
        spec = importlib.util.spec_from_file_location(path.stem, path)
        module = importlib.util.module_from_spec(spec)
        sys.modules[path.stem] = module
        spec.loader.exec_module(module)
        self.models = getattr(module, "MODELS", {})
        self.sheets = getattr(module, "SHEETS", {})
        self.finish = getattr(module, "FINISH", Finish())
        self.render = getattr(module, "RENDER", RenderConfig())
