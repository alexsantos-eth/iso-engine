use super::*;

fn covered(config: PatchConfig, label: &str) -> Vec<bool> {
    let patches = Patches::new(42, label, config);
    (0..200)
        .flat_map(|x| (0..200).map(move |y| (x * 2, y * 2)))
        .map(|(x, y)| patches.covers(x, y))
        .collect()
}

#[test]
fn they_cover_about_their_share() {
    for share in [0.16, 0.5] {
        let config = PatchConfig {
            share,
            ..PatchConfig::default()
        };
        let cells = covered(config, "lakes");
        let found = cells.iter().filter(|one| **one).count() as f64 / cells.len() as f64;
        assert!((found - share).abs() < 0.08, "{found} instead of {share}");
    }
}

#[test]
fn each_label_scatters_its_own() {
    let lakes = covered(PatchConfig::DEFAULT, "lakes");
    assert_eq!(lakes, covered(PatchConfig::DEFAULT, "lakes"));
    assert_ne!(lakes, covered(PatchConfig::DEFAULT, "clearings"));
}
