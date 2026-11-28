//! Textele ferestrei serialului, scrise la desenare ca să iasă în limba aleasă:
//! „SERIAL · 13 CAPITOLE”, „Capitolul 3” când lipsește titlul, „Sezonul 2”.

use crate::episode_ref::EpisodeRef;
use crate::lang::tr;
use crate::series_show::Show;
use crate::title_meta::Episode;

pub fn kicker(show: &Show) -> String {
    let count = show.episodes().len();
    let seasons = show.seasons().len();
    let text = match (count, show.chapters(), seasons > 1) {
        (0, _, _) => tr("SERIAL"),
        (_, true, _) => tr("SERIAL · {} CAPITOLE"),
        (_, false, true) => tr("SERIAL · {} SEZOANE"),
        (_, false, false) => tr("SERIAL · {} EPISOADE"),
    };
    let number = match seasons > 1 && !show.chapters() {
        true => seasons,
        false => count,
    };
    text.replace("{}", &number.to_string())
}

/// Titlul episodului; fără el, îl numerotăm în loc să-l ascundem (PLAN.md, 9b).
pub fn episode_name(episode: &Episode) -> String {
    if !episode.title.trim().is_empty() {
        return episode.title.clone();
    }
    let text = match episode.file {
        Some(_) => tr("Capitolul {}"),
        None => tr("Episodul {}"),
    };
    text.replace("{}", &episode.number.to_string())
}

pub fn season_name(season: u32) -> String {
    match season {
        0 => tr("Speciale").to_string(),
        _ => tr("Sezonul {}").replace("{}", &season.to_string()),
    }
}

/// „Continuă: Cap. 4” la un serial început, „Redă: Cap. 1” la unul nou.
pub fn continue_label(show: &Show, episode: &Episode) -> String {
    let text = match show.progress_of(episode) {
        Some(_) => tr("Continuă: {}"),
        None => tr("Redă: {}"),
    };
    text.replace("{}", &EpisodeRef::of(episode).tag())
}
