# Publishing a game

From the `.wasm` of a game to a website that phones can install, with a preview and pictures in each pull request. The
tools need Python 3.10 and nothing else. Take what you need: the site works on any host of files.

## Build the site

Say what your game is in `site.json`. Its paths start at its own folder:

```json
{
  "title": "Island",
  "wasm": "target/wasm32-unknown-unknown/release/island.wasm",
  "files": { "content": "content" },
  "icons": { "192": "web/icon-192.png", "512": "web/icon-512.png" }
}
```

```sh
cargo build --release --locked --target wasm32-unknown-unknown
export PYTHONPATH=path/to/iso-engine/tools
python3 -m iso_web build site.json --out dist
python3 -m iso_web serve dist
```

`dist` is made anew each time. This is in it:

| File | What it does |
| --- | --- |
| `index.html` | The canvas at full size, also under the clock and over the bar of a phone. There is one more for each of `routes` |
| `iso-page.js` | Keeps the page from scrolling, zooming or selecting, gives the keyboard to the game, and follows a phone that turns |
| `iso-engine.js` | The [sound](../crates/iso-engine/src/audio/mod.md) and the [saves](../crates/iso-engine/src/device/mod.md) of the engine |
| `mq_js_bundle.js` | Macroquad's own, from the version your game is built with |
| `manifest.json` | What a phone needs to install the game |
| `sw.js`, `asset-hashes.json` | Keep the files in the browser, and say which ones change |
| `_headers` | The type of the `.wasm`, for the hosts that read it |

[Configuration](CONFIGURATION.md#site--siteconfig) lists every setting. The [game example](../crates/iso-engine/examples/game/site.json)
has a small one.

The `Uncaught ReferenceError: register_plugin` in the console of the browser comes from Macroquad's bundle, which has a part for
connections that does not load. Nothing of the engine uses it.

### Your own page

`"page": "web/index.html"` takes the place of the engine's. In it `{{title}}`, `{{lang}}`, `{{background}}`, `{{wasm}}`,
`{{icon}}` and `{{root}}` get their values. The order of the scripts matters: `iso-engine.js` has to be there before the bundle
makes its sound.

```html
<script src="iso-page.js"></script>
<script src="iso-engine.js"></script>
<script src="mq_js_bundle.js"></script>
<script>miniquad_add_plugin(isoEngine); load("{{wasm}}");</script>
```

A file in `files` also wins over the one of the same name that the tool makes, such as `manifest.json`.

### Players download only what changes

The worker keeps each file with a hash of its content, so a new version only brings what is different: a page of the
atlas, and not all of it. Opening the page looks for a new version. With `"worker": false` nothing is kept.

## Publish it

Upload `dist` to any host of files. It also works in a folder of a site, as on GitHub Pages.

For Cloudflare, put a `wrangler.jsonc` next to your game:

```json
{ "name": "island", "compatibility_date": "2026-12-01", "workers_dev": true, "preview_urls": true, "assets": { "directory": "dist" } }
```

and a workflow that publishes what lands in `main`, and a preview of each pull request with its address in a comment:

```yaml
on:
  push: { branches: [main] }
  pull_request:
jobs:
  deploy:
    runs-on: ubuntu-24.04
    permissions: { contents: read, pull-requests: write }
    steps:
      - uses: actions/checkout@v4
        with: { submodules: true }
      - run: cargo build --release --locked --target wasm32-unknown-unknown
      - run: PYTHONPATH=engine/tools python3 -m iso_web build site.json --out dist
      - uses: ./engine/actions/cloudflare
        with:
          api-token: ${{ secrets.CLOUDFLARE_API_TOKEN }}
          account-id: ${{ secrets.CLOUDFLARE_ACCOUNT_ID }}
```

Without the secrets, as in a pull request from a fork, nothing is published and the workflow passes.

For a comment also when the build fails, give the step that builds an `id` and call the action with `if: always()` and
`built: ${{ steps.build.outcome == 'success' }}`. Never use `always()` without `built`, or what was left half done gets published.

`./engine/actions/…` is for a game that has the engine as a submodule in `engine`. Otherwise write
`alexsantos-eth/iso-engine/actions/cloudflare@<commit>`.

## Pictures of each pull request

A game that [plays scenes](GETTING_STARTED.md#see-it-without-playing) can show what a pull request changes. Say which scenes go
with which code in `.github/pr-screenshots-map.txt`:

```text
scenes  | scenes
watch   | src/*
ignore  | *.test.rs
default | spawn
src/water/* | lake waterfall-*
```

- `scenes` is their folder. One that the pull request adds or changes is always played.
- `watch` are the files that can change what is seen, or all of them if there is no such line. `ignore` are exceptions.
- Any other line gives its scenes to some files. Every line that matches counts.
- `default` are the scenes for what no line matches.

`*` also goes through folders, and `#` begins a comment.

```yaml
on:
  pull_request:
    types: [opened, synchronize, reopened, closed]
jobs:
  shots:
    if: github.event.action != 'closed'
    runs-on: ubuntu-24.04
    permissions: { contents: write, pull-requests: write }
    steps:
      - uses: actions/checkout@v4
        with: { submodules: true, fetch-depth: 2 }
      - uses: ./engine/actions/pick-scenes
        id: pick
      - if: steps.pick.outputs.count != '0'
        run: |
          sudo apt-get update && sudo apt-get install -y xvfb xauth libasound2-dev libgl1 libegl1 libglx-mesa0 libgl1-mesa-dri
          cargo build --release --locked
      - if: steps.pick.outputs.count != '0'
        uses: ./engine/actions/screenshots
        with:
          scenes: ${{ steps.pick.outputs.list }}
          binary: target/release/island
  cleanup:
    if: github.event.action == 'closed'
    runs-on: ubuntu-24.04
    permissions: { contents: write }
    steps:
      - uses: actions/checkout@v4
        with: { submodules: true }
      - uses: ./engine/actions/drop-screenshots
```

The pictures go to a branch of their own, `pr-screenshots`, and a comment shows them. The next push changes that comment. A
scene that fails or takes too long is in its table, and the rest are played all the same. When the pull request closes its
folder goes away, but the comment still finds the pictures by their commit.

The engine has its own in [`pr-screenshots.yml`](../.github/workflows/pr-screenshots.yml).

To try it on your computer:

```sh
python3 -m iso_ci pick .github/pr-screenshots-map.txt --base origin/main > scenes.txt
python3 -m iso_ci play scenes.txt --binary target/release/island --out shots
```

## Test the tools

```sh
python3 -m unittest discover -s tools -t tools
node --test crates/iso-engine/web/*.test.js
```
