//! Adaugă în listă o sursă nouă, dintr-un link lipit sau dintr-un fișier JSON.
//! Deocamdată nu descărcăm definiția: numele vine din adresă sau din numele
//! fișierului, iar tipul din forma linkului (`manifest.json` = add-on Stremio).

use std::path::Path;

use crate::prefs::Source;
use crate::swell::Swell;

/// Culorile pătratelor cu inițiala, luate pe rând pentru sursele noi.
const COLORS: [u32; 4] = [0x3B3566, 0x29434E, 0x5C3B1F, 0x2F5A4F];

/// Pentru butonul „Adaugă” și Enter: ia textul din câmp și îl golește.
pub fn add_from_link(swell: &mut Swell) {
    let link = swell.settings.link.text.trim().to_string();
    if link.is_empty() {
        return;
    }
    add_source(swell, link);
    swell.settings.link.text.clear();
}

/// Adaugă linkul sau calea fișierului ales cu „Alege fișier JSON”.
pub fn add_source(swell: &mut Swell, link: String) {
    push_source(&mut swell.prefs.sources, link);
}

/// Pune sursa la capătul listei; tot de aici le refac `Prefs` la pornire.
pub fn push_source(sources: &mut Vec<Source>, link: String) {
    // Același link de două ori ar dubla rezultatele căutării.
    for source in sources.iter() {
        if source.about == link {
            return;
        }
    }
    let kind = match link.ends_with("manifest.json") {
        true => "ADD-ON STREMIO",
        false => "SURSĂ JSON",
    };
    let color = COLORS[sources.len() % COLORS.len()];
    // `Source` ține texte `&'static str`, ca sursele de demonstrație; o sursă
    // adăugată de mână trăiește oricum până se închide aplicația, așa că o
    // „scăpăm” intenționat din memorie în loc să schimbăm structura comună.
    let name = short_name(&link).leak();
    sources.push(Source {
        name,
        kind,
        about: link.leak(),
        color,
        enabled: true,
        broken: false,
    });
}

/// „https://v3-cinemeta.strem.io/manifest.json” devine „v3-cinemeta.strem.io”;
/// „/Users/eu/arhiva.json” devine „arhiva”.
fn short_name(link: &str) -> String {
    if let Some((_, rest)) = link.split_once("://") {
        let host = rest.split('/').next().unwrap_or(rest);
        return host.to_string();
    }
    match Path::new(link).file_stem() {
        Some(stem) => stem.to_string_lossy().to_string(),
        None => link.to_string(),
    }
}
