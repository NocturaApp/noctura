//! Profilurile ca schimbări de sincronizare: felul „profile”, cheia e `uid`-ul,
//! iar corpul are numele, culoarea, „Copii”, PIN-ul și avatarul. Un profil șters
//! rămâne pe server ca `gone`, ca să plece și de pe celelalte dispozitive. Doar
//! date, fără disc: `noctura_sync_profiles.rs` le pune în aplicație.

use serde::{Deserialize, Serialize};

use crate::sync_state::SyncItem;
use crate::viewer::Viewer;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileBody {
    pub name: String,
    pub color: usize,
    pub kids: bool,
    pub pin: String,
    pub picture: String,
    pub gone: bool,
}

/// Ce a făcut o schimbare venită de pe server cu lista de aici.
#[derive(Debug, PartialEq)]
pub enum Taken {
    Nothing,
    Changed,
    /// Profilul a fost scos; apelantul îi șterge folderul.
    Removed(Viewer),
}

pub fn profile_item(viewer: &Viewer, at: i64) -> SyncItem {
    let body = ProfileBody {
        name: viewer.name.clone(),
        color: viewer.color,
        kids: viewer.kids,
        pin: viewer.pin.clone(),
        picture: viewer.picture.clone(),
        gone: false,
    };
    item(&viewer.uid, body, at)
}

pub fn gone_item(uid: &str, at: i64) -> SyncItem {
    let body = ProfileBody {
        gone: true,
        ..ProfileBody::default()
    };
    item(uid, body, at)
}

fn item(uid: &str, body: ProfileBody, at: i64) -> SyncItem {
    SyncItem {
        kind: "profile".into(),
        key: uid.to_string(),
        body: serde_json::to_value(body).unwrap_or_default(),
        changed_at: at,
    }
}

/// Profilurile care există încă pe server (fără cele șterse).
pub fn living(items: Vec<SyncItem>) -> Vec<SyncItem> {
    let mut alive = Vec::new();
    for item in items {
        if body_of(&item).is_some_and(|body| !body.gone) {
            alive.push(item);
        }
    }
    alive
}

pub fn body_of(item: &SyncItem) -> Option<ProfileBody> {
    if item.kind != "profile" {
        return None;
    }
    serde_json::from_value(item.body.clone()).ok()
}
