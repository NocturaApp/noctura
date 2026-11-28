//! Căutarea în sursele din `indexers/`, pe runtime-ul din `web.rs`. Definițiile se
//! citesc din nou la fiecare căutare: sunt câteva fișiere mici, iar o sursă
//! adăugată sau reparată se vede imediat, fără repornire.

use anyhow::{Result, anyhow};
use noctura_addons::Preview;
use noctura_indexers::{Definition, Kind, SearchResult, Searcher, load_folder};

use crate::addon_search::AddonsFound;
use crate::web::indexers_folder;

/// Ce a adus o căutare: rezultatele și câte surse au fost întrebate, ca ecranul
/// să spună adevărul („2 surse căutate, una cu probleme”).
pub struct Found {
    pub results: Vec<SearchResult>,
    /// Titlurile din add-on-urile Stremio (`addon_search.rs`).
    pub previews: Vec<Preview>,
    pub searched: usize,
    pub failed: usize,
}

impl Found {
    pub fn add(&mut self, more: AddonsFound) {
        self.previews.extend(more.previews);
        self.searched += more.searched;
        self.failed += more.failed;
    }
}

/// Caută în toate sursele video pornite odată; o sursă care nu răspunde nu le
/// oprește pe celelalte. `off` sunt numele surselor oprite din Setări.
pub async fn search_all(searcher: Searcher, query: String, off: Vec<String>) -> Found {
    let mut tasks = Vec::new();
    for source in video_sources() {
        if off.contains(&source.name) {
            continue;
        }
        let searcher = searcher.clone();
        let query = query.clone();
        tasks.push(tokio::spawn(async move {
            searcher.search(&source, &query, 1).await
        }));
    }
    let mut found = Found {
        results: Vec::new(),
        previews: Vec::new(),
        searched: tasks.len(),
        failed: 0,
    };
    for task in tasks {
        match task.await {
            Ok(Ok(results)) => found.results.extend(results),
            Ok(Err(error)) => {
                eprintln!("noctura: {error:#}");
                found.failed += 1;
            }
            Err(_) => found.failed += 1,
        }
    }
    found
}

/// O căutare într-o singură sursă, după `id`-ul ei; pentru rândurile de pe Acasă.
pub async fn search_one(
    searcher: Searcher,
    source: String,
    query: String,
) -> Result<Vec<SearchResult>> {
    for definition in video_sources() {
        if definition.id == source {
            return searcher.search(&definition, &query, 1).await;
        }
    }
    Err(anyhow!("sursa „{source}” nu e în `indexers/`"))
}

/// Sursele de filme; o definiție stricată se scrie în jurnal și se sare.
fn video_sources() -> Vec<Definition> {
    let (definitions, errors) = match load_folder(&indexers_folder()) {
        Ok(loaded) => loaded,
        Err(error) => {
            eprintln!("noctura: nu pot citi sursele din `indexers/`: {error:#}");
            return Vec::new();
        }
    };
    for error in errors {
        eprintln!("noctura: sursă stricată: {error:#}");
    }
    let mut video = Vec::new();
    for definition in definitions {
        if definition.kind.contains(&Kind::Video) {
            video.push(definition);
        }
    }
    video
}
