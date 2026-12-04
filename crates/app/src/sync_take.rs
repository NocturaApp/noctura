//! Schimbările venite de pe alt dispozitiv, puse în „Lista mea” și în gusturi.
//! Funcții fără disc și fără fereastră, ca să se poată testa; locul în care ai
//! rămas intră direct în bibliotecă (`Library::apply_synced`). Fiecare întoarce
//! dacă s-a schimbat ceva, ca doar atunci să scriem pe disc.

use crate::catalog::Item;
use crate::film::Film;
use crate::my_list_form::{Saved, to_item};
use crate::sync_state::SyncItem;
use crate::taste::{Note, Taste};

/// Pus în listă (la sfârșit, ca la butonul +) sau scos.
pub fn take_list(list: &mut Vec<Item>, item: &SyncItem) -> bool {
    let there = list.iter().any(|kept| kept.id.as_ref() == item.key);
    let on = item.body["on"].as_bool().unwrap_or(false);
    if on == there {
        return false;
    }
    if !on {
        list.retain(|kept| kept.id.as_ref() != item.key);
        return true;
    }
    match serde_json::from_value::<Saved>(item.body["item"].clone()) {
        Ok(saved) => {
            list.push(to_item(saved));
            true
        }
        Err(_) => false,
    }
}

pub fn take_taste(taste: &mut Taste, item: &SyncItem) -> bool {
    if item.key == "start" {
        taste.genres = strings(&item.body["genres"]);
        taste.eras = numbers(&item.body["eras"]);
        return true;
    }
    let Ok(mut note) = serde_json::from_value::<Note>(item.body["note"].clone()) else {
        return false;
    };
    if let Ok(film) = serde_json::from_value::<Film>(item.body["film"].clone()) {
        taste.learn(film);
    }
    // De câte ori a stat sus pe Acasă ține de ecranul fiecărui dispozitiv.
    if let Some(old) = taste.note_of(&note.id) {
        note.shown = old.shown;
    }
    taste.films.retain(|old| old.id != note.id);
    // Cel mai nou atins stă primul (`taste_events.rs`).
    let at = taste.films.iter().position(|old| old.last <= note.last);
    taste.films.insert(at.unwrap_or(taste.films.len()), note);
    true
}

fn strings(value: &serde_json::Value) -> Vec<String> {
    serde_json::from_value(value.clone()).unwrap_or_default()
}

fn numbers(value: &serde_json::Value) -> Vec<u32> {
    serde_json::from_value(value.clone()).unwrap_or_default()
}
