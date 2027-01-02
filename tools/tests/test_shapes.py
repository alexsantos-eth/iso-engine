import math
import unittest
from dataclasses import replace

import numpy as np

from iso_assets import mesh, template
from iso_assets.config import VolumeConfig
from iso_assets.shapes import Curve, ball, box, distance, extent, moved, pole, rotation, turned, upside_down
from iso_assets.volumes import encode, runs_of, volume


def at(*points):
    return np.array(points, float)


def size_of(made):
    points = np.array(made.verts)
    return points.min(axis=0), points.max(axis=0)


class Shapes(unittest.TestCase):
    def test_shapes_stand_on_their_height(self):
        for shape in (box(1, 2, 3, 10, 12, 14, "#fff000"), ball(1, 2, 3, 10, 12, 14, "#fff000")):
            self.assertEqual(shape.centre, (1, 2, 10))
            np.testing.assert_allclose(extent(shape), (5, 6, 7))
        np.testing.assert_allclose(extent(pole(0, 0, 0, 4, 30, "#fff000")), (4, 4, 15), atol=1e-9)

    def test_a_shape_is_never_rounder_than_it_can_be(self):
        self.assertEqual(box(0, 0, 0, 10, 10, 2, "#fff000", round=4).round, 1)
        self.assertEqual(pole(0, 0, 0, 2, 30, "#fff000", round=9).round, 2)

    def test_distance_tells_inside_from_outside(self):
        cube = box(0, 0, 0, 10, 10, 10, "#fff000", round=0)
        np.testing.assert_allclose(distance(cube, at((0, 0, 5), (8, 0, 5), (8, 9, 5))), (-5, 3, 5))
        np.testing.assert_allclose(distance(ball(0, 0, 0, 10, 10, 10, "#fff000"), at((0, 0, 5), (7, 0, 5))), (-5, 2))
        np.testing.assert_allclose(distance(pole(0, 0, 0, 3, 20, "#fff000"), at((0, 0, 10), (0, 5, 10), (0, 0, 24))), (-3, 2, 4))

    def test_round_corners_are_not_solid(self):
        corner = at((4.9, 4.9, 9.9))
        self.assertLess(distance(box(0, 0, 0, 10, 10, 10, "#fff000", round=0), corner)[0], 0)
        self.assertGreater(distance(box(0, 0, 0, 10, 10, 10, "#fff000", round=4), corner)[0], 0)

    def test_turning_follows_the_hand(self):
        east = np.array(rotation(yaw=90)) @ (1, 0, 0)
        up = np.array(rotation(pitch=90)) @ (1, 0, 0)
        rolled = np.array(rotation(roll=90)) @ (0, 1, 0)
        for got, wanted in ((east, (0, 1, 0)), (up, (0, 0, 1)), (rolled, (0, 0, 1))):
            np.testing.assert_allclose(got, wanted, atol=1e-12)

    def test_turned_shapes_keep_their_middle(self):
        beam = turned(box(0, 0, 0, 40, 4, 4, "#fff000"), yaw=90)
        np.testing.assert_allclose(extent(beam), (2, 20, 2), atol=1e-9)
        self.assertLess(distance(beam, at((0, 18, 2)))[0], 0)
        self.assertGreater(distance(beam, at((18, 0, 2)))[0], 0)

    def test_sheared_shapes_lean(self):
        leaning = replace(box(0, 0, 0, 10, 10, 20, "#fff000", round=0), shear=((1, 0, 1), (0, 1, 0), (0, 0, 1)))
        self.assertLess(distance(leaning, at((13, 0, 19)))[0], 0)
        self.assertGreater(distance(leaning, at((-4, 0, 19)))[0], 0)
        np.testing.assert_allclose(extent(leaning), (15, 5, 10))

    def test_upside_down_twice_is_the_same(self):
        shape = moved(turned(box(3, 4, 5, 6, 7, 8, "#fff000"), 10, 20, 30), x=2)
        again = upside_down(upside_down(shape, 2), 2)
        np.testing.assert_allclose(again.centre, shape.centre)
        np.testing.assert_allclose(again.turn, shape.turn)
        self.assertEqual(upside_down(box(0, 0, 0, 4, 4, 10, "#fff000"), 1).centre[2], template.BLOCK - 5)


