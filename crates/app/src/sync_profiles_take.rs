//! O schimbare de profil venită de pe server, pusă în lista de aici: un `uid`
//! necunoscut e un profil nou (cu folderul `profiles/uid`), `gone` îl scoate,
//! altfel se schimbă numele, culoarea, „Copii”, PIN-ul și avatarul. Profilul
//! principal și ultimul profil rămân mereu: în ele stau datele de pe dispozitiv.

use crate::sync_profiles::{ProfileBody, Taken, body_of};
use crate::sync_state::SyncItem;
use crate::viewer::{PROFILES, Viewer, Viewers};

pub fn take_profile(viewers: &mut Viewers, item: &SyncItem) -> Taken {
    let Some(body) = body_of(item) else {
        return Taken::Nothing;
    };
    let index = viewers
        .list
        .iter()
        .position(|viewer| viewer.uid == item.key);
    match (index, body.gone) {
        (None, true) => Taken::Nothing,
        (Some(index), true) => remove(viewers, index),
        (None, false) => {
            add(viewers, &item.key, body);
            Taken::Changed
        }
        (Some(index), false) => update(&mut viewers.list[index], body),
    }
}

fn remove(viewers: &mut Viewers, index: usize) -> Taken {
    let id = viewers.list[index].id;
    match viewers.remove(id) {
        Some(gone) => Taken::Removed(gone),
        None => Taken::Nothing,
    }
}

fn add(viewers: &mut Viewers, uid: &str, body: ProfileBody) {
    let mut id = 1;
    for viewer in &viewers.list {
        id = id.max(viewer.id + 1);
    }
    let mut viewer = Viewer {
        id,
        uid: uid.to_string(),
        folder: format!("{PROFILES}/{uid}"),
        ..Viewer::default()
    };
    update(&mut viewer, body);
    viewers.list.push(viewer);
}

fn update(viewer: &mut Viewer, body: ProfileBody) -> Taken {
    let before = viewer.clone();
    viewer.name = body.name;
    viewer.color = body.color;
    viewer.kids = body.kids;
    viewer.pin = body.pin;
    viewer.picture = body.picture;
    match *viewer == before {
        true => Taken::Nothing,
        false => Taken::Changed,
    }
}

/// La legare, „Unește după nume”: un profil de aici cu același nume ca unul de
/// pe server devine acela (îi ia `uid`-ul), ca datele lor să meargă împreună.
pub fn merge_by_name(viewers: &mut Viewers, server: &[SyncItem]) {
    for item in server {
        let Some(body) = body_of(item) else {
            continue;
        };
        if viewers.list.iter().any(|viewer| viewer.uid == item.key) {
            continue;
        }
        let name = plain(&body.name);
        let same = viewers
            .list
            .iter_mut()
            .find(|viewer| plain(&viewer.name) == name);
        if let Some(viewer) = same {
            viewer.uid = item.key.clone();
        }
    }
}

fn plain(name: &str) -> String {
    name.trim().to_lowercase()
}

/// La legare, „Doar profilurile serverului”: lista de aici se înlocuiește.
/// `None` dacă serverul n-are niciun profil viu.
pub fn server_profiles_only(server: &[SyncItem]) -> Option<Viewers> {
    let mut viewers = Viewers::default();
    for item in server {
        take_profile(&mut viewers, item);
    }
    let first = viewers.list.first()?.id;
    viewers.current = first;
    Some(viewers)
}
