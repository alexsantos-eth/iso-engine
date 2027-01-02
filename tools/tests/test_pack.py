import contextlib
import io
import json
import os
import tempfile
import unittest
from pathlib import Path

import numpy as np
from PIL import Image

from iso_assets import lite, pack, pixels, template, tree
from iso_assets.__main__ import main
from iso_assets.config import PackConfig

RED, BLUE, UP = (200, 30, 20, 255), (20, 40, 210, 255), (128, 128, 255, 255)
SMALL = PackConfig(pixels_per_tile=64)


def quiet(run, *args, **options):
    with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()) as errors:
        result = run(*args, **options)
    return result, errors.getvalue()


def image(path):
    with Image.open(path) as opened:
        return opened.convert("RGBA")


def drawn(size, box, color):
    image = Image.new("RGBA", size)
    image.paste(color, box)
    return image


class Folder(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        before = os.getcwd()
        self.addCleanup(os.chdir, before)
        os.chdir(scratch.name)

    def asset(self, name, color=RED, tiles=(1, 1, 1), box=(256, 200, 768, 600), normals=True, file="sprite.png"):
        tree.write_data("assets", name, tiles)
        path = tree.folder("assets", name) / file
        drawn(template.canvas_size(tiles), box, color).save(path)
        if normals:
            drawn(template.canvas_size(tiles), box, UP).save(tree.normal_path(path))

    def sheet(self, name="walker/walk", frames=3, normals=True, cell=(352, 297, 320, 320), poses=()):
        tree.write_grid("assets", name, frames, cell, ("east", "west"), poses)
        path = tree.folder("assets", name).with_suffix(".png")
        image = Image.new("RGBA", (160 * frames, 320))
        for column in range(frames):
            for row in range(2):
                left, top = 160 * column, 160 * row
                image.paste((50 * column + 50, 100 * row + 50, 9, 255), (left + 40, top + 40, left + 120, top + 150))
        image.save(path)
        if normals:
            image.save(tree.normal_path(path))

    def pack(self, config=SMALL, with_lite=True):
        where = ("out/lite/atlas.png", "out/lite.json") if with_lite else ()
        document, _ = quiet(pack.pack, "assets", "out/atlas.png", "out/assets.json", *where, config=config, workers=1)
        return {entry["id"]: entry for entry in document["entries"]}


class Tree(Folder):
    def test_data_keeps_what_it_does_not_know(self):
        tree.write_data("assets", "thing/big_lamp", (1, 1, 2), light=3)
        path = Path("assets/thing/big_lamp/data.json")
        data = json.loads(path.read_text())
        self.assertEqual(data, {"id": "thing_big_lamp", "name": "Big lamp", "tiles": "1x1x2", "light": 3})
        path.write_text(json.dumps({**data, "name": "Beacon"}))
        tree.write_data("assets", "thing/big_lamp", (2, 1, 2))
        self.assertEqual(json.loads(path.read_text()), {**data, "name": "Beacon", "tiles": "2x1x2"})

    def test_normals_are_next_to_their_image(self):
        self.assertEqual(tree.normal_path("a/sprite.png"), Path("a/normal.png"))
        self.assertEqual(tree.normal_path("a/reflection.png"), Path("a/reflection.normal.png"))

    def test_a_grid_is_read_back(self):
        tree.write_grid("assets", "walker/jump", 2, (1, 2, 3, 4), ("east",), ("up", "down"))
        grid = tree.read_grid("assets/walker/jump.json")
        self.assertEqual((grid["cell"], grid["poses"]), ([1, 2, 3, 4], ["up", "down"]))
        Path("assets/other.json").write_text("{}")
        self.assertIsNone(tree.read_grid("assets/other.json"))


class Pixels(unittest.TestCase):
    def test_bleeding_changes_colors_and_not_what_is_drawn(self):
        before = np.asarray(drawn((9, 9), (4, 4, 5, 5), RED))
        after = pixels.bleed(before, 2)
        np.testing.assert_array_equal(after[..., 3], before[..., 3])
        self.assertEqual(after[2, 2, :3].tolist(), list(RED[:3]))
        self.assertEqual(after[1, 1, :3].tolist(), [0, 0, 0])
        np.testing.assert_array_equal(pixels.bleed(before, 0), before)

    def test_normals_of_a_pose_are_marked_a_little_further(self):
        marked = np.asarray(pixels.covered(drawn((20, 20), (8, 8, 12, 12), UP), 3))
        self.assertEqual(marked[5, 5].tolist(), list(UP))
        self.assertEqual(marked[4, 4, 3], 0)

    def test_side_columns_repeat_the_next_one(self):
        image = drawn((40, 10), (0, 0, 40, 10), UP)
        image.paste(RED, (0, 0, 2, 10))
        image.paste(RED, (38, 0, 40, 10))
        self.assertEqual(set(pixels.settle_columns(image, 2).get_flattened_data()), {UP})
        self.assertIs(pixels.settle_columns(image, 0), image)

    def test_the_top_of_a_block_goes_over_its_ridge(self):
        image = Image.new("RGBA", (320, 267), RED)
        for x in range(320):
            edge = round(80 + min(x + 0.5, 320 - x - 0.5) / 2)
            image.paste(UP, (x, 0, x + 1, edge))
        settled = np.asarray(pixels.settle_ridge(image, 3))
        self.assertEqual(settled[162, 160].tolist(), list(UP))
        self.assertEqual(settled[170, 160].tolist(), list(RED))
        self.assertIs(pixels.settle_ridge(image, 0), image)

    def test_shrunk_normals_are_marked_or_not(self):
        small = pixels.shrink_normals(drawn((21, 21), (5, 5, 16, 16), UP), (10, 10))
        self.assertEqual(set(np.asarray(small)[..., 3].flat), {0, 255})

    def test_a_closed_outline_has_the_color_of_its_face(self):
        block = Image.new("RGBA", (40, 30))
        block.paste(BLUE, (2, 2, 38, 28))
        block.paste((9, 9, 9, 130), (1, 2, 2, 28))
        color, normals = pixels.close_outline(block, Image.new("RGBA", (20, 15), UP))
        self.assertEqual(color.getpixel((1, 15)), (*BLUE[:3], 255))
        self.assertEqual(normals.size, (20, 15))


class Shelves(unittest.TestCase):
    def test_sprites_never_touch_or_cross_a_page(self):
        sizes = [(700, 900), (900, 800), (1500, 700), (2000, 700), (3000, 600), (40, 500)] * 3
        placed = [(x, y, x + w, y + h) for (x, y), (w, h) in zip(pack.shelve(sizes), sizes)]
        for n, (left, top, right, bottom) in enumerate(placed):
            self.assertEqual(top // template.PAGE_ROWS, bottom // template.PAGE_ROWS)
            self.assertLess(right, template.PAGE_WIDTH)
            for other in placed[:n]:
                self.assertTrue(right < other[0] or other[2] < left or bottom < other[1] or other[3] < top)

    def test_what_is_larger_than_a_page_is_refused(self):
        for size in ((5000, 10), (10, 2730)):
            with self.assertRaises(ValueError):
                pack.shelve([size])
            with self.assertRaises(ValueError):
                lite.place_all([(size[0], size[1] + 10)])

    def test_the_skyline_fills_gaps_and_opens_pages(self):
        places, pages = lite.place_all([(2000, 2001), (2001, 1001), (2001, 1001), (4000, 2001)])
        self.assertEqual(places, [(0, 0, 0), (0, 2002, 0), (0, 2002, 1002), (1, 0, 0)])
        self.assertEqual(len(pages), 2)

    def test_what_is_drawn_least_spills_first(self):
        def entry(name, height):
            return {"id": name, "source": f"/{name}.png", "frame": {"width": 8000, "height": height}}

        entries = [entry("rare", 4000), entry("common", 3000)]
        self.assertEqual([e["id"] for e in lite.arrange(entries)[0]], ["rare", "common"])
        self.assertEqual([e["id"] for e in lite.arrange(entries, ["/rare"])[0]], ["common", "rare"])


class Pack(Folder):
    def test_a_sprite_is_where_the_manifest_says(self):
        self.asset("thing/rock")
        self.asset("thing/mast", BLUE, (1, 2, 3), normals=False)
        entries = self.pack()
        self.assertEqual(sorted(entries), ["shadow_white", "thing_mast", "thing_rock"])
        rock = entries["thing_rock"]
        self.assertEqual((rock["source"], rock["dataTiles"]), ("/assets/thing/rock.png", "1x1x1"))
        self.assertEqual(entries["thing_mast"]["dataTiles"], "1x2x3")
        self.assertAlmostEqual(rock["ink"]["x"], -0.25, delta=0.06)
        page = image("out/atlas.png")
        self.assertEqual(page.size, (template.PAGE_WIDTH, template.PAGE_HEIGHT))
        frame = rock["frame"]
        middle = frame["x"] + frame["width"] // 2, frame["y"] + frame["height"] // 2
        self.assertEqual(page.getpixel(middle), RED)
        self.assertEqual(page.getpixel((middle[0] // 2, template.PAGE_ROWS + middle[1] // 2)), UP)
        mast = entries["thing_mast"]["frame"]
        self.assertEqual(page.getpixel((mast["x"] // 2 + 3, template.PAGE_ROWS + mast["y"] // 2 + 3))[3], 0)

    def test_the_lite_copy_is_half_as_large(self):
        self.asset("thing/rock")
        self.sheet()
        entries = self.pack(PackConfig(pixels_per_tile=64, lite_flush=("/assets/thing/",)))
        small = json.loads(Path("out/lite.json").read_text())
        x, y, width, height = small["frames"]["thing_rock"]
        self.assertEqual(width, (entries["thing_rock"]["frame"]["width"] + 1) // 2)
        self.assertEqual(image("out/lite/atlas.png").getpixel((x + width // 2, y + height // 2)), RED)
        self.assertEqual(small["sheets"]["walker_walk"], {"texture": "out/lite/walker_walk.png", "cell": [10, 10]})
        self.assertEqual(image("out/lite/walker_walk.png").size, (60, 20))

    def test_a_sheet_is_a_texture_with_its_normals_on_the_right(self):
        self.sheet(poses=("a", "b", "c"))
        walk = self.pack(with_lite=False)["walker_walk"]
        self.assertEqual(walk["source"], "/assets/walker/walk.json")
        self.assertEqual(walk["sheet"], {"columns": 3, "rows": 2, "facings": ["east", "west"], "poses": ["a", "b", "c"]})
        self.assertEqual(walk["textureSize"], {"x": 0, "y": 0, "width": 60, "height": 40})
        self.assertEqual(walk["frames"][4], {"x": 20, "y": 20, "width": 20, "height": 20})
        texture = image(walk["texture"])
        self.assertEqual(texture.size, (120, 40))
        self.assertEqual(texture.getpixel((30, 32)), (100, 150, 9, 255))
        self.assertEqual(texture.getpixel((90, 32)), (100, 150, 9, 255))

    def test_a_sheet_asks_for_more_pixels_with_its_density(self):
        self.sheet()
        path = Path("assets/walker/walk.json")
        grid = json.loads(path.read_text())
        path.write_text(json.dumps({**grid, "density": 2}))
        walk = self.pack(with_lite=False)["walker_walk"]
        self.assertEqual(walk["frames"][0], {"x": 0, "y": 0, "width": 40, "height": 40})

    def test_a_sheet_without_normals_is_not_widened(self):
        self.sheet(normals=False)
        Path("assets/walker/notes.json").write_text("{}")
        drawn((8, 8), (0, 0, 8, 8), RED).save("assets/walker/notes.png")
        entries = self.pack()
        self.assertEqual(image(entries["walker_walk"]["texture"]).size, (60, 40))
        self.assertNotIn("walker_notes", entries)

    def test_reflections_hang_under_the_ground(self):
        self.asset("thing/rock")
        self.asset("thing/rock", BLUE, file="reflection.png")
        entries = self.pack()
        above, below = entries["thing_rock"], entries["thing_rock-reflection"]
        self.assertEqual(below["source"], "/assets/thing/rock-reflection.png")
        self.assertAlmostEqual(below["ink"]["y"] - above["ink"]["y"], 341 / 1024, places=5)

    def test_every_setting_reaches_the_atlas(self):
        self.asset("ground/plain", box=(0, 0, 1024, 853))
        whole = (1.0, 0.833008)
        entries = self.pack(PackConfig(pixels_per_tile=128, source_prefix="/art/", white_patch="/art/plain/white.png",
                                       flush=("/art/ground/",)))
        self.assertEqual(sorted(entries), ["ground_plain", "plain_white"])
        plain = entries["ground_plain"]
        self.assertEqual((plain["source"], plain["frame"]["width"]), ("/art/ground/plain.png", 128))
        self.assertAlmostEqual(plain["ink"]["height"], whole[1], delta=0.01)
        self.assertEqual(list(self.pack(PackConfig(white_patch=""))), ["ground_plain"])
        with self.assertRaises(ValueError):
            PackConfig(pixels_per_tile=0)

    def test_the_game_can_bring_its_own_white_patch(self):
        self.asset("shadow/white", (255, 255, 255, 255))
        self.assertEqual(list(self.pack()), ["shadow_white"])

    def test_old_pages_are_deleted_and_an_empty_sprite_has_no_ink(self):
        self.asset("thing/air", (0, 0, 0, 0))
        Path("out").mkdir()
        for page in (1, 2):
            Path(f"out/atlas-{page}.png").write_bytes(b"")
        self.assertNotIn("ink", self.pack()["thing_air"])
        self.assertEqual(list(Path("out").glob("atlas-*.png")), [])

    def test_mistakes_are_explained(self):
        with self.assertRaisesRegex(ValueError, "no assets"):
            self.pack()
        self.asset("a/b_c")
        self.asset("a_b/c")
        with self.assertRaisesRegex(ValueError, "a_b_c"):
            self.pack()
        Path("assets/a_b").rename("other")
        with self.assertRaisesRegex(ValueError, "folder of its own"):
            quiet(pack.pack, "assets", "out/atlas.png", "out/a.json", "out/lite.png", "out/l.json", SMALL, 1)

    def test_a_nearly_full_lite_atlas_warns(self):
        self.asset("thing/rock")
        config = PackConfig(pixels_per_tile=64, nearly_full=0.0)
        _, errors = quiet(pack.pack, "assets", "out/atlas.png", "out/a.json", "out/lite/a.png", "out/l.json", config, 1)
        self.assertIn("second page", errors)


class Command(Folder):
    def test_pack_reads_its_settings(self):
        self.asset("thing/rock")
        Path("pack.json").write_text('{"pixels_per_tile": 64}')
        quiet(main, ["pack", "--config", "pack.json"])  # in several processes, as the command does
        manifest = json.loads(Path("content/assets.json").read_text())
        self.assertLess(manifest["entries"][1]["frame"]["width"], 40)
        self.assertTrue(Path("content/lite/atlas.png").exists())
        quiet(main, ["pack", "--out", "plain", "--no-lite"])
        self.assertFalse(Path("plain/lite").exists())
        Path("pack.json").write_text('{"pixels": 64}')
        with self.assertRaisesRegex(SystemExit, "unknown settings: pixels"):
            main(["pack", "--config", "pack.json"])

    def test_volumes_are_of_what_throws_shadows(self):
        Path("models.py").write_text(
            "from iso_assets.models import Model\nfrom iso_assets.shapes import box\n"
            "one = [box(0, 0, 0, 20, 20, 20, '#ffffff')]\n"
            "MODELS = {'a/solid': Model(lambda: one), 'a/flat': Model(one, shadow=False)}\n")
        quiet(main, ["volumes", "models.py", "--out", "out/volumes.bin", "--prefix", "/art/"])
        blob = Path("out/volumes.bin").read_bytes()
        self.assertIn(b"/art/a/solid.png", blob)
        self.assertNotIn(b"flat", blob)


if __name__ == "__main__":
    unittest.main()
