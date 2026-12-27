//! Sărbătoarea de acum, după dată: de Crăciun, de Halloween și de Ziua
//! Îndrăgostiților, Acasă are un rând cu filme potrivite (`season_films.rs`).
//! Gusturile singure nu ajung: ele nu știu că e decembrie.

use crate::season_films::{CHRISTMAS, HALLOWEEN, VALENTINE};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Season {
    Christmas,
    Halloween,
    Valentine,
}

/// `month` și `day` încep de la 1, în fusul orar al omului.
pub fn season_on(month: u32, day: u32) -> Option<Season> {
    match (month, day) {
        // Până la Bobotează: filmele de Crăciun se văd și în vacanță.
        (12, _) | (1, 1..=6) => Some(Season::Christmas),
        (10, 15..=31) => Some(Season::Halloween),
        (2, 7..=14) => Some(Season::Valentine),
        _ => None,
    }
}

impl Season {
    /// Numele rândului în română; e și cheia traducerii.
    pub fn title(self) -> &'static str {
        match self {
            Season::Christmas => "Filme de Crăciun",
            Season::Halloween => "Filme de Halloween",
            Season::Valentine => "Filme de Ziua Îndrăgostiților",
        }
    }

    /// Id-urile IMDb, cele mai cunoscute primele.
    pub fn films(self) -> &'static [&'static str] {
        match self {
            Season::Christmas => CHRISTMAS,
            Season::Halloween => HALLOWEEN,
            Season::Valentine => VALENTINE,
        }
    }
}
