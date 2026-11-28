//! Manifestele și linkurile: ce add-on primim, ce știe să facă și unde îl întrebăm.

use noctura_addons::{base_of, manifest_url, parse_manifest, resource_url};

const CINEMETA: &str = include_str!("fixtures/manifest_cinemeta.json");
const STREAMS: &str = include_str!("fixtures/manifest_streams.json");

#[test]
fn cinemeta_is_a_catalog_and_meta_addon() {
    let manifest = parse_manifest(CINEMETA).unwrap();
    assert_eq!(manifest.name, "Cinemeta");
    assert!(manifest.has("catalog") && manifest.has("meta"));
    assert!(!manifest.has("stream"));
    assert!(manifest.serves("meta", "series", "tt0944947"));
    assert!(!manifest.serves("meta", "movie", "kitsu:1"));
}

#[test]
fn only_catalogs_without_other_required_extras_are_searchable() {
    let manifest = parse_manifest(CINEMETA).unwrap();
    let ids: Vec<String> = manifest
        .search_catalogs()
        .iter()
        .map(|catalog| format!("{}/{}", catalog.kind, catalog.id))
        .collect();
    assert_eq!(ids, ["movie/top", "series/top"]);
    // `extraRequired: ["search"]` e tot o căutare.
    assert_eq!(parse_manifest(STREAMS).unwrap().search_catalogs().len(), 1);
}

#[test]
fn a_resource_object_has_its_own_types_and_prefixes() {
    let manifest = parse_manifest(STREAMS).unwrap();
    assert!(manifest.serves("stream", "movie", "pd:7"));
    assert!(!manifest.serves("stream", "series", "tt0944947:1:1"));
    assert!(manifest.serves("catalog", "series", "tt1"));
}

#[test]
fn something_else_is_not_a_manifest() {
    assert!(parse_manifest("<html>404</html>").is_err());
    assert!(parse_manifest(r#"{"id":"x","name":"Fără resurse"}"#).is_err());
}

#[test]
fn links_become_manifest_addresses() {
    let link = "stremio://v3-cinemeta.strem.io/manifest.json";
    assert_eq!(
        manifest_url(link).unwrap(),
        "https://v3-cinemeta.strem.io/manifest.json"
    );
    let bare = "https://example.org/addon/";
    assert_eq!(
        manifest_url(bare).unwrap(),
        "https://example.org/addon/manifest.json"
    );
    assert!(manifest_url("ftp://example.org/manifest.json").is_err());
    assert_eq!(base_of("https://a.b/c/manifest.json"), "https://a.b/c");
}

#[test]
fn requests_encode_the_search_but_keep_episode_colons() {
    let extra = [("search".to_string(), "night & day".to_string())];
    let url = resource_url("https://a.b", "catalog", "movie", "top", &extra);
    assert_eq!(
        url,
        "https://a.b/catalog/movie/top/search=night%20%26%20day.json"
    );
    let url = resource_url("https://a.b", "stream", "series", "tt0944947:1:2", &[]);
    assert_eq!(url, "https://a.b/stream/series/tt0944947:1:2.json");
}

#[test]
fn only_catalogs_without_required_extras_can_be_browsed() {
    let manifest = parse_manifest(CINEMETA).unwrap();
    let movies = manifest.browse_catalogs("movie");
    assert_eq!(movies.len(), 1);
    assert_eq!(movies[0].id, "top");
    assert_eq!(manifest.browse_catalogs("series").len(), 1);
}
