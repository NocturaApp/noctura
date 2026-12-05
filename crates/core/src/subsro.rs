//! Subs.ro, cea mai mare comunitate de traducători români, ca add-on de subtitrări
//! care vine cu Noctura, lângă OpenSubtitles: acolo multe filme n-au română, aici
//! de obicei au. Folosim add-on-ul Stremio făcut de comunitate (allecsc/stremio-subs-ro),
//! care despachetează arhivele de pe subs.ro și dă subtitrări gata de pus în player.
//!
//! Subs.ro dă fiecărui om o cheie gratuită, cu o limită zilnică de cereri, deci nu
//! putem pune una pentru toți: fiecare își lipește cheia lui în „Surse și add-on-uri”
//! (`settings_subsro.rs`). Fără cheie nu se cere nimic.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use noctura_addons::{Addon, Manifest, Resource};

/// Numele rândului din „Surse și add-on-uri”.
pub const NAME: &str = "Subs.ro";

/// Unde stă add-on-ul; și un add-on instalat de mână de acolo e tot acesta.
pub const HOST: &str = "https://cdcd7719a6b3-stremio-subs-ro.baby-beamup.club";

/// Pagina de pe subs.ro unde omul își face cheia, după ce intră în cont.
pub const KEY_PAGE: &str = "https://subs.ro/utilizator/api";

/// Add-on-ul cu cheia omului. Ca la OpenSubtitles, manifestul îl știm, nu-l cerem.
pub fn addon(key: &str) -> Addon {
    let mut manifest = Manifest {
        id: "org.stremio.subsro".to_string(),
        name: "Subs.ro Subtitles".to_string(),
        types: vec!["movie".to_string(), "series".to_string()],
        id_prefixes: Some(vec!["tt".to_string()]),
        ..Manifest::default()
    };
    manifest
        .resources
        .push(Resource::Name("subtitles".to_string()));
    Addon {
        link: link(key),
        manifest,
    }
}

/// Add-on-ul își ia setările din link, ca JSON în base64: cheia și limbile dorite.
/// Cerem doar româna; celelalte limbi le aduce deja OpenSubtitles.
fn link(key: &str) -> String {
    let settings = serde_json::json!({ "apiKey": key, "languages": ["ro"] });
    let encoded = URL_SAFE_NO_PAD.encode(settings.to_string());
    format!("{HOST}/{encoded}/manifest.json")
}

#[cfg(test)]
mod tests {
    use super::link;

    #[test]
    fn the_key_travels_in_the_link_like_the_addon_page_makes_it() {
        assert_eq!(
            link("test"),
            "https://cdcd7719a6b3-stremio-subs-ro.baby-beamup.club/eyJhcGlLZXkiOiJ0ZXN0IiwibGFuZ3VhZ2VzIjpbInJvIl19/manifest.json"
        );
    }
}
