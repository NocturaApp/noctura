//! Teste pentru vitezele văzute la surse: o măsurătoare nouă o înlocuiește pe
//! cea veche, iar cele mai vechi de câteva zile nu mai contează.

use rusqlite::params;

use crate::{Library, Speed};

fn speed(source: &str, infohash: &str, bytes_per_s: f64) -> Speed {
    Speed {
        source: source.to_string(),
        infohash: infohash.to_string(),
        peers: 3,
        bytes_per_s,
    }
}

#[test]
fn a_new_measure_replaces_the_old_one() {
    let library = Library::open_in_memory().unwrap();
    library.save_speed(&speed("A", "h1", 100.)).unwrap();
    library.save_speed(&speed("A", "h1", 900.)).unwrap();
    library.save_speed(&speed("B", "h1", 50.)).unwrap();
    let mut list = library.recent_speeds().unwrap();
    list.sort_by(|a, b| a.source.cmp(&b.source));
    assert_eq!(list, vec![speed("A", "h1", 900.), speed("B", "h1", 50.)]);
}

#[test]
fn old_measures_are_forgotten() {
    let library = Library::open_in_memory().unwrap();
    library.save_speed(&speed("A", "old", 100.)).unwrap();
    library
        .conn
        .execute(
            "UPDATE source_stats SET seen_at = ?1 WHERE infohash = 'old'",
            params!["2000-01-01T00:00:00.000Z"],
        )
        .unwrap();
    assert!(library.recent_speeds().unwrap().is_empty());
    // Următoarea scriere o și șterge din tabelă.
    library.save_speed(&speed("A", "new", 100.)).unwrap();
    let count: i64 = library
        .conn
        .query_row("SELECT COUNT(*) FROM source_stats", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 1);
}
