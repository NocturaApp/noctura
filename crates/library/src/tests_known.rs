//! Testele pentru `known.rs`: lista tuturor fișierelor și căutarea după infohash.

use crate::Library;
use crate::tests::{file, title};

#[test]
fn known_files_are_listed_by_title() {
    let library = Library::open_in_memory().unwrap();
    library.watch(&title("Sintel"), &file("bb", 0)).unwrap();
    library
        .watch(&title("Big Buck Bunny"), &file("aa", 0))
        .unwrap();
    let names: Vec<String> = library
        .known_files()
        .unwrap()
        .into_iter()
        .map(|known| known.title.name)
        .collect();
    assert_eq!(names, ["Big Buck Bunny", "Sintel"]);
}

#[test]
fn a_file_is_found_by_hash_and_index() {
    let library = Library::open_in_memory().unwrap();
    let id = library.watch(&title("Sintel"), &file("aa", 2)).unwrap();
    let found = library.find_file("aa", 2).unwrap().unwrap();
    assert_eq!(found.title.name, "Sintel");
    assert_eq!(found.file.magnet, "magnet:?xt=urn:btih:aa");
    assert!(library.find_file("aa", 3).unwrap().is_none());

    assert!(library.progress_of("aa", 2).unwrap().is_none());
    library.save_position(id, 30., 100.).unwrap();
    let progress = library.progress_of("aa", 2).unwrap().unwrap();
    assert_eq!(progress.position_s, 30.);
}
