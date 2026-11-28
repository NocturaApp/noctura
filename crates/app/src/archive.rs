//! Adresele fixe ale Internet Archive pentru un identificator: torrentul,
//! metadatele și miniatura. Toate titlurile din Swell vin deocamdată de aici,
//! deci tot aici e și numele sursei, cum apare în istoric și în detalii.

/// `id`-ul sursei din `indexers/archive-org.json`; în istoric e `titles.source`.
pub const SOURCE: &str = "archive-org";
/// Numele sursei, cum îl arată fereastra de detalii; e un nume propriu, nu se traduce.
pub const SOURCE_NAME: &str = "Internet Archive";

pub fn torrent_url(id: &str) -> String {
    format!("https://archive.org/download/{id}/{id}_archive.torrent")
}

pub fn metadata_url(id: &str) -> String {
    format!("https://archive.org/metadata/{id}")
}

/// Miniatura titlului (cam 180×120), aceeași pe care o arată și site-ul.
pub fn thumb_url(id: &str) -> String {
    format!("https://archive.org/services/img/{id}")
}
