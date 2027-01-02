"""The shapes models are built from, and the maths of where they are solid.

Lengths are voxels: a tile is 128 by 128 and a block of height is 85. A model stands on z = 0 with the middle of its
anchor tile at the origin; x runs down and right on the screen, and y down and left.
"""
import math
from dataclasses import dataclass, replace

import numpy as np

from .template import BLOCK

STRAIGHT = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
BOX, ELLIPSOID, CYLINDER = "box", "ellipsoid", "cylinder"


@dataclass(frozen=True)
class Curve:
    """A rounded solid, `|x/a|^e + |y/b|^e + |z/c|^e <= 1`, that the outside of a shape follows.

    It is given in the shape's own axes. `along_x` has an exponent for each side of x. `axes` limits the pull to some
    axes, and `keep` pulls each point towards the part of the shape nearest to the middle of the solid.
    """

    centre: tuple
    half: tuple
    along_x: tuple = (6, 6)
    along_y: float = 6
    along_z: float = 6
    axes: tuple = (0, 1, 2)
    keep: bool = False


@dataclass(frozen=True)
class Shape:
    """One solid of a model. The functions of this module make them."""

    centre: tuple
    half: tuple
    color: str
    kind: str = BOX
    round: float = 0.0
    turn: tuple = STRAIGHT
    shear: tuple = None
    curve: Curve = None
    flat: int = 0  # with a value, the faces of a box stay flat between its round edges, cut this many times


def box(x, y, z, width, depth, height, color, round=2.0, flat=1):
    """A box with round edges that stands on height `z`, its middle over (`x`, `y`). With `flat=0` its faces are soft."""
    half = (width / 2, depth / 2, height / 2)
    return Shape((x, y, z + height / 2), half, color, round=min(round, *half), flat=flat)


def ball(x, y, z, width, depth, height, color):
    """An ellipsoid that stands on height `z`."""
    return Shape((x, y, z + height / 2), (width / 2, depth / 2, height / 2), color, ELLIPSOID)


def pole(x, y, z, radius, height, color, round=1.0):
    """An upright cylinder that stands on height `z`."""
    upright = rotation(pitch=90)
    round = min(round, radius, height / 2)
    return Shape((x, y, z + height / 2), (height / 2, radius, radius), color, CYLINDER, round, upright)


def rotation(yaw=0.0, pitch=0.0, roll=0.0):
    """The matrix that rolls around x, then tips x up by `pitch`, then turns around z by `yaw`, in degrees."""
    yaw, pitch, roll = (math.radians(angle) for angle in (yaw, pitch, roll))
    around_x = ((1, 0, 0), (0, math.cos(roll), -math.sin(roll)), (0, math.sin(roll), math.cos(roll)))
    around_y = ((math.cos(pitch), 0, -math.sin(pitch)), (0, 1, 0), (math.sin(pitch), 0, math.cos(pitch)))
    around_z = ((math.cos(yaw), -math.sin(yaw), 0), (math.sin(yaw), math.cos(yaw), 0), (0, 0, 1))
    return product(around_z, product(around_y, around_x))


def product(a, b):
    """Two 3 by 3 matrices, the second applied first."""
    return tuple(tuple(sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)) for i in range(3))


def turned(shape, yaw=0.0, pitch=0.0, roll=0.0):
    """The shape turned in place."""
    return replace(shape, turn=product(rotation(yaw, pitch, roll), shape.turn))


def moved(shape, x=0.0, y=0.0, z=0.0):
    """The shape somewhere else."""
    cx, cy, cz = shape.centre
    return replace(shape, centre=(cx + x, cy + y, cz + z))


def upside_down(shape, blocks):
    """The shape of a model `blocks` tall turned over on its feet, which is what water shows of it."""
    x, y, z = shape.centre
    flip = ((1, 0, 0), (0, 1, 0), (0, 0, -1))
    return replace(shape, centre=(x, y, BLOCK * blocks - z), turn=product(flip, shape.turn))


def extent(shape):
    """Half the size of the box, along the axes of the world, that holds the shape."""
    axes = np.array(shape.turn, float)
    if shape.shear is not None:
        axes = axes @ np.array(shape.shear, float)
    return np.abs(axes) @ np.array(shape.half, float)


def distance(shape, points):
    """How far each of `points` (n by 3) is from the surface of the shape; under zero inside. Curves are left out."""
    local = (np.asarray(points, float) - shape.centre) @ np.array(shape.turn, float)
    if shape.shear is not None:
        local = local @ np.linalg.inv(np.array(shape.shear, float)).T
    half = np.array(shape.half, float)
    if shape.kind == ELLIPSOID:
        return (np.sqrt(((local / half) ** 2).sum(axis=1)) - 1) * half.min()
    if shape.kind == CYLINDER:
        across = np.hypot(local[:, 1], local[:, 2] * (half[1] / half[2]))
        reach = np.stack([np.abs(local[:, 0]) - (half[0] - shape.round), across - (half[1] - shape.round)], axis=1)
    else:
        reach = np.abs(local) - (half - shape.round)
    outside = np.sqrt((np.maximum(reach, 0) ** 2).sum(axis=1))
    return outside + np.minimum(reach.max(axis=1), 0) - shape.round
