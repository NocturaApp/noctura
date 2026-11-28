//! Ajutoare pentru citirea unei definiții dintr-un `serde_json::Value`. Fiecare
//! primește calea completă a câmpului („search.fields.title”) și numele fișierului,
//! ca mesajul de eroare să spună exact unde e problema.

use anyhow::{Result, bail};
use serde_json::{Map, Value};

/// Ultima bucată din cale e cheia din obiect: „search.url” → „url”.
fn key_of(place: &str) -> &str {
    match place.rsplit_once('.') {
        Some((_, key)) => key,
        None => place,
    }
}

/// Tot fișierul, care trebuie să fie un obiect JSON.
pub fn json_object(text: &str, file: &str) -> Result<Map<String, Value>> {
    let value: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => bail!(
            "`{file}` nu e JSON valid (linia {}, coloana {})",
            error.line(),
            error.column()
        ),
    };
    match value {
        Value::Object(map) => Ok(map),
        _ => bail!("`{file}` trebuie să conțină un obiect JSON, între acolade"),
    }
}

/// Un câmp necunoscut e aproape sigur o greșeală de scriere („seeds” în loc de
/// „seeders”); dacă l-am ignora, sursa ar merge pe jumătate fără să știe nimeni de ce.
pub fn reject_unknown(
    map: &Map<String, Value>,
    known: &[&str],
    parent: &str,
    file: &str,
) -> Result<()> {
    for key in map.keys() {
        if known.contains(&key.as_str()) {
            continue;
        }
        let place = if parent.is_empty() {
            key.clone()
        } else {
            format!("{parent}.{key}")
        };
        bail!(
            "`{place}` nu e un câmp cunoscut în `{file}`; se pot folosi: {}",
            known.join(", ")
        );
    }
    Ok(())
}

pub fn required_object(
    map: &Map<String, Value>,
    place: &str,
    file: &str,
) -> Result<Map<String, Value>> {
    match map.get(key_of(place)) {
        None | Some(Value::Null) => bail!("`{place}` lipsește în `{file}`"),
        Some(Value::Object(inner)) => Ok(inner.clone()),
        Some(_) => bail!("`{place}` trebuie să fie un obiect, între acolade, în `{file}`"),
    }
}

pub fn required_text(map: &Map<String, Value>, place: &str, file: &str) -> Result<String> {
    match optional_text(map, place, file)? {
        Some(text) => Ok(text),
        None => bail!("`{place}` lipsește în `{file}`"),
    }
}

pub fn optional_text(map: &Map<String, Value>, place: &str, file: &str) -> Result<Option<String>> {
    match map.get(key_of(place)) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if text.trim().is_empty() => bail!("`{place}` e gol în `{file}`"),
        Some(Value::String(text)) => Ok(Some(text.trim().to_string())),
        Some(_) => bail!("`{place}` trebuie să fie text, între ghilimele, în `{file}`"),
    }
}

/// O listă de texte, cu cel puțin un element (de exemplu `kind`).
pub fn required_text_list(
    map: &Map<String, Value>,
    place: &str,
    file: &str,
) -> Result<Vec<String>> {
    let items = match map.get(key_of(place)) {
        None | Some(Value::Null) => bail!("`{place}` lipsește în `{file}`"),
        Some(Value::Array(items)) if items.is_empty() => {
            bail!("`{place}` e o listă goală în `{file}`")
        }
        Some(Value::Array(items)) => items,
        Some(_) => bail!("`{place}` trebuie să fie o listă, între paranteze drepte, în `{file}`"),
    };
    let mut texts = Vec::new();
    for (index, item) in items.iter().enumerate() {
        match item {
            Value::String(text) => texts.push(text.trim().to_string()),
            _ => bail!("`{place}[{index}]` trebuie să fie text în `{file}`"),
        }
    }
    Ok(texts)
}
