"""The comments of a pull request, through the `gh` command."""
import json
import re
import subprocess


def gh(*args, body=None):
    done = subprocess.run(["gh", "api", *args], input=body, stdout=subprocess.PIPE, stderr=subprocess.PIPE, encoding="utf-8")
    if done.returncode:
        raise ValueError(f"gh api: {done.stderr.strip() or done.stdout.strip()}")
    return json.loads(done.stdout) if done.stdout.strip() else None


def own_comment(comments, marker):
    """The comment of an action that begins with its mark. One that somebody else wrote does not count."""
    for comment in comments:
        if comment["user"]["type"] == "Bot" and comment["body"].startswith(marker):
            return comment["id"]
    return None


def say(repository, number, name, text):
    """Writes a comment, or changes the one that was there under the same name."""
    marker, page, found = f"<!-- {name} -->", 1, None
    while found is None:
        comments = gh(f"repos/{repository}/issues/{number}/comments?per_page=100&page={page}")
        found = own_comment(comments, marker)
        if len(comments) < 100:
            break
        page += 1
    body = json.dumps({"body": f"{marker}\n{text}"})
    if found is None:
        gh("-X", "POST", f"repos/{repository}/issues/{number}/comments", "--input", "-", body=body)
    else:
        gh("-X", "PATCH", f"repos/{repository}/issues/comments/{found}", "--input", "-", body=body)


def preview_url(log, alias):
    """The address that wrangler gave to a preview."""
    urls = re.findall(r"https://[a-zA-Z0-9.-]+\.workers\.dev", log)
    for url in reversed(urls):
        if url.startswith(f"https://{alias}-"):
            return url
    # Older versions only print the one of the upload, whose first part is its own.
    return f"https://{alias}-{urls[-1].split('-', 1)[1]}" if urls and "-" in urls[-1] else ""


def preview_text(url, sha, run_url, ready=True):
    """The comment about a preview."""
    if url:
        return f"🚀 **Preview ready!**\n\n👉 {url}\n\n🔖 Commit `{sha[:7]}` · [See the run]({run_url})\n"
    if not ready:
        return "⚠️ **No preview:** the repository has no Cloudflare secrets.\n"
    return f"❌ **The preview could not be published** 😢\n\n🔎 See the [run]({run_url}) for the error.\n"
