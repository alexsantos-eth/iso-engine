/// The variables that say the language of a desktop, from the one that counts most to the least.
#[cfg(any(not(target_arch = "wasm32"), test))]
const LANGUAGE_VARIABLES: [&str; 4] = ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"];

/// The language tags in `variables`, in their order. `LANGUAGE` may have several, and `C` is none.
#[cfg(any(not(target_arch = "wasm32"), test))]
fn tags_of(variables: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut tags: Vec<String> = Vec::new();
    for variable in variables {
        for tag in variable.split(':').filter(|tag| !tag.is_empty()) {
            let is_language = tag != "POSIX" && tag.split('.').next() != Some("C");
            if is_language && !tags.iter().any(|known| known == tag) {
                tags.push(tag.to_owned());
            }
        }
    }
    tags
}

/// The languages of the device, from the one the player likes most, for [`pick_language`](crate::i18n::pick_language).
pub fn device_languages() -> Vec<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let tags = super::page::languages().unwrap_or_default();
        tags.split(',').map(str::to_owned).collect()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        tags_of(
            LANGUAGE_VARIABLES
                .iter()
                .filter_map(|name| std::env::var(name).ok()),
        )
    }
}

/// Whether the device is meant for fingers, such as a phone.
pub fn is_touch_first() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        super::page::touch_first()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        cfg!(any(target_os = "android", target_os = "ios"))
    }
}

#[cfg(test)]
#[path = "about.test.rs"]
mod tests;
