//! Citește și scrie `prefs.json` (vezi `prefs_saved.rs`). Un fișier stricat sau
//! dintr-o versiune pe care n-o înțelegem nu oprește aplicația: pornim cu valorile
//! implicite și scriem de ce în jurnal. Scrierea trece printr-un fișier temporar,
//! ca o cădere de curent în mijlocul ei să nu lase un JSON pe jumătate.

use std::io::ErrorKind;
use std::path::PathBuf;

use crate::prefs_saved::Saved;

/// Alegerile de data trecută; la prima pornire, cele implicite.
pub fn load() -> Saved {
    let Some(path) = saved_path() else {
        return Saved::default();
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        // La prima pornire fișierul nu există încă; nu e o greșeală.
        Err(error) if error.kind() == ErrorKind::NotFound => return Saved::default(),
        Err(error) => {
            eprintln!("noctura: nu pot citi setările ({error}); pornesc cu cele implicite");
            return Saved::default();
        }
    };
    match serde_json::from_str(&text) {
        Ok(saved) => saved,
        Err(error) => {
            eprintln!(
                "noctura: setările din {path:?} sunt stricate ({error}); pornesc cu cele implicite"
            );
            Saved::default()
        }
    }
}

/// Scrie alegerile. O eroare nu e gravă: ele rămân valabile cât e aplicația deschisă.
pub fn save(saved: &Saved) {
    let Some(path) = saved_path() else {
        return;
    };
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let text = match serde_json::to_string_pretty(saved) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("noctura: nu pot pregăti setările pentru salvare: {error}");
            return;
        }
    };
    let temporary = path.with_extension("json.tmp");
    let written = std::fs::write(&temporary, text).and_then(|_| std::fs::rename(&temporary, &path));
    if let Err(error) = written {
        eprintln!("noctura: nu pot salva setările: {error}");
    }
}

fn saved_path() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("Noctura").join("prefs.json"))
}
