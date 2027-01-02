import importlib.util
import math
import os
import unittest
from pathlib import Path

import numpy as np
from PIL import Image

from iso_assets import mesh, template
from iso_assets.__main__ import main
from iso_assets.config import RenderConfig
from iso_assets.finish import Finish, light_of
from iso_assets.shapes import ball, box, pole

from .test_pack import Folder

REQUIRED = os.environ.get("ISO_ASSETS_BLENDER_REQUIRED") == "1"
if REQUIRED or importlib.util.find_spec("bpy"):
    from iso_assets import blender
else:
    blender = None

GREEN, ORANGE = "#40a040", "#e08030"
FAST = RenderConfig(samples=4, normal_samples=2, denoise=False, sheet_scale=25)


def pixels_of(path):
    with Image.open(path) as image:
        return np.asarray(image.convert("RGBA")).astype(int)


class Finishes(unittest.TestCase):
    def test_colors_become_light(self):
        self.assertEqual(light_of("#ff0000"), (1, 0, 0, 1))
        self.assertAlmostEqual(light_of("#808080")[0], 0.2159, places=4)

    def test_only_what_exists_can_be_set(self):
        self.assertEqual(Finish(roughness=0.4).roughness, 0.4)
        self.assertEqual(Finish().roughness, 1)
        for name in ("shine", "mesh", "__doc__"):
            with self.assertRaises(TypeError):
                Finish(**{name: 1})

    def test_the_facet_reaches_the_mesh(self):
        big = [ball(0, 0, 0, 120, 120, 120, GREEN)]
        self.assertLess(len(Finish(facet=math.inf).mesh(big).faces), len(Finish().mesh(big).faces))


