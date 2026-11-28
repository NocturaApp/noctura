//! Fișierele JSON mici din `metadata/`: o citire care nu se plânge când fișierul
//! lipsește și o scriere prin fișier temporar, ca o cădere în mijlocul ei să nu
//! lase un JSON pe jumătate. E generică doar pentru că aceeași citire servește
//! metadatele de la archive.org, de la Cinemeta și potrivirile găsite.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::thumbs::safe_name;
use crate::web::data_path;

/// `metadata/{nume}.json`; bucățile se curăță ca să rămână în folder.
pub fn meta_file(pieces: &[&str]) -> PathBuf {
    let mut safe = Vec::new();
    for piece in pieces {
        safe.push(safe_name(piece));
    }
    data_path("metadata").join(format!("{}.json", safe.join("~")))
}

/// Un nume scurt de fișier pentru un text lung (o adresă web). `DefaultHasher` se
/// poate schimba între versiuni de Rust; atunci fișierul se face din nou, nimic mai rău.
pub fn short_hash(text: &str) -> String {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let part = path.with_extension("part");
    std::fs::write(&part, serde_json::to_string(value)?)?;
    std::fs::rename(&part, path)?;
    Ok(())
}
