use super::*;

const fn entry(id: &'static str, label: &'static str) -> BrowseEntry<'static> {
    BrowseEntry { id, label }
}

const ENTRIES: [BrowseEntry<'static>; 5] = [
    entry("bench_y", "Seats"),
    entry("bench_x", "Seats"),
    entry("Old_stool", "Seats"),
    entry("lamp", "Lights"),
    entry("gate_y", "Walls"),
];

#[test]
fn without_words_everything_is_listed_once() {
    assert_eq!(browse(&ENTRIES, " _ "), [1, 2, 3, 4]);
}

#[test]
fn every_word_has_to_be_there() {
    assert_eq!(browse(&ENTRIES, "stool OLD"), [2]);
    assert_eq!(browse(&ENTRIES, "seat"), [1, 2]);
    assert_eq!(browse(&ENTRIES, "seat lamp"), [] as [usize; 0]);
}

#[test]
fn the_second_way_is_listed_as_the_first_if_there_is_one() {
    assert_eq!(listed_index(&ENTRIES, 0), 1);
    for index in [1, 2, 3, 4, 99] {
        assert_eq!(listed_index(&ENTRIES, index), index);
    }
}

#[test]
fn names_are_written_to_be_read() {
    assert_eq!(display_name("old_bench"), "Old bench");
    assert_eq!(display_name(""), "");
}
