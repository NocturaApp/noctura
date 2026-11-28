//! Serialul deschis pe ecranul Seriale: titlul, episoadele din metadate
//! (Cinemeta `videos` sau capitolele de pe archive.org) și progresul fiecărui
//! episod din istoric. Aici sunt doar întrebările despre ele, fără desenare.

use noctura_library::{EpisodeSeen, Progress};

use crate::catalog::Item;
use crate::title_meta::{Episode, Meta};

pub struct Show {
    pub item: Item,
    /// `None` cât se încarcă sau dacă n-au venit.
    pub meta: Option<Meta>,
    pub loaded: bool,
    /// Episoadele începute, din istoric; cel atins ultimul e primul.
    pub seen: Vec<EpisodeSeen>,
    /// Episodul pentru care se cer variante add-on-urilor, ca index în `episodes()`.
    pub asking: Option<usize>,
    /// Episodul pentru care niciun add-on n-a dat o variantă de redat.
    pub missing: Option<usize>,
}

impl Show {
    pub fn new(item: Item, meta: Option<Meta>) -> Show {
        Show {
            item,
            loaded: meta.is_some(),
            meta,
            seen: Vec::new(),
            asking: None,
            missing: None,
        }
    }

    pub fn episodes(&self) -> &[Episode] {
        match &self.meta {
            Some(meta) => &meta.episodes,
            None => &[],
        }
    }

    /// Capitolele unui serial de cinema au fișierul lor și n-au sezoane.
    pub fn chapters(&self) -> bool {
        self.episodes().iter().any(|episode| episode.file.is_some())
    }

    /// Sezoanele, în ordinea episoadelor (specialele, sezonul 0, vin la sfârșit).
    pub fn seasons(&self) -> Vec<u32> {
        let mut seasons = Vec::new();
        for episode in self.episodes() {
            if !seasons.contains(&episode.season) {
                seasons.push(episode.season);
            }
        }
        seasons
    }

    /// Unde ai rămas în episod.
    pub fn progress_of(&self, episode: &Episode) -> Option<&Progress> {
        for seen in &self.seen {
            if matches(seen, episode) {
                return Some(&seen.progress);
            }
        }
        None
    }

    /// Episodul de la care continui: cel atins ultimul, sau următorul dacă l-ai
    /// văzut până la capăt; fără istoric, primul. `None` doar fără episoade.
    pub fn resume_index(&self) -> Option<usize> {
        let episodes = self.episodes();
        if let Some(last) = self.seen.first() {
            for (index, episode) in episodes.iter().enumerate() {
                if !matches(last, episode) {
                    continue;
                }
                return match last.progress.finished && index + 1 < episodes.len() {
                    true => Some(index + 1),
                    false => Some(index),
                };
            }
        }
        match episodes.is_empty() {
            true => None,
            false => Some(0),
        }
    }
}

/// Un capitol din istoric n-are sezon, deci se potrivește doar după număr.
fn matches(seen: &EpisodeSeen, episode: &Episode) -> bool {
    let same_season = match seen.season {
        Some(season) => season == i64::from(episode.season),
        None => true,
    };
    same_season && seen.episode == i64::from(episode.number)
}
