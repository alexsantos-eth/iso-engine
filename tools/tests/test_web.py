import contextlib
import io
import json
import os
import re
import tempfile
import threading
import unittest
import urllib.request
from pathlib import Path
from unittest import mock

from iso_web import __main__ as command
from iso_web import build
from iso_web.config import SiteConfig, read_config


class Site(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(scratch.name)
        self.write("out/island.wasm", "wasm")
        self.write("bundle.js", "bundle")

    def write(self, path, text):
        Path(path).parent.mkdir(parents=True, exist_ok=True)
        Path(path).write_text(text, encoding="utf-8")

    def build(self, **settings):
        return build.build(SiteConfig(**{"wasm": "out/island.wasm", "bundle": "bundle.js", **settings}), ".", "dist")

    def read(self, path):
        return Path("dist", path).read_text(encoding="utf-8")

    def test_a_site_has_all_that_a_game_needs(self):
        sizes = self.build(title="Fish & chips", background="#123456")
        self.assertEqual(sorted(sizes), ["_headers", "asset-hashes.json", "index.html", "island.wasm", "iso-engine.js",
                                         "iso-page.js", "manifest.json", "mq_js_bundle.js", "sw.js"])
        self.assertEqual(sizes["island.wasm"], 4)
        page = self.read("index.html")
        self.assertIn("<title>Fish &amp; chips</title>", page)
        self.assertIn('load("island.wasm")', page)
        self.assertNotIn("{{", page)
        order = [page.index(f'src="{script}"') for script in ("iso-page.js", "iso-engine.js", "mq_js_bundle.js")]
        self.assertEqual(order, sorted(order))
        manifest = json.loads(self.read("manifest.json"))
        self.assertEqual((manifest["name"], manifest["background_color"]), ("Fish & chips", "#123456"))

    def test_every_script_of_the_page_is_served(self):
        self.build()
        for script in re.findall(r'(?:src|href)="([^"#]+\.(?:js|json))"', self.read("index.html")):
            self.assertTrue(Path("dist", script).is_file(), script)

    def test_an_address_opens_the_same_game(self):
        self.build(routes=("editor", "play/night"))
        for page, root in (("index.html", "./"), ("editor/index.html", "../"), ("play/night/index.html", "../../")):
            self.assertIn(f'<base href="{root}" />', self.read(page))

    def test_files_are_served_where_they_are_asked_for(self):
        self.write("art/atlas.png", "atlas")
        self.write("icon.png", "icon")
        self.write("site/manifest.json", "{}")
        self.build(files={"content": "art", "manifest.json": "site/manifest.json"}, icons={"192": "icon.png", "512": "icon.png"})
        self.assertEqual(self.read("content/atlas.png"), "atlas")
        self.assertEqual(self.read("manifest.json"), "{}", "the one of the game wins")
        self.assertIn('<link rel="apple-touch-icon" href="icons/512.png" />', self.read("index.html"))

    def test_a_game_brings_its_own_page(self):
        self.write("page.html", "<title>{{title}}</title>")
        self.build(title="Mine", page="page.html")
        self.assertEqual(self.read("index.html"), "<title>Mine</title>")

    def test_hashes_leave_out_what_announces_a_change(self):
        self.write("art/manifest.json", "{}")
        self.build(routes=("editor",), files={"art": "art"})
        hashes = json.loads(self.read("asset-hashes.json"))
        self.assertEqual(sorted(hashes), ["/art/manifest.json", "/island.wasm", "/iso-engine.js", "/iso-page.js", "/mq_js_bundle.js"])
        self.write("out/island.wasm", "other")
        self.build(routes=("editor",), files={"art": "art"})
        changed = json.loads(self.read("asset-hashes.json"))
        self.assertEqual([path for path in hashes if hashes[path] != changed[path]], ["/island.wasm"])

    def test_without_the_worker_nothing_is_kept(self):
        self.build(worker=False)
        self.assertEqual(json.loads(self.read("asset-hashes.json")), {})

    def test_a_site_is_made_anew_but_nothing_else_is_thrown_away(self):
        self.build()
        self.write("dist/old.png", "old")
        self.assertNotIn("old.png", self.build())
        self.write("precious/work.txt", "work")
        with self.assertRaisesRegex(ValueError, "something else"):
            build.build(SiteConfig("out/island.wasm", bundle="bundle.js"), ".", "precious")
        self.assertTrue(Path("precious/work.txt").exists())
        Path("empty").mkdir()
        build.build(SiteConfig("out/island.wasm", bundle="bundle.js"), ".", "empty")

    def test_what_is_wrong_is_said_before_anything_is_written(self):
        for settings, error in (({"wasm": "no.wasm"}, "no.wasm does not exist"), ({"routes": ("../up",)}, "out of the site"),
                                ({"files": {"/etc/x": "bundle.js"}}, "out of the site")):
            with self.assertRaisesRegex(ValueError, error):
                self.build(**settings)
        self.assertFalse(Path("dist").exists())

    def test_the_bundle_is_the_one_of_the_macroquad_of_the_game(self):
        packages = [{"name": "serde", "manifest_path": "/a/Cargo.toml"}, {"name": "macroquad", "manifest_path": "/b/Cargo.toml"}]
        with mock.patch.object(build.subprocess, "run") as run:
            run.return_value.stdout = json.dumps({"packages": packages})
            self.assertEqual(build.macroquad_bundle("Cargo.toml"), Path("/b/js/mq_js_bundle.js"))
            run.return_value.stdout = json.dumps({"packages": packages[:1]})
            with self.assertRaisesRegex(ValueError, "does not use macroquad"):
                build.macroquad_bundle("Cargo.toml")

    def test_settings_come_from_a_file(self):
        self.write("site.json", json.dumps({"wasm": "a.wasm", "routes": ["editor"]}))
        self.assertEqual(read_config("site.json"), SiteConfig("a.wasm", routes=["editor"]))
        for text, error in (('{"wasm": "a", "titel": "b"}', "unknown settings: titel"), ("{}", "which .wasm")):
            self.write("site.json", text)
            with self.assertRaisesRegex(ValueError, error):
                read_config("site.json")

    def test_the_command_builds_from_the_folder_of_its_file(self):
        self.write("web/site.json", json.dumps({"wasm": "../out/island.wasm", "bundle": "../bundle.js"}))
        with contextlib.redirect_stdout(io.StringIO()) as said:
            command.main(["build", "web/site.json", "--out", "public"])
        self.assertIn("public: 9 files", said.getvalue())
        with self.assertRaisesRegex(SystemExit, "iso_web: .*nothing.json"):
            command.main(["build", "nothing.json"])

    def test_a_site_is_opened_on_this_computer(self):
        self.build()
        with command.server("dist", 0) as http:
            threading.Thread(target=http.serve_forever, daemon=True).start()
            with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(
                    f"http://127.0.0.1:{http.server_port}/island.wasm") as answer:
                self.assertEqual(answer.read(), b"wasm")
                self.assertEqual(answer.headers["Content-Type"], "application/wasm")
                self.assertEqual(answer.headers["Cache-Control"], "no-cache")
            http.shutdown()

    def test_serving_ends_with_the_keyboard(self):
        with mock.patch.object(command.ThreadingHTTPServer, "serve_forever", side_effect=KeyboardInterrupt), \
                contextlib.redirect_stdout(io.StringIO()) as said:
            command.main(["serve", ".", "--port", "0"])
        self.assertIn("http://127.0.0.1:", said.getvalue())


if __name__ == "__main__":
    unittest.main()
