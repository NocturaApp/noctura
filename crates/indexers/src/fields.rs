//! Câmpurile unui rezultat dintr-o definiție: unde se găsesc titlul, linkul,
//! mărimea și seederii. Stau separat de restul definiției pentru că le folosesc și
//! validarea, și cititoarele de JSON și HTML.

use anyhow::Result;
use serde_json::{Map, Value};

use crate::read;

/// Unde se află fiecare câmp într-un rezultat: o cale cu puncte la JSON, un
/// selector CSS cu `| text` sau `| attr:nume` la HTML.
#[derive(Debug, Clone, Default)]
pub struct Fields {
    pub title: String,
    pub id: Option<String>,
    pub magnet: Option<String>,
    pub infohash: Option<String>,
    pub torrent: Option<String>,
    pub size: Option<String>,
    pub seeders: Option<String>,
    pub year: Option<String>,
}

/// Numele câmpurilor pe care le poate avea un rezultat.
pub const FIELD_NAMES: [&str; 8] = [
    "title", "id", "magnet", "infohash", "torrent", "size", "seeders", "year",
];

pub fn read_fields(search: &Map<String, Value>, file: &str) -> Result<Fields> {
    let fields = read::required_object(search, "search.fields", file)?;
    read::reject_unknown(&fields, &FIELD_NAMES, "search.fields", file)?;
    Ok(Fields {
        title: read::required_text(&fields, "search.fields.title", file)?,
        id: read::optional_text(&fields, "search.fields.id", file)?,
        magnet: read::optional_text(&fields, "search.fields.magnet", file)?,
        infohash: read::optional_text(&fields, "search.fields.infohash", file)?,
        torrent: read::optional_text(&fields, "search.fields.torrent", file)?,
        size: read::optional_text(&fields, "search.fields.size", file)?,
        seeders: read::optional_text(&fields, "search.fields.seeders", file)?,
        year: read::optional_text(&fields, "search.fields.year", file)?,
    })
}

impl Fields {
    /// Câmpurile completate, ca perechi (nume, cale sau selector), în ordinea fixă.
    pub fn all(&self) -> Vec<(&'static str, &str)> {
        let mut list = vec![("title", self.title.as_str())];
        let optional = [
            ("id", &self.id),
            ("magnet", &self.magnet),
            ("infohash", &self.infohash),
            ("torrent", &self.torrent),
            ("size", &self.size),
            ("seeders", &self.seeders),
            ("year", &self.year),
        ];
        for (name, value) in optional {
            if let Some(value) = value {
                list.push((name, value.as_str()));
            }
        }
        list
    }
}
