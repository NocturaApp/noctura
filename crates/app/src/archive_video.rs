//! Fișierul video al unui titlu, din lista `files` a metadatelor archive.org.
//! Alegem la fel ca motorul de torrent (`noctura-torrent`, `files.rs`): cel mai
//! mare fișier video, eventual doar dintre cele care conțin `hint` în nume. Așa
//! fereastra de detalii arată mărimea exact a fișierului care se va reda.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::archive_meta::text;
use crate::archive_minutes::file_minutes;
use crate::lang::{Lang, current};

/// Aceleași extensii ca în motorul de torrent.
const VIDEO: [&str; 11] = [
    "mp4", "m4v", "mkv", "webm", "avi", "mov", "ogv", "mpg", "mpeg", "ts", "wmv",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VideoFile {
    pub name: String,
    /// Mărimea în octeți.
    pub size: u64,
    pub minutes: Option<u32>,
}

pub fn pick_video(files: &[Value], hint: Option<&str>) -> Option<VideoFile> {
    let mut best: Option<VideoFile> = None;
    for file in files {
        let Value::Object(fields) = file else {
            continue;
        };
        let Some(name) = text(fields, "name") else {
            continue;
        };
        if !is_video(&name) {
            continue;
        }
        if let Some(hint) = hint
            && !name.contains(hint)
        {
            continue;
        }
        let size = text(fields, "size")
            .and_then(|size| size.parse::<u64>().ok())
            .unwrap_or(0);
        let bigger = match &best {
            Some(best) => size > best.size,
            None => true,
        };
        if bigger {
            let minutes = text(fields, "length").and_then(|length| file_minutes(&length));
            best = Some(VideoFile {
                name,
                size,
                minutes,
            });
        }
    }
    best
}

pub fn is_video(name: &str) -> bool {
    let extension = match Path::new(name).extension() {
        Some(extension) => extension.to_string_lossy().to_lowercase(),
        None => return false,
    };
    VIDEO.contains(&extension.as_str())
}

/// Mărimea pentru oameni: „283 MB” sau „1,4 GB” (în engleză „1.4 GB”), ca în Setări.
pub fn size_text(bytes: u64) -> String {
    let megabytes = bytes as f64 / 1_000_000.;
    let text = match megabytes < 1000. {
        true => format!("{megabytes:.0} MB"),
        false => format!("{:.1} GB", megabytes / 1000.),
    };
    match current() {
        Lang::Ro => text.replace('.', ","),
        Lang::En => text,
    }
}
