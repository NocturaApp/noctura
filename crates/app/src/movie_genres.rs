//! Genurile ecranului Filme, din `indexers/movies/genres.json`: fiecare gen e un
//! nume, o căutare în archive.org și numele genurilor Stremio care îi corespund.
//! O listă mică și fixă, ca filtrele să fie aceleași oricât de ciudate ar fi
//! subiectele de pe archive.org sau genurile scrise de add-on-uri. Stă într-un
//! fișier, ca rândurile de pe Acasă, ca un gen nou să fie doar câteva linii de JSON.

use anyhow::{Result, bail};
use serde::Deserialize;

use crate::home_rows::RowTitle;

#[derive(Deserialize)]
pub struct GenresFile {
    pub format: u32,
    /// `id`-ul sursei din `indexers/` în care se caută genurile.
    pub source: String,
    pub genres: Vec<GenreDef>,
}

#[derive(Clone, Deserialize)]
pub struct GenreDef {
    /// Cheia genului în cache și în filtrul ales.
    pub id: String,
    pub title: RowTitle,
    pub query: String,
    /// Genurile Stremio (Cinemeta le scrie în engleză) care intră aici.
    #[serde(default)]
    pub stremio: Vec<String>,
}

pub fn parse_genres(text: &str) -> Result<GenresFile> {
    let file: GenresFile = serde_json::from_str(text)?;
    if file.format != 1 {
        bail!(
            "genres.json are formatul {}, iar Noctura îl știe doar pe 1",
            file.format
        );
    }
    Ok(file)
}

/// Genurile noastre în care intră un titlu cu genurile Stremio date.
pub fn genres_of(stremio: &[String], defs: &[GenreDef]) -> Vec<String> {
    let mut found = Vec::new();
    for def in defs {
        let fits = def
            .stremio
            .iter()
            .any(|name| stremio.iter().any(|given| given.eq_ignore_ascii_case(name)));
        if fits {
            found.push(def.id.clone());
        }
    }
    found
}
