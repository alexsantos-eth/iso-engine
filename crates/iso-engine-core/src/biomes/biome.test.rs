use super::*;

struct Land(&'static str, f64, f64, Vec<Species>);

impl Biome for Land {
    fn id(&self) -> &str {
        self.0
    }
    fn share(&self) -> f64 {
        self.1
    }
    fn coverage(&self) -> f64 {
        self.2
    }
    fn species(&self) -> &[Species] {
        &self.3
    }
}

fn oak(weight: f64) -> Vec<Species> {
    vec![Species {
        blueprint: "oak".to_owned(),
        weight,
    }]
}

#[test]
fn good_biomes_pass() {
    let lands = [
        Land("forest", 2.0, 0.4, oak(1.0)),
        Land("desert", 1.0, 1.0, vec![]),
    ];
    assert_eq!(check_biomes(&lands), Ok(()));
    assert_eq!(check_species(&lands, &["oak"]), Ok(()));
}

#[test]
fn every_mistake_has_its_error() {
    let a = || "a".to_owned();
    let no_biomes: [Land; 0] = [];
    assert_eq!(check_biomes(&no_biomes), Err(BiomeError::NoBiomes));
    let check = |lands: Vec<Land>| check_biomes(&lands).unwrap_err();
    assert_eq!(check(vec![Land("", 1.0, 0.5, vec![])]), BiomeError::EmptyId);
    let twice = vec![Land("a", 1.0, 0.5, vec![]), Land("a", 1.0, 0.5, vec![])];
    assert_eq!(check(twice), BiomeError::DuplicateId { id: a() });
    for share in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let error = check(vec![Land("a", share, 0.5, vec![])]);
        assert_eq!(error, BiomeError::InvalidShare { id: a() });
    }
    for coverage in [0.0, 1.5, f64::NAN] {
        let error = check(vec![Land("a", 1.0, coverage, vec![])]);
        assert_eq!(error, BiomeError::InvalidCoverage { id: a() });
    }
    let error = check(vec![Land("a", 1.0, 0.5, oak(0.0))]);
    let blueprint = "oak".to_owned();
    assert_eq!(
        error,
        BiomeError::InvalidWeight {
            biome: a(),
            blueprint
        }
    );
}

#[test]
fn a_species_the_game_does_not_have_is_found() {
    let lands = [Land("a", 1.0, 0.5, oak(1.0))];
    let error = check_species(&lands, &["pine"]).unwrap_err();
    assert!(error.to_string().contains("oak"));
}

#[test]
fn errors_say_which_biome_is_wrong() {
    let id = || "taiga".to_owned();
    for error in [
        BiomeError::DuplicateId { id: id() },
        BiomeError::InvalidShare { id: id() },
        BiomeError::InvalidCoverage { id: id() },
        BiomeError::InvalidWeight {
            biome: id(),
            blueprint: "oak".to_owned(),
        },
    ] {
        assert!(error.to_string().contains("taiga"), "{error}");
    }
    assert!(!BiomeError::NoBiomes.to_string().is_empty());
    assert!(!BiomeError::EmptyId.to_string().is_empty());
}
