//! Rezultatele dintr-un răspuns JSON. Definiția spune unde e lista (`response.docs`)
//! și, pentru fiecare câmp, calea lui în element, cu puncte între chei.

use anyhow::{Result, bail};
use serde_json::Value;

use crate::fields::Fields;
use crate::result::RawRow;

/// Valoarea de la o cale ca `response.docs` sau `files.0.name` (un număr e poziția
/// într-o listă). `None` dacă o bucată din cale nu există. Întoarce o copie: e
/// puțină memorie și ne scutește de durate de viață în semnătură.
pub fn lookup(value: &Value, path: &str) -> Option<Value> {
    let mut current = value;
    for part in path.split('.') {
        current = match current {
            Value::Object(map) => map.get(part)?,
            Value::Array(items) => items.get(part.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(current.clone())
}

/// O valoare ca text: numerele devin text, iar dintr-o listă se ia primul element
/// (Internet Archive dă uneori titlul ca listă de texte).
pub fn as_text(value: &Value) -> Option<String> {
    let text = match value {
        Value::String(text) => text.trim().to_string(),
        Value::Number(number) => number.to_string(),
        Value::Array(items) => return as_text(items.first()?),
        _ => return None,
    };
    if text.is_empty() { None } else { Some(text) }
}

pub fn rows(body: &str, results: &str, fields: &Fields) -> Result<Vec<RawRow>> {
    let Ok(root) = serde_json::from_str::<Value>(body) else {
        bail!("răspunsul nu e JSON valid");
    };
    let Some(Value::Array(items)) = lookup(&root, results) else {
        bail!("răspunsul nu are o listă la `{results}`");
    };
    let mut rows = Vec::new();
    for item in items {
        let mut row = RawRow::default();
        for (name, path) in fields.all() {
            if let Some(value) = lookup(&item, path)
                && let Some(text) = as_text(&value)
            {
                row.set(name, text);
            }
        }
        rows.push(row);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn follows_dotted_paths() {
        let value = json!({"response": {"docs": [{"title": "A"}, {"title": "B"}]}});
        assert_eq!(lookup(&value, "response.docs.1.title"), Some(json!("B")));
        assert_eq!(lookup(&value, "response.missing"), None);
        assert_eq!(lookup(&value, "response.docs.9"), None);
    }

    #[test]
    fn turns_values_into_text() {
        assert_eq!(as_text(&json!(" Titlu ")), Some("Titlu".to_string()));
        assert_eq!(as_text(&json!(252757326)), Some("252757326".to_string()));
        assert_eq!(
            as_text(&json!(["primul", "al doilea"])),
            Some("primul".to_string())
        );
        assert_eq!(as_text(&json!([])), None);
        assert_eq!(as_text(&json!("")), None);
        assert_eq!(as_text(&json!({"a": 1})), None);
    }

    #[test]
    fn reads_rows_from_an_archive_like_answer() {
        let body = r#"{"response": {"docs": [
            {"identifier": "bbb", "title": ["Big Buck Bunny"], "item_size": 5271133},
            {"identifier": "fara-titlu"}
        ]}}"#;
        let fields = Fields {
            title: "title".to_string(),
            id: Some("identifier".to_string()),
            size: Some("item_size".to_string()),
            ..Fields::default()
        };
        let rows = rows(body, "response.docs", &fields).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].title.as_deref(), Some("Big Buck Bunny"));
        assert_eq!(rows[0].id.as_deref(), Some("bbb"));
        assert_eq!(rows[0].size.as_deref(), Some("5271133"));
        assert_eq!(rows[1].title, None);
    }

    #[test]
    fn reports_a_missing_list() {
        let fields = Fields {
            title: "title".to_string(),
            ..Fields::default()
        };
        let error = rows(r#"{"response": {}}"#, "response.docs", &fields).unwrap_err();
        assert_eq!(
            error.to_string(),
            "răspunsul nu are o listă la `response.docs`"
        );
    }
}
