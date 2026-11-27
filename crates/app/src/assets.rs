//! Iconițele și imaginile aplicației, citite din folderul `assets/` al crate-ului.
//! GPUI cere un `AssetSource` ca să găsească fișierele după nume („icons/play.svg”).
//! Deocamdată le citim de pe disc; la împachetare le vom include în binar.

use std::borrow::Cow;
use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use gpui::{AssetSource, SharedString};

pub struct Assets {
    root: PathBuf,
}

impl Assets {
    pub fn new() -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
        Assets { root }
    }
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes = fs::read(self.root.join(path))?;
        Ok(Some(Cow::Owned(bytes)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(self.root.join(path))? {
            let name = entry?.file_name().to_string_lossy().to_string();
            names.push(SharedString::from(name));
        }
        Ok(names)
    }
}
