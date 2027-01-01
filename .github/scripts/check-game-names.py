#!/usr/bin/env python3
"""Keeps the names of a game's content out of the engine 🧱

The engine holds mechanisms and a game brings what fills them, so the sources of the crates, their names, texts and
comments, may say "biome" but not "tundra". Tests, guides and examples are small games: they can name anything.

Usage: check-game-names.py [root]
"""

import pathlib
import re
import sys

CONTENT = {
    "the ground": "grass sand ice snow mud lava moss gravel",
    "plants": "tree oak pine palm birch bush flower mushroom cactus fern reed stump wood",
    "biomes": "forest tundra desert taiga meadow swamp jungle savanna beach",
    "animals and people": "rabbit hen chicken crab deer cow sheep wolf bird fish slime zombie goblin villager merchant viking npc",
    "buildings and things": "house barn torch campfire brazier chest fence tent forge signpost geyser boat ship",
    "items": "sword axe pickaxe hammer bow arrow potion coin gem berry jetpack",
    "characters and brands": "hero wisp armada",
}
# Plurals that are also another word.
SINGULAR_ONLY = {"axe", "bow"}
# Names of Rust.
OTHER = re.compile(r"\bBTree\w*")
WORD = re.compile(r"[A-Z]+(?![a-z])|[A-Z]?[a-z]+")


def banned():
    words = {}
    for kind, names in CONTENT.items():
        for name in names.split():
            words[name] = kind
            if name not in SINGULAR_ONLY:
                words[name + "s"] = kind
                words[name + "es"] = kind
    return words


def main():
    root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    words = banned()
    files = [path for path in sorted(root.glob("crates/*/src/**/*.rs")) if not path.name.endswith(".test.rs")]
    if not files:
        sys.exit("no sources found 🤔; run this from the root of the repository")
    problems = 0
    for path in files:
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            for word in WORD.findall(OTHER.sub("", line)):
                kind = words.get(word.lower())
                if kind:
                    problems += 1
                    print(f"::error file={path.relative_to(root)},line={number}::❌ \"{word}\" names content of a game ({kind})")
    if problems:
        sys.exit(f"{problems} name(s) of game content 😬; call things by what they do in the engine")
    print("✅ no game content in the engine")


if __name__ == "__main__":
    main()
