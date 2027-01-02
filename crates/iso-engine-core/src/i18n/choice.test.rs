use super::*;

const OURS: [&str; 3] = ["en", "es", "pt-BR"];

#[test]
fn a_tag_picks_its_language_whatever_its_country() {
    for (tag, language) in [
        ("es-MX", Some("es")),
        ("en_US.UTF-8", Some("en")),
        (" ES ", Some("es")),
        ("pt-br", Some("pt-BR")),
        ("pt", Some("pt-BR")),
        ("fr-FR", None),
        ("", None),
    ] {
        assert_eq!(pick_language(&OURS, [tag]), language, "{tag}");
    }
}

#[test]
fn the_exact_tag_goes_before_one_of_another_country() {
    assert_eq!(pick_language(&["pt-PT", "pt-BR"], ["pt-BR"]), Some("pt-BR"));
}

#[test]
fn the_first_known_tag_wins() {
    assert_eq!(pick_language(&OURS, ["fr", "es-AR", "en"]), Some("es"));
    assert_eq!(pick_language(&OURS, ["fr", "de"]), None);
}
