//! Ce știe ecranul Acasă despre un titlu: tipurile de date pe care le desenează.
//! Interfața depinde doar de ele, nu de unde vin datele (demo, bibliotecă, surse).

/// Un card dintr-un rând: titlu, o linie de detalii și imaginea din `assets/art`.
pub struct Card {
    pub name: &'static str,
    pub info: &'static str,
    pub art: &'static str,
    /// Cât s-a vizionat, între 0 și 1; doar pentru „Continuă vizionarea”.
    pub progress: Option<f32>,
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
    pub progress: f32,
    pub resume_at: &'static str,
}

/// Calea imaginii unui titlu, pentru `img()`: „art/sintel.jpg”.
pub fn art_path(art: &str) -> String {
    format!("art/{art}.jpg")
}
