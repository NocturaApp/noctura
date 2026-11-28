//! Valorile din panoul „Detalii stream” (`player_stats.rs`), scrise ca text: calitatea
//! și viteza, cât s-a descărcat, furnizorul și seederii. Stau separat ca panoul să
//! rămână doar așezarea rândurilor.

use noctura_torrent::Stats;

use crate::lang::tr;
use crate::player::PlayerState;

/// Ce scriem când o cifră nu se știe încă (torrentul se pregătește) sau nu există (link direct).
const UNKNOWN: &str = "—";

/// Înălțimea imaginii, ca „1080p”, și viteza cu care vine torrentul.
pub fn quality(state: &PlayerState, live: &Option<Stats>) -> String {
    let height = match &state.video {
        Some(video) => video.height(),
        None => 0,
    };
    let lines = match height > 0 {
        true => format!("{height}p"),
        false => UNKNOWN.to_string(),
    };
    match live {
        Some(live) => format!("{lines} · {:.1} MB/s", live.download_mib),
        None => lines,
    }
}

pub fn downloaded(live: &Option<Stats>) -> String {
    match live {
        Some(live) => format!("{:.0}%", live.done * 100.),
        None => UNKNOWN.to_string(),
    }
}

pub fn provider(state: &PlayerState) -> String {
    match &state.torrent {
        Some(_) => "Internet Archive".to_string(),
        None => tr("Link direct").to_string(),
    }
}

/// Seederii conectați acum, din toți peers aflați de la trackere.
pub fn seeders(live: &Option<Stats>) -> String {
    let Some(live) = live else {
        return UNKNOWN.to_string();
    };
    tr("{} din {}")
        .replacen("{}", &live.seeders.to_string(), 1)
        .replacen("{}", &live.known.to_string(), 1)
}
