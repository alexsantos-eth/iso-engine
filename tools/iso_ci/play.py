"""Plays scenes, each in a folder of its own, and keeps what came of each one."""
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

RESULTS = "results.json"
# What a computer without a sound card says over and over.
NOISE = ("Audio thread died", "ALSA lib", "PCM device")
NO_TIME = 124


def command_for(binary, scene, screen):
    """How to play a scene. On Linux it gets a screen made up for it, which draws the same everywhere."""
    play = [str(binary), "--scene", str(scene)]
    return ["xvfb-run", "-a", "-s", f"-screen 0 {screen}x24", *play] if shutil.which("xvfb-run") else play


def run(command, folder, log, timeout):
    """Runs a command, and everything it opens, until it ends or its time runs out."""
    with open(log, "wb") as output:
        process = subprocess.Popen(command, cwd=folder, stdout=output, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            return process.wait(timeout)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, 9)
            process.wait()
            return NO_TIME


def notes_of(folder):
    """What the report of a scene warns about."""
    for report in sorted(folder.rglob("report.json")):
        try:
            return [str(note) for note in json.loads(report.read_text(encoding="utf-8")).get("notes", [])]
        except (ValueError, AttributeError):
            return [f"{report.name} cannot be read"]
    return []


def play(scenes, binary, out, folder=".", timeout=300, screen="1600x1000"):
    """Plays each scene from `folder`. One that fails does not stop the rest."""
    out, results = Path(out).resolve(), []
    for scene in map(Path, scenes):
        here = out / scene.stem
        here.mkdir(parents=True, exist_ok=True)
        copy, log = here / "scene.json", here / "run.log"
        shutil.copyfile(scene, copy)
        print(f"::group::{scene.stem}", flush=True)
        began = time.monotonic()
        code = run(command_for(Path(binary).resolve(), copy, screen), folder, log, timeout)
        seconds = round(time.monotonic() - began)
        said = [line for line in log.read_text(encoding="utf-8", errors="replace").splitlines()
                if not any(noise in line for noise in NOISE)]
        print("\n".join(said[-40:]))
        print("::endgroup::", flush=True)
        shots = sorted(here.rglob("*.png"), key=lambda shot: (shot.stat().st_mtime_ns, shot.name))
        results.append({"scene": scene.stem, "code": code, "seconds": seconds, "notes": notes_of(here),
                        "shots": [shot.relative_to(here).as_posix() for shot in shots]})
    out.mkdir(parents=True, exist_ok=True)
    (out / RESULTS).write_text(json.dumps(results, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    if not any(result["shots"] for result in results):
        print("no scene left a picture", file=sys.stderr)
        return False
    return True
