//! Forma de pe disc a unui titlu din „Lista mea” (`my_list_disk.rs`) și trecerea
//! din și în `Item`. Câmpuri simple, text, ca un om să poată citi fișierul.

use serde::{Deserialize, Serialize};

use crate::catalog::{Art, Item, Origin};

/// Un titlu din listă, în forma de pe disc.
#[derive(Serialize, Deserialize)]
pub struct Saved {
    /// „archive” sau „addon”.
    source: String,
    /// Tipul Stremio (`movie`, `series`), doar pentru un titlu dintr-un add-on.
    #[serde(default)]
    kind: String,
    id: String,
    title: String,
    /// „asset”, „thumb” sau „poster”: felul imaginii din `picture`.
    art: String,
    /// Numele pozei din `assets/art`, id-ul archive.org sau adresa posterului.
    picture: String,
    #[serde(default)]
    file: Option<String>,
}

pub fn from_item(item: &Item) -> Saved {
    let (source, kind) = match &item.origin {
        Origin::Archive => ("archive", String::new()),
        Origin::Addon { kind } => ("addon", kind.to_string()),
    };
    let (art, picture) = match &item.art {
        Art::Asset(name) => ("asset", name.to_string()),
        Art::Thumb(id) => ("thumb", id.to_string()),
        Art::Poster(url) => ("poster", url.to_string()),
    };
    Saved {
        source: source.to_string(),
        kind,
        id: item.id.to_string(),
        title: item.name.to_string(),
        art: art.to_string(),
        picture,
        file: item.file.as_ref().map(|file| file.to_string()),
    }
}

pub fn to_item(saved: Saved) -> Item {
    let origin = match saved.source.as_str() {
        "addon" => Origin::Addon {
            kind: saved.kind.into(),
        },
        _ => Origin::Archive,
    };
    let art = match saved.art.as_str() {
        "asset" => Art::Asset(saved.picture.into()),
        "poster" => Art::Poster(saved.picture.into()),
        _ => Art::Thumb(saved.picture.into()),
    };
    Item {
        id: saved.id.into(),
        name: saved.title.into(),
        art,
        file: saved.file.map(|file| file.into()),
        origin,
        // Varianta aleasă dintr-un add-on nu se ține minte: detaliile le cer din nou.
        stream: None,
        episode: None,
    }
}
