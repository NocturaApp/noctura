//! Teste pentru albumele de poze: fișierul `indexers/photos/albums.json` din proiect,
//! citirea metadatelor unui album (pe un răspuns scris aici, în forma reală de la
//! archive.org) și adresele fișierelor, care pot avea spații în nume.

use crate::archive::file_url;
use crate::photo_full::full_key;
use crate::photos_albums::{albums_query, parse_albums};
use crate::photos_meta::parse_album;
use crate::photos_rights::Rights;
use crate::photos_words::{album_note, photo_name};

const APOLLO: &str = r#"{
  "metadata": {
    "identifier": "apollo_11_201608",
    "title": "Apollo 11",
    "date": "2016-08-01",
    "addeddate": "2016-08-02 03:59:47",
    "creator": "Ken Johnston Sr.",
    "licenseurl": "http://creativecommons.org/publicdomain/mark/1.0/"
  },
  "files": [
    {"name": "__ia_thumb.jpg", "source": "original", "format": "Item Tile"},
    {"name": "AS11-40-5903.jpg", "source": "original", "format": "JPEG", "size": "1727548"},
    {"name": "AS11-40-5903_thumb.jpg", "source": "derivative", "format": "JPEG Thumb", "original": "AS11-40-5903.jpg"},
    {"name": "AS11-36-5306.jpg", "source": "original", "format": "JPEG", "title": "Earthrise"},
    {"name": "apollo_11_201608_meta.xml", "source": "original", "format": "Metadata"}
  ]
}"#;

#[test]
fn the_project_albums_file_is_valid() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../indexers/photos/albums.json"
    );
    let file = parse_albums(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(file.source, "archive-org-images");
    assert!(file.albums.len() >= 3);
    assert!(albums_query(&file).starts_with("identifier:(apollo_11_201608 OR "));
}

#[test]
fn an_album_lists_its_pictures_with_thumbs() {
    let meta = parse_album(APOLLO).unwrap();
    assert_eq!(meta.title, "Apollo 11");
    assert_eq!(meta.photos.len(), 2);
    // În ordinea numelor, ca numerotarea NASA.
    assert_eq!(meta.photos[0].name, "AS11-36-5306.jpg");
    assert_eq!(photo_name(&meta.photos[0]), "Earthrise");
    assert_eq!(meta.photos[0].thumb, None);
    assert_eq!(photo_name(&meta.photos[1]), "AS11-40-5903");
    assert_eq!(
        meta.photos[1].thumb.as_deref(),
        Some("AS11-40-5903_thumb.jpg")
    );
    assert_eq!(meta.photos[1].size, Some(1727548));
}

#[test]
fn the_upload_date_is_not_shown_as_the_photo_date() {
    let meta = parse_album(APOLLO).unwrap();
    assert_eq!(meta.date, None);
    assert_eq!(meta.rights, Some(Rights::PublicDomain));
    assert_eq!(album_note(&meta), "Ken Johnston Sr. · Domeniu public");
}

#[test]
fn museum_rights_and_old_dates_are_kept() {
    let body = r#"{"metadata": {"title": "Italian Sketchbook", "date": "1867-1868",
        "creator": "Sanford Robinson Gifford",
        "rights": "<a href=\"x\">No known copyright restrictions</a>"}, "files": []}"#;
    let meta = parse_album(body).unwrap();
    assert_eq!(meta.date.as_deref(), Some("1867-1868"));
    assert_eq!(meta.rights, Some(Rights::NoKnownRestrictions));
}

#[test]
fn an_email_is_not_a_creator() {
    let body = r#"{"metadata": {"title": "Artemis I", "creator": "someone@nasa.gov"}}"#;
    assert_eq!(parse_album(body).unwrap().creator, None);
    assert!(parse_album("{}").is_err());
}

#[test]
fn file_addresses_are_encoded() {
    assert_eq!(
        file_url("Apollo_Slides", "Apollo 10-1-1Ritter Crater.jpg"),
        "https://archive.org/download/Apollo_Slides/Apollo%2010-1-1Ritter%20Crater.jpg"
    );
    assert_eq!(
        file_url("x", "folder/a.jpg"),
        "https://archive.org/download/x/folder/a.jpg"
    );
    let key = full_key("apollo-12", "Folder/Photo.JPG");
    assert!(key.starts_with("apollo-12~") && key.ends_with(".jpg") && !key.contains('/'));
}
