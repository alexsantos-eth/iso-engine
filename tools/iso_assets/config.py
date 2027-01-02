"""Every setting of the tools, with its default."""
from dataclasses import dataclass


@dataclass(frozen=True)
class RenderConfig:
    """How Blender renders."""

    samples: int = 32
    normal_samples: int = 8
    denoise: bool = True
    bounces: int = 3
    sky: float = 1.0  # light from all around; with 1, a face in the open shows its own color
    sheet_scale: int = 50  # percent of the canvas that the poses of a sheet are rendered at
    front: bool = False  # looks at the model from the front, for an icon, and not from the camera of the tiles
    front_middle: float = 28.0  # height, in voxels, of the middle of that view


@dataclass(frozen=True)
class VolumeConfig:
    """How finely the solid shape of a model is kept for its shadow."""

    column: int = 4  # voxels along each side of a column; a divisor of a tile


@dataclass(frozen=True)
class PackConfig:
    """How artwork is packed. Patterns are regular expressions that match sources from their start."""

    pixels_per_tile: float = 320.0
    source_prefix: str = "/assets/"  # what the game calls the root of the assets
    white_patch: str = "/assets/shadow/white.png"  # `SpriteConfig::white_patch`, painted if no asset is it; "" for none
    edge_rings: int = 2  # pixels that the color of a sprite is spread around it
    normal_rings: int = 3  # the same for its normals
    flush: tuple = ()  # blocks that are drawn side by side, whose edges get the normals of the faces next to them
    flush_columns: int = 2  # pixels of that on the left and on the right
    flush_ridge: int = 3  # pixels of that around the front edge of the top
    lite_flush: tuple = ()  # blocks drawn side by side, whose outline is closed at half size
    lite_last: tuple = ()  # what goes to a second page first, because it is drawn least
    nearly_full: float = 0.95  # share of the only page of the lite atlas that prints a warning

    def __post_init__(self):
        if self.pixels_per_tile <= 0:
            raise ValueError("pixels_per_tile has to be over zero")
        for name in ("flush", "lite_flush", "lite_last"):
            object.__setattr__(self, name, tuple(getattr(self, name)))
