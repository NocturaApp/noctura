//! Episodul pornit dintr-un serial, ținut lângă titlu (`Item::episode`): din el
//! vin eticheta scurtă („Cap. 4”, „S1 E4”) din player și de pe cardul „Continuă”,
//! rândul din istoric și fișierul ales dintr-un pachet de sezon.

use noctura_torrent::Pick;

use crate::lang::tr;
use crate::title_meta::Episode;

#[derive(Clone, Debug, PartialEq)]
pub struct EpisodeRef {
    /// `None` la capitolele unui serial de cinema, care n-au sezoane.
    pub season: Option<u32>,
    pub number: u32,
    /// Id-ul cerut add-on-urilor (`tt…:1:4`); gol dacă nu se știe.
    pub stremio_id: String,
}

impl EpisodeRef {
    /// Un capitol de pe archive.org (cu fișierul lui) n-are sezon, chiar dacă în
    /// listă stă în sezonul 1, ca să se poată alege la fel ca episoadele.
    pub fn of(episode: &Episode) -> EpisodeRef {
        let season = match episode.file {
            Some(_) => None,
            None => Some(episode.season),
        };
        EpisodeRef {
            season,
            number: episode.number,
            stremio_id: episode.id.clone(),
        }
    }

    /// „Cap. 4” la capitole, „S1 E4” la seriale cu sezoane.
    pub fn tag(&self) -> String {
        match self.season {
            Some(season) => format!("S{season} E{}", self.number),
            None => tr("Cap. {}").replace("{}", &self.number.to_string()),
        }
    }

    /// Fișierul episodului dintr-un torrent cu tot sezonul, când add-on-ul nu
    /// spune indexul lui; un capitol fără sezon se caută în primul sezon.
    pub fn pick(&self) -> Pick {
        Pick::Episode {
            season: self.season.unwrap_or(1),
            episode: self.number,
        }
    }
}

/// „Flash Gordon · Cap. 4” în player; un film rămâne doar cu numele lui.
pub fn shown_name(name: &str, episode: Option<&EpisodeRef>) -> String {
    match episode {
        Some(episode) => format!("{name} · {}", episode.tag()),
        None => name.to_string(),
    }
}
