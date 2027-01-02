"""The command: `python3 -m iso_ci pick | play | publish | drop | preview`. See docs/DEPLOYMENT.md."""
import argparse
import os
import subprocess
import sys
from pathlib import Path

from . import github
from .pick import all_scenes, changed_files, pick, read_map
from .play import play
from .publish import comment, drop, publish, results_in


def run_url():
    server, repository = os.environ.get("GITHUB_SERVER_URL", "https://github.com"), os.environ["GITHUB_REPOSITORY"]
    return f"{server}/{repository}/actions/runs/{os.environ.get('GITHUB_RUN_ID', '0')}"


def run_pick(args):
    scene_map = read_map(args.map)
    for scene in pick(scene_map, changed_files(args.base), all_scenes(scene_map)):
        print(scene)


def run_play(args):
    scenes = [line for line in Path(args.scenes).read_text(encoding="utf-8").splitlines() if line]
    if not play(scenes, args.binary, args.out, args.folder, args.timeout, args.screen):
        sys.exit(1)


def run_publish(args):
    repository = os.environ["GITHUB_REPOSITORY"]
    commit = publish(".", args.branch, args.shots, args.number, args.sha)
    images = commit and f"https://raw.githubusercontent.com/{repository}/{commit}/pr-{args.number}/{args.sha[:7]}"
    text = comment(results_in(args.shots), args.sha, run_url(), images, args.branch)
    github.say(repository, args.number, "pr-screenshots", text)


def run_drop(args):
    drop(".", args.branch, args.number)


def run_preview(args):
    log = Path(args.log)
    url = github.preview_url(log.read_text(encoding="utf-8"), f"pr-{args.number}") if log.is_file() else ""
    text = github.preview_text(url if not args.failed else "", args.sha, run_url(), not args.no_secrets)
    github.say(os.environ["GITHUB_REPOSITORY"], args.number, "pages-preview", text)


def main(argv=None):
    parser = argparse.ArgumentParser(prog="iso_ci", description="Pictures and previews of a game for its pull requests.")
    commands = parser.add_subparsers(required=True)

    command = commands.add_parser("pick", help="lists the scenes for what changed since a commit")
    command.add_argument("map", help="file that says which scenes go with which code")
    command.add_argument("--base", required=True, help="commit to compare with")
    command.set_defaults(run=run_pick)

    command = commands.add_parser("play", help="plays scenes and keeps their pictures")
    command.add_argument("scenes", help="file with a scene per line, as `pick` lists them")
    command.add_argument("--binary", required=True, help="the game, which takes `--scene`")
    command.add_argument("--out", required=True, help="folder for the pictures")
    command.add_argument("--folder", default=".", help="where the game finds its files")
    command.add_argument("--timeout", type=float, default=300, help="seconds for each scene")
    command.add_argument("--screen", default="1600x1000", help="size of the screen made up for it")
    command.set_defaults(run=run_play)

    command = commands.add_parser("publish", help="pushes the pictures and comments on the pull request")
    command.add_argument("shots", help="folder that `play` filled")
    command.set_defaults(run=run_publish)

    command = commands.add_parser("drop", help="takes the pictures of a closed pull request away")
    command.set_defaults(run=run_drop)
    for name in ("publish", "drop"):
        commands.choices[name].add_argument("--branch", default="pr-screenshots")

    command = commands.add_parser("preview", help="comments the address of a preview")
    command.add_argument("log", help="what wrangler printed")
    command.add_argument("--failed", action="store_true", help="the upload failed")
    command.add_argument("--no-secrets", action="store_true", help="there was no access to Cloudflare")
    command.set_defaults(run=run_preview)
    for name in ("publish", "drop", "preview"):
        commands.choices[name].add_argument("--number", type=int, required=True, help="the pull request")
    for name in ("publish", "preview"):
        commands.choices[name].add_argument("--sha", required=True, help="its last commit")

    args = parser.parse_args(argv)
    try:
        args.run(args)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        sys.exit(f"iso_ci: {error}")


if __name__ == "__main__":
    main()