class Meshes(unittest.TestCase):
    def test_a_mesh_fills_its_shape(self):
        for shape in (box(5, 0, 0, 20, 10, 30, "#fff000"), ball(5, 0, 0, 20, 10, 30, "#fff000"),
                      pole(5, 0, 0, 10, 30, "#fff000"), box(5, 0, 0, 20, 10, 30, "#fff000", flat=0)):
            low, high = size_of(mesh.shape_mesh(shape))
            np.testing.assert_allclose((low + high) / 2, shape.centre, atol=1e-6)
            np.testing.assert_allclose((high - low) / 2, extent(shape), atol=0.05)

    def test_its_points_are_on_the_surface(self):
        for shape in (box(0, 0, 0, 20, 10, 30, "#fff000", round=4), pole(0, 0, 0, 10, 30, "#fff000")):
            self.assertLess(np.abs(distance(shape, mesh.shape_mesh(shape).verts)).max(), 0.01)

    def test_big_round_things_have_more_sides(self):
        small, big = (mesh.shape_mesh(ball(0, 0, 0, side, side, side, "#fff000")) for side in (10, 120))
        self.assertLess(len(small.faces), len(big.faces))
        coarse = mesh.shape_mesh(ball(0, 0, 0, 120, 120, 120, "#fff000"), facet=math.inf)
        self.assertEqual(len(coarse.faces), len(small.faces))

    def test_a_flat_box_has_flat_faces_and_a_sharp_one_few(self):
        flat = mesh.shape_mesh(box(0, 0, 0, 20, 20, 20, "#fff000"))
        largest = max(np.linalg.norm(np.subtract(flat.verts[f[0]], flat.verts[f[2]])) for f in flat.faces)
        self.assertGreater(largest, 20)
        self.assertEqual(len(mesh.shape_mesh(box(0, 0, 0, 20, 20, 20, "#fff000", round=0, flat=0)).faces), 6)

    def test_a_curve_pulls_in_what_is_out_of_it(self):
        ball_like = Curve((0, 0, 0), (10, 10, 10), (2, 2), 2, 2)
        plain = box(0, 0, 0, 20, 20, 20, "#fff000", round=0, flat=0)
        bent = mesh.shape_mesh(replace(plain, curve=ball_like))
        away = np.linalg.norm(np.subtract(bent.verts, plain.centre), axis=1)
        np.testing.assert_allclose(away, 10, atol=1e-3)
        level = mesh.shape_mesh(replace(plain, curve=replace(ball_like, axes=(0, 1))))
        self.assertAlmostEqual(max(v[2] for v in level.verts), 20, places=2)
        kept = mesh.shape_mesh(replace(plain, curve=replace(ball_like, centre=(0, 0, -14), keep=True)))
        self.assertLess(max(v[2] for v in kept.verts), 20)

    def test_meshes_add_up(self):
        both = mesh.mesh_of([box(0, 0, 0, 4, 4, 4, "#fff000"), ball(0, 0, 0, 4, 4, 4, "#00ffff")])
        again = mesh.Mesh()
        again.extend(both)
        again.extend(both)
        self.assertEqual(len(again.faces), 2 * len(both.faces))
        self.assertEqual(set(both.colors), {"#fff000", "#00ffff"})
        self.assertLess(max(map(max, again.faces)), len(again.verts))

    def test_cuts_are_closed(self):
        cut = mesh.solid([box(0, 0, 0, 20, 20, 20, "#fff000")], [(0, 2, 1), (2, 5, -1)])
        low, high = size_of(cut)
        np.testing.assert_allclose((high[0], low[2]), (2, 5))
        edges = {}
        for face in cut.faces:
            for a, b in zip(face, face[1:] + face[:1]):
                edges[frozenset((a, b))] = edges.get(frozenset((a, b)), 0) + 1
        self.assertEqual(set(edges.values()), {2})
        self.assertEqual(mesh.solid([box(0, 0, 0, 20, 20, 20, "#fff000")], [(0, -50, 1)]).faces, [])
        own = mesh.solid([box(0, 0, 0, 20, 20, 20, "#fff000")], own=lambda shape: [(0, 0, 1)])
        self.assertEqual(size_of(own)[1][0], 0)

    def test_a_block_has_its_corners(self):
        low, high = size_of(mesh.block((1, 2, 3), (4, 5, 6)))
        self.assertEqual((low.tolist(), high.tolist()), ([1, 2, 3], [4, 5, 6]))

    def test_outlines_are_closed_and_smooth(self):
        loops = mesh.outlines(lambda x, y: math.hypot(x, y) < 10 or math.hypot(x - 30, y) < 5, -40, 40)
        self.assertEqual(len(loops), 2)
        circle = max(loops, key=len)
        away = [math.hypot(x, y) for x, y in circle]
        self.assertLess(max(away) - min(away), 0.8)
        corner = mesh.outlines(lambda x, y: (x < 0) == (y < 0), -10, 10, blur=0)
        self.assertGreaterEqual(len(corner), 1)
        self.assertEqual(mesh.outlines(lambda x, y: False, -4, 4), [])


