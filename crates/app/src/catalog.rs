//! Ce știe interfața despre un titlu: tipurile de date pe care le desenează.
//! Interfața depinde doar de ele, nu de unde vin datele (căutare, istoric, add-on-uri).
//! Textele sunt `SharedString`: vin din surse și din istoric, nu din cod, iar GPUI
//! le copiază ieftin în fiecare buton care trebuie să le țină minte.

use gpui::SharedString;
use swell_addons::Play;

use crate::episode_ref::EpisodeRef;
use crate::title_meta::Meta;

/// Imaginea unui titlu. Titlurile alese de noi au poze mari în `assets/art`;
/// restul au miniatura de pe Internet Archive sau posterul de la un add-on,
/// descărcate în cache (`thumbs.rs`).
#[derive(Clone, Debug, PartialEq)]
pub enum Art {
    /// Numele pozei din `assets/art`, fără „.jpg”.
    Asset(SharedString),
    /// Identificatorul titlului pe Internet Archive.
    Thumb(SharedString),
    /// Adresa posterului, de la un add-on Stremio (Cinemeta, de exemplu).
    Poster(SharedString),
}

/// Un titlu: tot ce trebuie ca să-l deschidem și să-l redăm.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// Identificatorul archive.org sau, pentru un titlu dintr-un add-on, id-ul
    /// Stremio (de obicei IMDb, `tt…`); metadatele și sursele se găsesc după el.
    pub id: SharedString,
    pub name: SharedString,
    pub art: Art,
    /// O bucată din numele fișierului, doar când cel mai mare video din torrent
    /// nu e cel bun (un documentar, alt episod); vezi `demo_torrents.rs`.
    pub file: Option<SharedString>,
    pub origin: Origin,
    /// Varianta aleasă dintr-un add-on (`details_versions.rs`); fără ea, un titlu
    /// de pe archive.org pornește torrentul lui de acolo.
    pub stream: Option<Play>,
    /// Episodul pornit, la un serial; `name` rămâne numele serialului.
    pub episode: Option<EpisodeRef>,
}

/// De unde vine un titlu.
#[derive(Clone, Debug, PartialEq)]
pub enum Origin {
    Archive,
    /// Dintr-un catalog de add-on; `kind` e tipul Stremio (`movie`, `series`).
    Addon { kind: SharedString },
}

/// Un card dintr-un rând sau dintr-o grilă.
#[derive(Clone)]
pub struct Card {
    pub item: Item,
    /// O linie de detalii, de obicei anul.
    pub info: SharedString,
    /// Unde ai rămas, din istoric; doar pentru „Continuă vizionarea”.
    pub watched: Option<Watched>,
    /// Fișierul a fost șters din cache și se descarcă din nou la Play.
    pub out_of_cache: bool,
}

/// Un rând de pe Acasă. Titlul e deja în limba aleasă: rândurile se refac la
/// schimbarea limbii (vezi `Swell::refresh_shelves`).
pub struct Shelf {
    pub name: SharedString,
    pub cards: Vec<Card>,
}

/// Titlul din imaginea mare de sus, ales de `hero_pick.rs`.
pub struct Featured {
    pub item: Item,
    /// Numele rândului din care vine, cu majuscule; e deja tradus.
    pub kicker: SharedString,
    /// Fundalul de la Cinemeta sau poza noastră din `assets/art`.
    pub picture: Art,
    pub meta: Option<Meta>,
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

/// O descărcare în curs, pentru meniul de descărcări (încă date demo).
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
    pub item: Item,
    /// Metadatele de la archive.org; `None` cât se încarcă sau dacă n-au venit.
    pub meta: Option<Meta>,
    /// `true` după ce cererea de metadate s-a terminat, cu sau fără succes.
    pub loaded: bool,
    /// Unde ai rămas, dacă titlul e început; „Redă” devine „Redă de la …”.
    pub watched: Option<Watched>,
}
