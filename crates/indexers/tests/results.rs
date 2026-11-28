//! Citirea rezultatelor dintr-un răspuns deja primit (fără rețea): JSON în stilul
//! Internet Archive și o pagină HTML mică, scrisă aici.

use noctura_indexers::{Definition, SearchResult, parse_results};

const HTML_DEFINITION: &str = r#"{
  "format": 1,
  "id": "exemplu-html",
  "name": "Exemplu HTML",
  "kind": ["video"],
  "search": {
    "url": "https://exemplu.org/search?q={query}&p={page}",
    "response": "html",
    "results": "table.results tr.row",
    "fields": {
      "title":   "td.name a | text",
      "magnet":  "a[href^='magnet:'] | attr:href",
      "torrent": "a.file | attr:href",
      "size":    "td.size | text",
      "seeders": "td.seeds"
    }
  }
}"#;

const HTML_PAGE: &str = r#"<html><body><table class="results">
  <tr><th>Nume</th></tr>
  <tr class="row">
    <td class="name"><a href="/t/1">  Big Buck
        Bunny (2008) </a></td>
    <td><a href="magnet:?xt=urn:btih:ABC">magnet</a> <a class="file" href="/dl/1.torrent">.torrent</a></td>
    <td class="size">1,5 GiB</td>
    <td class="seeds">1,204</td>
  </tr>
  <tr class="row">
    <td class="name"><a href="/t/2">Fără link</a></td>
  </tr>
  <tr class="row">
    <td class="name"><a href="/t/3">Sintel</a></td>
    <td><a class="file" href="https://alt.org/sintel.torrent">.torrent</a></td>
    <td class="size">necunoscută</td>
  </tr>
</table></body></html>"#;

#[test]
fn reads_an_html_page() {
    let definition = Definition::parse(HTML_DEFINITION, "exemplu-html.json").unwrap();
    let url = "https://exemplu.org/search?q=bunny&p=1";
    let results = parse_results(&definition, HTML_PAGE, url).unwrap();
    // Rândul fără niciun link se sare.
    assert_eq!(results.len(), 2);
    assert_eq!(
        results[0],
        SearchResult {
            source: "exemplu-html".to_string(),
            title: "Big Buck Bunny (2008)".to_string(),
            id: None,
            magnet: Some("magnet:?xt=urn:btih:ABC".to_string()),
            infohash: None,
            torrent: Some("https://exemplu.org/dl/1.torrent".to_string()),
            size: Some(1_610_612_736),
            seeders: Some(1204),
            year: None,
        }
    );
    assert_eq!(results[1].title, "Sintel");
    assert_eq!(
        results[1].torrent.as_deref(),
        Some("https://alt.org/sintel.torrent")
    );
    assert_eq!(results[1].size, None);
    assert_eq!(results[1].seeders, None);
}

#[test]
fn reads_an_archive_org_answer() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../indexers/archive-org.json");
    let definition = Definition::load(&path).unwrap();
    let body = r#"{"responseHeader": {"status": 0}, "response": {"numFound": 2, "docs": [
        {"identifier": "big-buck-bunny-trailer", "item_size": 5271133, "title": "Big Buck Bunny Trailer", "year": 2008},
        {"identifier": "fara-titlu", "item_size": 10}
    ]}}"#;
    let results =
        parse_results(&definition, body, "https://archive.org/advancedsearch.php").unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].title, "Big Buck Bunny Trailer");
    assert_eq!(results[0].size, Some(5_271_133));
    assert_eq!(results[0].id.as_deref(), Some("big-buck-bunny-trailer"));
    assert_eq!(results[0].year, Some(2008));
    assert_eq!(
        results[0].torrent.as_deref(),
        Some(
            "https://archive.org/download/big-buck-bunny-trailer/big-buck-bunny-trailer_archive.torrent"
        )
    );
}
