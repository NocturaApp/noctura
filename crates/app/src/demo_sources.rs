//! Sursele care vin cu Swell, în „Surse și add-on-uri”: Cinemeta (metadatele, vezi
//! `cinemeta.rs`) și Internet Archive. Nu venim cu add-on-uri de stream-uri (PLAN.md,
//! secțiunea 4b): pe acelea le adaugă omul. Ultima e încă de demonstrație și are
//! intenționat o greșeală, ca să se vadă cum arată o sursă stricată.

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
        link: "",
    }
}
