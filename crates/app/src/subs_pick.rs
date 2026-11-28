//! Ce subtitrări descărcăm din cele date de add-on-uri. OpenSubtitles dă zeci pentru
//! un film (19 în spaniolă, de exemplu), iar playerul are nevoie doar de una pe
//! limbă: prima, care e de obicei cea mai descărcată. Limba aplicației vine prima,
//! apoi engleza, apoi restul, în ordinea primită; cel mult `MOST`.

use swell_addons::Subtitle;

use crate::lang::{Lang, tr};

/// Puține: serverul OpenSubtitles răspunde „429 Too Many Requests” la prea multe
/// descărcări una după alta, iar omul alege de obicei limba lui sau engleza.
const MOST: usize = 4;

/// Una pe limbă, cea preferată prima.
pub fn pick(all: Vec<Subtitle>, lang: Lang) -> Vec<Subtitle> {
    let wanted = match lang {
        Lang::Ro => "ro",
        Lang::En => "en",
    };
    let mut first = Vec::new();
    let mut english = Vec::new();
    let mut rest = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for subtitle in all {
        let key = lang_key(&subtitle.lang);
        if subtitle.url.is_empty() || seen.contains(&key) {
            continue;
        }
        seen.push(key.clone());
        match key.as_str() {
            k if k == wanted => first.push(subtitle),
            "en" => english.push(subtitle),
            _ => rest.push(subtitle),
        }
    }
    first.append(&mut english);
    first.append(&mut rest);
    first.truncate(MOST);
    first
}

/// Același cod pentru aceeași limbă: „rum”, „ron” și „ro” sunt toate româna.
pub fn lang_key(code: &str) -> String {
    let code = code.trim().to_lowercase();
    match code.as_str() {
        "ro" | "ron" | "rum" => "ro".to_string(),
        "en" | "eng" => "en".to_string(),
        "fr" | "fra" | "fre" => "fr".to_string(),
        "de" | "deu" | "ger" => "de".to_string(),
        "es" | "spa" => "es".to_string(),
        "it" | "ita" => "it".to_string(),
        "hu" | "hun" => "hu".to_string(),
        "pt" | "por" => "pt".to_string(),
        _ => code,
    }
}

/// Numele limbii, în limba aplicației; un cod necunoscut apare cu majuscule.
pub fn lang_label(code: &str) -> String {
    let key = lang_key(code);
    let name = match key.as_str() {
        "ro" => "Română",
        "en" => "Engleză",
        "fr" => "Franceză",
        "de" => "Germană",
        "es" => "Spaniolă",
        "it" => "Italiană",
        "hu" => "Maghiară",
        "pt" => "Portugheză",
        "pob" => "Portugheză (Brazilia)",
        _ => return key.to_uppercase(),
    };
    tr(name).to_string()
}
