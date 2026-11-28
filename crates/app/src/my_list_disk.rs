//! „Lista mea” pe disc, în `my-list.json` din folderul profilului (`viewer_path.rs`), ca titlurile
//! adăugate cu + să rămână și după repornire. Ținem doar cât trebuie ca să desenăm
//! cardul și să deschidem din nou detaliile: sursa, id-ul, numele și imaginea; restul
//! (descrierea, variantele) se cere din nou la deschidere, ca la orice card.

use std::io::ErrorKind;

use crate::catalog::Item;
use crate::disk_json::write_json;
use crate::my_list_form::{Saved, from_item, to_item};
use crate::viewer_path::viewer_path;

const FILE: &str = "my-list.json";

/// Lista de data trecută. La prima pornire e goală; un fișier stricat la fel,
/// dar spunem în jurnal de ce, ca titlurile pierdute să nu dispară fără urmă.
pub fn load() -> Vec<Item> {
    let path = viewer_path(FILE);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            eprintln!("noctura: nu pot citi „Lista mea” ({error}); pornesc cu ea goală");
            return Vec::new();
        }
    };
    let saved: Vec<Saved> = match serde_json::from_str(&text) {
        Ok(saved) => saved,
        Err(error) => {
            eprintln!(
                "noctura: „Lista mea” din {path:?} e stricată ({error}); pornesc cu ea goală"
            );
            return Vec::new();
        }
    };
    let mut items = Vec::new();
    for one in saved {
        items.push(to_item(one));
    }
    items
}

/// Scrie lista. O eroare nu e gravă: lista rămâne valabilă cât e aplicația deschisă.
pub fn save(items: &[Item]) {
    let mut saved = Vec::new();
    for item in items {
        saved.push(from_item(item));
    }
    if let Err(error) = write_json(&viewer_path(FILE), &saved) {
        eprintln!("noctura: nu pot salva „Lista mea”: {error:#}");
    }
}
