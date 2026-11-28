//! Înlocuiește `Noctura.app` cu cea din arhiva nouă. Pe macOS un program pornit
//! poate fi mutat și șters (fișierele lui rămân în memorie până se închide), deci
//! ajung două redenumiri: aplicația veche iese din drum, cea nouă îi ia locul.
//! `ditto` despachetează ca Finder-ul: păstrează semnătura și legăturile din pachet.
//! Fișierul descărcat de noi nu primește atributul de carantină, deci aplicația
//! (semnată doar local, vezi `scripts/package_mac.py`) pornește fără întrebări.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::update_install::STAGING;

pub fn install(app: &Path, zip: &Path) -> Result<PathBuf> {
    let parent = app.parent().context("aplicația nu are un folder părinte")?;
    let staging = parent.join(STAGING);
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir(&staging).with_context(|| format!("nu pot scrie în {}", parent.display()))?;
    let status = Command::new("/usr/bin/ditto")
        .arg("-x")
        .arg("-k")
        .arg(zip)
        .arg(&staging)
        .status()?;
    if !status.success() {
        bail!("ditto n-a putut despacheta arhiva");
    }
    let new_app = staging.join("Noctura.app");
    if !new_app.join("Contents/MacOS/noctura").is_file() {
        bail!("arhiva nu conține Noctura.app");
    }
    let old_app = staging.join("old.app");
    fs::rename(app, &old_app)?;
    if let Err(error) = fs::rename(&new_app, app) {
        // Aplicația veche se întoarce la locul ei; omul nu rămâne fără Noctura.
        let _ = fs::rename(&old_app, app);
        return Err(error.into());
    }
    let _ = fs::remove_dir_all(&staging);
    Ok(app.join("Contents/MacOS/noctura"))
}
