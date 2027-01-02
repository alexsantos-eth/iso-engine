"""The models of the `kit` example: some ground, what stands on it and someone who walks.

    PYTHONPATH=tools python3 -m iso_assets render crates/iso-engine/examples/kit/models.py --assets target/kit
"""
import math

from iso_assets.finish import Finish
from iso_assets.models import Model, Sheet
from iso_assets.shapes import ball, box, moved, pole, turned

GRASS, EARTH, SAND, STONE, PAVED = "#86b958", "#a87a55", "#ebd597", "#9aa3ad", "#cec4b2"
BARK, LEAVES, PLASTER, ROOF, DOOR = "#7d5539", "#5c9c50", "#efe3cb", "#c4593f", "#6d4a35"
IRON, FLAME, COAT, SKIN, HAIR, BOOTS = "#4a4e59", "#ffd27a", "#3f7fb5", "#f0c49a", "#5b3a29", "#3a3541"


def ground(side, top=None, thick=0):
    """A block that fills its tile, so that it meets the next ones, with a layer of something else on top."""
    earth = box(0, 0, 0, 128, 128, 85 - thick, side, round=0)
    return [earth, box(0, 0, 85 - thick, 128, 128, thick, top, round=0)] if thick else [earth]


def tree():
    return [
        pole(0, 0, 0, 9, 60, BARK),
        ball(0, 0, 44, 92, 92, 74, LEAVES),
        ball(-10, 12, 84, 66, 66, 56, LEAVES),
        ball(14, -6, 104, 48, 48, 42, LEAVES),
    ]


def rock():
    stone = box(0, 0, 0, 62, 48, 34, STONE, round=7)
    return [turned(stone, yaw=25), turned(box(22, -24, 0, 30, 26, 18, STONE, round=5), yaw=-15)]


def hut():
    roof = [turned(box(0, side * 23, 72, 104, 62, 8, ROOF), roll=-side * 42) for side in (-1, 1)]
    return [
        box(0, 0, 0, 84, 76, 62, PLASTER),
        turned(box(0, 0, 35, 82, 52, 52, PLASTER), roll=45),
        *roof,
        box(42, 0, 0, 5, 24, 40, DOOR, round=1),
        box(-12, 38, 24, 22, 4, 20, FLAME, round=1),
        box(-24, -14, 84, 14, 14, 38, STONE, round=1),
    ]


def lamp():
    return [
        pole(0, 0, 0, 10, 6, IRON),
        pole(0, 0, 0, 3, 76, IRON),
        box(0, 0, 76, 16, 16, 18, FLAME, round=3),
        box(0, 0, 94, 22, 22, 5, IRON),
    ]


def walker(moment):
    """Someone who looks along x, at a moment of their step from 0 to 1."""
    swing = math.sin(math.tau * moment)
    bob = 2.0 * abs(swing)
    limbs = []
    for side in (-1, 1):
        angle = 34 * swing * side
        leg = turned(box(0, side * 6, 0, 9, 9, 20, BOOTS), pitch=angle)
        limbs.append(moved(leg, x=9 * math.sin(math.radians(angle)), z=1))
        arm = turned(box(0, side * 15, 19 + bob, 7, 7, 18, COAT), pitch=-angle)
        limbs.append(moved(arm, x=-8 * math.sin(math.radians(angle))))
    return limbs + [
        box(0, 0, 16 + bob, 18, 23, 23, COAT, round=6),
        ball(0, 0, 36 + bob, 25, 25, 25, SKIN),
        ball(-3, 0, 42 + bob, 27, 27, 21, HAIR),
    ]


MODELS = {
    "ground/grass": Model(ground(EARTH, GRASS, 14), shadow=False),
    "ground/earth": Model(ground(EARTH), shadow=False),
    "ground/sand": Model(ground(SAND), shadow=False),
    "ground/road": Model(ground(EARTH, PAVED, 8), shadow=False),
    "plant/tree": Model(tree, (1, 1, 2), reflection=True),
    "thing/rock": Model(rock, reflection=True),
    "thing/hut": Model(hut, (1, 1, 2)),
    "thing/lamp": Model(lamp, (1, 1, 2), reflection=True),
}
SHEETS = {"walker/walk": Sheet([walker(n / 6) for n in range(6)], cell=(372, 322, 280, 310))}
FINISH = Finish(glow={FLAME: 1.0})
