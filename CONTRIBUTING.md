# Contributing

Everything in this repository is written in English: code, docs, commits, pull requests and what the workflows print.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
xvfb-run -a cargo test --workspace
node --test crates/iso-engine/web/*.test.js
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
.github/scripts/check-tests-layout.sh
python3 -I .github/scripts/check-code-docs.py
python3 -I .github/scripts/check-game-names.py
```

On a desktop, run `cargo test` without `xvfb-run`. Without a display, the tests that draw are skipped; CI runs them with
Mesa.

CI also lints and builds the examples for `wasm32-unknown-unknown` and holds a floor on line coverage. The floor only
goes up. Require `CI` and `Format` in the branch rule.

## Rules

- **Tests** live next to their source, in `<name>.test.rs`. Tests that cross modules go in the crate's `tests/`.
- **Comments** are one `///` line of up to 110 characters above an item, saying what it is. Longer explanations go in
  the module's `mod.md`. Tests and examples may comment freely.
- **Guides.** Each module folder has a `mod.md`. When its code changes, so does the guide.
- **Defaults.** A new tuning value is a field of the module's configuration, with its default, a test that overrides
  it and a row in [docs/CONFIGURATION.md](docs/CONFIGURATION.md).
- **No game content,** not even in names: `check-game-names.py` looks for it. See [what belongs in the engine](docs/ARCHITECTURE.md#what-belongs-in-the-engine).

## Pull requests

- Branch from `main`: `feature/<topic>`, `fix/<topic>` or `release/<version>`.
- Titles and commits read `<feat|fix|docs|refactor|perf|chore>(<scope>): <description>`: imperative, lowercase, no final
  period. For example, `feat(terrain): add cliffs`.
- Versions follow [SemVer](https://semver.org). While on `0.x`, a breaking change raises the minor version. Both crates
  share one version, in the root `Cargo.toml`. Note the change in [CHANGELOG.md](CHANGELOG.md).
