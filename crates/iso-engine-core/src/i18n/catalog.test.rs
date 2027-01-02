use super::*;

const ENGLISH: &str = r#"{ "menu": { "play": "Play", "hello": "Hello, %{name}" }, "bye": "Bye" }"#;
const SPANISH: &str = r#"{ "menu": { "play": "Jugar", "hello": "Hola, %{name}" } }"#;

fn texts() -> Texts {
    Texts::parse("en", &[("en", ENGLISH), ("es", SPANISH)]).expect("two good catalogs")
}

#[test]
fn texts_come_in_the_language_of_the_moment() {
    let mut texts = texts();
    assert_eq!(texts.languages(), ["en", "es"]);
    assert_eq!((texts.language(), texts.text("menu.play")), ("en", "Play"));
    assert!(texts.set_language("es"));
    assert_eq!((texts.language(), texts.text("menu.play")), ("es", "Jugar"));
    assert!(!texts.set_language("fr"));
    assert_eq!(texts.language(), "es");
}

#[test]
fn a_missing_text_comes_in_the_fallback_language_and_then_as_its_key() {
    let mut texts = texts();
    texts.set_language("es");
    assert_eq!(texts.text("bye"), "Bye");
    assert_eq!(texts.text("menu.none"), "menu.none");
    assert_eq!(texts.find("es", "menu.none"), None);
    assert_eq!(texts.text("menu"), "menu", "a group is not a text");
}

#[test]
fn blanks_are_filled_once() {
    assert_eq!(
        texts().text_with("menu.hello", &[("name", "Ana")]),
        "Hello, Ana"
    );
    assert_eq!(
        fill("%{a} and %{b}", &[("a", "%{b}"), ("b", "2")]),
        "%{b} and 2"
    );
    assert_eq!(fill("%{a} %{b", &[("a", "1"), ("b", "2")]), "1 %{b");
    assert_eq!(fill("%{unknown}!", &[]), "%{unknown}!");
}

#[test]
fn what_is_not_a_catalog_says_why() {
    let error = |catalogs: &[(&str, &str)]| Texts::parse("en", catalogs).unwrap_err().to_string();
    assert!(error(&[("en", "{")]).starts_with("the texts in en are not JSON"));
    assert_eq!(
        error(&[("en", r#"{ "menu": { "play": 3 } }"#)]),
        "menu.play is not a text in en"
    );
    assert_eq!(error(&[("es", SPANISH)]), "there are no texts in en");
}

#[test]
fn gaps_tell_what_a_translation_lacks() {
    let spanish = r#"{ "menu": { "play": " ", "hello": "Hola, %{nombre}", "more": "Más" } }"#;
    let texts = Texts::parse("en", &[("en", ENGLISH), ("es", spanish)]).expect("good catalogs");
    let gaps: Vec<_> = texts
        .gaps()
        .into_iter()
        .map(|gap| (gap.language, gap.key, gap.problem))
        .collect();
    let gap = |language: &str, key: &str, problem| (language.to_owned(), key.to_owned(), problem);
    assert_eq!(
        gaps,
        [
            gap("en", "menu.more", GapProblem::Missing),
            gap("es", "bye", GapProblem::Missing),
            gap("es", "menu.hello", GapProblem::Blanks),
            gap("es", "menu.play", GapProblem::Empty),
        ]
    );
    let whole = Texts::parse("en", &[("en", ENGLISH)]).expect("a good catalog");
    assert!(whole.gaps().is_empty());
}
