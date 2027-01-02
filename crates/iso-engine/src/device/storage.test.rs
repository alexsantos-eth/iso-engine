use std::collections::BTreeMap;

use super::*;

/// A storage of its own for the test called `name`, empty.
fn empty(name: &str) -> Storage {
    let folder = std::env::temp_dir().join(format!("iso-engine-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    Storage::new(folder)
}

#[test]
fn what_is_kept_is_read_back_until_it_is_removed() {
    let storage = empty("kept");
    assert_eq!(storage.read("note.txt"), None);
    storage
        .write("note.txt", "first")
        .expect("a folder of ours");
    storage
        .write("note.txt", "árbol")
        .expect("a folder of ours");
    assert_eq!(storage.read("note.txt").as_deref(), Some("árbol"));
    let files = fs::read_dir(storage.folder()).expect("it was made").count();
    assert_eq!(files, 1, "nothing half done is left");
    storage.remove("note.txt").expect("it is there");
    storage
        .remove("note.txt")
        .expect("it is fine to remove nothing");
    assert_eq!(storage.read("note.txt"), None);
    fs::remove_dir_all(storage.folder()).expect("it is ours");
}

#[test]
fn values_are_kept_in_json() {
    let storage = empty("json");
    let score = BTreeMap::from([("ana".to_owned(), 3)]);
    storage
        .write_json("score.json", &score)
        .expect("a folder of ours");
    assert_eq!(storage.read_json("score.json"), Some(score));
    storage.write("score.json", "{").expect("a folder of ours");
    assert_eq!(
        storage.read_json::<BTreeMap<String, i32>>("score.json"),
        None
    );
    let no_json = BTreeMap::from([((1, 2), 3)]);
    assert!(storage.write_json("pairs.json", &no_json).is_err());
    fs::remove_dir_all(storage.folder()).expect("it is ours");
}

#[test]
fn a_place_that_cannot_be_written_says_so() {
    let storage = empty("blocked");
    fs::write(storage.folder(), "a file, not a folder").expect("a place of ours");
    let error = storage.write("save.json", "{}").unwrap_err();
    assert_eq!(error.name, "save.json");
    assert!(error.to_string().starts_with("could not keep save.json: "));
    assert!(storage.remove("save.json").is_err());
    fs::remove_file(storage.folder()).expect("it is ours");
}
