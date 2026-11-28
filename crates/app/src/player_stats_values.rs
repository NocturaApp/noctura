//! Valorile din panoul „Detalii stream” (`player_stats.rs`), scrise ca text: calitatea
//! și viteza, cât s-a descărcat, furnizorul și seederii. Stau separat ca panoul să
//! rămână doar așezarea rândurilor. Conexiunea e în `player_stats_link.rs`.

use noctura_addons::Play;
use noctura_torrent::Stats;

use crate::lang::tr;
use crate::pick_group::key;
use crate::player::PlayerState;
use crate::version_look::look;

/// Ce scriem când o cifră nu se știe încă (torrentul se pregătește) sau nu există (link direct).
const UNKNOWN: &str = "—";

/// Calitatea ca la surse („1080p”) și viteza cu care vine torrentul.
pub fn quality(state: &PlayerState, live: &Option<Stats>) -> String {
    let (width, height) = match &state.video {
        Some(video) => (video.width(), video.height()),
        None => (0, 0),
    };
    let lines = match height > 0 {
        true => format!("{}p", standard_lines(width, height)),
        false => UNKNOWN.to_string(),
    };
    match live {
        Some(live) => format!("{lines} · {:.1} MB/s", live.download_mib),
        None => lines,
    }
}

/// Un film pentru ecran lat are benzile negre tăiate: 1920×804 e tot 1080p.
/// Treapta se află deci după lățime, nu doar după înălțime.
pub(crate) fn standard_lines(width: i64, height: i64) -> i64 {
    if width >= 3200 || height >= 1800 {
        return 2160;
    }
    if width >= 1800 || height >= 1000 {
        return 1080;
    }
    if width >= 1200 || height >= 700 {
        return 720;
    }
    height
}

pub fn downloaded(live: &Option<Stats>) -> String {
    match live {
        Some(live) => format!("{:.0}%", live.done * 100.),
        None => UNKNOWN.to_string(),
    }
}

/// De unde vine fișierul: add-on-ul și site-ul pe care l-a găsit („Torrentio ·
/// ThePirateBay”), sau archive.org când titlul pornește de acolo.
pub fn provider(state: &PlayerState) -> String {
    let Some(play) = &state.item.stream else {
        return match &state.torrent {
            Some(_) => "Internet Archive".to_string(),
            None => tr("Link direct").to_string(),
        };
    };
    let wanted = key(play);
    for version in &state.sources {
        if key(&version.play) == wanted {
            let parts = look(&version.label, &version.addon);
            return match parts.provider.is_empty() {
                true => version.addon.clone(),
                false => format!("{} · {}", version.addon, parts.provider),
            };
        }
    }
    // Pornit din istoric: lista de surse nu mai e aici, știm doar felul.
    match play {
        Play::Torrent { .. } => tr("Torrent de la un add-on").to_string(),
        _ => tr("Link direct").to_string(),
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
