//! Erorile de validare: fiecare greșeală dintr-o definiție trebuie să spună exact
//! câmpul și fișierul, în română (PLAN.md, secțiunea 4).

use noctura_indexers::{Definition, Kind, Response};

/// O definiție bună, din care fiecare test strică un singur lucru.
const GOOD: &str = r#"{
  "format": 1,
  "id": "exemplu",
  "name": "Exemplu",
  "kind": ["video"],
  "search": {
    "url": "https://exemplu.org/s?q={query}&p={page}",
    "response": "json",
    "results": "items",
    "fields": { "title": "name", "id": "key", "size": "bytes" },
    "torrent": "https://exemplu.org/t/{id}.torrent"
  }
}"#;

fn error_for(from: &str, to: &str) -> String {
    let text = GOOD.replace(from, to);
    assert_ne!(text, GOOD, "testul nu a schimbat nimic: {from}");
    Definition::parse(&text, "exemplu.json")
        .unwrap_err()
        .to_string()
}

#[test]
fn accepts_the_good_definition() {
    let definition = Definition::parse(GOOD, "exemplu.json").unwrap();
    assert_eq!(definition.id, "exemplu");
    assert_eq!(definition.kind, vec![Kind::Video]);
    assert_eq!(definition.response, Response::Json);
    assert_eq!(definition.fields.id.as_deref(), Some("key"));
}

#[test]
fn missing_title() {
    let error = error_for(r#""title": "name", "#, "");
    assert_eq!(error, "`search.fields.title` lipsește în `exemplu.json`");
}

#[test]
fn missing_link() {
    let text = r#"{
      "format": 1, "id": "exemplu", "name": "Exemplu", "kind": ["video"],
      "search": {
        "url": "https://exemplu.org/s?q={query}", "response": "json", "results": "items",
        "fields": { "title": "name" }
      }
    }"#;
    let error = Definition::parse(text, "exemplu.json")
        .unwrap_err()
        .to_string();
    assert!(
        error.starts_with("`search.fields` din `exemplu.json` trebuie să aibă `magnet`"),
        "{error}"
    );
}

#[test]
fn template_needs_an_id_field() {
    let error = error_for(r#", "id": "key""#, "");
    assert_eq!(
        error,
        "`search.torrent` din `exemplu.json` folosește `{id}`, dar `search.fields.id` lipsește"
    );
}

#[test]
fn unknown_format() {
    let error = error_for(r#""format": 1"#, r#""format": 7"#);
    assert_eq!(
        error,
        "`format` 7 nu e cunoscut în `exemplu.json`: acest Noctura citește doar formatul 1"
    );
}

#[test]
fn misspelled_field() {
    let error = error_for(r#""size": "bytes""#, r#""seeds": "bytes""#);
    assert!(
        error.starts_with("`search.fields.seeds` nu e un câmp cunoscut în `exemplu.json`"),
        "{error}"
    );
}

#[test]
fn wrong_response_kind() {
    let error = error_for(r#""response": "json""#, r#""response": "xml""#);
    assert_eq!(
        error,
        "`search.response` e „xml” în `exemplu.json`; se poate „json” sau „html”"
    );
}

#[test]
fn url_without_query() {
    let error = error_for("q={query}&", "");
    assert_eq!(
        error,
        "`search.url` din `exemplu.json` nu conține `{query}`, locul textului căutat"
    );
}

#[test]
fn plain_http_is_refused() {
    let error = error_for("https://exemplu.org/s", "http://exemplu.org/s");
    assert_eq!(
        error,
        "`search.url` din `exemplu.json` trebuie să înceapă cu „https://”"
    );
}

#[test]
fn wrong_types_and_bad_json() {
    assert_eq!(
        error_for(r#""name": "Exemplu""#, r#""name": 3"#),
        "`name` trebuie să fie text, între ghilimele, în `exemplu.json`"
    );
    assert_eq!(
        error_for(r#"["video"]"#, r#"["film"]"#),
        "`kind[0]` e „film” în `exemplu.json`; se poate „video” sau „photo”"
    );
    assert_eq!(
        error_for(r#""id": "exemplu""#, r#""id": "Exemplu Mare""#),
        "`id` „Exemplu Mare” din `exemplu.json` poate avea doar litere mici, cifre și „-”"
    );
    let error = Definition::parse("{ \"format\": 1,", "exemplu.json")
        .unwrap_err()
        .to_string();
    assert!(
        error.starts_with("`exemplu.json` nu e JSON valid (linia 1"),
        "{error}"
    );
}

#[test]
fn bad_html_selector() {
    let text = GOOD.replace(r#""response": "json""#, r#""response": "html""#);
    let text = text.replace(r#""title": "name""#, r#""title": "td..x | text""#);
    let error = Definition::parse(&text, "exemplu.json")
        .unwrap_err()
        .to_string();
    assert_eq!(
        error,
        "`search.fields.title` din `exemplu.json` are un selector CSS greșit: „td..x”"
    );
}

#[test]
fn bad_html_extract() {
    let text = GOOD.replace(r#""response": "json""#, r#""response": "html""#);
    let inner = text.replace(r#""title": "name""#, r#""title": "td a | inner""#);
    let error = Definition::parse(&inner, "exemplu.json")
        .unwrap_err()
        .to_string();
    assert_eq!(
        error,
        "`search.fields.title` din `exemplu.json` se termină cu „| inner”; se poate „| text” sau „| attr:nume”"
    );
    let empty = text.replace(r#""title": "name""#, r#""title": "td a | attr:""#);
    let error = Definition::parse(&empty, "exemplu.json")
        .unwrap_err()
        .to_string();
    assert_eq!(
        error,
        "`search.fields.title` din `exemplu.json` are `attr:` fără numele atributului"
    );
}

#[test]
fn shipped_definitions_are_valid() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../indexers");
    let (definitions, errors) = noctura_indexers::load_folder(&folder).unwrap();
    assert!(errors.is_empty(), "{errors:?}");
    assert!(
        definitions
            .iter()
            .any(|definition| definition.id == "archive-org")
    );
}
