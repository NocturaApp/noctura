//! Semnalele care intră în `Taste`.

use crate::taste::Taste;
use crate::taste_tests_util::NOW;

#[test]
fn letters_typed_one_after_another_are_one_search() {
    let mut taste = Taste::default();
    taste.searched("spi", NOW);
    taste.searched("spider", NOW + 2);
    taste.searched("matrix", NOW + 300);
    let texts: Vec<&str> = taste
        .searches
        .iter()
        .map(|search| search.text.as_str())
        .collect();
    assert_eq!(texts, ["matrix", "spider"]);
}

#[test]
fn a_title_counts_as_shown_once_per_launch() {
    let mut taste = Taste::default();
    assert!(taste.shown("tt1", "Film", NOW));
    assert!(!taste.shown("tt1", "Film", NOW));
    assert_eq!(taste.note_of("tt1").unwrap().shown, 1);
}

#[test]
fn old_seen_ids_become_played_notes() {
    let mut taste = Taste::default();
    taste.seen = vec!["new".to_string(), "old".to_string()];
    taste.move_old_seen(NOW);
    assert!(taste.seen.is_empty());
    assert_eq!(taste.films[0].id, "new");
    assert_eq!(taste.films[0].plays, 1);
    assert!(taste.films[1].last < taste.films[0].last);
}

#[test]
fn taking_a_title_off_my_list_is_remembered() {
    let mut taste = Taste::default();
    taste.listed("tt1", "Film", true, NOW);
    taste.listed("tt1", "Film", false, NOW);
    let note = taste.note_of("tt1").unwrap();
    assert!(!note.listed && note.unlisted);
}
