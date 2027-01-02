import contextlib
import io
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from iso_ci import github, play, publish
from iso_ci.__main__ import main
from iso_ci.pick import SceneMap, pick, read_map

MAP = """
# What goes with what.
scenes  | game/scenes/
watch   | game/*
ignore  | *.md      # Guides.
default | calm
game/sea/*  | wave-*
game/sky*   | calm storm
"""
SCENES = [f"game/scenes/{name}.json" for name in ("calm", "storm", "wave-big", "wave-small")]
# A game that leaves a picture and a report, and does what its scene says.
GAME = """#!/bin/sh
cd "$(dirname "$2")"
case "$(cat scene.json)" in
  *crash*) echo "it broke"; exit 3 ;;
  *slow*) sleep 30 ;;
esac
echo "ALSA lib: no sound"
echo "played in $OLDPWD"
mkdir shots
echo one > shots/b.png
touch -d "2001-01-01" shots/b.png
echo two > shots/a.png
echo '{"notes": ["a | b", "<c>"]}' > shots/report.json
"""
# Answers as the `gh` command, from a file with its comments, and writes down what it is asked.
GH = """#!/usr/bin/env python3
import json, pathlib, sys
here = pathlib.Path(__file__).parent
args = sys.argv[1:]
if "-X" not in args:
    page = int(args[1].split("&page=")[1])
    comments = json.loads((here / "comments.json").read_text())
    print(json.dumps(comments[100 * (page - 1):100 * page]))
elif (here / "broken").exists():
    sys.exit("not allowed")
else:
    (here / "sent.json").write_text(json.dumps([args[2], args[3], json.load(sys.stdin)["body"]]))
"""


def quiet(run, *args, **options):
    with contextlib.redirect_stdout(io.StringIO()) as said, contextlib.redirect_stderr(io.StringIO()):
        return run(*args, **options), said.getvalue()


