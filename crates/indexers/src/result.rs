//! Un rezultat de căutare: ce s-a citit dintr-un rând (JSON sau HTML), transformat
//! în ceva ce poate reda motorul de torrent. Rândurile fără titlu sau fără link se
//! sar: un rând stricat nu trebuie să strice toată căutarea.

use url::Url;

use crate::definition::Definition;
use crate::{size, template};

/// Ce aduce sursa despre un titlu, încă nefiltrat și nesortat (PLAN.md, secțiunea 4c).
#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    /// `id`-ul definiției din care vine rezultatul.
    pub source: String,
    pub title: String,
    pub magnet: Option<String>,
    /// Cu litere mici, ca același torrent de la două surse să se poată uni.
    pub infohash: Option<String>,
    /// Adresa absolută a fișierului .torrent.
    pub torrent: Option<String>,
    /// Mărimea în octeți, când sursa o spune într-o formă pe care o înțelegem.
    pub size: Option<u64>,
    /// Seederii raportați de sursă: pot fi vechi sau umflați, deci doar un indiciu.
    pub seeders: Option<u32>,
}

/// Textele brute dintr-un rând, după numele câmpului din definiție.
#[derive(Debug, Default)]
pub struct RawRow {
    pub title: Option<String>,
    pub id: Option<String>,
    pub magnet: Option<String>,
    pub infohash: Option<String>,
    pub torrent: Option<String>,
    pub size: Option<String>,
    pub seeders: Option<String>,
}

impl RawRow {
    pub fn set(&mut self, name: &str, value: String) {
        match name {
            "title" => self.title = Some(value),
            "id" => self.id = Some(value),
            "magnet" => self.magnet = Some(value),
            "infohash" => self.infohash = Some(value),
            "torrent" => self.torrent = Some(value),
            "size" => self.size = Some(value),
            "seeders" => self.seeders = Some(value),
            _ => {}
        }
    }
}

/// `search_url` e adresa de la care a venit pagina; față de ea se fac absolute
/// linkurile relative din HTML („/download/123.torrent”).
pub fn finish(row: RawRow, definition: &Definition, search_url: &str) -> Option<SearchResult> {
    let title = row.title?;
    let torrent = torrent_url(row.torrent, row.id.as_deref(), definition, search_url);
    let magnet = row.magnet.filter(|link| link.starts_with("magnet:"));
    let infohash = row.infohash.map(|hash| hash.to_lowercase());
    if magnet.is_none() && infohash.is_none() && torrent.is_none() {
        return None;
    }
    Some(SearchResult {
        source: definition.id.clone(),
        title,
        magnet,
        infohash,
        torrent,
        size: row.size.as_deref().and_then(size::parse_size),
        seeders: row.seeders.as_deref().and_then(size::parse_count),
    })
}

/// Linkul din rând are prioritate; altfel îl facem din șablon și ID.
fn torrent_url(
    link: Option<String>,
    id: Option<&str>,
    definition: &Definition,
    search_url: &str,
) -> Option<String> {
    if let Some(link) = link {
        let base = Url::parse(search_url).ok()?;
        return Some(base.join(&link).ok()?.to_string());
    }
    match (&definition.torrent, id) {
        (Some(pattern), Some(id)) => Some(template::torrent_url(pattern, id)),
        _ => None,
    }
}
