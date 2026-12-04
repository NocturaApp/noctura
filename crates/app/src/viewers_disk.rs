//! Profilurile pe disc, în `viewers.json` din folderul Noctura. Migrarea e fără
//! mutări: când fișierul lipsește, facem un singur profil, principal, al cărui
//! folder e chiar folderul Noctura. Așa gusturile, istoricul (`library.db`),
//! „Lista mea” și limba de dinainte devin ale lui fără să atingem vreun fișier,
//! iar serverul de acasă găsește biblioteca tot unde o știe.

use std::path::{Path, PathBuf};

use crate::disk_json::{read_json, write_json};
use crate::lang::tr;
use crate::viewer::{Viewer, Viewers};
use crate::viewer_uid::{fill_uids, new_uid};

const FILE: &str = "viewers.json";

/// Profilurile salvate sau, la prima pornire cu profiluri, cel principal.
pub fn load(root: &Path) -> Viewers {
    let path = root.join(FILE);
    let (mut viewers, fresh) = match read_json::<Viewers>(&path) {
        Some(viewers) if !viewers.list.is_empty() => (viewers, false),
        _ => {
            if path.exists() {
                eprintln!("noctura: {path:?} e stricat; pornesc doar cu profilul principal");
            }
            (first_viewers(), true)
        }
    };
    // Salvat imediat, ca `uid`-ul nou să fie același și la pornirea următoare.
    if fill_uids(&mut viewers) || fresh {
        save(root, &viewers);
    }
    viewers
}

/// Profilul principal, cu datele aflate deja în folderul Noctura.
pub fn first_viewers() -> Viewers {
    let main = Viewer {
        id: 1,
        uid: new_uid(),
        name: tr("Profilul meu").to_string(),
        folder: String::new(),
        ..Viewer::default()
    };
    Viewers {
        list: vec![main],
        current: 1,
    }
}

/// O eroare nu e gravă: profilurile rămân cât e aplicația deschisă.
pub fn save(root: &Path, viewers: &Viewers) {
    if let Err(error) = write_json(&root.join(FILE), viewers) {
        eprintln!("noctura: nu pot salva profilurile: {error:#}");
    }
}

/// Folderul cu datele profilului.
pub fn folder_of(root: &Path, viewer: &Viewer) -> PathBuf {
    match viewer.is_main() {
        true => root.to_path_buf(),
        false => root.join(&viewer.folder),
    }
}

/// Șterge datele unui profil scos din listă. Folderul principal nu se șterge
/// niciodată: în el stau și cache-ul, setările și serverul.
pub fn remove_folder(root: &Path, viewer: &Viewer) {
    if viewer.is_main() {
        return;
    }
    let folder = folder_of(root, viewer);
    if let Err(error) = std::fs::remove_dir_all(&folder) {
        eprintln!("noctura: nu pot șterge {folder:?}: {error}");
    }
}