class Volumes(unittest.TestCase):
    def test_narrow_gaps_are_closed(self):
        row = np.zeros(40, bool)
        row[[0, 1, 4, 5, 20, 21, 22]] = True
        self.assertEqual(runs_of(row), [[0, 5], [20, 22]])
        self.assertEqual(runs_of(np.zeros(4, bool)), [])

    def test_a_crown_leaves_air_under_it(self):
        columns = volume([pole(0, 0, 0, 6, 60, "#fff000"), ball(0, 0, 50, 90, 90, 60, "#00ff00")], (1, 1, 2))
        at_rim = next(runs for x, y, runs in columns if (x, y) == (24, 16))
        in_the_middle = next(runs for x, y, runs in columns if (x, y) == (16, 16))
        self.assertGreater(at_rim[0][0], 55)
        self.assertEqual((in_the_middle[0][0], len(in_the_middle)), (0, 1))

    def test_what_is_outside_the_footprint_or_too_high_is_left_out(self):
        self.assertEqual(volume([box(500, 0, 0, 9, 9, 9, "#fff000")], (1, 1, 1)), [])
        columns = volume([box(0, 0, 0, 20, 20, 400, "#fff000", round=0)], (1, 1, 5))
        self.assertEqual(columns[0][2], [[0, 255]])
        self.assertEqual(volume([box(0, 0, 0, 20, 20, 400, "#fff000", round=0)], (1, 1, 1))[0][2], [[0, 84]])

    def test_columns_can_be_wider(self):
        slab = [box(0, 0, 0, 128, 128, 10, "#fff000", round=0)]
        self.assertEqual(len(volume(slab, (1, 1, 1))), 32 * 32)
        self.assertEqual(len(volume(slab, (1, 1, 1), VolumeConfig(column=8))), 16 * 16)
        with self.assertRaises(ValueError):
            volume(slab, (1, 1, 1), VolumeConfig(column=5))

    def test_the_file_says_what_it_is(self):
        blob = encode({"/a.png": ((1, 2, 1), [(3, 4, [[0, 9]])])}, VolumeConfig(column=8))
        self.assertEqual(blob[:4], b"ASVL")
        self.assertEqual(blob[6], 8)
        self.assertTrue(blob.endswith(bytes((3, 4, 1, 0, 9))))


class Template(unittest.TestCase):
    def test_footprints(self):
        self.assertEqual(template.tile_counts("3x1x5"), (3, 1, 5))
        self.assertEqual(template.tile_counts("2"), (2, 1, 1))
        self.assertEqual(template.tile_counts(None), (1, 1, 1))
        self.assertEqual(template.canvas_size((1, 1, 2)), (1024, 1194))

    def test_ink_is_measured_from_the_ground(self):
        whole = template.ink_box((1024, 853), (0, 0, 1024, 853), (1, 1, 1))
        self.assertEqual(whole, {"x": -0.5, "y": -0.583008, "width": 1.0, "height": 0.833008})
        half = template.ink_box((512, 427), (0, 0, 512, 427), (1, 1, 1))
        self.assertEqual(half["x"], -0.5)
        below = template.ink_box((1024, 853), (0, 0, 1024, 853), (1, 1, 1), below=True)
        self.assertEqual(below["y"], -0.25)

    def test_sheets_are_measured_from_the_same_point(self):
        self.assertEqual(template.sheet_box((0, 0, 1024, 853)), template.ink_box((1024, 853), (0, 0, 1024, 853), (1, 1, 1)))


if __name__ == "__main__":
    unittest.main()
