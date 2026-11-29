//! Actualizarea de la cap la coadă, pe runtime-ul web (`web.rs`): descarcă fișierul
//! într-un folder temporar, îl verifică, apoi înlocuiește aplicația după felul
//! instalării. Întoarce executabilul nou, pe care `update_restart.rs` îl pornește
//! după ce se închide aplicația aceasta.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use anyhow::{Context, Result, anyhow};

use crate::update_check::Asset;
use crate::update_download::download;
use crate::update_target::Target;
use crate::{update_appimage, update_mac, update_windows};

/// Folderul de lucru, lângă aplicație: acolo o redenumire nu mută date între discuri.
pub const STAGING: &str = ".noctura-update";

pub async fn fetch_and_install(
    clients: Vec<reqwest::Client>,
    asset: Asset,
    target: Target,
    got: Arc<AtomicU64>,
) -> Result<PathBuf> {
    let file = std::env::temp_dir().join(&asset.name);
    let downloaded = download_on(&clients, &asset, &file, &got).await;
    let installed = match downloaded {
        // Despachetarea și mutările sunt pe disc; nu țin firele care așteaptă rețeaua.
        Ok(()) => {
            let zip = file.clone();
            tokio::task::spawn_blocking(move || install(&target, &zip))
                .await
                .context("actualizarea s-a oprit")?
        }
        Err(error) => Err(error),
    };
    let _ = std::fs::remove_file(&file);
    installed
}

/// Pe fiecare drum (`update_route.rs`), până merge unul.
async fn download_on(
    clients: &[reqwest::Client],
    asset: &Asset,
    file: &Path,
    got: &Arc<AtomicU64>,
) -> Result<()> {
    let mut last = anyhow!("niciun drum spre GitHub");
    for http in clients {
        match download(http, asset, file, got).await {
            Ok(()) => return Ok(()),
            Err(error) => {
                eprintln!("noctura: descărcarea n-a mers pe drumul acesta: {error:#}");
                last = error;
            }
        }
    }
    Err(last)
}

fn install(target: &Target, file: &Path) -> Result<PathBuf> {
    match target {
        Target::MacApp(app) => update_mac::install(app, file),
        Target::WindowsFolder(folder) => update_windows::install(folder, file),
        Target::AppImage(appimage) => update_appimage::install(appimage, file),
    }
}

/// La pornire: ce a rămas de la o actualizare (pe Windows, fișierele vechi `.old`,
/// care nu se puteau șterge cât rulau; peste tot, folderul de lucru, după o cădere).
pub fn clean_leftovers(target: &Target) {
    match target {
        Target::MacApp(app) => remove_staging(app.parent()),
        Target::WindowsFolder(folder) => {
            remove_staging(Some(folder));
            update_windows::remove_old(folder);
        }
        Target::AppImage(_) => {}
    }
}

fn remove_staging(folder: Option<&Path>) {
    if let Some(folder) = folder {
        let _ = std::fs::remove_dir_all(folder.join(STAGING));
    }
}
