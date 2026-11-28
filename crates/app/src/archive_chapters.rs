//! Capitolele unui serial de cinema de pe archive.org: un titlu cu multe fișiere
//! video, fiecare cu numărul în nume („E04 - Battling the Sea Beast.mp4”,
//! „Ch01 New Worlds to Conquer.mp4”). Le citim cu același cititor ca motorul de
//! torrent, ca fiecare capitol să fie un episod cu fișierul și progresul lui.

use serde_json::{Map, Value};
use swell_torrent::{episode_in_name, episode_title};

use crate::archive_meta::text;
use crate::archive_minutes::file_minutes;
use crate::archive_video::is_video;
use crate::title_meta::Episode;

/// Un singur fișier numerotat e doar un film cu „Part 1” în nume, nu un serial.
const AT_LEAST: usize = 2;

/// Capitolele în ordine; gol dacă titlul nu e un serial.
pub fn chapters(files: &[Value]) -> Vec<Episode> {
    // archive.org pune lângă fiecare video și copii făcute de el (`.ogv`, `.ia.mp4`);
    // capitolele vin din fișierele încărcate de om, dacă le știm.
    let mut list = numbered(files, true);
    if list.is_empty() {
        list = numbered(files, false);
    }
    list.sort_by_key(|episode| episode.number);
    match list.len() >= AT_LEAST {
        true => list,
        false => Vec::new(),
    }
}

fn numbered(files: &[Value], originals_only: bool) -> Vec<Episode> {
    let mut list: Vec<Episode> = Vec::new();
    for file in files {
        let Value::Object(fields) = file else {
            continue;
        };
        let Some(name) = text(fields, "name") else {
            continue;
        };
        let original = text(fields, "source").as_deref() == Some("original");
        if !is_video(&name) || (originals_only && !original) {
            continue;
        }
        let Some(found) = episode_in_name(&name) else {
            continue;
        };
        // Același capitol în două formate: rămâne primul găsit.
        if list.iter().any(|episode| episode.number == found.episode) {
            continue;
        }
        list.push(chapter(fields, &name, found.episode));
    }
    list
}

fn chapter(fields: &Map<String, Value>, name: &str, number: u32) -> Episode {
    Episode {
        id: String::new(),
        season: 1,
        number,
        title: episode_title(name).unwrap_or_default(),
        file: Some(name.to_string()),
        minutes: text(fields, "length").and_then(|length| file_minutes(&length)),
        thumbnail: None,
    }
}
