//! Titlurile marcate „Păstrează pe disc” în fereastra de detalii (PLAN.md,
//! secțiunea 6): curățenia cache-ului nu le șterge niciodată. Lista stă într-un
//! fișier text, un titlu pe rând, lângă alegerea limbii, ca să rămână marcate și
//! după repornire; e prea mică pentru o tabelă în bibliotecă.

use std::path::PathBuf;

/// Titlurile păstrate de data trecută; fără fișier, lista e goală.
pub fn load() -> Vec<String> {
    let Some(path) = saved_path() else {
        return Vec::new();
    };
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let mut titles = Vec::new();
    for line in text.lines() {
        if !line.trim().is_empty() {
            titles.push(line.trim().to_string());
        }
    }
    titles
}

/// Scrie lista. O eroare nu e gravă: titlul rămâne păstrat cât e aplicația deschisă.
pub fn save(titles: &[String]) {
    let Some(path) = saved_path() else {
        return;
    };
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    if let Err(error) = std::fs::write(&path, titles.join("\n")) {
        eprintln!("swell: nu pot salva titlurile păstrate: {error}");
    }
}

fn saved_path() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("Swell").join("keep"))
}
