//! Limbile Noctura, după câți oameni le vorbesc; româna e prima, fiind limba
//! codului. Aici stă doar lista; limba aleasă și traducerile țin de fiecare
//! aplicație (pe desktop `lang.rs`, pe Android resursele `strings.xml`).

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

/// Limbile din care se poate alege, în ordinea din listă. Desktopul ține
/// poziția din `ALL` ca limbă curentă, deci ordinea nu se schimbă.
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

/// Limba cu codul dat („ro”, „en”); `None` pentru un cod necunoscut.
pub fn from_code(code: &str) -> Option<Lang> {
    for lang in ALL {
        if lang.code() == code {
            return Some(lang);
        }
    }
    None
}
