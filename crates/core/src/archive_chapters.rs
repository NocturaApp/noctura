//! Capitolele unui serial de cinema de pe archive.org: un titlu cu multe fișiere
//! video, fiecare cu numărul în nume („E04 - Battling the Sea Beast.mp4”,
//! „Ch01 New Worlds to Conquer.mp4”). Le citim cu același cititor ca motorul de
//! torrent, ca fiecare capitol să fie un episod cu fișierul și progresul lui.

use noctura_torrent::{episode_in_name, episode_title};
use serde_json::{Map, Value};

use crate::archive_frames::frame;
use crate::archive_meta::text;
use crate::archive_minutes::file_minutes;
use crate::archive_video::is_video;
use crate::title_meta::Episode;

/// Un singur fișier numerotat e doar un film cu „Part 1” în nume, nu un serial.
const AT_LEAST: usize = 2;

/// Capitolele în ordine; gol dacă titlul nu e un serial. `id` e itemul, pentru
/// adresele cadrelor din video care devin imaginile capitolelor.
pub fn chapters(files: &[Value], id: &str) -> Vec<Episode> {
    // archive.org pune lângă fiecare video și copii făcute de el (`.ogv`, `.ia.mp4`);
    // capitolele vin din fișierele încărcate de om, dacă le știm.
    let mut list = numbered(files, id, true);
    if list.is_empty() {
        list = numbered(files, id, false);
    }
    list.sort_by_key(|episode| episode.number);
    match list.len() >= AT_LEAST {
        true => list,
        false => Vec::new(),
    }
}

fn numbered(files: &[Value], id: &str, originals_only: bool) -> Vec<Episode> {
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
        let mut one = chapter(fields, &name, found.episode);
        one.thumbnail = frame(files, id, &name);
        list.push(one);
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
