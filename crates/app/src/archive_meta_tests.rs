//! Teste pentru citirea metadatelor archive.org și pentru cardurile din rezultate,
//! pe răspunsuri scrise aici, ca testele să nu iasă pe internet. Răspunsurile
//! copiază forma reală: câmpuri ca text, ca listă sau ca număr, și HTML în descriere.

use noctura_indexers::SearchResult;

use crate::archive_meta::parse;
use noctura_core::archive_minutes::minutes;
use crate::archive_picks::item;
use crate::archive_text::{license, short, strip_html};
use crate::size_text::size_text;
use crate::catalog::Art;
use crate::found_cards::cards_of;
use crate::title_meta::License;
use crate::title_meta::meta_line;

const SINTEL: &str = r#"{
  "metadata": {
    "identifier": "Sintel",
    "title": "Sintel",
    "date": "2010-09-30",
    "creator": ["Blender Foundation"],
    "runtime": "14:48",
    "licenseurl": "http://creativecommons.org/licenses/by/3.0/",
    "description": "<p>Sintel is an <b>independently</b> produced short film &amp; more.</p><br/>Second line"
  },
  "files": [
    {"name": "sintel-2048-stereo.mp4", "size": "283000000", "length": "888.06"},
    {"name": "Sintel.2010.Documentary.avi", "size": "900000000", "length": "1800"},
    {"name": "sintel.jpg", "size": "5000000000"}
  ]
}"#;

#[test]
fn sintel_is_read_with_the_hinted_video() {
    let meta = parse(SINTEL, Some("sintel-2048-stereo.mp4")).unwrap();
    assert_eq!(meta.title, "Sintel");
    assert_eq!(meta.year, Some(2010));
    assert_eq!(meta.minutes, Some(15));
    assert_eq!(meta.creator.as_deref(), Some("Blender Foundation"));
    assert_eq!(meta.license, Some(License::Named("CC BY 3.0".to_string())));
    assert_eq!(
        meta.about,
        "Sintel is an independently produced short film & more. Second line"
    );
    let video = meta.video.clone().unwrap();
    assert_eq!(video.name, "sintel-2048-stereo.mp4");
    assert_eq!(video.size, 283_000_000);
    assert_eq!(meta_line(&meta), "2010 · 15 min");
}

#[test]
fn without_a_hint_the_biggest_video_wins() {
    let meta = parse(SINTEL, None).unwrap();
    assert_eq!(meta.video.unwrap().name, "Sintel.2010.Documentary.avi");
}

#[test]
fn missing_runtime_comes_from_the_file_and_year_from_a_number() {
    let body = r#"{"metadata": {"title": "X", "year": 1922},
        "files": [{"name": "x.mp4", "size": "10", "length": "00:05:30"}]}"#;
    let meta = parse(body, None).unwrap();
    assert_eq!(meta.year, Some(1922));
    assert_eq!(meta.minutes, Some(6));
    assert_eq!(meta.license, None);
}

#[test]
fn an_unknown_identifier_is_an_error() {
    assert!(parse("{}", None).is_err());
    assert!(parse("not json", None).is_err());
}

#[test]
fn text_helpers() {
    assert_eq!(
        strip_html("a&lt;b&gt; <i>c</i>\n\n d &amp;amp;"),
        "a<b> c d &amp;"
    );
    assert_eq!(minutes("1:33:20"), Some(93));
    assert_eq!(minutes("93 min"), Some(93));
    assert_eq!(minutes("n/a"), None);
    assert_eq!(
        license("https://creativecommons.org/publicdomain/mark/1.0/"),
        License::PublicDomain
    );
    assert_eq!(
        license("http://creativecommons.org/publicdomain/zero/1.0/"),
        License::Named("CC0".into())
    );
    assert_eq!(short("unu doi trei patru", 9), "unu doi…");
    assert_eq!(size_text(283_400_000), "283 MB");
    assert_eq!(size_text(1_400_000_000), "1,4 GB");
}

fn result(id: Option<&str>, title: &str, source: &str) -> SearchResult {
    SearchResult {
        source: source.to_string(),
        title: title.to_string(),
        id: id.map(String::from),
        magnet: None,
        infohash: None,
        torrent: None,
        size: None,
        seeders: None,
        year: Some(1927),
    }
}

#[test]
fn cards_skip_results_without_id_and_duplicates() {
    let results = vec![
        result(
            Some("Metropolis1927EnglishVersion"),
            "Metropolis",
            "archive-org",
        ),
        result(
            Some("Metropolis1927EnglishVersion"),
            "Metropolis",
            "archive-org",
        ),
        result(None, "Fără id", "archive-org"),
        result(Some("other"), "Altă sursă", "elsewhere"),
        result(Some("some_film"), "Some Film", "archive-org"),
    ];
    let cards = cards_of(&results);
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].item.art, Art::Asset("metropolis".into()));
    assert_eq!(cards[0].info.as_ref(), "1927");
    assert_eq!(cards[1].item.art, Art::Thumb("some_film".into()));
    assert_eq!(cards[1].item.file, None);
}

#[test]
fn a_known_identifier_keeps_its_file_hint() {
    let sintel = item("Sintel", "Sintel (2010)");
    assert_eq!(sintel.name.as_ref(), "Sintel (2010)");
    assert_eq!(sintel.file, Some("sintel-2048-stereo.mp4".into()));
}
