# Biomes

Regions with a nature of their own. The engine decides where each one is and where its species grow; what a biome looks
like is up to the game.

```rust
use iso_engine_core::biomes::{Biome, Species, WorldBiomes};

struct Region {
    name: &'static str,
    share: f64,
    trees: Vec<Species>,
    snow: bool,
}

impl Biome for Region {
    fn id(&self) -> &str {
        self.name
    }
    fn share(&self) -> f64 {
        self.share
    }
    fn coverage(&self) -> f64 {
        0.3
    }
    fn species(&self) -> &[Species] {
        &self.trees
    }
}

let tree = |name: &str| Species { blueprint: name.to_owned(), weight: 1.0 };
let world = WorldBiomes::new(
    42,
    vec![
        Region { name: "forest", share: 3.0, trees: vec![tree("oak"), tree("birch")], snow: false },
        Region { name: "taiga", share: 1.0, trees: vec![tree("pine")], snow: true },
    ],
)?;

let here = world.biome(120, -40);
if let Some(species) = world.formation(120, -40) {
    println!("a {} grows in the {}", here.trees[species].blueprint, here.name);
}
if here.snow {
    println!("and it is covered in snow");
}
# Ok::<(), iso_engine_core::biomes::BiomeError>(())
```

- Three quarters of this world are forest: shares only count next to each other. Biomes that follow one another in the
  list are also neighbours on the map.
- Species grow in clusters of one kind, such as groves, with clearings between them. `coverage` is how much of the biome they take.
- Everything comes from the seed and the coordinates, so there is nothing to save and chunks always match.
- `Patches` scatters spots over the world, such as frozen lakes: check them together with the biome.

`BiomeConfig` sets the size of the regions and of the `clusters`, and `PatchConfig` that of the patches.

Biomes place what grows in clusters, and [`wfc`](crate::wfc) the rest. `WfcSolve::with_excluded` keeps them from placing
the same thing twice.
