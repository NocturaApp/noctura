//! Date de demonstrație pentru Acasă, aceleași ca în prototipul de design (filme
//! libere: Blender Studio și clasice intrate în domeniul public). Le înlocuim cu
//! biblioteca locală și cu sursele când acelea există.

use crate::catalog::{Card, Download, Featured, Shelf};

pub fn featured() -> Featured {
    Featured {
        name: "Sintel",
        kicker: "FILM · BLENDER STUDIO",
        meta: "2010 · 15 min · Animație · Fantasy",
        about: "O tânără pornește într-o căutare periculoasă după puiul de dragon pe care l-a crescut.",
        art: "sintel",
        progress: 0.42,
        resume_at: "Ai rămas la 6:12",
    }
}

pub fn downloads() -> Vec<Download> {
    vec![
        Download {
            name: "Night of the Living Dead",
            art: "notld",
            progress: 0.62,
            detail: "62% · 4,2 MB/s · 3 min rămase",
        },
        Download {
            name: "Flash Gordon · Cap. 5",
            art: "flash5",
            progress: 0.18,
            detail: "18% · 1,6 MB/s · 9 min rămase",
        },
    ]
}

pub fn continue_watching() -> Shelf {
    let mut nosferatu = resume("Nosferatu", "Rămas 63 min", "nosferatu", 0.33);
    nosferatu.out_of_cache = true;
    let cards = vec![
        resume("Sintel", "Rămas 8 min", "sintel", 0.42),
        resume("Flash Gordon", "Cap. 4 · Rămas 8 min", "flash", 0.60),
        resume("Night of the Living Dead", "Rămas 54 min", "notld", 0.44),
        nosferatu,
        resume("Tears of Steel", "Rămas 4 min", "tears", 0.67),
    ];
    Shelf {
        name: "Continuă vizionarea",
        cards,
    }
}

pub fn shelves() -> Vec<Shelf> {
    let blender = vec![
        card("Big Buck Bunny", "2008 · 10 min", "bunny"),
        card("Cosmos Laundromat", "2015 · 12 min", "cosmos"),
        card("Tears of Steel", "2012 · 12 min", "tears"),
        card("Elephants Dream", "2006 · 11 min", "elephants"),
        card("Spring", "2019 · 8 min", "spring"),
        card("Sprite Fright", "2021 · 10 min", "sprite"),
        card("Charge", "2022 · 4 min", "charge"),
    ];
    let classics = vec![
        card("Nosferatu", "1922 · 94 min", "nosferatu"),
        card("Metropolis", "1927 · 153 min", "metropolis"),
        card("The General", "1926 · 78 min", "general"),
        card("His Girl Friday", "1940 · 92 min", "friday"),
        card("Plan 9 from Outer Space", "1957 · 79 min", "plan9"),
        card("Night of the Living Dead", "1968 · 96 min", "notld"),
    ];
    let recent = vec![
        card("Charade", "1963 · 113 min", "charade"),
        card("Charge", "2022 · 4 min", "charge"),
        card("Spring", "2019 · 8 min", "spring"),
        card("Sprite Fright", "2021 · 10 min", "sprite"),
        card("Big Buck Bunny", "2008 · 10 min", "bunny"),
        card("The General", "1926 · 78 min", "general"),
    ];
    vec![
        Shelf {
            name: "Animații Blender Studio",
            cards: blender,
        },
        Shelf {
            name: "Clasice alb-negru",
            cards: classics,
        },
        Shelf {
            name: "Adăugate recent",
            cards: recent,
        },
    ]
}

fn card(name: &'static str, info: &'static str, art: &'static str) -> Card {
    Card {
        name,
        info,
        art,
        progress: None,
        out_of_cache: false,
    }
}

fn resume(name: &'static str, info: &'static str, art: &'static str, progress: f32) -> Card {
    Card {
        name,
        info,
        art,
        progress: Some(progress),
        out_of_cache: false,
    }
}
