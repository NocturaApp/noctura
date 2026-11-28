//! Desface rândul lung al unei variante („Torrentio 4k DV | HDR10+ · Film.2160p.mkv
//! 👤 1216 💾 26.28 GB ⚙️ ThePirateBay 🇬🇧 / 🇮🇹”) în bucăți pe care fereastra de
//! detalii le poate arăta separat: calitatea ca etichetă, fișierul pe un rând,
//! seederii, mărimea, sursa și limbile mărunt dedesubt.
//!
//! Semnele 👤 💾 ⚙️ sunt cele folosite de Torrentio și de add-on-urile făcute după
//! el. Un add-on care scrie altfel nu le are; atunci totul rămâne în `file`.

use crate::version_look_put::put;

/// Bucățile unei variante; cele lipsă rămân goale.
#[derive(Default, Debug, PartialEq)]
pub struct Look {
    pub quality: String,
    pub file: String,
    pub seeders: String,
    pub size: String,
    pub provider: String,
    /// Steagurile limbilor („🇬🇧”), în ordinea din add-on.
    pub flags: Vec<String>,
    /// Ce mai vine după sursă, de obicei „Multi Audio”.
    pub extra: String,
}

/// În ce bucată intră cuvântul următor.
#[derive(Clone, Copy)]
pub enum Field {
    File,
    Seeders,
    Size,
    Provider,
    Extra,
}

pub fn look(label: &str, addon: &str) -> Look {
    let (head, rest) = label.split_once(" · ").unwrap_or((label, ""));
    let mut look = Look {
        quality: quality(head, addon),
        ..Look::default()
    };
    let mut field = Field::File;
    for word in rest.split_whitespace() {
        field = match marker(word) {
            Some(next) => next,
            None => {
                put(&mut look, field, word);
                after(field)
            }
        };
    }
    look
}

/// Numele add-on-ului nu mai trebuie repetat: se vede oricum sub rând.
fn quality(head: &str, addon: &str) -> String {
    let mut words = Vec::new();
    for word in head.split_whitespace() {
        if !word.eq_ignore_ascii_case(addon) {
            words.push(word.replace("4k", "4K").replace("|", "·"));
        }
    }
    words.join(" ")
}

fn marker(word: &str) -> Option<Field> {
    match word.trim_end_matches('\u{FE0F}') {
        "👤" => Some(Field::Seeders),
        "💾" => Some(Field::Size),
        "⚙" => Some(Field::Provider),
        _ => None,
    }
}

/// Sursa e un singur cuvânt; ce urmează după ea e altceva.
fn after(field: Field) -> Field {
    match field {
        Field::Provider => Field::Extra,
        other => other,
    }
}
