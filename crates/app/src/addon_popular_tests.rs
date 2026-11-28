//! Teste pentru `addon_popular.rs`: ordinea din pagina „Popular”.

use noctura_addons::parse_collection;

use crate::addon_popular::{by_popularity, slug, slugs};

#[test]
fn reads_the_order_of_the_links_once() {
    let html = r#"<a href="/addons/comet">x</a><a href="/addons/torrentio"><a href="/addons/comet"><a href="/addons/Bad Name">"#;
    assert_eq!(slugs(html), ["comet", "torrentio"]);
}

#[test]
fn names_become_slugs_like_on_the_site() {
    assert_eq!(slug("MediaFusion | ElfHosted"), "mediafusion-elfhosted");
    assert_eq!(slug("The Movie Database Addon"), "the-movie-database-addon");
    assert_eq!(slug("  Torrentio! "), "torrentio");
}

#[test]
fn popular_ones_come_first() {
    let body = r#"[
        {"transportUrl": "https://a.example/manifest.json", "manifest": {"id": "a", "name": "Alpha"}},
        {"transportUrl": "https://b.example/manifest.json", "manifest": {"id": "b", "name": "Beta"}},
        {"transportUrl": "https://c.example/manifest.json", "manifest": {"id": "c", "name": "Gamma Ray"}}
    ]"#;
    let list = parse_collection(body).unwrap();
    let sorted = by_popularity(list, &["gamma-ray".to_string(), "nope".to_string()]);
    let names: Vec<&str> = sorted.iter().map(|l| l.manifest.name.as_str()).collect();
    assert_eq!(names, ["Gamma Ray", "Alpha", "Beta"]);
}
