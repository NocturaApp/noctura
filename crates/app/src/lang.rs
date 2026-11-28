//! Limba interfeței. Codul e scris cu textele în română, iar textul românesc e
//! și cheia traducerii: `tr("Filme")` dă „Movies” în engleză. Așa codul rămâne
//! ușor de citit, iar un text fără traducere apare în engleză (sau în română).
//! Pentru o limbă nouă: o variantă în `Lang`, un fișier ca `lang_en.rs` și un
//! rând în `lang_find.rs`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};

use crate::lang_find::find;
use crate::lang_system::system_lang;
use crate::viewer_path::viewer_path;

/// Limbile, după câți oameni le vorbesc; româna e prima, fiind limba codului.
/// Ordinea de aici e și cea din `ALL`, pentru că `CURRENT` ține poziția.
/// `Default` (engleza) e doar pentru structuri cu valori implicite, ca `Wanted`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Lang {
    Ro,
    #[default]
    En,
    Zh,
    Hi,
    Es,
    Ar,
    Fr,
    Bn,
    Pt,
    Ru,
    Id,
    Ur,
    De,
    Ja,
}

/// Limbile din care se poate alege, în ordinea din listă.
pub const ALL: [Lang; 14] = [
    Lang::Ro,
    Lang::En,
    Lang::Zh,
    Lang::Hi,
    Lang::Es,
    Lang::Ar,
    Lang::Fr,
    Lang::Bn,
    Lang::Pt,
    Lang::Ru,
    Lang::Id,
    Lang::Ur,
    Lang::De,
    Lang::Ja,
];

/// Limba aleasă. E globală, pentru că o citește aproape fiecare funcție care
/// desenează text; altfel ar trebui trimisă ca parametru prin toată aplicația.
static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn current() -> Lang {
    let index = CURRENT.load(Ordering::Relaxed) as usize;
    ALL.get(index).copied().unwrap_or(Lang::Ro)
}

/// Schimbă limba și o ține minte pentru pornirea următoare.
pub fn set(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
    if let Some(path) = saved_path() {
        let _ = std::fs::create_dir_all(path.parent().unwrap_or(&path));
        let _ = std::fs::write(path, lang.code());
    }
}

/// Citește limba aleasă data trecută. Fără alegere (la prima pornire sau la un
/// profil nou) e limba sistemului. Se citește din nou la schimbarea profilului.
pub fn load() {
    CURRENT.store(system_lang() as u8, Ordering::Relaxed);
    let Some(path) = saved_path() else { return };
    let saved = std::fs::read_to_string(path).unwrap_or_default();
    for lang in ALL {
        if saved.trim() == lang.code() {
            CURRENT.store(lang as u8, Ordering::Relaxed);
        }
    }
}

/// Textul în limba aleasă. Ce lipsește dintr-o limbă apare în engleză, pe care
/// o înțelege mai multă lume decât româna.
pub fn tr(ro: &'static str) -> &'static str {
    let lang = current();
    if lang == Lang::Ro {
        return ro;
    }
    find(lang, ro).or(find(Lang::En, ro)).unwrap_or(ro)
}

/// Un număr cu zecimale („1.4 GB”) cu virgulă în limbile care o folosesc.
pub fn local_number(text: String) -> String {
    match current() {
        Lang::Ro | Lang::Es | Lang::Fr | Lang::Pt | Lang::Ru | Lang::Id | Lang::De => {
            text.replace('.', ",")
        }
        _ => text,
    }
}

/// Fiecare profil are limba lui, în folderul lui.
fn saved_path() -> Option<PathBuf> {
    Some(viewer_path("language"))
}
