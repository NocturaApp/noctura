//! Pagina sau JSON-ul întors de o sursă, citit cu fiecare definiție livrată în
//! `indexers/`. Site-urile se schimbă și pot întoarce orice.

#![no_main]

use std::path::Path;
use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;
use noctura_indexers::{Definition, load_folder, parse_results};

/// Definițiile se citesc o singură dată, nu la fiecare intrare.
fn definitions() -> &'static Vec<Definition> {
    static ALL: OnceLock<Vec<Definition>> = OnceLock::new();
    ALL.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../indexers");
        let mut all = Vec::new();
        for folder in [root.clone(), root.join("home"), root.join("movies"), root.join("photos")] {
            if let Ok((found, _)) = load_folder(&folder) {
                all.extend(found);
            }
        }
        all
    })
}

fuzz_target!(|data: &[u8]| {
    let Ok(body) = std::str::from_utf8(data) else {
        return;
    };
    for definition in definitions() {
        let _ = parse_results(definition, body, "https://example.org/search?q=fuzz");
    }
});
