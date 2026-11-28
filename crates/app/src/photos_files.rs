//! Pozele dintr-un item de pe archive.org: fișierele JPEG și PNG încărcate de om,
//! fiecare cu miniatura pe care archive.org o face singur („…_thumb.jpg”). Restul
//! fișierelor (metadate, torrentul, coperta itemului) nu sunt poze de arătat.

use std::collections::HashMap;

use serde_json::{Map, Value};

use crate::archive_meta::text;
use crate::photos_meta::PhotoFile;

/// Mai multe poze nu se văd fără mult derulat; un album uriaș nu ține ecranul pe loc.
const MOST: usize = 200;

/// Pozele originale, în ordinea numelor (așa le-a numerotat NASA), cu miniaturile lor.
pub fn photo_files(files: &[Value]) -> Vec<PhotoFile> {
    let mut thumbs: HashMap<String, String> = HashMap::new();
    for file in files {
        let Value::Object(file) = file else { continue };
        if text(file, "format").as_deref() == Some("JPEG Thumb")
            && let (Some(original), Some(name)) = (text(file, "original"), text(file, "name"))
        {
            thumbs.insert(original, name);
        }
    }
    let mut photos = Vec::new();
    for file in files {
        let Value::Object(file) = file else { continue };
        if let Some(name) = original_picture(file) {
            photos.push(PhotoFile {
                thumb: thumbs.get(&name).cloned(),
                title: text(file, "title"),
                size: text(file, "size").and_then(|size| size.parse().ok()),
                name,
            });
        }
    }
    photos.sort_by(|a, b| a.name.cmp(&b.name));
    photos.truncate(MOST);
    photos
}

/// Numele unui JPEG sau PNG încărcat de om; miniaturile și coperta itemului nu contează.
fn original_picture(file: &Map<String, Value>) -> Option<String> {
    let name = text(file, "name")?;
    let format = text(file, "format")?;
    let source = text(file, "source")?;
    match (format.as_str(), source.as_str()) {
        ("JPEG" | "PNG", "original") if !name.starts_with("__ia_") => Some(name),
        _ => None,
    }
}
