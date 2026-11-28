//! Teste pentru alegerea folderului de filme: un folder bun se folosește, unul care
//! lipsește cu tot drumul sau o cale relativă duc la folderul obișnuit, fără eroare.

use noctura_torrent::cache_folder;

use crate::cache_dir::resolve;

#[test]
fn a_writable_folder_is_used() {
    let folder = std::env::temp_dir().join("noctura-cache-dir-test");
    let chosen = resolve(&folder.display().to_string());
    assert!(!chosen.fell_back);
    assert_eq!(chosen.path, folder);
    let _ = std::fs::remove_dir(&folder);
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
