//! Add-on-urile instalate, ținute pe disc în `addons/`: câte un fișier cu
//! manifestul fiecăruia, după link. Lista de linkuri stă în `prefs.json`
//! (`sources_added`); manifestul îl ținem aici, ca numele și ce știe add-on-ul să
//! se vadă imediat la pornire, fără să-l întrebăm din nou.

use std::path::PathBuf;

use swell_addons::Addon;

use crate::disk_json::{read_json, short_hash, write_json};
use crate::web::data_path;

fn addon_file(link: &str) -> PathBuf {
    data_path("addons").join(format!("{}.json", short_hash(link)))
}

pub fn load_addon(link: &str) -> Option<Addon> {
    read_json::<Addon>(&addon_file(link))
}

pub fn save_addon(addon: &Addon) {
    if let Err(error) = write_json(&addon_file(&addon.link), addon) {
        eprintln!(
            "swell: nu pot salva add-on-ul {}: {error:#}",
            addon.manifest.name
        );
    }
}