@unittest.skipUnless(blender, "needs bpy")
class Blender(Folder):
    def test_a_tile_lands_on_the_canvas_to_the_pixel(self):
        blender.render([box(0, 0, 0, 128, 128, 85, GREEN, round=0)], (1, 1, 1), "out/sprite.png", config=FAST)
        sprite, normals = pixels_of("out/sprite.png"), pixels_of("out/normal.png")
        self.assertEqual(sprite.shape, (853, 1024, 4))
        rows, columns = np.nonzero(sprite[..., 3] > 127)
        for got, wanted in ((columns.min(), 0), (columns.max(), 1023), (rows.min(), 0), (rows.max(), 852)):
            self.assertLessEqual(abs(got - wanted), 2)
        np.testing.assert_allclose(sprite[250, 512], (0x40, 0xA0, 0x40, 255), atol=3)
        np.testing.assert_allclose(normals[250, 512, :3], (128, 128, 255), atol=2)
        np.testing.assert_allclose(normals[600, 300, :3], (128, 0, 128), atol=2)
        np.testing.assert_allclose(normals[600, 724, :3], (255, 128, 128), atol=4)

    def test_water_shows_a_model_upside_down(self):
        cap = [pole(0, 0, 0, 6, 80, GREEN), box(0, 0, 60, 60, 60, 20, ORANGE)]
        blender.render(cap, (1, 1, 1), "out/sprite.png", config=FAST)
        blender.render(cap, (1, 1, 1), "out/reflection.png", config=FAST, below=True)

        def height_of_cap(path):
            drawn = pixels_of(path)
            return np.nonzero((drawn[..., 0] > 150) & (drawn[..., 3] > 0))[0].mean()

        self.assertLess(height_of_cap("out/sprite.png") + 150, height_of_cap("out/reflection.png"))

    def test_an_icon_is_seen_from_the_front(self):
        front = RenderConfig(samples=2, normal_samples=2, denoise=False, front=True, front_middle=10)
        blender.render([box(0, 0, 0, 20, 20, 20, GREEN)], (1, 1, 1), "out/icon.png", config=front)
        normals = pixels_of("out/icon.normal.png")
        np.testing.assert_allclose(normals[426, 512, :3], (255, 128, 128), atol=2)

    def test_a_game_brings_its_own_finish(self):
        seen = []

        class Glossy(Finish):
            roughness = 0.2
            glow = {ORANGE.upper(): 2.0}

            def surface(self, material, shader, color):
                seen.append((color, shader.inputs["Roughness"].default_value, shader.inputs["Emission Strength"].default_value))

            def form(self, obj):
                seen.append(obj.name)

        blender.clear()
        both = mesh.mesh_of([box(0, 0, 0, 9, 9, 9, GREEN), box(0, 0, 9, 9, 9, 9, ORANGE)])
        made = blender.add(both, Glossy())
        self.assertEqual([item if isinstance(item, str) else item[0] for item in seen], [GREEN, ORANGE, "model"])
        self.assertAlmostEqual(seen[0][1], 0.2, places=5)
        glow = made.data.materials[1].node_tree.nodes["Principled BSDF"].inputs["Emission Strength"]
        self.assertEqual(glow.default_value, 2)
        seen.clear()
        blender.add(both, Glossy(), bare=True)
        blender.add(both, formed=False, materials={GREEN: made.data.materials[0]})
        self.assertEqual(seen, [])

    def test_solids_are_cut_joined_and_painted(self):
        blender.clear()
        made = blender.add(mesh.mesh_of([box(0, 0, 0, 40, 40, 20, GREEN), box(20, 0, 0, 40, 40, 20, GREEN)]))
        blender.fuse(made)
        blender.carve(made, mesh.block((-5, -5, 10), (5, 5, 30), ORANGE))
        names = [material.name.split(".")[0] for material in made.data.materials]
        self.assertIn(ORANGE, names)
        floor = [p for p in made.data.polygons if abs(p.center[0]) < 5 and abs(p.center[1]) < 5 and 9 < p.center[2] < 11]
        self.assertTrue(floor and all(names[p.material_index] == ORANGE for p in floor))
        blender.carve(made, mesh.block((-50, -50, 0), (0, 50, 30)), operation="INTERSECT")
        self.assertLessEqual(max(v.co.x for v in made.data.vertices), 0.01)
        before = len(made.data.polygons)
        blender.join(made, mesh.block((50, 0, 0), (60, 9, 9), ORANGE))
        self.assertEqual(len(made.data.polygons), before + 6)
        blender.paint(made, [box(0, 0, 0, 400, 400, 400, "#123456", round=0)],
                      extra=lambda point: ORANGE if point[0] > 45 else None, only=lambda face: face.center.x > -1000)
        colors = {made.data.materials[p.material_index].name.split(".")[0] for p in made.data.polygons}
        self.assertEqual(colors, {"#123456", ORANGE})
        blender.paint(made, only=lambda face: False)

    def test_melted_shapes_are_one_skin_with_their_colors(self):
        blender.clear()
        made = blender.add(mesh.mesh_of([box(0, 0, 0, 20, 20, 20, GREEN), box(18, 0, 0, 20, 20, 20, ORANGE)]))
        blender.melt(made, skin=2, smoothing=2)
        left = {p.material_index for p in made.data.polygons if p.center.x < 5}
        right = {p.material_index for p in made.data.polygons if p.center.x > 14}
        self.assertEqual((left, right), ({0}, {1}))

    def test_meshes_are_exported(self):
        crate = mesh.mesh_of([box(0, 0, 0, 9, 9, 9, GREEN)])
        blender.export({"crate": crate, "other": crate}, "out")
        for name in ("crate", "other"):
            written = Path(f"out/{name}.glb").read_bytes()
            self.assertEqual(written[:4], b"glTF")
            self.assertIn(f'"name":"{GREEN}"'.encode(), written, "every file calls its material as its color")

    def test_the_command_renders_what_is_missing_and_what_is_named(self):
        Path("models.py").write_text(
            "from iso_assets.config import RenderConfig\nfrom iso_assets.models import Model, Sheet\n"
            "from iso_assets.shapes import box\n"
            "nose = [box(0, 0, 0, 20, 20, 20, '#40a040'), box(16, 0, 8, 12, 6, 6, '#e08030')]\n"
            "MODELS = {'thing/nose': Model(nose, reflection=True)}\n"
            "SHEETS = {'walker/turn': Sheet(lambda: [nose], (352, 397, 320, 320), ('south-east', 'north-west'))}\n"
            "RENDER = RenderConfig(samples=2, normal_samples=2, denoise=False, sheet_scale=25)\n")
        main(["render", "models.py"])
        folder = Path("assets/thing/nose")
        self.assertEqual(sorted(path.name for path in folder.iterdir()),
                         ["data.json", "normal.png", "reflection.normal.png", "reflection.png", "sprite.png"])
        turn = pixels_of("assets/walker/turn.png")
        self.assertEqual(turn.shape, (160, 80, 4))
        seen = [(half[..., 0] > 190).sum() for half in (turn[:80], turn[80:])]
        self.assertGreater(seen[0], 2 * seen[1])
        self.assertEqual(pixels_of("assets/walker/turn.normal.png").shape, turn.shape)
        times = {path: path.stat().st_mtime_ns for path in Path("assets").rglob("*.png")}
        main(["render", "models.py"])
        self.assertEqual(times, {path: path.stat().st_mtime_ns for path in times})
        main(["render", "models.py", "thing/nose"])
        changed = {path.parent.name for path in times if path.stat().st_mtime_ns != times[path]}
        self.assertEqual(changed, {"nose"})
        with self.assertRaisesRegex(SystemExit, "has no thing/other"):
            main(["render", "models.py", "thing/other"])


if __name__ == "__main__":
    unittest.main()
