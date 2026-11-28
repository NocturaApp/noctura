//! Unde stau folderele livrate cu aplicația (`assets/`, `indexers/`). Pe macOS,
//! în `Noctura.app/Contents/Resources`; pe Windows și Linux, lângă executabil, în
//! arhiva făcută de build-urile de pe GitHub. La dezvoltare nu există niciunul,
//! deci le citim din sursă, ca schimbările să se vadă imediat.

use std::path::PathBuf;

/// Folderul `name` livrat cu aplicația sau, la dezvoltare, `dev`.
pub fn resource_folder(name: &str, dev: PathBuf) -> PathBuf {
    let Ok(exe) = std::env::current_exe() else {
        return dev;
    };
    let Some(exe_dir) = exe.parent() else {
        return dev;
    };
    // macOS: Contents/MacOS/noctura → Contents/Resources/<name>.
    if let Some(contents) = exe_dir.parent() {
        let bundled = contents.join("Resources").join(name);
        if bundled.is_dir() {
            return bundled;
        }
    }
    let beside = exe_dir.join(name);
    match beside.is_dir() {
        true => beside,
        false => dev,
    }
}
