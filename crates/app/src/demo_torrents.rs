//! Titlurile alese de noi: filme libere sau din domeniul public de pe Internet
//! Archive, cu o poză mare în `assets/art`. Sunt titluri ca oricare altele (se redau
//! după identificator, ca orice rezultat din căutare); tabelul le dă doar poza și,
//! unde trebuie, bucata din numele fișierului care se redă. Îl folosesc ecranele
//! încă demo (Filme, Seriale, Lista mea) și `SWELL_PLAY`, care caută după nume.

use gpui::SharedString;

use crate::catalog::{Art, Item, Origin};

/// Un film de pe Internet Archive. `file` e o bucată din numele fișierului, doar când
/// cel mai mare video din torrent nu e cel bun (un documentar, alt episod, alt format).
/// Sintel, de exemplu, are în torrent și un documentar mai mare decât filmul.
pub struct ArchiveItem {
    pub name: &'static str,
    /// Imaginea titlului din `assets/art`, aceeași ca pe card.
    pub art: &'static str,
    pub id: &'static str,
    pub file: Option<&'static str>,
}

const fn entry(
    name: &'static str,
    art: &'static str,
    id: &'static str,
    file: Option<&'static str>,
) -> ArchiveItem {
    ArchiveItem {
        name,
        art,
        id,
        file,
    }
}

const CHARADE: &str =
    "charade-1963-cary-grant-audrey-hepburn-comedy-mystery-romance-thriller-full-movie";
/// Serialul din 1936, cu toate cele 13 capitole într-un singur torrent.
const FLASH_GORDON: &str = "flashgordone03capturedbysharkmen";
const CHAPTER_4: &str = "E04 - Battling the Sea Beast.mp4";
/// Serialul din 1938, cu cele 15 capitole într-un singur torrent.
pub const TRIP_TO_MARS: &str = "flash-gordon-s-trip-to-mars-serial";

// Un titlu pe rând, ca tabelul să se citească ușor; rustfmt l-ar rupe pe bucăți.
#[rustfmt::skip]
static ITEMS: [ArchiveItem; 19] = [
    entry("Sintel", "sintel", "Sintel", Some("sintel-2048-stereo.mp4")),
    entry("Big Buck Bunny", "bunny", "BigBuckBunny_124", None),
    entry("Tears of Steel", "tears", "Tears-of-Steel", None),
    entry("Cosmos Laundromat", "cosmos", "CosmosLaundromatFirstCycle", None),
    entry("Elephants Dream", "elephants", "ElephantsDream", None),
    entry("Spring", "spring", "spring_blenderopenmovie", None),
    entry("Sprite Fright", "sprite", "sprite-fright", None),
    entry("Charge", "charge", "charge-blender-open-movie-1608p", None),
    entry("Night of the Living Dead", "notld", "night_of_the_living_dead_dvd", None),
    entry("Nosferatu", "nosferatu", "Nosferatu1922", Some("Nosferatu.mp4")),
    entry("Metropolis", "metropolis", "Metropolis1927EnglishVersion", None),
    entry("The General", "general", "The_General_Buster_Keaton", Some("The_General.mp4")),
    entry("His Girl Friday", "friday", "his_girl_friday", Some("his_girl_friday.mp4")),
    entry("Charade", "charade", CHARADE, None),
    entry("Plan 9 from Outer Space", "plan9", "plan-9-from-outer-space", None),
    // Pagina serialului pornește capitolul 4; „Flash Gordon” singur duce tot acolo.
    entry("Flash Gordon", "flash", FLASH_GORDON, Some(CHAPTER_4)),
    entry("Flash Gordon · Cap. 4", "flash4", FLASH_GORDON, Some(CHAPTER_4)),
    entry("Flash Gordon · Cap. 5", "flash5", FLASH_GORDON, Some("E05 - The Destroying Ray")),
    entry("Flash Gordon's Trip to Mars", "flashmars", TRIP_TO_MARS, None),
];

pub fn archive_item(title: &str) -> Option<&'static ArchiveItem> {
    for item in &ITEMS {
        if item.name == title {
            return Some(item);
        }
    }
    None
}

/// Titlul demo cu numele dat, ca `Item`; `None` dacă nu e în tabel.
pub fn demo_item(title: &str) -> Option<Item> {
    let known = archive_item(title)?;
    Some(Item {
        id: known.id.into(),
        name: known.name.into(),
        art: Art::Asset(known.art.into()),
        file: known.file.map(SharedString::from),
        origin: Origin::Archive,
        stream: None,
        episode: None,
    })
}

/// Orice titlu de pe Internet Archive. Dacă identificatorul e în tabel, primește
/// poza mare și bucata din numele fișierului; altfel, miniatura de pe archive.org.
/// Numele rămâne cel dat (din căutare sau din istoric).
pub fn item(id: &str, name: &str) -> Item {
    for known in &ITEMS {
        if known.id == id {
            return Item {
                id: id.to_string().into(),
                name: name.to_string().into(),
                art: Art::Asset(known.art.into()),
                file: known.file.map(SharedString::from),
                origin: Origin::Archive,
                stream: None,
                episode: None,
            };
        }
    }
    Item {
        id: id.to_string().into(),
        name: name.to_string().into(),
        art: Art::Thumb(id.to_string().into()),
        file: None,
        origin: Origin::Archive,
        stream: None,
        episode: None,
    }
}

/// Toate titlurile din tabel, pentru mutarea istoricului vechi (`history.rs`).
pub fn all() -> &'static [ArchiveItem] {
    &ITEMS
}
