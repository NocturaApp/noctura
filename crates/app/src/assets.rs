//! Iconițele și imaginile aplicației, citite de pe disc dintr-un folder `assets/`.
//! GPUI cere un `AssetSource` ca să găsească fișierele după nume („icons/play.svg”).
//! În aplicația împachetată (Noctura.app) folderul stă în `Contents/Resources`, lângă
//! executabil; la dezvoltare îl citim direct din crate, ca schimbările să se vadă imediat.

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
        let root = match bundled_root() {
            Some(root) => root,
            None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"),
        };
        Assets { root }
    }
}

/// `Noctura.app/Contents/Resources/assets`, dacă rulăm din aplicația împachetată.
fn bundled_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let root = exe.parent()?.parent()?.join("Resources").join("assets");
    match root.is_dir() {
        true => Some(root),
        false => None,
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
