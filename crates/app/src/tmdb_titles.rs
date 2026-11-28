//! Titlurile traduse ale cardurilor (catalog, căutare, rânduri de pe Acasă). Un
//! card are numele din catalog, de obicei în engleză; traducerea vine mai târziu
//! de la TMDB (`noctura_tmdb_cards.rs`). Le ținem aici, global, ca `tr()`: cardul
//! își citește titlul la desen, oriunde ar fi în aplicație, fără să-l schimbăm în
//! fiecare listă în care apare.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use crate::lang::{Lang, current};

/// Cheia e „limbă:id IMDb”. `None` înseamnă întrebat, fără traducere (încă).
static TITLES: LazyLock<Mutex<HashMap<String, Option<String>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Titlul de arătat pe card: cel tradus, dacă îl știm, altfel cel din catalog.
pub fn card_title(id: &str, name: &str) -> String {
    let Ok(titles) = TITLES.lock() else {
        return name.to_string();
    };
    match titles.get(&key(current(), id)) {
        Some(Some(title)) => title.clone(),
        _ => name.to_string(),
    }
}

/// Dacă trebuie cerut titlul; îl notează ca cerut, ca să nu-l cerem de două ori.
pub fn ask_once(id: &str, lang: Lang) -> bool {
    if lang == Lang::En || !id.starts_with("tt") {
        return false;
    }
    let Ok(mut titles) = TITLES.lock() else {
        return false;
    };
    let wanted = key(lang, id);
    if titles.contains_key(&wanted) {
        return false;
    }
    titles.insert(wanted, None);
    true
}

/// Titlul venit de la TMDB; unul gol lasă numele din catalog.
pub fn remember(id: &str, lang: Lang, title: &str) {
    if title.trim().is_empty() {
        return;
    }
    if let Ok(mut titles) = TITLES.lock() {
        titles.insert(key(lang, id), Some(title.trim().to_string()));
    }
}

fn key(lang: Lang, id: &str) -> String {
    format!("{}:{id}", lang.code())
}
