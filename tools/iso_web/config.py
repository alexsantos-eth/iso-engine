"""What a game says about its site."""
import json
from dataclasses import dataclass, field, fields
from pathlib import Path


@dataclass(frozen=True)
class SiteConfig:
    """The settings of a site. Paths start at the folder of the file they are written in."""

    # The game, built for wasm32-unknown-unknown.
    wasm: str
    # The name of the game, in the tab and under its icon.
    title: str = "Game"
    # The language of the page.
    lang: str = "en"
    # The color around the game and while it loads. What is drawn half transparent lets it through.
    background: str = "#000000"
    # The addresses that open the game, besides the site itself: "editor" is /editor.
    routes: tuple = ()
    # What else is served: where, and from which file or folder.
    files: dict = field(default_factory=dict)
    # Square PNGs for the icon of the installed game, by their side in pixels.
    icons: dict = field(default_factory=dict)
    # A page to use in place of the engine's.
    page: str = ""
    # A mq_js_bundle.js to use in place of the one of the Macroquad that the game is built with.
    bundle: str = ""
    # The Cargo.toml of the game, to find that Macroquad.
    manifest_path: str = "Cargo.toml"
    # Whether browsers keep the files and download only those that change.
    worker: bool = True


def read_config(path):
    """The `SiteConfig` in a JSON file."""
    values = json.loads(Path(path).read_text(encoding="utf-8"))
    unknown = sorted(set(values) - {setting.name for setting in fields(SiteConfig)})
    if unknown:
        raise ValueError(f"{path} has unknown settings: {', '.join(unknown)}")
    if "wasm" not in values:
        raise ValueError(f"{path} does not say which .wasm to serve")
    return SiteConfig(**values)
