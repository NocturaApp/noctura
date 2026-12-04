//! Forma schimbărilor trimise la sincronizare: ce JSON are fiecare fel și cum se
//! citește înapoi. Serverul nu-l înțelege, doar îl păstrează (`sync_state.rs`).
//! - „progress”, cheia `infohash:fișier`: titlul, fișierul și unde ai rămas;
//! - „list”, cheia id-ul titlului: în „Lista mea” sau scos de acolo;
//! - „taste”, cheia `film:id`: ce ai făcut cu un titlu și ce știm despre el;
//!   cheia `start`: genurile și deceniile alese la prima pornire.

use noctura_library::{Known, MediaFile, Synced, Title};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::film::Film;
use crate::sync_state::SyncItem;
use crate::taste::Note;

#[derive(Serialize, Deserialize)]
struct ProgressBody {
    kind: String,
    name: String,
    poster: String,
    source: String,
    source_id: String,
    infohash: String,
    file_index: i64,
    file_name: String,
    magnet: String,
    season: Option<i64>,
    episode: Option<i64>,
    position: f64,
    duration: f64,
    finished: bool,
}

pub fn progress_item(synced: &Synced) -> SyncItem {
    let (title, file) = (&synced.known.title, &synced.known.file);
    let body = ProgressBody {
        kind: title.kind.clone(),
        name: title.name.clone(),
        poster: title.poster.clone(),
        source: title.source.clone(),
        source_id: title.source_id.clone(),
        infohash: file.infohash.clone(),
        file_index: file.file_index,
        file_name: file.file_name.clone(),
        magnet: file.magnet.clone(),
        season: file.season,
        episode: file.episode,
        position: synced.position_s,
        duration: synced.duration_s,
        finished: synced.finished,
    };
    SyncItem {
        kind: "progress".into(),
        key: format!("{}:{}", file.infohash, file.file_index),
        body: serde_json::to_value(body).unwrap_or(Value::Null),
        changed_at: synced.changed_ms,
    }
}

/// `None` dacă JSON-ul nu are forma știută (de pildă de la o versiune mai nouă).
pub fn synced_of(item: &SyncItem) -> Option<Synced> {
    let body: ProgressBody = serde_json::from_value(item.body.clone()).ok()?;
    let title = Title {
        kind: body.kind,
        name: body.name,
        poster: body.poster,
        source: body.source,
        source_id: body.source_id,
    };
    let file = MediaFile {
        infohash: body.infohash,
        file_index: body.file_index,
        file_name: body.file_name,
        magnet: body.magnet,
        season: body.season,
        episode: body.episode,
    };
    Some(Synced {
        known: Known { title, file },
        position_s: body.position,
        duration_s: body.duration,
        finished: body.finished,
        changed_ms: item.changed_at,
    })
}

/// `saved` e titlul în forma din `my_list_form.rs`; la scoatere nu mai trebuie.
pub fn list_item(id: &str, saved: Option<Value>, at: i64) -> SyncItem {
    let body = match saved {
        Some(saved) => json!({ "on": true, "item": saved }),
        None => json!({ "on": false }),
    };
    SyncItem {
        kind: "list".into(),
        key: id.to_string(),
        body,
        changed_at: at,
    }
}

pub fn note_item(note: &Note, film: Option<&Film>, at: i64) -> SyncItem {
    SyncItem {
        kind: "taste".into(),
        key: format!("film:{}", note.id),
        body: json!({ "note": note, "film": film }),
        changed_at: at,
    }
}

pub fn start_item(genres: &[String], eras: &[u32], at: i64) -> SyncItem {
    SyncItem {
        kind: "taste".into(),
        key: "start".into(),
        body: json!({ "genres": genres, "eras": eras }),
        changed_at: at,
    }
}
