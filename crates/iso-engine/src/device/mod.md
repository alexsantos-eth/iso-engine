# Device

What a game asks of the machine it runs on: to keep its saves, which languages its player reads and whether it is meant for
fingers. It works the same on a computer and in a browser.

## Saves and settings

```rust
use iso_engine::device::Storage;

let storage = Storage::new(std::env::temp_dir().join("my-game"));
storage.write_json("settings.json", &("es", 0.8))?;
assert_eq!(storage.read_json("settings.json"), Some(("es".to_owned(), 0.8)));
storage.remove("settings.json")?;
assert_eq!(storage.read("settings.json"), None);
# Ok::<(), iso_engine::device::StorageError>(())
```

- On a computer, `Storage` is a folder and each name a file. It writes aside and then swaps the files, so a game that closes
  halfway keeps its last good save.
- In a browser it is `localStorage`, with the folder before each name: `saves/settings.json`. A browser gives a page about
  5 MB. Errors come back from `write`, for example when the space runs out or a private window forbids it. Tell the player.
- Names are plain file names, without folders.
- `read_json` gives `None` for a file that makes no sense, so an old or broken one does not stop the game.

For the world, keep the save a [`ChunkArchive`](iso_engine_core::world::ChunkArchive) makes:

```rust,no_run
use iso_engine::device::Storage;
use iso_engine::world::{ChunkArchive, SaveFormat, WorldSave};

let storage = Storage::new("saves");
let value: Option<serde_json::Value> = storage.read_json("world.json");
let save: Option<WorldSave> = value.and_then(|value| SaveFormat::DEFAULT.parse(&value).ok());
let archive = save.as_ref().map(ChunkArchive::restore).unwrap_or_default();
// … play …
let save = archive.snapshot(serde_json::json!({}), serde_json::json!({}));
storage.write_json("world.json", &save)?;
# Ok::<(), iso_engine::device::StorageError>(())
```

## Languages and fingers

`device_languages` gives the languages of the browser, or of the desktop, for [`pick_language`](crate::i18n::pick_language).
`is_touch_first` says whether to show the stick and the buttons for fingers from the start.

## In a browser

The page needs [`web/iso-engine.js`](https://github.com/alexsantos-eth/iso-engine/blob/main/crates/iso-engine/web/iso-engine.js).
The [getting started guide](https://github.com/alexsantos-eth/iso-engine/blob/main/docs/GETTING_STARTED.md#ship-it-to-the-web) has
the whole page. Without the file the game runs, but it forgets everything when it closes.
