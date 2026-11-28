//! Albumele de poze demonstrative: fotografii NASA din misiunile Apollo, din
//! domeniul public. Până se leagă biblioteca reală, ecranul Poze le arată pe ele.

pub struct Album {
    pub name: &'static str,
    pub note: &'static str,
    /// Data, aparatul și sursa, scrise lângă numele pozei deschise.
    pub caption: &'static str,
    /// Începutul numelui oficial NASA al pozelor, ca „AS11-40-”.
    pub prefix: &'static str,
    pub first: usize,
    pub total: usize,
    /// Câte poze din album sunt deja descărcate.
    pub ready: usize,
    /// Imaginile folosite pe rând pentru casete; avem doar câteva în aplicație.
    pub arts: [&'static str; 4],
}

pub struct Photo {
    pub name: String,
    pub art: &'static str,
    /// Cât s-a descărcat, în procente, dacă poza e chiar acum în descărcare.
    pub loading: Option<f32>,
    /// Poza încă așteaptă la coadă, așa că apare estompată.
    pub queued: bool,
}

/// Câte poze arată grila dintr-un album; restul vin pe măsură ce se derulează.
pub const SHOWN: usize = 15;

pub const ALBUMS: [Album; 2] = [
    Album {
        name: "Apollo 11",
        note: "Fotografii NASA · domeniu public · iulie 1969",
        caption: "20 iulie 1969 · Hasselblad 500EL · NASA",
        prefix: "AS11-40-",
        first: 5895,
        total: 340,
        ready: 128,
        arts: ["apollo", "apollo2", "apollo3", "apollo4"],
    },
    Album {
        name: "Apollo 17",
        note: "Fotografii NASA · domeniu public · decembrie 1972",
        caption: "11 decembrie 1972 · Hasselblad 500EL · NASA",
        prefix: "AS17-134-",
        first: 20380,
        total: 180,
        ready: 72,
        arts: ["apollo3", "apollo4", "apollo", "apollo2"],
    },
];

/// Pozele afișate din `album`. Ca în prototip, două se descarcă acum, iar
/// ultimele trei așteaptă la coadă.
pub fn photos(album: &Album) -> Vec<Photo> {
    let mut list = Vec::new();
    for index in 0..SHOWN {
        let loading = match index {
            10 => Some(62.),
            11 => Some(18.),
            _ => None,
        };
        list.push(Photo {
            name: format!("{}{}", album.prefix, album.first + index),
            art: album.arts[index % album.arts.len()],
            loading,
            queued: index > 11,
        });
    }
    list
}
