//! Același torrent dat de mai multe add-on-uri e un singur candidat (PLAN.md,
//! secțiunea 4c, pasul 1): altfel cursa ar porni de două ori același lucru.
//! Candidatul păstrează toate sursele care l-au dat și toate trackerele lor, ca
//! motorul să găsească mai mulți peers.

use noctura_addons::Play;

use crate::versions::Version;

/// O variantă, cu tot ce s-a aflat despre ea din toate sursele.
#[derive(Clone)]
pub struct Candidate {
    /// Prima variantă găsită, cu trackerele tuturor în magnet.
    pub version: Version,
    /// Numele add-on-urilor care au dat-o.
    pub addons: Vec<String>,
    /// Textele tuturor; calitatea și seederii se caută în toate.
    pub labels: Vec<String>,
    pub score: u32,
}

/// Infohash-ul dintr-un magnet, cu litere mici; `None` la linkuri `.torrent` sau HTTP.
pub fn info_hash(play: &Play) -> Option<String> {
    let Play::Torrent { magnet, .. } = play else {
        return None;
    };
    let start = magnet.find("urn:btih:")? + "urn:btih:".len();
    let rest = &magnet[start..];
    let end = rest.find('&').unwrap_or(rest.len());
    Some(rest[..end].to_lowercase())
}

/// Ce deosebește o variantă de alta, și după repornire: torrentul cu fișierul
/// lui, altfel linkul. Așa se ține minte alegerea omului (`noctura_chosen.rs`).
pub fn key(play: &Play) -> String {
    let index = match play {
        Play::Torrent { file_idx, .. } => *file_idx,
        _ => None,
    };
    match (info_hash(play), index, play) {
        (Some(hash), Some(index), _) => format!("{hash}:{index}"),
        (Some(hash), None, _) => hash,
        (None, _, Play::Torrent { magnet, .. }) => magnet.clone(),
        (None, _, Play::Url(url) | Play::External(url)) => url.clone(),
    }
}

/// Unește variantele cu aceeași cheie, în ordinea în care au venit.
pub fn group(versions: &[Version]) -> Vec<Candidate> {
    let mut list: Vec<Candidate> = Vec::new();
    for version in versions {
        let wanted = key(&version.play);
        let found = list.iter_mut().find(|c| key(&c.version.play) == wanted);
        let Some(same) = found else {
            list.push(Candidate {
                version: version.clone(),
                addons: vec![version.addon.clone()],
                labels: vec![version.label.clone()],
                score: 0,
            });
            continue;
        };
        if !same.addons.contains(&version.addon) {
            same.addons.push(version.addon.clone());
        }
        same.labels.push(version.label.clone());
        add_trackers(&mut same.version.play, &version.play);
    }
    list
}

/// Pune în magnetul lui `into` trackerele din `from` pe care nu le are încă.
fn add_trackers(into: &mut Play, from: &Play) {
    let (Play::Torrent { magnet: ours, .. }, Play::Torrent { magnet: theirs, .. }) = (into, from)
    else {
        return;
    };
    for part in theirs.split('&') {
        let tracker = format!("&{part}");
        if part.starts_with("tr=") && !ours.contains(&tracker) {
            ours.push_str(&tracker);
        }
    }
}
