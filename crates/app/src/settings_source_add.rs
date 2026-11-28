//! Adaugă în listă o sursă nouă, dintr-un link lipit sau dintr-un fișier JSON.
//! Un link de add-on Stremio (`…/manifest.json`, `stremio://…`) se verifică întâi:
//! citim manifestul și îl arătăm, cu avertismentul, înainte de instalare
//! (`noctura_addons.rs`). O definiție JSON încă nu se descarcă: numele vine din adresă
//! sau din numele fișierului.

use std::path::Path;

use gpui::Context;
use noctura_addons::Addon;

use crate::addons_disk::load_addon;
use crate::noctura::Noctura;
use crate::prefs::Source;

/// Culorile pătratelor cu inițiala, luate pe rând pentru sursele noi.
pub const COLORS: [u32; 4] = [0x3B3566, 0x29434E, 0x5C3B1F, 0x2F5A4F];

/// Pentru butonul „Adaugă” și Enter: ia textul din câmp și îl golește.
pub fn add_from_link(noctura: &mut Noctura, cx: &mut Context<Noctura>) {
    let link = noctura.settings.link.text.trim().to_string();
    if link.is_empty() {
        return;
    }
    match is_addon_link(&link) {
        true => noctura.check_addon(link, cx),
        false => add_source(noctura, link),
    }
    noctura.settings.link.text.clear();
}

/// Adaugă calea fișierului ales cu „Alege fișier JSON” (sau un link de definiție).
pub fn add_source(noctura: &mut Noctura, link: String) {
    push_source(&mut noctura.prefs.sources, link);
}

/// Un link http fără `.json` la capăt e adresa de bază a unui add-on.
fn is_addon_link(link: &str) -> bool {
    let web = link.starts_with("https://") || link.starts_with("http://");
    link.starts_with("stremio://")
        || link.ends_with("manifest.json")
        || (web && !link.ends_with(".json"))
}

/// Pune sursa la capătul listei; tot de aici le refac `Prefs` la pornire. Un
/// add-on deja verificat primește numele și descrierea din manifest.
pub fn push_source(sources: &mut Vec<Source>, link: String) {
    if let Some(addon) = load_addon(&link) {
        push_addon(sources, &addon);
        return;
    }
    let kind = match is_addon_link(&link) {
        true => "ADD-ON STREMIO",
        false => "SURSĂ JSON",
    };
    push_row(sources, short_name(&link), kind, link.clone(), link);
}

/// Rândul unui add-on instalat.
pub fn push_addon(sources: &mut Vec<Source>, addon: &Addon) {
    let about = match addon.manifest.description.trim().is_empty() {
        true => addon.link.clone(),
        false => addon.manifest.description.trim().to_string(),
    };
    let name = addon.manifest.name.clone();
    push_row(sources, name, "ADD-ON STREMIO", about, addon.link.clone());
}

fn push_row(
    sources: &mut Vec<Source>,
    name: String,
    kind: &'static str,
    about: String,
    link: String,
) {
    // Același link de două ori ar dubla rezultatele căutării.
    for source in sources.iter() {
        if source.link == link {
            return;
        }
    }
    let color = COLORS[sources.len() % COLORS.len()];
    // `Source` ține texte `&'static str`, ca sursele care vin cu Noctura; o sursă
    // adăugată de mână trăiește oricum până se închide aplicația, așa că o
    // „scăpăm” intenționat din memorie în loc să schimbăm structura comună.
    sources.push(Source {
        name: name.leak(),
        kind,
        about: about.leak(),
        color,
        enabled: true,
        broken: None,
        link: link.leak(),
    });
}

/// „https://v3-cinemeta.strem.io/manifest.json” devine „v3-cinemeta.strem.io”;
/// „/Users/eu/arhiva.json” devine „arhiva”.
fn short_name(link: &str) -> String {
    if let Some((_, rest)) = link.split_once("://") {
        let host = rest.split('/').next().unwrap_or(rest);
        return host.to_string();
    }
    match Path::new(link).file_stem() {
        Some(stem) => stem.to_string_lossy().to_string(),
        None => link.to_string(),
    }
}
