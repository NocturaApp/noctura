//! Ce subtitrări descărcăm din cele date de add-on-uri. OpenSubtitles dă zeci pentru
//! un film (19 în spaniolă, de exemplu), iar playerul are nevoie doar de una pe
//! limbă: prima, care e de obicei cea mai descărcată. Limba aplicației vine prima,
//! apoi engleza, apoi restul, în ordinea primită. Se descarcă doar primele
//! (`subs_fetch.rs`); celelalte, abia când omul le alege din player.

use swell_addons::Subtitle;

use crate::lang::Lang;
use crate::subs_lang::lang_key;

/// Codul limbii aplicației, ca la `lang_key`.
pub fn app_key(lang: Lang) -> &'static str {
    match lang {
        Lang::Ro => "ro",
        Lang::En => "en",
    }
}

/// Una pe limbă, cea preferată prima.
pub fn pick(all: Vec<Subtitle>, lang: Lang) -> Vec<Subtitle> {
    let wanted = app_key(lang);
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
    first
}
