//! Legătura dintre aplicație și istoricul de vizionare (`swell-library`): ce se
//! scrie când pornește un film, de unde se reia și ce apare în „Continuă
//! vizionarea”. Fiecare titlu e un titlu Internet Archive: sursa e „archive-org”,
//! id-ul e identificatorul, iar posterul e adresa miniaturii.

use swell_library::{Library, MediaFile, Title, default_path};
use swell_torrent::Opened;

use crate::archive::{SOURCE, thumb_url};
use crate::catalog::{Card, Item, Shelf, Watched};
use crate::demo_torrents::{all, item};
use crate::lang::tr;

/// Câte carduri are rândul „Continuă vizionarea”.
const ROW_LIMIT: usize = 10;

/// Fără bibliotecă aplicația merge mai departe, doar fără istoric.
pub fn open_library() -> Option<Library> {
    let library = match Library::open(&default_path()) {
        Ok(library) => library,
        Err(error) => {
            eprintln!("swell: biblioteca n-a pornit: {error:#}");
            return None;
        }
    };
    move_demo_titles(&library);
    Some(library)
}

/// Primele versiuni scriau titlurile demo cu sursa „demo” și numele ca id. Acum
/// sunt titluri Internet Archive ca toate celelalte; le mutăm, cu progres cu tot.
/// Fără rânduri vechi, fiecare pas e o singură căutare care nu găsește nimic.
fn move_demo_titles(library: &Library) {
    for known in all() {
        let title = title_of(&item(known.id, known.name));
        if let Err(error) = library.retag("demo", known.name, &title) {
            eprintln!("swell: nu pot muta {} în istoric: {error:#}", known.name);
        }
    }
}

fn title_of(item: &Item) -> Title {
    Title {
        kind: "movie".to_string(),
        name: item.name.to_string(),
        poster: thumb_url(&item.id),
        source: SOURCE.to_string(),
        source_id: item.id.to_string(),
    }
}

/// Scrie în istoric filmul care pornește; dă id-ul fișierului, pentru poziție.
/// `link` e linkul .torrent, ca filmul să pornească din nou și după ștergerea din cache.
pub fn remember(library: &Library, item: &Item, link: &str, opened: &Opened) -> Option<i64> {
    let file = MediaFile {
        infohash: opened.info_hash.clone(),
        file_index: opened.file_index as i64,
        file_name: opened.file_name.clone(),
        magnet: link.to_string(),
    };
    match library.watch(&title_of(item), &file) {
        Ok(id) => Some(id),
        Err(error) => {
            eprintln!("swell: nu pot scrie în istoric {}: {error:#}", item.name);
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
pub fn watched(library: &Library, id: &str) -> Option<Watched> {
    match library.title_progress(SOURCE, id) {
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
        // Alte surse nu există încă; un rând necunoscut s-ar reda de la altcineva.
        if resume.source != SOURCE {
            continue;
        }
        cards.push(Card {
            item: item(&resume.source_id, &resume.name),
            info: Default::default(),
            watched: Some(Watched::from_progress(&resume.progress)),
            out_of_cache: false,
        });
    }
    match cards.is_empty() {
        true => None,
        false => Some(Shelf {
            name: tr("Continuă vizionarea").into(),
            cards,
        }),
    }
}
