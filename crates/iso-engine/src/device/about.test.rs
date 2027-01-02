use super::*;

#[test]
fn a_desktop_says_its_languages_once_and_in_order() {
    let tags = |list: &[&str]| tags_of(list.iter().map(|text| (*text).to_owned()));
    assert_eq!(
        tags(&["es_GT.UTF-8", "es_GT.UTF-8", "es_GT:es:en"]),
        ["es_GT.UTF-8", "es_GT", "es", "en"]
    );
    assert!(tags(&["C", "C.UTF-8", "POSIX", ""]).is_empty());
}

#[test]
fn a_desktop_is_not_for_fingers() {
    assert!(!is_touch_first());
    assert!(device_languages().iter().all(|tag| !tag.is_empty()));
}
