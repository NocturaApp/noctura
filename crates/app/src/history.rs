//! Legătura dintre aplicație și istoricul de vizionare (`swell-library`): ce se
//! scrie când pornește un film, de unde se reia și ce apare în „Continuă
//! vizionarea”. Titlurile vin deocamdată din catalogul demo (`demo_torrents.rs`),
//! deci sursa lor e „demo”, iar id-ul lor e chiar numele.

use swell_library::{Library, MediaFile, Title, default_path};
use swell_torrent::Opened;

use crate::catalog::{Card, Shelf, Watched};
use crate::demo_torrents::archive_item;

/// Metadatele reale (PLAN.md, secțiunea 9) vor scrie aici tmdb, tvmaze…
const SOURCE: &str = "demo";
/// Câte carduri are rândul „Continuă vizionarea”.
const ROW_LIMIT: usize = 10;

/// Fără bibliotecă aplicația merge mai departe, doar fără istoric.
pub fn open_library() -> Option<Library> {
    match Library::open(&default_path()) {
        Ok(library) => Some(library),
        Err(error) => {
            eprintln!("swell: biblioteca n-a pornit: {error:#}");
            None
        }
    }
}

/// Scrie în istoric filmul care pornește; dă id-ul fișierului, pentru poziție.
/// `link` e linkul .torrent, ca filmul să pornească din nou și după ștergerea din cache.
pub fn remember(
    library: &Library,
    name: &str,
    art: &str,
    link: &str,
    opened: &Opened,
) -> Option<i64> {
    let title = Title {
        kind: "movie".to_string(),
        name: name.to_string(),
        poster: art.to_string(),
        source: SOURCE.to_string(),
        source_id: name.to_string(),
    };
    let file = MediaFile {
        infohash: opened.info_hash.clone(),
        file_index: opened.file_index as i64,
        file_name: opened.file_name.clone(),
        magnet: link.to_string(),
    };
    match library.watch(&title, &file) {
        Ok(id) => Some(id),
        Err(error) => {
            eprintln!("swell: nu pot scrie în istoric {name}: {error:#}");
            None
        }
    }
}

/// De unde pornește fișierul: unde ai rămas sau, după un film văzut până la capăt
/// (ori niciodată pornit), de la început.
pub fn start_at(library: &Library, file_id: i64) -> f64 {
    match library.file_progress(file_id) {
        Ok(Some(progress)) if !progress.finished => progress.position_s,
        Ok(_) => 0.,
        Err(error) => {
            eprintln!("swell: nu pot citi poziția din istoric: {error:#}");
            0.
        }
    }
}

/// Unde ai rămas într-un titlu început și nevăzut până la capăt.
pub fn watched(library: &Library, name: &str) -> Option<Watched> {
    match library.title_progress(SOURCE, name) {
        Ok(Some(progress)) if !progress.finished => Some(Watched::from_progress(&progress)),
        _ => None,
    }
}

/// Rândul „Continuă vizionarea”; `None` cu istoricul gol, ca rândul să lipsească.
pub fn continue_shelf(library: &Library) -> Option<Shelf> {
    let list = match library.continue_watching(ROW_LIMIT) {
        Ok(list) => list,
        Err(error) => {
            eprintln!("swell: nu pot citi istoricul: {error:#}");
            return None;
        }
    };
    let mut cards = Vec::new();
    for resume in list {
        // Cardurile și playerul lucrează cu textele `'static` ale catalogului demo,
        // așa că numele și imaginea vin din el (imaginea e aceeași cu `poster_file`).
        // Un titlu care nu mai e în catalog se sare, până vin metadatele reale.
        let Some(item) = archive_item(&resume.source_id) else {
            continue;
        };
        cards.push(Card {
            name: item.name,
            info: "",
            art: item.art,
            watched: Some(Watched::from_progress(&resume.progress)),
            out_of_cache: false,
        });
    }
    match cards.is_empty() {
        true => None,
        false => Some(Shelf {
            name: "Continuă vizionarea",
            cards,
        }),
    }
}
