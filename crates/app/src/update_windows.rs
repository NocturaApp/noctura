//! Înlocuiește folderul de Windows cu cel din arhiva nouă. Un `.exe` sau `.dll`
//! pornit nu se poate suprascrie sau șterge, dar se poate redenumi: fiecare fișier
//! vechi devine `nume.old`, iar cel nou îi ia locul. Fișierele `.old` se șterg la
//! pornirea următoare (`update_install::clean_leftovers`). Arhiva o despachetează
//! `tar.exe`, care vine cu Windows 10 și 11.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::update_install::STAGING;

pub fn install(folder: &Path, zip: &Path) -> Result<PathBuf> {
    let staging = folder.join(STAGING);
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir(&staging).with_context(|| format!("nu pot scrie în {}", folder.display()))?;
    let status = Command::new("tar")
        .arg("-xf")
        .arg(zip)
        .arg("-C")
        .arg(&staging)
        .status()?;
    if !status.success() {
        bail!("tar n-a putut despacheta arhiva");
    }
    // Arhiva are un singur folder, `Noctura` (vezi `build.yml`).
    let new = staging.join("Noctura");
    if !new.join("noctura.exe").is_file() {
        bail!("arhiva nu conține noctura.exe");
    }
    for entry in fs::read_dir(&new)? {
        let entry = entry?;
        let here = folder.join(entry.file_name());
        if here.exists() {
            let old = old_name(&here);
            remove_any(&old);
            fs::rename(&here, &old)?;
        }
        fs::rename(entry.path(), &here)?;
    }
    let _ = fs::remove_dir_all(&staging);
    Ok(folder.join("noctura.exe"))
}

/// Șterge ce a rămas de la actualizarea trecută (`noctura.exe.old`, `assets.old` …).
pub fn remove_old(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().ends_with(".old") {
            remove_any(&entry.path());
        }
    }
}

fn old_name(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".old");
    PathBuf::from(name)
}

fn remove_any(path: &Path) {
    // Ce nu se poate șterge acum (încă deschis) se încearcă din nou la pornirea următoare.
    if path.is_dir() {
        let _ = fs::remove_dir_all(path);
    } else {
        let _ = fs::remove_file(path);
    }
}
