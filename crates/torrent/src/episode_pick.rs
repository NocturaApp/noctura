//! Fișierul unui episod dintr-un pachet de sezon: întâi după nume (`episodes.rs`),
//! apoi, dacă niciun video nu are număr în nume, după ordinea lor alfabetică
//! (pachetele numesc fișierele „01.mkv”, „02.mkv” sau doar titlul episodului).

use crate::episodes::episode_in_name;
use crate::files::{TorrentFile, is_video};

/// `season` e cel cerut add-on-urilor; un nume fără sezon („Chapter 4”) se
/// potrivește cu orice sezon, dar un nume cu sezonul exact are întâietate.
pub fn pick_episode(files: &[TorrentFile], season: u32, episode: u32) -> Option<&TorrentFile> {
    let videos = playable(files);
    let mut exact: Option<&TorrentFile> = None;
    let mut loose: Option<&TorrentFile> = None;
    let mut any_number = false;
    for file in &videos {
        let Some(found) = episode_in_name(&file.name) else {
            continue;
        };
        any_number = true;
        if found.episode != episode {
            continue;
        }
        match found.season {
            Some(number) if number == season && bigger(exact, file) => exact = Some(file),
            None if bigger(loose, file) => loose = Some(file),
            _ => {}
        }
    }
    if exact.is_some() {
        return exact;
    }
    if loose.is_some() || any_number {
        return loose;
    }
    by_order(videos, episode)
}

/// Videourile, fără mostrele de un minut pe care le pun unele pachete.
fn playable(files: &[TorrentFile]) -> Vec<&TorrentFile> {
    let mut videos = Vec::new();
    for file in files {
        if is_video(&file.name) && !file.name.to_lowercase().contains("sample") {
            videos.push(file);
        }
    }
    videos
}

/// Același episod în două formate (mp4 și ogv): îl luăm pe cel mai mare, ca filmele.
fn bigger(best: Option<&TorrentFile>, file: &TorrentFile) -> bool {
    match best {
        Some(best) => file.len > best.len,
        None => true,
    }
}

fn by_order(mut videos: Vec<&TorrentFile>, episode: u32) -> Option<&TorrentFile> {
    videos.sort_by_key(|file| file.name.to_lowercase());
    let position = (episode as usize).checked_sub(1)?;
    videos.get(position).copied()
}
