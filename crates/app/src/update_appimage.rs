//! Înlocuiește AppImage-ul de Linux. Fișierul nou se copiază lângă cel vechi, apoi
//! o redenumire îl pune peste: pe Linux asta merge și cât rulează cel vechi, iar
//! cine pornește aplicația în acel moment găsește fie fișierul vechi, fie pe cel nou,
//! niciodată unul pe jumătate.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

pub fn install(appimage: &Path, file: &Path) -> Result<PathBuf> {
    let mut name = appimage.as_os_str().to_owned();
    name.push(".new");
    let new = PathBuf::from(name);
    fs::copy(file, &new).with_context(|| format!("nu pot scrie {}", new.display()))?;
    make_runnable(&new)?;
    if let Err(error) = fs::rename(&new, appimage) {
        let _ = fs::remove_file(&new);
        return Err(error.into());
    }
    Ok(appimage.to_path_buf())
}

#[cfg(unix)]
fn make_runnable(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

#[cfg(not(unix))]
fn make_runnable(_: &Path) -> Result<()> {
    Ok(())
}
