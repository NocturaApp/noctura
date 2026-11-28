//! Un cadru din video pentru imaginea unui capitol. archive.org face singur
//! cadre din fiecare video (`{item}.thumbs/{video}_000063.jpg`); pentru
//! serialele vechi Cinemeta n-are imagini, iar fără ele toate capitolele ar
//! arăta aceeași poză a serialului.

use serde_json::Value;

use crate::archive::file_url;
use crate::archive_meta::text;

/// Adresa unui cadru din `video`, dacă archive.org a făcut cadre pentru el.
pub fn frame(files: &[Value], id: &str, video: &str) -> Option<String> {
    let stem = match video.rsplit_once('.') {
        Some((stem, _)) => stem,
        None => video,
    };
    let mut frames = Vec::new();
    for file in files {
        let Value::Object(fields) = file else {
            continue;
        };
        let Some(name) = text(fields, "name") else {
            continue;
        };
        if is_frame_of(&name, stem) {
            frames.push(name);
        }
    }
    frames.sort();
    // Primul cadru e de obicei genericul; o treime din capitol arată acțiunea.
    let picked = frames.get(frames.len() / 3)?;
    Some(file_url(id, picked))
}

/// Cadrele stau fie într-un folder al itemului (`item.thumbs/video_000063.jpg`),
/// fie într-unul al videoului (`video.thumbs/000063.jpg`).
fn is_frame_of(name: &str, stem: &str) -> bool {
    let Some((folder, file)) = name.rsplit_once('/') else {
        return false;
    };
    if !folder.ends_with(".thumbs") {
        return false;
    }
    folder == format!("{stem}.thumbs") || file.starts_with(&format!("{stem}_"))
}
