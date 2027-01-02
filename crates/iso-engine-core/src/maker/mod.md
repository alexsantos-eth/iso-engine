# Maker

The rules of an editor for the worlds of a game: what a stroke of the brush does to the ground and to what stands on it,
which cell is under the mouse, and how to take it back. Nothing here draws or reads a key. With `iso-engine`, `Maker`
does both over the land of a game.

## What can be edited

Anything that is an [`EditableWorld`](crate::maker::EditableWorld): it tells what is on a cell and takes changes. The `Land`
of `iso-engine` is one as soon as its content lists its blueprints. Write your own if your world is kept in another way.

## A stroke

A [`MakerBrush`](crate::maker::MakerBrush) is a tool and what it works with. [`apply_brush`](crate::maker::apply_brush) uses it on
a cell and says what changed:

| Tool | What it does |
| --- | --- |
| `Raise`, `Lower` | Moves the ground one block. Ground that sinks under the shore becomes water, and water that comes out of it, shore |
| `Surface` | Changes what the ground is made of. Water sinks it to the level −1, and anything else brings it back to 0 |
| `Tint` | Gives the cell one of the colours of its ground |
| `Top` | Gives the cell one of the tops of its ground, or the plain one |
| `Place` | Puts up a blueprint, if there is room |
| `Erase` | Takes away what stands there or, if nothing does, its colour and its top |

## Someone editing

A [`MakerEditor`](crate::maker::MakerEditor) turns the pointer into strokes. While it is held, each cell it goes through gets one,
and the whole drag is taken back at once, in every chunk it went through:

```rust
use iso_engine_core::maker::{EditableWorld, MakerChoices, MakerConfig, MakerEditor, MakerPointer, MakerTool, Painted};
use iso_engine_core::terrain::BasicMaterial;

/// What the ground of this game offers.
fn choices() -> MakerChoices {
    MakerChoices {
        surfaces: vec![BasicMaterial::Cover, BasicMaterial::Shore, BasicMaterial::Water],
        tints: 4,
        tops: 2,
    }
}

fn start<E: Clone>() -> MakerEditor<E> {
    let mut editor = MakerEditor::new(MakerConfig::DEFAULT, choices());
    editor.take(MakerTool::Raise);
    editor
}

/// Once per frame.
fn frame<W: EditableWorld>(
    editor: &mut MakerEditor<W::Entity, W::Material>,
    world: &mut W,
    pointer: MakerPointer,
    undo: bool,
) {
    if undo {
        editor.undo(world);
    }
    if editor.follow(world, pointer) == Painted::Outside {
        println!("only this chunk can be changed");
    }
}
```

- A press that begins on the interface never paints, even if it leaves it: say `on_interface` in the
  [`MakerPointer`](crate::maker::MakerPointer).
- It is generic over the entities and the material, not over the world, so you can keep it while the world is borrowed anew each
  frame.
- With [`within`](crate::maker::MakerEditor::within) only one chunk can be changed.
- A [`MakerCommand`](crate::maker::MakerCommand) is what a key or a button asks for: to take a tool, to undo, to turn what is in
  hand or to go through the choices.
- If your game changes the world by itself, such as with a building that is put up where the player stands, take a
  [`MakerStep`](crate::maker::MakerStep) before and give it to [`remember`](crate::maker::MakerEditor::remember).

## Colours and tops

A world decides the colour of each cell and what grows on it with noise. What is chosen by hand goes over that, in a
[`Dressing`](crate::maker::Dressing). It is empty in a world that nobody edited. It goes to JSON and back with serde:

```rust
use iso_engine_core::grid::WorldCoord;
use iso_engine_core::maker::Dressing;

let mut dressing = Dressing::default();
dressing.set_tint(WorldCoord { x: 3, y: 4 }, Some(2));
let saved = serde_json::to_string(&dressing)?;
let back: Dressing = serde_json::from_str(&saved)?;
assert_eq!(back.tint(WorldCoord { x: 3, y: 4 }), Some(2));
# Ok::<(), serde_json::Error>(())
```

## A list to choose from

[`browse`](crate::maker::browse) finds blueprints by any word of their name or of a label of yours, such as their category in the
language of the player. What comes facing two ways, `bench_x` and `bench_y`, is listed once:

```rust
use iso_engine_core::maker::{BrowseEntry, browse, display_name};

let entries = [
    BrowseEntry { id: "old_bench_x", label: "Seats" },
    BrowseEntry { id: "old_bench_y", label: "Seats" },
    BrowseEntry { id: "lamp", label: "Lights" },
];
assert_eq!(browse(&entries, "seats old"), [0]);
assert_eq!(display_name("old_lamp"), "Old lamp");
```

## Configuration

[`MakerConfig`](crate::maker::MakerConfig) has the limits of the ground, what it turns into at the shore and how many strokes can be
taken back. Name the materials of your game with `MakerConfig::new(water, shore)`.
