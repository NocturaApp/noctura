//! Teste pentru profiluri: migrarea (datele de dinainte devin ale primului
//! profil, fără să se mute sau să se piardă ceva), folderele profilurilor noi
//! și regulile listei. Fiecare test lucrează într-un folder temporar al lui.

use std::fs;
use std::path::PathBuf;

use crate::disk_json::read_json;
use crate::taste::Taste;
use crate::viewers_disk::{first_viewers, folder_of, load, remove_folder, save};

/// Un folder Noctura gol, doar pentru testul `name`.
fn fresh_root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("noctura-viewers-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn migration_gives_old_data_to_the_first_viewer() {
    let root = fresh_root("migration");
    fs::write(root.join("taste.json"), r#"{"genres":["Comedy"]}"#).unwrap();
    fs::write(root.join("library.db"), b"istoric").unwrap();
    let viewers = load(&root);
    assert_eq!(viewers.list.len(), 1);
    let main = viewers.now();
    assert!(main.is_main());
    assert_eq!(folder_of(&root, main), root);
    let taste: Taste = read_json(&folder_of(&root, main).join("taste.json")).unwrap();
    assert_eq!(taste.genres, vec!["Comedy".to_string()]);
    // Nimic mutat: fișierele vechi sunt neatinse. Se scrie doar `viewers.json`,
    // ca id-ul profilului pe server (`uid`) să rămână același.
    assert_eq!(fs::read(root.join("library.db")).unwrap(), b"istoric");
    assert_eq!(load(&root), viewers);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn saved_viewers_come_back() {
    let root = fresh_root("round-trip");
    let mut viewers = first_viewers();
    let id = viewers.add("Ana", true, "1234");
    viewers.current = id;
    save(&root, &viewers);
    assert_eq!(load(&root), viewers);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn broken_file_keeps_the_main_viewer() {
    let root = fresh_root("broken");
    fs::write(root.join("viewers.json"), "{").unwrap();
    let loaded = load(&root);
    assert_eq!(loaded.list.len(), 1);
    assert!(loaded.now().is_main() && !loaded.now().uid.is_empty());
    // Al doilea drum găsește același profil, cu același `uid`.
    assert_eq!(load(&root), loaded);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn new_viewer_has_its_own_folder() {
    let root = PathBuf::from("/Noctura");
    let mut viewers = first_viewers();
    let id = viewers.add("  Ana ", true, "1234");
    let ana = viewers.get(id).unwrap();
    assert_eq!(ana.name, "Ana");
    assert_eq!(folder_of(&root, ana), PathBuf::from("/Noctura/profiles/2"));
    assert!(ana.locked());
    assert_ne!(viewers.add("Dan", false, ""), id);
}

#[test]
fn main_viewer_cannot_be_removed() {
    let mut viewers = first_viewers();
    let id = viewers.add("Ana", false, "");
    viewers.current = id;
    assert!(viewers.remove(1).is_none());
    assert_eq!(viewers.remove(id).unwrap().name, "Ana");
    assert_eq!(viewers.current, 1);
    assert_eq!(viewers.list.len(), 1);
}

#[test]
fn removing_a_viewer_keeps_the_main_folder() {
    let root = fresh_root("remove");
    fs::write(root.join("taste.json"), "{}").unwrap();
    let mut viewers = first_viewers();
    let id = viewers.add("Ana", false, "");
    let ana = viewers.get(id).unwrap().clone();
    fs::create_dir_all(folder_of(&root, &ana)).unwrap();
    remove_folder(&root, &ana);
    remove_folder(&root, viewers.now());
    assert!(!folder_of(&root, &ana).exists());
    assert!(root.join("taste.json").exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn every_avatar_has_a_drawing_and_unknown_ones_fall_back() {
    use crate::avatars::{AVATARS, avatar_asset, known};
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    for name in AVATARS {
        assert!(assets.join(avatar_asset(name)).exists(), "lipsește {name}");
    }
    assert!(known("emoji-01"));
    // Gol sau scos din aplicație: rămân culoarea și inițiala.
    assert!(!known(""));
    assert!(!known("../brand/noctura"));
}
