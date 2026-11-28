//! Ce știe ecranul Acasă despre un titlu: tipurile de date pe care le desenează.
//! Interfața depinde doar de ele, nu de unde vin datele (demo, bibliotecă, surse).

/// Un card dintr-un rând: titlu, o linie de detalii și imaginea din `assets/art`.
pub struct Card {
    pub name: &'static str,
    pub info: &'static str,
    pub art: &'static str,
    /// Unde ai rămas, din istoric; doar pentru „Continuă vizionarea”.
    pub watched: Option<Watched>,
    /// Fișierul a fost șters din cache și se descarcă din nou la Play.
    pub out_of_cache: bool,
}

/// Un rând de pe Acasă, cu titlul lui.
pub struct Shelf {
    pub name: &'static str,
    pub cards: Vec<Card>,
}

/// Titlul din imaginea mare de sus.
pub struct Featured {
    pub name: &'static str,
    pub kicker: &'static str,
    pub meta: &'static str,
    pub about: &'static str,
    pub art: &'static str,
    /// Unde ai rămas, dacă titlul e început; altfel bara „Ai rămas la …” lipsește.
    pub watched: Option<Watched>,
}

/// Unde ai rămas într-un titlu, din istoricul de vizionare (`swell-library`).
#[derive(Clone, Copy)]
pub struct Watched {
    /// Cât s-a văzut, între 0 și 1.
    pub progress: f32,
    pub position_s: f64,
    pub duration_s: f64,
}

/// O descărcare în curs, pentru meniul de descărcări.
pub struct Download {
    pub name: &'static str,
    pub art: &'static str,
    /// Cât s-a descărcat, între 0 și 1.
    pub progress: f32,
    pub detail: &'static str,
}

/// Calea imaginii unui titlu, pentru `img()`: „art/sintel.jpg”.
pub fn art_path(art: &str) -> String {
    format!("art/{art}.jpg")
}

/// Tot ce arată fereastra de detalii a unui titlu.
pub struct Details {
    pub name: &'static str,
    pub art: &'static str,
    /// Anul și durata, ca „2010 · 15 min”.
    pub meta: &'static str,
    pub about: &'static str,
    /// Perechi „etichetă: valoare”, ca „Regie: Colin Levy”.
    pub facts: Vec<(&'static str, &'static str)>,
    /// Unde ai rămas, dacă titlul e început; „Redă” devine „Redă de la …”.
    pub watched: Option<Watched>,
}

/// O sursă din care se poate reda titlul, în lista „Alege altă versiune”.
pub struct Version {
    pub quality: &'static str,
    pub source: &'static str,
    pub detail: &'static str,
    pub tag: &'static str,
    pub tag_color: u32,
}

/// Un titlu din „Mai multe ca acesta”.
pub struct Similar {
    pub name: &'static str,
    pub meta: &'static str,
    pub art: &'static str,
    pub about: &'static str,
}
