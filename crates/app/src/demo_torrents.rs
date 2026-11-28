//! Torrentele titlurilor demo: toate sunt filme libere sau din domeniul public,
//! găsite pe Internet Archive. Fiecare are un identificator archive.org, iar torrentul
//! e la adresa fixă `…/download/{id}/{id}_archive.torrent`. Le înlocuim cu sursele
//! reale (PLAN.md, secțiunea 4) când acelea există. Tabelul e și lista titlurilor
//! care ajung în istoric, deci din el aflăm înapoi numele și imaginea unui titlu.

/// Un film de pe Internet Archive. `file` e o bucată din numele fișierului, doar când
/// cel mai mare video din torrent nu e cel bun (un documentar, alt episod, alt format).
pub struct ArchiveItem {
    pub name: &'static str,
    /// Imaginea titlului din `assets/art`, aceeași ca pe card.
    pub art: &'static str,
    pub id: &'static str,
    pub file: Option<&'static str>,
}

const fn item(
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

// Un titlu pe rând, ca tabelul să se citească ușor; rustfmt l-ar rupe pe bucăți.
#[rustfmt::skip]
static ITEMS: [ArchiveItem; 18] = [
    item("Sintel", "sintel", "Sintel", Some("sintel-2048-stereo.mp4")),
    item("Big Buck Bunny", "bunny", "BigBuckBunny_124", None),
    item("Tears of Steel", "tears", "Tears-of-Steel", None),
    item("Cosmos Laundromat", "cosmos", "CosmosLaundromatFirstCycle", None),
    item("Elephants Dream", "elephants", "ElephantsDream", None),
    item("Spring", "spring", "spring_blenderopenmovie", None),
    item("Sprite Fright", "sprite", "sprite-fright", None),
    item("Charge", "charge", "charge-blender-open-movie-1608p", None),
    item("Night of the Living Dead", "notld", "night_of_the_living_dead_dvd", None),
    item("Nosferatu", "nosferatu", "Nosferatu1922", Some("Nosferatu.mp4")),
    item("Metropolis", "metropolis", "Metropolis1927EnglishVersion", None),
    item("The General", "general", "The_General_Buster_Keaton", Some("The_General.mp4")),
    item("His Girl Friday", "friday", "his_girl_friday", Some("his_girl_friday.mp4")),
    item("Charade", "charade", CHARADE, None),
    item("Plan 9 from Outer Space", "plan9", "plan-9-from-outer-space", None),
    // Pagina serialului pornește capitolul 4; „Flash Gordon” singur duce tot acolo.
    item("Flash Gordon", "flash", FLASH_GORDON, Some(CHAPTER_4)),
    item("Flash Gordon · Cap. 4", "flash4", FLASH_GORDON, Some(CHAPTER_4)),
    item("Flash Gordon · Cap. 5", "flash5", FLASH_GORDON, Some("E05 - The Destroying Ray")),
];

pub fn archive_item(title: &str) -> Option<&'static ArchiveItem> {
    for item in &ITEMS {
        if item.name == title {
            return Some(item);
        }
    }
    None
}

pub fn torrent_url(id: &str) -> String {
    format!("https://archive.org/download/{id}/{id}_archive.torrent")
}
