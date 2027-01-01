use super::*;
use crate::biomes::Species;

#[derive(Clone, Debug)]
struct Land {
    id: &'static str,
    share: f64,
    species: Vec<Species>,
}

impl Biome for Land {
    fn id(&self) -> &str {
        self.id
    }
    fn share(&self) -> f64 {
        self.share
    }
    fn coverage(&self) -> f64 {
        0.35
    }
    fn species(&self) -> &[Species] {
        &self.species
    }
}

fn land(id: &'static str, share: f64, species: &[(&str, f64)]) -> Land {
    let species = species
        .iter()
        .map(|(blueprint, weight)| Species {
            blueprint: (*blueprint).to_owned(),
            weight: *weight,
        })
        .collect();
    Land { id, share, species }
}

fn lands() -> Vec<Land> {
    vec![
        land("forest", 60.0, &[("oak", 3.0), ("birch", 1.0)]),
        land("taiga", 20.0, &[("pine", 1.0), ("birch", 1.0)]),
        land("desert", 20.0, &[]),
    ]
}

fn sample(side: i32, step: i32) -> impl Iterator<Item = (i32, i32)> {
    (0..side).flat_map(move |x| (0..side).map(move |y| (x * step, y * step)))
}

#[test]
fn each_biome_covers_about_its_share() {
    let world = WorldBiomes::new(42, lands()).expect("good biomes");
    let mut counts = [0.0_f64; 3];
    sample(95, 5).for_each(|(x, y)| counts[world.biome_index(x, y)] += 1.0 / (95.0 * 95.0));
    for (found, share) in counts.into_iter().zip([0.6, 0.2, 0.2]) {
        assert!((found - share).abs() < 0.12, "{found} instead of {share}");
    }
}

#[test]
fn a_seed_always_lays_the_same_world() {
    let map = |seed| {
        let world = WorldBiomes::new(seed, lands()).expect("good biomes");
        sample(40, 9)
            .map(|(x, y)| (world.biome(x, y).id, world.formation(x, y)))
            .collect::<Vec<_>>()
    };
    assert_eq!(map(1), map(1));
    assert_ne!(map(1), map(2));
}

#[test]
fn only_its_own_species_grow_in_a_biome_with_clearings() {
    let world = WorldBiomes::new(42, lands()).expect("good biomes");
    let (mut grown, mut open) = (0, 0);
    for (x, y) in sample(120, 3) {
        match world.formation(x, y) {
            Some(species) => {
                assert!(species < world.biome(x, y).species.len());
                grown += 1;
            }
            None => open += 1,
        }
    }
    assert!(grown > 1_000 && open > grown, "{grown} grown, {open} open");
}

#[test]
fn a_species_is_found_in_every_biome_that_has_it() {
    let world = WorldBiomes::new(1, lands()).expect("good biomes");
    assert_eq!(world.species_of("birch"), [(0, 1), (1, 1)]);
    assert!(world.species_of("palm").is_empty());
    assert_eq!(world.biomes().len(), 3);
}

#[test]
fn a_game_chooses_the_size_of_the_regions() {
    let changes = |region_scale| {
        let config = BiomeConfig {
            region_scale,
            ..BiomeConfig::default()
        };
        let world = WorldBiomes::with_config(config, 5, lands()).expect("good biomes");
        (0..2_000)
            .filter(|x| world.biome_index(*x, 0) != world.biome_index(x + 1, 0))
            .count()
    };
    assert!(changes(30.0) > 2 * changes(200.0));
}

#[test]
fn bad_biomes_make_no_world() {
    let none = WorldBiomes::<Land>::new(1, Vec::new());
    assert_eq!(none.unwrap_err(), BiomeError::NoBiomes);
}
