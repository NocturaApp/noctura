//! Testele bibliotecii, pe o bază de date în memorie: migrările, pornirea unui
//! film, salvarea poziției, „văzut” la 90% și rândul „Continuă vizionarea”.

use crate::{Library, MediaFile, Title, migrate};

pub fn title(name: &str) -> Title {
    Title {
        kind: "movie".to_string(),
        name: name.to_string(),
        poster: name.to_lowercase(),
        source: "demo".to_string(),
        source_id: name.to_string(),
    }
}

pub fn file(infohash: &str, file_index: i64) -> MediaFile {
    MediaFile {
        infohash: infohash.to_string(),
        file_index,
        file_name: format!("{infohash}.mp4"),
        magnet: format!("magnet:?xt=urn:btih:{infohash}"),
        season: None,
        episode: None,
    }
}

#[test]
fn migrations_reach_latest_version_and_run_once() {
    let library = Library::open_in_memory().unwrap();
    let version: i64 = library
        .conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, migrate::latest());
    // A doua oară nu mai e nimic de făcut (altfel CREATE TABLE ar da eroare).
    migrate::migrate(&library.conn).unwrap();
}

#[test]
fn same_file_gets_same_id() {
    let library = Library::open_in_memory().unwrap();
    let first = library.watch(&title("Sintel"), &file("aa", 0)).unwrap();
    let again = library.watch(&title("Sintel"), &file("aa", 0)).unwrap();
    let other = library.watch(&title("Sintel"), &file("aa", 1)).unwrap();
    assert_eq!(first, again);
    assert_ne!(first, other);
}

#[test]
fn position_is_saved_and_loaded() {
    let library = Library::open_in_memory().unwrap();
    let id = library.watch(&title("Sintel"), &file("aa", 0)).unwrap();
    assert!(library.file_progress(id).unwrap().is_none());
    library.save_position(id, 372., 888.).unwrap();
    let progress = library.file_progress(id).unwrap().unwrap();
    assert_eq!(progress.position_s, 372.);
    assert_eq!(progress.duration_s, 888.);
    assert!(!progress.finished);
    let by_title = library.title_progress("demo", "Sintel").unwrap().unwrap();
    assert_eq!(by_title.position_s, 372.);
}

#[test]
fn ninety_percent_counts_as_finished() {
    let library = Library::open_in_memory().unwrap();
    let id = library.watch(&title("Sintel"), &file("aa", 0)).unwrap();
    library.save_position(id, 800., 888.).unwrap();
    assert!(library.file_progress(id).unwrap().unwrap().finished);
    assert!(library.continue_watching(10).unwrap().is_empty());
    // Pornit din nou de la început, titlul revine în „Continuă vizionarea”.
    library.save_position(id, 30., 888.).unwrap();
    assert_eq!(library.continue_watching(10).unwrap().len(), 1);
}

#[test]
fn continue_watching_is_newest_first_one_per_title() {
    let library = Library::open_in_memory().unwrap();
    let sintel = library.watch(&title("Sintel"), &file("aa", 0)).unwrap();
    let bunny = library
        .watch(&title("Big Buck Bunny"), &file("bb", 0))
        .unwrap();
    // Același titlu din alt torrent.
    let sintel_again = library.watch(&title("Sintel"), &file("cc", 0)).unwrap();
    library.save_position(sintel, 100., 888.).unwrap();
    library.save_position(bunny, 60., 600.).unwrap();
    library.save_position(sintel_again, 200., 888.).unwrap();
    let list = library.continue_watching(10).unwrap();
    let names: Vec<&str> = list.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["Sintel", "Big Buck Bunny"]);
    assert_eq!(list[0].progress.position_s, 200.);
    assert_eq!(list[0].poster, "sintel");
    assert_eq!(library.continue_watching(1).unwrap().len(), 1);
}

#[test]
fn library_file_survives_reopening() {
    let folder = std::env::temp_dir().join(format!("noctura-library-test-{}", std::process::id()));
    let path = folder.join("library.db");
    let id = {
        let library = Library::open(&path).unwrap();
        let id = library.watch(&title("Sintel"), &file("aa", 0)).unwrap();
        library.save_position(id, 42., 888.).unwrap();
        id
    };
    let library = Library::open(&path).unwrap();
    assert_eq!(library.file_progress(id).unwrap().unwrap().position_s, 42.);
    drop(library);
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn retag_moves_files_and_progress_to_the_new_title() {
    let library = Library::open_in_memory().unwrap();
    let file_id = library.watch(&title("Sintel"), &file("aa", 0)).unwrap();
    library.save_position(file_id, 100., 888.).unwrap();
    let real = Title {
        source: "archive-org".to_string(),
        source_id: "Sintel".to_string(),
        ..title("Sintel")
    };
    library.retag("demo", "Sintel", &real).unwrap();
    // A doua oară nu mai e nimic de mutat.
    library.retag("demo", "Sintel", &real).unwrap();
    assert!(library.title_progress("demo", "Sintel").unwrap().is_none());
    let moved = library
        .title_progress("archive-org", "Sintel")
        .unwrap()
        .unwrap();
    assert_eq!(moved.position_s, 100.);
    let list = library.continue_watching(10).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].source, "archive-org");
    // Fișierul rămâne același, deci și poziția lui.
    assert_eq!(library.watch(&real, &file("aa", 0)).unwrap(), file_id);
}
