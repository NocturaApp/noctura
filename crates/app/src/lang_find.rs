//! Căutarea în tabelul fiecărei limbi și traducerea textelor care nu sunt scrise
//! în cod, ca titlurile rândurilor de pe Acasă („Seriale: Dramă”), compuse din
//! bucăți care sunt fiecare în tabel.

use crate::lang::Lang;
use crate::{lang_ar, lang_bn, lang_de, lang_en, lang_es, lang_fr, lang_hi};
use crate::{lang_id, lang_ja, lang_pt, lang_ru, lang_ur, lang_zh};

/// Traducerea exactă din tabelul limbii; româna n-are tabel, e chiar cheia.
pub fn find(lang: Lang, ro: &str) -> Option<&'static str> {
    match lang {
        Lang::Ro => None,
        Lang::En => lang_en::find(ro),
        Lang::Zh => lang_zh::find(ro),
        Lang::Hi => lang_hi::find(ro),
        Lang::Es => lang_es::find(ro),
        Lang::Ar => lang_ar::find(ro),
        Lang::Fr => lang_fr::find(ro),
        Lang::Bn => lang_bn::find(ro),
        Lang::Pt => lang_pt::find(ro),
        Lang::Ru => lang_ru::find(ro),
        Lang::Id => lang_id::find(ro),
        Lang::Ur => lang_ur::find(ro),
        Lang::De => lang_de::find(ro),
        Lang::Ja => lang_ja::find(ro),
    }
}

/// Tiparele din care se compun titlurile rândurilor (`discover_plan.rs`).
const PATTERNS: [&str; 3] = ["Cele mai apreciate: {}", "Seriale: {}", "Noutăți {}"];

/// Un text compus: întâi întreg, apoi după tipare, cu bucata din `{}` tradusă
/// și ea („Dramă”) sau lăsată cum e („2026”). `None` dacă nu se potrivește nimic.
pub fn find_text(lang: Lang, ro: &str) -> Option<String> {
    if let Some(text) = find(lang, ro) {
        return Some(text.to_string());
    }
    for pattern in PATTERNS {
        let Some((before, after)) = pattern.split_once("{}") else {
            continue;
        };
        let Some(rest) = ro.strip_prefix(before) else {
            continue;
        };
        let Some(middle) = rest.strip_suffix(after) else {
            continue;
        };
        let Some(shape) = find(lang, pattern) else {
            continue;
        };
        let inner = find(lang, middle).unwrap_or(middle);
        return Some(shape.replace("{}", inner));
    }
    None
}