class Scratch(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.addCleanup(os.chdir, os.getcwd())
        self.here = Path(scratch.name).resolve()
        os.chdir(self.here)

    def write(self, path, text, runs=False):
        path = self.here / path
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        if runs:
            path.chmod(0o755)
        return path

    def git(self, *args, folder="."):
        return subprocess.run(["git", "-C", folder, "-c", "user.name=a", "-c", "user.email=a@b.c", *args], check=True,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE, encoding="utf-8").stdout.strip()

    def repository(self):
        """A repository in the folder `repo`, with a remote in the folder `remote`."""
        self.git("init", "-q", "--bare", "remote")
        self.git("init", "-q", "-b", "main", "repo")
        self.git("remote", "add", "origin", str(self.here / "remote"), folder="repo")
        self.write("repo/file", "")
        self.git("add", "-A", folder="repo")
        self.git("commit", "-q", "-m", "first", folder="repo")

    def gh(self, *comments):
        self.write("bin/gh", GH, runs=True)
        self.write("bin/comments.json", json.dumps(
            [{"id": number, "user": {"type": kind}, "body": body} for number, (kind, body) in enumerate(comments, 1)]))
        place = mock.patch.dict(os.environ, {"PATH": f"{self.here / 'bin'}:{os.environ['PATH']}", "GITHUB_REPOSITORY": "me/game",
                                             "GITHUB_RUN_ID": "7", "GITHUB_SERVER_URL": "https://github.com"})
        place.start()
        self.addCleanup(place.stop)

    def sent(self):
        return json.loads((self.here / "bin/sent.json").read_text())


class Pick(Scratch):
    def setUp(self):
        super().setUp()
        self.map = read_map(self.write("map.txt", MAP))

    def names(self, *changed):
        return [Path(scene).stem for scene in pick(self.map, changed, SCENES)]

    def test_scenes_go_with_the_code_that_changes(self):
        self.assertEqual(self.names("game/sea/foam/drop.rs"), ["wave-big", "wave-small"])
        self.assertEqual(self.names("game/sea/foam.rs", "game/sky.rs"), ["calm", "storm", "wave-big", "wave-small"])

    def test_code_without_a_rule_gets_the_default(self):
        self.assertEqual(self.names("game/main.rs"), ["calm"])

    def test_guides_and_what_is_not_watched_get_none(self):
        self.assertEqual(self.names("game/sea/guide.md", "tools/build.py"), [])
        self.assertEqual(pick(SceneMap(default=["calm"]), ["any/file"], SCENES), SCENES[:1], "without `watch` it is all")

    def test_a_scene_that_changes_is_played_and_one_that_is_gone_is_not(self):
        self.assertEqual(self.names("game/scenes/storm.json", "game/scenes/gone.json"), ["storm"])

    def test_a_line_that_is_not_a_rule_is_refused(self):
        with self.assertRaisesRegex(ValueError, "map.txt:2: expected"):
            read_map(self.write("map.txt", "scenes | a\nwatch game\n"))

    def test_the_command_compares_with_where_the_branch_left(self):
        self.repository()
        for scene in SCENES:
            self.write(f"repo/{scene}", "{}")
        self.write("repo/map.txt", MAP)
        self.write("repo/game/sky.rs", "")
        self.git("add", "-A", folder="repo")
        self.git("commit", "-q", "-m", "second", folder="repo")
        self.git("checkout", "-q", "-b", "change", folder="repo")
        self.git("mv", "game/sky.rs", "game/cloud.rs", folder="repo")
        self.git("commit", "-q", "-m", "third", folder="repo")
        os.chdir("repo")
        _, said = quiet(main, ["pick", "map.txt", "--base", "main"])
        self.assertEqual(said.split(), SCENES[:2])
        with self.assertRaisesRegex(SystemExit, "iso_ci: "), contextlib.redirect_stderr(io.StringIO()):
            main(["pick", "map.txt", "--base", "nowhere"])


class Play(Scratch):
    def setUp(self):
        super().setUp()
        self.write("game", GAME, runs=True)
        for name in ("good", "crash", "slow"):
            self.write(f"scenes/{name}.json", json.dumps(name))
        none = mock.patch.object(play.shutil, "which", return_value=None)
        none.start()
        self.addCleanup(none.stop)

    def results(self):
        return {result["scene"]: result for result in publish.results_in("shots")}

    def test_each_scene_is_played_even_after_one_that_fails(self):
        self.write("list", "scenes/crash.json\n\nscenes/good.json\n")
        Path("content").mkdir()
        _, said = quiet(main, ["play", "list", "--binary", "game", "--out", "shots", "--folder", "content"])
        self.assertIn(f"played in {self.here / 'content'}", said)
        self.assertNotIn("ALSA", said)
        results = self.results()
        self.assertEqual((results["crash"]["code"], results["crash"]["shots"]), (3, []))
        self.assertEqual(results["good"]["shots"], ["shots/b.png", "shots/a.png"], "in the order they were taken")
        self.assertEqual(results["good"]["notes"], ["a | b", "<c>"])

    def test_a_scene_out_of_time_is_ended_with_all_it_opened(self):
        ok, _ = quiet(play.play, ["scenes/slow.json", "scenes/good.json"], "game", "shots", timeout=0.3)
        self.assertTrue(ok)
        self.assertEqual(self.results()["slow"]["code"], play.NO_TIME)
        self.assertLess(self.results()["slow"]["seconds"], 5)

    def test_without_any_picture_it_fails(self):
        self.write("list", "scenes/crash.json\n")
        with self.assertRaises(SystemExit) as end:
            quiet(main, ["play", "list", "--binary", "game", "--out", "shots"])
        self.assertEqual(end.exception.code, 1)
        self.assertEqual(self.results()["crash"]["code"], 3)

    def test_a_report_that_cannot_be_read_is_a_note(self):
        self.write("one/report.json", "{")
        self.assertEqual(play.notes_of(self.here / "one"), ["report.json cannot be read"])

    def test_linux_gets_a_made_up_screen(self):
        with mock.patch.object(play.shutil, "which", return_value="/usr/bin/xvfb-run"):
            command = play.command_for("game", "a.json", "800x600")
        self.assertEqual(command, ["xvfb-run", "-a", "-s", "-screen 0 800x600x24", "game", "--scene", "a.json"])


class Publish(Scratch):
    def setUp(self):
        super().setUp()
        self.repository()
        self.gh()
        self.write("shots/sea side/one.png", "picture")
        self.write("shots/sea side/secret.log", "log")
        self.write("shots/results.json", json.dumps([
            {"scene": "sea side", "code": 0, "seconds": 4, "notes": ["a | b", "<c>"], "shots": ["one.png"]},
            {"scene": "sky", "code": 3, "seconds": 1, "notes": [], "shots": []},
            {"scene": "sun", "code": play.NO_TIME, "seconds": 300, "notes": [], "shots": []}]))
        os.chdir("repo")

    def files(self, branch="pr-screenshots"):
        listed = self.git("ls-tree", "-r", "-z", "--name-only", branch, folder=str(self.here / "remote"))
        return sorted(file for file in listed.split("\0") if file)

    def publish(self, number="12", sha="abcdef1234"):
        quiet(main, ["publish", str(self.here / "shots"), "--number", number, "--sha", sha])

    def test_pictures_go_to_their_branch_and_the_comment_shows_them(self):
        self.publish()
        self.assertEqual(self.files(), ["README.md", "pr-12/abcdef1/sea side/one.png"])
        commit = self.git("rev-parse", "pr-screenshots", folder=str(self.here / "remote"))
        method, where, body = self.sent()
        self.assertEqual((method, where), ("POST", "repos/me/game/issues/12/comments"))
        self.assertTrue(body.startswith("<!-- pr-screenshots -->\n"))
        self.assertIn(f"https://raw.githubusercontent.com/me/game/{commit}/pr-12/abcdef1/sea%20side/one.png", body)
        self.assertIn("https://github.com/me/game/actions/runs/7", body)
        self.assertIn("| `sea side` | ✅ ok | 1 | 4 s | a \\| b; &lt;c&gt; |", body)
        self.assertIn("❌ ended with code 3", body)
        self.assertIn("⏱️ out of time after 300 s", body)

    def test_each_pull_request_has_its_folder_until_it_closes(self):
        self.publish()
        self.publish("13")
        main(["drop", "--number", "12"])
        self.assertEqual(self.files(), ["README.md", "pr-13/abcdef1/sea side/one.png"])
        before = self.git("rev-parse", "pr-screenshots", folder=str(self.here / "remote"))
        main(["drop", "--number", "12"])
        self.assertEqual(self.git("rev-parse", "pr-screenshots", folder=str(self.here / "remote")), before)

    def test_when_another_gets_there_first_it_tries_again(self):
        self.publish()
        tries = []

        def add(work):
            tries.append(work)
            if len(tries) == 1:
                publish.publish(".", "pr-screenshots", self.here / "shots", 13, "1234567")
            (work / "new").write_text("")

        self.assertIsNotNone(publish.change(".", "pr-screenshots", "add", add, pause=0))
        self.assertEqual(len(tries), 2)
        self.assertEqual(len(self.files()), 4)

    def test_without_access_the_comment_says_where_the_pictures_are(self):
        self.write("remote/hooks/pre-receive", "#!/bin/sh\nexit 1\n", runs=True)
        with mock.patch.object(publish.time, "sleep"):
            self.publish()
        self.assertIn("could not be pushed to the branch `pr-screenshots`", self.sent()[2])

    def test_the_access_of_the_checkout_is_used(self):
        name = "http.https://github.com/.extraheader"
        self.git("config", name, "AUTHORIZATION: basic abc", folder=".")
        with tempfile.TemporaryDirectory() as work:
            self.assertFalse(publish.open_branch(".", work, "none"))
            self.assertEqual(self.git("config", name, folder=work), "AUTHORIZATION: basic abc")

    def test_a_git_that_fails_says_why(self):
        with self.assertRaisesRegex(ValueError, "git remote: "):
            publish.git(".", "remote", "get-url", "nowhere")


class Comments(Scratch):
    MARK = "<!-- pages-preview -->"

    def preview(self, log, *more):
        self.write("log", log)
        main(["preview", "log", "--number", "5", "--sha", "abcdef1234", *more])
        return self.sent()

    def test_a_comment_is_changed_and_not_repeated(self):
        others = [("User", "hello")] * 100
        self.gh(*others, ("User", self.MARK), ("Bot", f"See {self.MARK}"), ("Bot", f"{self.MARK}\nold"))
        method, where, body = self.preview("https://pr-5-game.me.workers.dev")
        self.assertEqual((method, where), ("PATCH", "repos/me/game/issues/comments/103"))
        self.assertIn("👉 https://pr-5-game.me.workers.dev", body)

    def test_a_preview_that_is_not_there_says_why(self):
        self.gh()
        self.assertIn("could not be published", self.preview("https://pr-5-game.me.workers.dev", "--failed")[2])
        Path("log").unlink()
        main(["preview", "no-log", "--no-secrets", "--number", "5", "--sha", "abcdef1234"])
        self.assertIn("no Cloudflare secrets", self.sent()[2])

    def test_the_address_of_a_preview(self):
        log = "Worker Version Preview URL: https://0a1b-game.me.workers.dev\n"
        alias = "https://pr-5-game.me.workers.dev"
        self.assertEqual(github.preview_url(f"Alias: {alias}\n{log}", "pr-5"), alias)
        self.assertEqual(github.preview_url(log, "pr-5"), alias)
        self.assertEqual(github.preview_url("nothing", "pr-5"), "")

    def test_what_github_refuses_is_said(self):
        self.gh()
        self.write("bin/broken", "")
        with self.assertRaisesRegex(SystemExit, "iso_ci: gh api: not allowed"):
            self.preview("")


if __name__ == "__main__":
    unittest.main()
