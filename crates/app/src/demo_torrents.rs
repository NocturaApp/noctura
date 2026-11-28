//! Torrentele titlurilor demo: toate sunt filme libere sau din domeniul public,
//! găsite pe Internet Archive. Fiecare are un identificator archive.org, iar torrentul
//! e la adresa fixă `…/download/{id}/{id}_archive.torrent`. Le înlocuim cu sursele
//! reale (PLAN.md, secțiunea 4) când acelea există.

/// Un film de pe Internet Archive. `file` e o bucată din numele fișierului, doar când
/// cel mai mare video din torrent nu e cel bun (un documentar, alt episod, alt format).
pub struct ArchiveItem {
    pub id: &'static str,
    pub file: Option<&'static str>,
}

pub fn archive_item(title: &str) -> Option<ArchiveItem> {
    let (id, file) = match title {
        "Sintel" => ("Sintel", Some("sintel-2048-stereo.mp4")),
        "Big Buck Bunny" => ("BigBuckBunny_124", None),
        "Tears of Steel" => ("Tears-of-Steel", None),
        "Cosmos Laundromat" => ("CosmosLaundromatFirstCycle", None),
        "Elephants Dream" => ("ElephantsDream", None),
        "Spring" => ("spring_blenderopenmovie", None),
        "Sprite Fright" => ("sprite-fright", None),
        "Charge" => ("charge-blender-open-movie-1608p", None),
        "Night of the Living Dead" => ("night_of_the_living_dead_dvd", None),
        "Nosferatu" => ("Nosferatu1922", Some("Nosferatu.mp4")),
        "Metropolis" => ("Metropolis1927EnglishVersion", None),
        "The General" => ("The_General_Buster_Keaton", Some("The_General.mp4")),
        "His Girl Friday" => ("his_girl_friday", Some("his_girl_friday.mp4")),
        "Charade" => (CHARADE, None),
        "Plan 9 from Outer Space" => ("plan-9-from-outer-space", None),
        // „Continuă vizionarea” și pagina serialului pornesc capitolul 4.
        "Flash Gordon" | "Flash Gordon · Cap. 4" => {
            (FLASH_GORDON, Some("E04 - Battling the Sea Beast.mp4"))
        }
        "Flash Gordon · Cap. 5" => (FLASH_GORDON, Some("E05 - The Destroying Ray")),
        _ => return None,
    };
    Some(ArchiveItem { id, file })
}

const CHARADE: &str =
    "charade-1963-cary-grant-audrey-hepburn-comedy-mystery-romance-thriller-full-movie";
/// Serialul din 1936, cu toate cele 13 capitole într-un singur torrent.
const FLASH_GORDON: &str = "flashgordone03capturedbysharkmen";

pub fn torrent_url(id: &str) -> String {
    format!("https://archive.org/download/{id}/{id}_archive.torrent")
}
