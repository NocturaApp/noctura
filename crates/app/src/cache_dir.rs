//! Folderul în care motorul de torrent descarcă filmele: cel ales în Setări (poate
//! fi pe un disc extern), sau cel obișnuit al aplicației când alegerea nu merge.
//! Un disc scos din priză nu trebuie să oprească filmele, dar nici să le mute pe
//! ascuns: Setările spun că s-a folosit folderul obișnuit. Fișierele deja descărcate
//! rămân unde sunt; nu mutăm nimic între foldere.

use std::path::{Path, PathBuf};

use noctura_torrent::cache_folder;

/// Folderul în care a pornit motorul și alegerea din Setări din care a ieșit.
#[derive(Clone)]
pub struct CacheDir {
    /// Textul din Setări, așa cum era la pornirea motorului.
    pub choice: String,
    pub path: PathBuf,
    /// Alegerea nu s-a putut folosi, deci `path` e folderul obișnuit.
    pub fell_back: bool,
}

/// Alegerea din Setări, verificată pe disc. Se cheamă doar când alegerea se schimbă,
/// pentru că încearcă să scrie un fișier mic în folder.
pub fn resolve(choice: &str) -> CacheDir {
    let choice = choice.trim().to_string();
    let wanted = match choice.is_empty() {
        true => cache_folder(),
        false => expand(&choice),
    };
    // Folderul obișnuit îl face motorul, cu tot drumul, chiar la prima pornire.
    if wanted == cache_folder() || usable(&wanted) {
        return CacheDir {
            choice,
            path: wanted,
            fell_back: false,
        };
    }
    eprintln!(
        "noctura: folderul ales pentru filme ({wanted:?}) nu se poate folosi; folosesc {:?}",
        cache_folder()
    );
    CacheDir {
        choice,
        path: cache_folder(),
        fell_back: true,
    }
}

/// Înainte de un film: discul ales poate fi scos, adormit sau revenit de la pornirea
/// motorului. Altfel motorul scria mai departe pe un disc care nu mai e, iar filmul
/// stătea pe loc fără niciun mesaj. `Some` cu folderul nou când trebuie schimbat.
pub fn recheck(now: &CacheDir) -> Option<CacheDir> {
    // Folderul obișnuit e mereu pe discul sistemului; nu-l mai încercăm.
    if now.choice.is_empty() || (now.path == cache_folder() && !now.fell_back) {
        return None;
    }
    let fresh = resolve(&now.choice);
    (fresh.path != now.path).then_some(fresh)
}

/// Folderul obișnuit, scris cu „~” ca în câmpul din Setări.
pub fn default_text() -> String {
    let path = cache_folder();
    let home = dirs::home_dir().unwrap_or_default();
    match path.strip_prefix(&home) {
        Ok(rest) if !home.as_os_str().is_empty() => format!("~/{}", rest.display()),
        _ => path.display().to_string(),
    }
}

/// „~/Filme” devine calea din folderul personal; o cale relativă n-are sens aici.
fn expand(text: &str) -> PathBuf {
    match (text.strip_prefix("~/"), dirs::home_dir()) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(text),
    }
}

/// Folderul există (sau doar el lipsește, dintr-un părinte care există) și se poate
/// scrie în el. Nu creăm un drum întreg: sub /Volumes ar apărea un disc fals.
fn usable(path: &Path) -> bool {
    if !path.is_absolute() {
        return false;
    }
    if !path.is_dir() {
        let parent_there = path.parent().is_some_and(|parent| parent.is_dir());
        if !parent_there || std::fs::create_dir(path).is_err() {
            return false;
        }
    }
    let probe = path.join(".noctura-test");
    let written = std::fs::write(&probe, b"noctura").is_ok();
    let _ = std::fs::remove_file(&probe);
    written
}
