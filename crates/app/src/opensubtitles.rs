//! OpenSubtitles, add-on-ul de subtitrări al Stremio, vine cu Noctura ca și Cinemeta:
//! fără el subtitrările depindeau de un add-on pe care omul trebuia să știe să-l
//! instaleze, iar o instalare nouă nu avea niciuna. Se oprește din rândul
//! „OpenSubtitles” din „Surse și add-on-uri”; oprit, nu se cere nimic.

use noctura_addons::{Addon, Manifest, Resource};

/// Alt nume decât al manifestului („OpenSubtitles v3”), ca rândul nostru să nu se
/// încurce cu al celui instalat de mână înainte.
pub const NAME: &str = "OpenSubtitles";
pub const LINK: &str = "https://opensubtitles-v3.strem.io/manifest.json";

/// Ca la Cinemeta: manifestul îl știm, nu-l mai cerem la fiecare pornire.
pub fn addon() -> Addon {
    let mut manifest = Manifest {
        id: "org.stremio.opensubtitlesv3".to_string(),
        name: "OpenSubtitles v3".to_string(),
        types: vec!["movie".to_string(), "series".to_string()],
        id_prefixes: Some(vec!["tt".to_string()]),
        ..Manifest::default()
    };
    manifest
        .resources
        .push(Resource::Name("subtitles".to_string()));
    Addon {
        link: LINK.to_string(),
        manifest,
    }
}
