//! Cârlig doar pentru dezvoltare: `NOCTURA_EXTRA_VERSION=480p test|<link>` pune încă
//! o variantă (un link `.torrent` sau magnet) lângă cele venite de la add-on-uri.
//! Un add-on din domeniul public dă de obicei o singură variantă pe film, deci
//! fără el cursa dintre candidați n-ar putea fi verificată cu ecranul blocat.

use noctura_addons::Play;

use crate::versions::Version;

pub fn extra_versions() -> Vec<Version> {
    let wanted = std::env::var("NOCTURA_EXTRA_VERSION").unwrap_or_default();
    let Some((label, link)) = wanted.split_once('|') else {
        return Vec::new();
    };
    vec![Version {
        addon: "NOCTURA_EXTRA_VERSION".to_string(),
        label: label.to_string(),
        play: Play::Torrent {
            magnet: link.to_string(),
            file_idx: None,
            filename: None,
        },
    }]
}
