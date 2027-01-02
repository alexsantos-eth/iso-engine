"""The solid shape of each model, for `iso_engine::lighting::parse_shadow_volumes` to throw its shadow from.

A model is cut in square columns, and each keeps at most two runs of solid height: small gaps are closed, and the air
under a wide crown stays. Heights are bytes, so what is over three blocks is left out.
"""
import struct

import numpy as np

from .config import VolumeConfig
from .shapes import distance, extent
from .template import BLOCK, TILE

VERSION = 1
MAX_RUNS = 2
TALLEST = 255


def runs_of(solid):
    """The runs of `True` in a row of heights, as [lowest, highest], with the narrowest gaps closed."""
    edges = np.flatnonzero(np.diff(np.concatenate(([False], solid, [False]))))
    runs = [[int(low), int(high) - 1] for low, high in zip(edges[::2], edges[1::2])]
    while len(runs) > MAX_RUNS:
        gap = min(range(len(runs) - 1), key=lambda n: runs[n + 1][0] - runs[n][1])
        runs[gap][1] = runs[gap + 1][1]
        del runs[gap + 1]
    return runs


def volume(shapes, tiles, config=VolumeConfig()):
    """The columns of a model, as (column x, column y, runs), counted from its corner."""
    side = config.column
    if side <= 0 or TILE % side:
        raise ValueError(f"a tile of {TILE} voxels cannot be cut in columns of {side}")
    along, across, high = tiles
    tall = min(BLOCK * high, TALLEST + 1)
    size = (along * TILE // side, across * TILE // side)
    corner = -TILE // 2
    solid = np.zeros((*size, tall), bool)
    offsets = (side / 4, side * 3 / 4)
    for shape in shapes:
        reach = extent(shape)
        low, top = np.array(shape.centre) - reach, np.array(shape.centre) + reach
        xs = np.arange(max(0, int((low[0] - corner) // side)), min(size[0], int((top[0] - corner) // side) + 1))
        ys = np.arange(max(0, int((low[1] - corner) // side)), min(size[1], int((top[1] - corner) // side) + 1))
        zs = np.arange(max(0, int(low[2])), min(tall - 1, int(top[2])) + 1)
        if not (len(xs) and len(ys) and len(zs)):
            continue
        grid = np.stack(np.meshgrid(xs, ys, zs, indexing="ij"), axis=-1).reshape(-1, 3)
        inside = np.zeros(len(grid), bool)
        for dx in offsets:
            for dy in offsets:
                points = np.stack([corner + grid[:, 0] * side + dx, corner + grid[:, 1] * side + dy, grid[:, 2] + 0.5], axis=1)
                inside |= distance(shape, points) <= 0
        where = grid[inside]
        solid[where[:, 0], where[:, 1], where[:, 2]] = True
    return [(int(x), int(y), runs_of(solid[x, y])) for x, y in np.argwhere(solid.any(axis=2))]


def encode(volumes, config=VolumeConfig()):
    """The bytes of a file with `volumes`: {source: (tiles, columns)}."""
    out = bytearray(b"ASVL")
    out += struct.pack("<4HI", VERSION, config.column, TILE, BLOCK, len(volumes))
    for source, (tiles, columns) in volumes.items():
        name = source.encode()
        out += struct.pack("<H", len(name)) + name + struct.pack("<BBI", tiles[0], tiles[1], len(columns))
        for x, y, runs in columns:
            out += struct.pack("<3B", x, y, len(runs))
            for low, high in runs:
                out += struct.pack("<2B", low, high)
    return bytes(out)
