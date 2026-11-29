//! Citește și scrie `window.json` (vezi `window_saved.rs`). Ca la `prefs_file.rs`:
//! un fișier lipsă sau stricat nu oprește aplicația, ea pornește la mărimea obișnuită.

use std::path::PathBuf;

use crate::window_saved::SavedWindow;

/// Fereastra de data trecută; la prima pornire, cea obișnuită.
pub fn load() -> SavedWindow {
    let Some(path) = saved_path() else {
        return SavedWindow::default();
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return SavedWindow::default();
    };
    match serde_json::from_str(&text) {
        Ok(saved) => saved,
        Err(error) => {
            eprintln!("noctura: {path:?} e stricat ({error}); deschid fereastra obișnuită");
            SavedWindow::default()
        }
    }
}

/// O eroare la scriere nu e gravă: data viitoare fereastra pornește la mărimea obișnuită.
pub fn save(saved: &SavedWindow) {
    let Some(path) = saved_path() else {
        return;
    };
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let Ok(text) = serde_json::to_string_pretty(saved) else {
        return;
    };
    // Prin fișier temporar, ca o închidere în mijlocul scrierii să nu lase JSON pe jumătate.
    let temporary = path.with_extension("json.tmp");
    let written = std::fs::write(&temporary, text).and_then(|_| std::fs::rename(&temporary, &path));
    if let Err(error) = written {
        eprintln!("noctura: nu pot salva mărimea ferestrei: {error}");
    }
}

fn saved_path() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("Noctura").join("window.json"))
}
