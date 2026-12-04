//! Rândul „Continuă vizionarea” din istoric. La un serial cardul e al episodului
//! atins ultimul („Cap. 4 · Rămas 8 min”) și pornește chiar acel fișier, nu
//! serialul de la început.

use noctura_addons::Play;
use noctura_library::{Library, Resume};

use crate::archive::SOURCE;
use crate::archive_picks::item;
use crate::catalog::{Art, Card, Item, Origin, ROW_ALL, Shelf, Watched};
use crate::episode_ref::EpisodeRef;
use crate::history::STREMIO;
use crate::lang::tr;

/// Câte carduri are rândul „Continuă vizionarea” pe Acasă; restul, pe pagina lui.
const ROW_LIMIT: usize = 10;

/// `None` cu istoricul gol, ca rândul să lipsească.
pub fn continue_shelf(library: &Library) -> Option<Shelf> {
    let list = match library.continue_watching(ROW_ALL) {
        Ok(list) => list,
        Err(error) => {
            eprintln!("noctura: nu pot citi istoricul: {error:#}");
            return None;
        }
    };
    let mut cards = Vec::new();
    for resume in list {
        let Some(item) = resume_item(&resume) else {
            continue;
        };
        cards.push(Card {
            item,
            info: Default::default(),
            watched: Some(Watched::from_progress(&resume.progress)),
            out_of_cache: false,
            rating: None,
        });
    }
    match cards.is_empty() {
        true => None,
        false => {
            let mut shelf = Shelf::new(tr("Continuă vizionarea"), cards);
            shelf.more = shelf.cards.split_off(ROW_LIMIT.min(shelf.cards.len()));
            Some(shelf)
        }
    }
}

/// Titlul de pornit; `None` pentru o sursă necunoscută, care s-ar reda de la altcineva.
pub fn resume_item(resume: &Resume) -> Option<Item> {
    let episode = episode_of(resume);
    match resume.source.as_str() {
        SOURCE => {
            let mut found = item(&resume.source_id, &resume.name);
            // Capitolul se alege după numele fișierului lui din torrentul titlului.
            if episode.is_some() {
                found.file = Some(resume.file.file_name.clone().into());
            }
            found.episode = episode;
            Some(found)
        }
        // Din add-on-uri: filme și episoade, fiecare cu torrentul și fișierul lui.
        STREMIO => Some(Item {
            id: resume.source_id.clone().into(),
            name: resume.name.clone().into(),
            art: Art::Poster(resume.poster.clone().into()),
            file: None,
            origin: Origin::Addon {
                kind: addon_kind(episode.as_ref()).into(),
            },
            stream: Some(Play::Torrent {
                magnet: resume.file.magnet.clone(),
                file_idx: Some(resume.file.file_index as usize),
                filename: Some(resume.file.file_name.clone()),
            }),
            episode,
        }),
        _ => None,
    }
}

/// Felul titlului din add-on, ca fereastra de detalii să ceară metadatele potrivite.
fn addon_kind(episode: Option<&EpisodeRef>) -> &'static str {
    match episode {
        Some(_) => "series",
        None => "movie",
    }
}

/// Id-ul Stremio al episodului se reface după forma lui Cinemeta (`tt…:1:4`).
fn episode_of(resume: &Resume) -> Option<EpisodeRef> {
    let number = u32::try_from(resume.file.episode?).ok()?;
    let season = resume
        .file
        .season
        .and_then(|season| u32::try_from(season).ok());
    let stremio_id = match (resume.source.as_str(), season) {
        (STREMIO, Some(season)) => format!("{}:{season}:{number}", resume.source_id),
        _ => String::new(),
    };
    Some(EpisodeRef {
        season,
        number,
        stremio_id,
    })
}
