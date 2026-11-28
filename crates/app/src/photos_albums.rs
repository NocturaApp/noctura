//! Albumele ecranului Poze, din `indexers/photos/albums.json`: o sursă de imagini și
//! identificatorii câtorva iteme de pe archive.org, alese de noi pentru că sunt din
//! domeniul public sau fără restricții de copyright cunoscute. Stau într-un fișier,
//! ca la rândurile de pe Acasă, ca un album nou să fie o linie de JSON. Tot aici e
//! lista găsită data trecută, ținută pe disc ca ecranul să apară și fără internet.

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

use crate::disk_json::{read_json, write_json};
use crate::photos_meta::AlbumMeta;
use crate::web::{data_path, indexers_folder};

const SAVED_FILE: &str = "photo-albums.json";

#[derive(Deserialize)]
pub struct AlbumsFile {
    pub format: u32,
    /// `id`-ul sursei de imagini din `indexers/` în care se caută albumele.
    pub source: String,
    /// Identificatorii itemelor, în ordinea în care apar pastilele.
    pub albums: Vec<String>,
}

/// Un album cum îl dă căutarea: doar cât trebuie pentru pastila lui.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AlbumRef {
    pub id: String,
    pub title: String,
}

/// Un album pe ecran: numele, iar după ce sosesc metadatele, pozele lui.
pub struct Album {
    pub id: String,
    pub title: String,
    pub meta: Option<AlbumMeta>,
    /// Metadatele au fost cerute deja, ca să nu le cerem de două ori.
    pub asked: bool,
}

pub fn parse_albums(text: &str) -> Result<AlbumsFile> {
    let file: AlbumsFile = serde_json::from_str(text)?;
    if file.format != 1 {
        bail!(
            "albums.json are formatul {}, iar Noctura îl știe doar pe 1",
            file.format
        );
    }
    Ok(file)
}

/// Căutarea care găsește toate albumele odată: `identifier:(a OR b OR c)`.
pub fn albums_query(file: &AlbumsFile) -> String {
    format!("identifier:({})", file.albums.join(" OR "))
}

pub fn read_albums_file() -> Result<AlbumsFile> {
    let path = indexers_folder().join("photos").join("albums.json");
    match std::fs::read_to_string(&path) {
        Ok(text) => parse_albums(&text),
        Err(error) => bail!("nu pot citi {}: {error}", path.display()),
    }
}

/// Lista de data trecută; lipsă sau stricată, e doar goală.
pub fn read_saved() -> Vec<AlbumRef> {
    read_json(&data_path(SAVED_FILE)).unwrap_or_default()
}

pub fn save_albums(albums: &[AlbumRef]) {
    if let Err(error) = write_json(&data_path(SAVED_FILE), &albums) {
        eprintln!("noctura: nu pot salva albumele de poze: {error:#}");
    }
}
