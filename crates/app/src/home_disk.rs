//! Fișierele rândurilor de pe Acasă: definițiile din `indexers/home/rows.json` și
//! ultimele titluri găsite, ținute în datele aplicației. Cu ele Acasă apare plină
//! imediat la pornire, și fără internet; căutările noi doar le împrospătează.
//! Se citesc și se scriu doar pe runtime-ul din `web.rs`, niciodată pe firul ferestrei.

use std::collections::HashMap;

use anyhow::Result;

use crate::home_rows::{RowItem, RowsFile, parse_rows};
use crate::web::{data_path, indexers_folder};

/// Titlurile fiecărui rând, după `id`-ul lui.
pub type Saved = HashMap<String, Vec<RowItem>>;

const SAVED_FILE: &str = "home-rows.json";

/// Definițiile și ce s-a găsit data trecută. Un cache lipsă sau stricat e doar gol.
pub fn read_home() -> (Result<RowsFile>, Saved) {
    let path = indexers_folder().join("home").join("rows.json");
    let rows = match std::fs::read_to_string(&path) {
        Ok(text) => parse_rows(&text),
        Err(error) => Err(anyhow::anyhow!("nu pot citi {}: {error}", path.display())),
    };
    let saved = match std::fs::read_to_string(data_path(SAVED_FILE)) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => Saved::new(),
    };
    (rows, saved)
}

/// Scrie titlurile rândurilor; o eroare înseamnă doar că pornirea următoare le caută din nou.
pub fn save_home(saved: &Saved) {
    let path = data_path(SAVED_FILE);
    let result = match serde_json::to_string(saved) {
        Ok(text) => write(&path, &text),
        Err(error) => Err(error.into()),
    };
    if let Err(error) = result {
        eprintln!("noctura: nu pot salva rândurile de pe Acasă: {error:#}");
    }
}

fn write(path: &std::path::Path, text: &str) -> Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    // Întâi alt nume, apoi redenumire, ca o oprire la mijloc să nu strice cache-ul.
    let part = path.with_extension("part");
    std::fs::write(&part, text)?;
    std::fs::rename(&part, path)?;
    Ok(())
}
