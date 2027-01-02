"""Puts a site together."""
import hashlib
import html
import json
import shutil
import subprocess
from pathlib import Path

ENGINE = Path(__file__).resolve().parents[2] / "crates" / "iso-engine" / "web"
HASHES, WORKER, MANIFEST, HEADERS = "asset-hashes.json", "sw.js", "manifest.json", "_headers"


def macroquad_bundle(manifest_path):
    """The mq_js_bundle.js of the Macroquad that a game is built with."""
    metadata = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--manifest-path", str(manifest_path)],
        check=True, stdout=subprocess.PIPE, encoding="utf-8").stdout
    for package in json.loads(metadata)["packages"]:
        if package["name"] == "macroquad":
            return Path(package["manifest_path"]).parent / "js" / "mq_js_bundle.js"
    raise ValueError(f"{manifest_path} does not use macroquad")


def place(source, target):
    """Copies a file or a whole folder."""
    target.parent.mkdir(parents=True, exist_ok=True)
    if source.is_dir():
        shutil.copytree(source, target, dirs_exist_ok=True)
    else:
        shutil.copyfile(source, target)


def page_for(template, config, route):
    """The page of one address. From it, the files are as many folders up as the address has."""
    biggest = max(config.icons, key=int, default=None)
    icon = f'<link rel="icon" type="image/png" href="icons/{biggest}.png" />\n    ' \
           f'<link rel="apple-touch-icon" href="icons/{biggest}.png" />' if biggest else ""
    values = {"title": html.escape(config.title), "lang": html.escape(config.lang), "icon": icon,
              "background": html.escape(config.background), "wasm": Path(config.wasm).name,
              "root": "../" * len(Path(route).parts) or "./"}
    for name, value in values.items():
        template = template.replace("{{" + name + "}}", value)
    return template


def manifest_for(config):
    """What a phone needs to install the game."""
    icons = [{"src": f"icons/{side}.png", "sizes": f"{side}x{side}", "type": "image/png"} for side in config.icons]
    return {"name": config.title, "short_name": config.title, "lang": config.lang, "start_url": "./", "scope": "./",
            "display": "standalone", "background_color": config.background, "theme_color": config.background,
            "icons": icons}


def hashes_of(out, pages):
    """A short hash of each file that browsers may keep. Those that announce a change are left out."""
    never = {HASHES, WORKER, MANIFEST, HEADERS, *pages}
    files = sorted(path.relative_to(out).as_posix() for path in out.rglob("*") if path.is_file())
    return {f"/{file}": hashlib.sha256((out / file).read_bytes()).hexdigest()[:16] for file in files if file not in never}


def compact(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"))


def is_a_site(folder):
    """Whether `build` made what is in a folder, so that it can be thrown away."""
    return (folder / HASHES).is_file() or (folder / WORKER).is_file() or not any(folder.iterdir())


def build(config, base, out):
    """Writes the site in `out`, whose files start at the folder `base`. Returns the size of each one."""
    base, out = Path(base), Path(out)
    sources = {"iso-page.js": ENGINE / "iso-page.js", "iso-engine.js": ENGINE / "iso-engine.js",
               "mq_js_bundle.js": base / config.bundle if config.bundle else macroquad_bundle(base / config.manifest_path),
               Path(config.wasm).name: base / config.wasm,
               WORKER: ENGINE / "iso-worker.js",
               **{f"icons/{side}.png": base / path for side, path in config.icons.items()},
               **{name: base / path for name, path in config.files.items()}}
    template = base / config.page if config.page else Path(__file__).with_name("page.html")
    for source in (*sources.values(), template):
        if not source.exists():
            raise ValueError(f"{source} does not exist")
    for name in (*sources, *config.routes):
        if Path(name).is_absolute() or ".." in Path(name).parts:
            raise ValueError(f"{name} is out of the site")
    if out.exists():
        if not is_a_site(out):
            raise ValueError(f"{out} has something else in it")
        shutil.rmtree(out)
    out.mkdir(parents=True)

    (out / MANIFEST).write_text(json.dumps(manifest_for(config), ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    (out / HEADERS).write_text("/*.wasm\n  Content-Type: application/wasm\n", encoding="utf-8")
    for name, source in sources.items():
        place(source, out / name)
    pages = [(Path(route) / "index.html").as_posix() for route in ("", *config.routes)]
    text = template.read_text(encoding="utf-8")
    for page, route in zip(pages, ("", *config.routes)):
        (out / page).parent.mkdir(parents=True, exist_ok=True)
        (out / page).write_text(page_for(text, config, route), encoding="utf-8")
    # Without hashes the worker keeps nothing.
    (out / HASHES).write_text(compact(hashes_of(out, pages) if config.worker else {}) + "\n", encoding="utf-8")
    return {path.relative_to(out).as_posix(): path.stat().st_size for path in sorted(out.rglob("*")) if path.is_file()}
