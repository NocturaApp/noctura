//! Teste pentru alegerea folderului de filme: un folder bun se folosește, unul care
//! lipsește cu tot drumul sau o cale relativă duc la folderul obișnuit, fără eroare.

use noctura_torrent::cache_folder;

use crate::cache_dir::{recheck, resolve};

#[test]
fn a_writable_folder_is_used() {
    let folder = std::env::temp_dir().join("noctura-cache-dir-test");
    let chosen = resolve(&folder.display().to_string());
    assert!(!chosen.fell_back);
    assert_eq!(chosen.path, folder);
    let _ = std::fs::remove_dir(&folder);
}

#[test]
fn a_drive_gone_after_start_moves_films_to_the_usual_folder() {
    let drive = std::env::temp_dir().join("noctura-cache-recheck");
    let folder = drive.join("Filme");
    std::fs::create_dir_all(&folder).unwrap();
    let started = resolve(&folder.display().to_string());
    assert!(recheck(&started).is_none());
    // Discul dispare cu tot cu folder: filmele merg în folderul obișnuit.
    std::fs::remove_dir_all(&drive).unwrap();
    let moved = recheck(&started).expect("folderul obișnuit");
    assert!(moved.fell_back);
    assert_eq!(moved.path, cache_folder());
    // Discul revine: la următorul film folosim iar folderul ales.
    std::fs::create_dir_all(&folder).unwrap();
    let back = recheck(&moved).expect("folderul ales");
    assert_eq!(back.path, folder);
    let _ = std::fs::remove_dir_all(&drive);
}

#[test]
fn a_missing_drive_falls_back_to_the_usual_folder() {
    let chosen = resolve("/Volumes/Noctura-disc-care-nu-exista/Filme");
    assert!(chosen.fell_back);
    assert_eq!(chosen.path, cache_folder());
}

#[test]
fn a_relative_path_falls_back_and_empty_means_usual() {
    assert!(resolve("Filme/Noctura").fell_back);
    let empty = resolve("  ");
    assert!(!empty.fell_back);
    assert_eq!(empty.path, cache_folder());
}
