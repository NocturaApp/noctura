//! Sursele și add-on-urile de demonstrație, aceleași ca în designul ecranului
//! „Surse și add-on-uri”. Ultima are intenționat o greșeală, ca să se vadă eroarea.

use crate::prefs::Source;

pub fn sources() -> Vec<Source> {
    vec![
        source(
            "Cinemeta",
            "ADD-ON STREMIO",
            "Cataloage și informații despre filme și seriale",
            0x3B3566,
        ),
        source(
            "OpenSubtitles v3",
            "ADD-ON STREMIO",
            "Subtitrări în română și alte limbi",
            0x29434E,
        ),
        source(
            "[Add-on de stream-uri]",
            "ADD-ON STREMIO",
            "Variante de redare pentru fiecare titlu",
            0x5C3B1F,
        ),
        source(
            "Internet Archive",
            "SURSĂ JSON",
            "Filme și poze din domeniul public",
            0x2F5A4F,
        ),
        Source {
            broken: true,
            enabled: false,
            ..source(
                "Exemplu HTML",
                "SURSĂ JSON",
                "Nu merge: definiției îi lipsește câmpul „title”",
                0x4A536B,
            )
        },
    ]
}

fn source(name: &'static str, kind: &'static str, about: &'static str, color: u32) -> Source {
    Source {
        name,
        kind,
        about,
        color,
        enabled: true,
        broken: false,
    }
}
