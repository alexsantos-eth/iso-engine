# Maker

An editor for the worlds of a game, inside the game: raise the ground, paint it and put things up with the mouse, a finger
or the keyboard. The [core guide](iso_engine_core::maker) says what each tool does.

List what can be put up with [`Blueprints`](crate::maker::Blueprints), next to your [`Scenery`](crate::game::Scenery). The names are those
of your saves:

```rust,no_run
# use iso_engine::prelude::*;
# use iso_engine::world::{PlacedAtOnce, SavedEntity};
# #[derive(Clone)]
# struct Thing { cell: WorldCoord, kind: usize }
# impl WorldEntity for Thing { fn cell(&self) -> WorldCoord { self.cell } }
# struct Yard;
# impl WorldContent for Yard {
#     type Material = BasicMaterial;
#     type Entity = Thing;
#     type Task = PlacedAtOnce<Thing>;
#     fn terrain(&self, _: ChunkGrid, _: ChunkCoord) -> Vec<TerrainColumn> { Vec::new() }
#     fn place(&self, _: ChunkCoord, columns: Vec<TerrainColumn>) -> Self::Task { PlacedAtOnce::new(columns, Vec::new()) }
#     fn save_entity(&self, _: &Thing) -> SavedEntity { unimplemented!() }
#     fn restore_entity(&self, _: &SavedEntity) -> Option<Thing> { None }
# }
# impl Scenery for Yard { fn source<'a>(&'a self, _: &'a Thing) -> &'a str { "/thing.png" } }
use iso_engine::blocks::BlockSet;
use iso_engine::maker::{Blueprints, Maker, MakerChoices, MakerConfig};

impl Blueprints for Yard {
    fn blueprint_id(&self, index: usize) -> Option<&str> {
        ["bench_x", "bench_y", "lamp"].get(index).copied()
    }
}

struct Workshop {
    maker: Maker<Yard>,
}

impl Workshop {
    fn new() -> Self {
        let choices = MakerChoices {
            surfaces: vec![BasicMaterial::Cover, BasicMaterial::Road, BasicMaterial::Water],
            tints: 3,
            tops: 2,
        };
        Self { maker: Maker::new(MakerConfig::DEFAULT, choices) }
    }
}

impl Game for Workshop {
    type World = Yard;
    type Look = BlockSet<BasicMaterial>;

    fn input(&mut self, engine: &mut Engine<Yard>, _: f32) {
        let on_interface = false; // Whether the pointer is on one of your buttons.
        self.maker.play(engine, on_interface);
    }

    fn step(&mut self, _: &mut Engine<Yard>) {}

    fn actors(&self, _: f64) -> Vec<Actor<'_>> {
        Vec::new()
    }

    fn interface(&mut self, engine: &mut Engine<Yard>) {
        self.maker.draw(engine);
    }
}
```

The `maker` example is a whole editor, with a panel of tools and an island that is saved.

## Its keys

| Keys | What they do |
| --- | --- |
| `1` … `7` | Take a tool: raise, lower, surface, tint, top, place, erase |
| `0` | Leaves the hands free |
| `Z` | Takes the last stroke back |
| `R` | Turns what is in hand |
| `;` `'` | The ground before and after |
| `-` `=` | The colour before and after |
| `,` `.` | The top before and after |
| `[` `]` | The blueprint before and after |

They are [`Bindings`](crate::input::Bindings) of [`MakerCommand`](crate::maker::MakerCommand), which the player can change. For buttons of
your own, give the same commands to [`MakerEditor::obey`](crate::maker::MakerEditor::obey), or change `maker.editor.brush`.
An editor belongs to the entities and the material of a [`BlockWorld`](crate::blocks::BlockWorld), so it can also follow another
[`EditableWorld`](crate::maker::EditableWorld) made of the same.

The menus of an editor are the game's. So is the pointer if you need another:
[`Maker::point_at`](crate::maker::Maker::point_at) takes the place of `play`.

## Colours and tops

They are only numbers here: your [`BlockLook`](crate::blocks::BlockLook) decides what they look like. Read the top in `pick`,
from `place.dressing()`, and the colour in `tint_dressed`.

`Land::save` leaves them out. Keep them with what the game saves of its own, and put them back after `Land::load`:

```rust
# use iso_engine::game::{Land, Scenery};
# use iso_engine::world::WorldSave;
fn save<W: Scenery>(land: &mut Land<W>) -> WorldSave<W::Material> {
    let systems = serde_json::json!({ "dressing": land.dressing() });
    land.save(serde_json::Value::Null, systems)
}

fn load<W: Scenery>(land: &mut Land<W>, save: &WorldSave<W::Material>) {
    land.load(save);
    let dressing = serde_json::from_value(save.systems["dressing"].clone());
    *land.dressing_mut() = dressing.unwrap_or_default();
}
```

## Configuration

[`MakerConfig`](crate::maker::MakerConfig) has the limits, and [`MakerStyle`](crate::maker::MakerStyle) how the cell about to be changed is
marked.
