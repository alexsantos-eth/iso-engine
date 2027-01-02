"""Keeps pictures in a branch of their own, and writes the comment that shows them."""
import html
import json
import shutil
import subprocess
import tempfile
import time
from pathlib import Path
from urllib.parse import quote

from .play import NO_TIME, RESULTS

BOT = ("github-actions[bot]", "41898282+github-actions[bot]@users.noreply.github.com")
README = "# Pictures of pull requests\n\nAn action writes them. There is no code here: do not merge it.\n"


def git(folder, *args, check=True):
    done = subprocess.run(["git", "-C", str(folder), *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE, encoding="utf-8")
    if check and done.returncode:
        raise ValueError(f"git {args[0]}: {done.stderr.strip()}")
    return done.stdout.strip() if done.returncode == 0 else None


def open_branch(repo, work, branch):
    """Gets a branch ready in the folder `work` with the remote and the access of `repo`. Says whether it existed."""
    git(work, "init", "-q")
    git(work, "remote", "add", "origin", git(repo, "remote", "get-url", "origin"))
    # actions/checkout leaves the access to GitHub in this setting, or in a file that it includes.
    for setting in (git(repo, "config", "--get-regexp", r"^http\..*\.extraheader$", check=False) or "").splitlines():
        name, _, value = setting.partition(" ")
        git(work, "config", "--add", name, value)
    git(work, "config", "user.name", BOT[0])
    git(work, "config", "user.email", BOT[1])
    return refresh(work, branch)


def refresh(work, branch):
    """Takes what the remote has of a branch, or starts it."""
    if git(work, "fetch", "-q", "--depth", "1", "origin", branch, check=False) is None:
        # After a try that could not be pushed it has been started already.
        git(work, "checkout", "-q", "--orphan", branch, check=False)
        return False
    git(work, "checkout", "-q", "-f", "-B", branch, "FETCH_HEAD")
    return True


def change(repo, branch, message, edit, tries=5, pause=3):
    """Commits to a branch what `edit` does to its folder, and gives the commit, or `None` if it could not be pushed."""
    with tempfile.TemporaryDirectory() as work:
        open_branch(repo, work, branch)
        for attempt in range(1, tries + 1):
            if edit(Path(work)) is False:
                return None
            git(work, "add", "-A")
            git(work, "commit", "-q", "--allow-empty", "-m", message)
            if git(work, "push", "-q", "origin", f"HEAD:refs/heads/{branch}", check=False) is not None:
                return git(work, "rev-parse", "HEAD")
            time.sleep(attempt * pause)
            refresh(work, branch)
    return None


def publish(repo, branch, shots, number, sha, pause=3):
    """Adds the pictures of a pull request, in pr-<number>/<commit>."""
    shots, place = Path(shots), Path(f"pr-{number}") / sha[:7]

    def add(work):
        if not (work / "README.md").exists():
            (work / "README.md").write_text(README, encoding="utf-8")
        shutil.rmtree(work / place, ignore_errors=True)
        for result in results_in(shots):
            for shot in result["shots"]:
                target = work / place / result["scene"] / shot
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(shots / result["scene"] / shot, target)

    return change(repo, branch, f"screenshots: PR #{number} at {sha[:7]}", add, pause=pause)


def drop(repo, branch, number, pause=3):
    """Takes the pictures of a pull request off the branch. Its comment still finds them by their commit."""
    def remove(work):
        folder = work / f"pr-{number}"
        if not folder.is_dir():
            return False
        shutil.rmtree(folder)

    return change(repo, branch, f"screenshots: drop PR #{number}", remove, pause=pause)


def results_in(shots):
    return json.loads((Path(shots) / RESULTS).read_text(encoding="utf-8"))


def cell(text):
    return html.escape(text, quote=False).replace("|", "\\|").replace("\n", " ")


def verdict(result):
    if result["code"] == NO_TIME:
        return f"⏱️ out of time after {result['seconds']} s"
    return f"❌ ended with code {result['code']}" if result["code"] else "✅ ok"


def comment(results, sha, run_url, images=None, branch="pr-screenshots", width=640):
    """The comment with what came of each scene. `images` is the address of the pictures, if they were published."""
    lines = [f"### 📸 Game screenshots · `{sha[:7]}`", "",
             f"Only the scenes for the code that this pull request changes. [Run and artifact]({run_url})", "",
             "| Scene | Result | Shots | Time | Notes |", "| --- | --- | --- | --- | --- |"]
    lines += [f"| `{result['scene']}` | {verdict(result)} | {len(result['shots'])} | {result['seconds']} s "
              f"| {cell('; '.join(result['notes']))} |" for result in results]
    lines.append("")
    if images is None:
        lines.append(f"> ⚠️ The pictures could not be pushed to the branch `{branch}`. They are in the artifact of the run.")
    else:
        for result in results:
            if result["shots"]:
                lines += [f"#### `{result['scene']}`", ""]
                lines += [f'<img src="{images}/{quote(result["scene"])}/{quote(shot)}" alt="{html.escape(shot)}" width="{width}">'
                          for shot in result["shots"]]
                lines.append("")
    return "\n".join(lines).rstrip() + "\n"
