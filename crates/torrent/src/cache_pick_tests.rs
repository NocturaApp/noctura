//! Testele regulii de curățenie: cu liste făcute de mână pentru alegere și cu un
//! folder temporar cu fișiere mici pentru citirea discului, nu cu filme adevărate.

use std::time::{Duration, SystemTime};

use super::*;
use crate::cache_scan::{disk_bytes, scan};

/// O intrare deschisă acum `age` secunde, de `gb` GB.
fn entry(name: &str, gb: u64, age: u64) -> Entry {
    Entry {
        name: name.to_string(),
        bytes: gb * GB,
        opened: SystemTime::now() - Duration::from_secs(age),
    }
}

fn films() -> Vec<Entry> {
    vec![
        entry("nou", 5, 10),
        entry("vechi", 5, 3000),
        entry("mijloc", 5, 500),
    ]
}

#[test]
fn over_the_limit_the_oldest_go_first() {
    let doomed = pick(films(), CacheMode::Limit(9 * GB), 100 * GB, &[]);
    assert_eq!(doomed, ["vechi", "mijloc"]);
}

#[test]
fn under_the_limit_nothing_goes() {
    assert!(pick(films(), CacheMode::Limit(20 * GB), 100 * GB, &[]).is_empty());
}

#[test]
fn playing_and_kept_films_are_never_deleted() {
    let safe = ["vechi".to_string(), "mijloc".to_string()];
    let doomed = pick(films(), CacheMode::Limit(GB), 100 * GB, &safe);
    assert_eq!(doomed, ["nou"]);
}

#[test]
fn the_limit_is_at_most_90_percent_of_the_room() {
    // 15 GB în cache și 5 GB liberi: cache-ul are loc de cel mult 18 GB, nu 20.
    assert_eq!(real_limit(20 * GB, 15 * GB, 5 * GB), 18 * GB);
    assert_eq!(real_limit(10 * GB, 15 * GB, 5 * GB), 10 * GB);
    let doomed = pick(films(), CacheMode::Limit(20 * GB), GB, &[]);
    assert_eq!(doomed, ["vechi"]);
}

#[test]
fn after_watch_deletes_everything_not_in_use() {
    let safe = ["nou".to_string()];
    let doomed = pick(films(), CacheMode::AfterWatch, 100 * GB, &safe);
    assert_eq!(doomed, ["vechi", "mijloc"]);
}

#[test]
fn keep_all_deletes_nothing() {
    assert!(pick(films(), CacheMode::KeepAll, 0, &[]).is_empty());
}

#[test]
fn scan_counts_bytes_really_written() {
    let folder = tempfile::tempdir().unwrap();
    let film = folder.path().join("Film");
    std::fs::create_dir(&film).unwrap();
    std::fs::write(film.join("a.mp4"), vec![1u8; 256 * 1024]).unwrap();
    // Un fișier „sparse” de 1 GB, ca cele create de librqbit, nu ocupă aproape nimic.
    let sparse = std::fs::File::create(film.join("b.mp4")).unwrap();
    sparse.set_len(GB).unwrap();
    std::fs::write(folder.path().join("single.mkv"), vec![1u8; 4096]).unwrap();

    let mut entries = scan(folder.path());
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].name, "Film");
    assert!(entries[0].bytes >= 256 * 1024 && entries[0].bytes < 1024 * 1024);
    assert_eq!(entries[1].name, "single.mkv");
    assert_eq!(
        disk_bytes(folder.path()),
        entries[0].bytes + entries[1].bytes
    );
}
