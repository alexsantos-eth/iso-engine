# Languages

The texts of a game in each of its languages. The languages and the texts are yours; the engine has none.

Write one JSON file per language, with the same keys. Group them as you like: a group adds its name and a dot to the key.

```rust
use iso_engine_core::i18n::{Texts, pick_language};

// A game would use `include_str!("locales/en.json")`.
let english = r#"{ "shop": { "buy": "Buy", "sold": "Sold %{item}" } }"#;
let spanish = r#"{ "shop": { "buy": "Comprar", "sold": "Vendiste %{item}" } }"#;
let mut texts = Texts::parse("en", &[("en", english), ("es", spanish)])?;

// What the player's device asks for, from what they like most to what they like least.
if let Some(language) = pick_language(&texts.languages(), ["fr-FR", "es-GT"]) {
    let language = language.to_owned();
    texts.set_language(&language);
}
assert_eq!(texts.text("shop.buy"), "Comprar");
assert_eq!(texts.text_with("shop.sold", &[("item", "pan")]), "Vendiste pan");
# Ok::<(), iso_engine_core::i18n::TextsError>(())
```

- The first language you give to `parse` is the fallback: a text missing in another comes in this one. If that one does
  not have it either, you see its key, which is easy to spot while you play.
- `find` looks in a language of your choice and says when there is no text, for names that may come from your data.
- `iso_engine::device::device_languages` gives the languages of the device to `pick_language`.
- `Texts` is a value. Keep it in your game, or in a `static` of yours if you want to reach it from anywhere.

## Keep translations whole

`gaps` lists the texts a language lacks, the empty ones and those with other blanks than the fallback. One test is enough:

```rust
# use iso_engine_core::i18n::{GapProblem, Texts};
let texts = Texts::parse("en", &[
    ("en", r#"{ "hello": "Hello, %{name}", "bye": "Bye" }"#),
    ("es", r#"{ "hello": "Hola, %{nombre}" }"#),
])?;
let gaps: Vec<_> = texts.gaps().into_iter().map(|gap| (gap.key, gap.problem)).collect();
assert_eq!(gaps, [("bye".to_owned(), GapProblem::Missing), ("hello".to_owned(), GapProblem::Blanks)]);
# Ok::<(), iso_engine_core::i18n::TextsError>(())
```

In your game, `assert_eq!(texts.gaps(), [])`.
