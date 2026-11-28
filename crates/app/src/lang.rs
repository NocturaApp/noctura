//! Limba interfeței. Codul e scris cu textele în română, iar textul românesc e
//! și cheia traducerii: `tr("Filme")` dă „Movies” în engleză. Așa codul rămâne
//! ușor de citit, iar un text fără traducere apare pur și simplu în română.
//! Pentru o limbă nouă: o variantă în `Lang` și un fișier ca `lang_en.rs`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};

use crate::lang_en;
use crate::viewer_path::viewer_path;

#[derive(Clone, Copy, PartialEq)]
pub enum Lang {
    Ro,
    En,
}

/// Limbile din care se poate alege, în ordinea din listă.
pub const ALL: [Lang; 2] = [Lang::Ro, Lang::En];

/// Limba aleasă. E globală, pentru că o citește aproape fiecare funcție care
/// desenează text; altfel ar trebui trimisă ca parametru prin toată aplicația.
static CURRENT: AtomicU8 = AtomicU8::new(0);

impl Lang {
    /// Numele limbii scris în limba ei, ca oricine să și-o recunoască.
    pub fn name(self) -> &'static str {
        match self {
            Lang::Ro => "Română",
            Lang::En => "English",
        }
    }

    fn code(self) -> &'static str {
        match self {
            Lang::Ro => "ro",
            Lang::En => "en",
        }
    }
}

pub fn current() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::En,
        _ => Lang::Ro,
    }
}

/// Schimbă limba și o ține minte pentru pornirea următoare.
pub fn set(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
    if let Some(path) = saved_path() {
        let _ = std::fs::create_dir_all(path.parent().unwrap_or(&path));
        let _ = std::fs::write(path, lang.code());
    }
}

/// Citește limba aleasă data trecută; fără alegere (la prima pornire sau la
/// un profil nou) e româna. Se citește din nou la schimbarea profilului.
pub fn load() {
    CURRENT.store(Lang::Ro as u8, Ordering::Relaxed);
    let Some(path) = saved_path() else { return };
    let saved = std::fs::read_to_string(path).unwrap_or_default();
    for lang in ALL {
        if saved.trim() == lang.code() {
            CURRENT.store(lang as u8, Ordering::Relaxed);
        }
    }
}

/// Textul în limba aleasă.
pub fn tr(ro: &'static str) -> &'static str {
    match current() {
        Lang::Ro => ro,
        Lang::En => lang_en::find(ro).unwrap_or(ro),
    }
}

/// Fiecare profil are limba lui, în folderul lui.
fn saved_path() -> Option<PathBuf> {
    Some(viewer_path("language"))
}
