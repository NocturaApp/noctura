//! Teste pentru forma de pe disc a „Listei mele”: un titlu scris și citit înapoi
//! trebuie să deschidă aceleași detalii, de la aceeași sursă, cu aceeași imagine.

use crate::catalog::{Art, Item, Origin};
use crate::my_list_form::{Saved, from_item, to_item};

fn addon_title() -> Item {
    Item {
        id: "tt0032138".into(),
        name: "The Wizard of Oz".into(),
        art: Art::Poster("https://images.example/oz.jpg".into()),
        file: None,
        origin: Origin::Addon {
            kind: "movie".into(),
        },
        stream: None,
        episode: None,
    }
}

#[test]
fn a_title_comes_back_the_same() {
    let item = addon_title();
    assert_eq!(to_item(from_item(&item)), item);
}

#[test]
fn reads_an_archive_title_written_by_hand() {
    let text =
        r#"[{"source":"archive","id":"Sintel","title":"Sintel","art":"thumb","picture":"Sintel"}]"#;
    let saved: Vec<Saved> = serde_json::from_str(text).unwrap();
    let mut items = Vec::new();
    for one in saved {
        items.push(to_item(one));
    }
    assert_eq!(items[0].origin, Origin::Archive);
    assert_eq!(items[0].art, Art::Thumb("Sintel".into()));
}

#[test]
fn a_broken_file_is_an_error_not_a_crash() {
    let broken: Result<Vec<Saved>, _> = serde_json::from_str("[{\"source\":");
    assert!(broken.is_err());
}
