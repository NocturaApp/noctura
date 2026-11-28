//! Teste pentru varianta aleasă de om: se ține minte per titlu, o alegere nouă
//! o înlocuiește pe cea veche, iar „uită” întoarce titlul la alegerea automată.

use crate::Library;

#[test]
fn nothing_chosen_at_first() {
    let library = Library::open_in_memory().unwrap();
    assert_eq!(library.chosen_version("stremio", "tt1").unwrap(), None);
}

#[test]
fn a_new_choice_replaces_the_old_one() {
    let library = Library::open_in_memory().unwrap();
    library.choose_version("stremio", "tt1", "aaa:0").unwrap();
    library.choose_version("stremio", "tt1", "bbb:2").unwrap();
    let chosen = library.chosen_version("stremio", "tt1").unwrap();
    assert_eq!(chosen.as_deref(), Some("bbb:2"));
}

#[test]
fn choices_are_per_title_and_source() {
    let library = Library::open_in_memory().unwrap();
    library.choose_version("stremio", "tt1", "aaa:0").unwrap();
    assert_eq!(library.chosen_version("stremio", "tt2").unwrap(), None);
    assert_eq!(library.chosen_version("archive-org", "tt1").unwrap(), None);
}

#[test]
fn forgetting_goes_back_to_automatic() {
    let library = Library::open_in_memory().unwrap();
    library.choose_version("stremio", "tt1", "aaa:0").unwrap();
    library.forget_version("stremio", "tt1").unwrap();
    assert_eq!(library.chosen_version("stremio", "tt1").unwrap(), None);
    // Uitarea unui titlu fără alegere nu e o greșeală.
    library.forget_version("stremio", "tt9").unwrap();
}
