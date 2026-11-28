//! Teste pentru rândurile de pe Acasă: fișierul `indexers/home/rows.json` din
//! proiect trebuie să se citească, iar rezultatele devin titluri de rând fără dubluri.

use noctura_indexers::SearchResult;

use crate::home_rows::{parse_rows, row_items};

#[test]
fn the_project_rows_file_is_valid() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../indexers/home/rows.json");
    let file = parse_rows(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(file.source, "archive-org");
    assert!(file.rows.len() >= 4);
    assert!(!file.hints.is_empty());
    for row in &file.rows {
        assert!(!row.id.is_empty() && !row.query.is_empty());
        assert!(!row.title.ro.is_empty() && !row.title.en.is_empty());
    }
    // Limba implicită în teste e româna.
    assert_eq!(file.rows[0].title.current(), file.rows[0].title.ro);
}

#[test]
fn another_format_is_refused() {
    let text = r#"{"format": 2, "source": "x", "hints": [], "rows": []}"#;
    assert!(parse_rows(text).is_err());
}

#[test]
fn results_become_row_items() {
    let mut results = Vec::new();
    for id in [Some("a"), None, Some("a"), Some("b")] {
        results.push(SearchResult {
            source: "archive-org".to_string(),
            title: format!("Titlu {id:?}"),
            id: id.map(String::from),
            magnet: None,
            infohash: None,
            torrent: None,
            size: None,
            seeders: None,
            year: Some(1950),
        });
    }
    let items = row_items(&results, 20);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].id, "a");
    assert_eq!(items[1].id, "b");
    assert_eq!(items[1].year, Some(1950));
}
