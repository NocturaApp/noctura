//! Legătura dispozitivului cu un Noctura Server (PLAN.md, secțiunea 14), în
//! `sync.json` din folderul Noctura: adresa serverului, cheia primită la legarea
//! cu cod, până unde am citit (`since`) și coada de schimbări încă netrimise.
//! Legătura e a dispozitivului, nu a unui profil: toate profilurile merg pe ea.
//! Ce vine pentru alt profil decât cel de acum așteaptă în `inbox` până intră
//! cineva în el, iar `uploaded` ține profilurile al căror trecut a plecat deja.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::disk_json::{read_json, write_json};

/// Alt nume decât `sync.json` de dinainte, care ținea legătura unui profil de un cont.
const FILE: &str = "sync-link.json";

/// O schimbare, în forma lui `/api/sync` (noctura-server, `sync_store.rs`):
/// felul („profile”, „progress”, „list”, „taste”), cheia și JSON-ul aplicației.
/// Cheile unui profil încep cu id-ul lui: `uid/cheie`. `changed_at` e ora
/// dispozitivului, în milisecunde de la 1970.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SyncItem {
    pub kind: String,
    pub key: String,
    pub body: serde_json::Value,
    pub changed_at: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SyncState {
    /// De exemplu `http://192.168.1.5:8787`; gol cât dispozitivul nu e legat.
    pub server: String,
    /// Cheia din `/api/pair`; goală dacă serverul a scos dispozitivul.
    pub token: String,
    pub since: i64,
    pub pending: Vec<SyncItem>,
    pub inbox: Vec<SyncItem>,
    pub uploaded: Vec<String>,
}

impl SyncState {
    pub fn linked(&self) -> bool {
        !self.server.is_empty()
    }

    /// O schimbare nouă înlocuiește una mai veche a aceleiași chei din coadă:
    /// serverul păstrează oricum doar ultima.
    pub fn queue(&mut self, item: SyncItem) {
        if !self.linked() {
            return;
        }
        self.pending.retain(|old| !same_key(old, &item));
        self.pending.push(item);
    }

    /// Avem aici o schimbare netrimisă a aceleiași chei, cel puțin la fel de nouă:
    /// cea venită de pe server nu trebuie să treacă peste ea.
    pub fn has_newer(&self, item: &SyncItem) -> bool {
        let newer = |old: &SyncItem| same_key(old, item) && old.changed_at >= item.changed_at;
        self.pending.iter().any(newer)
    }

    /// Scoate din coadă ce a ajuns pe server, dacă între timp nu s-a schimbat iar.
    pub fn sent(&mut self, items: &[SyncItem]) {
        self.pending.retain(|old| !items.contains(old));
    }

    /// Pentru alt profil: așteaptă până intră cineva în el. Rămâne doar cea mai nouă.
    pub fn keep_for_later(&mut self, item: SyncItem) {
        let newer = |old: &SyncItem| same_key(old, &item) && old.changed_at >= item.changed_at;
        if self.inbox.iter().any(newer) {
            return;
        }
        self.inbox.retain(|old| !same_key(old, &item));
        self.inbox.push(item);
    }

    /// Ce a așteptat profilul `uid`, scos din `inbox`.
    pub fn take_inbox(&mut self, uid: &str) -> Vec<SyncItem> {
        let mut taken = Vec::new();
        let mut kept = Vec::new();
        for item in self.inbox.drain(..) {
            match owner(&item.key) == Some(uid) {
                true => taken.push(item),
                false => kept.push(item),
            }
        }
        self.inbox = kept;
        taken
    }
}

fn same_key(one: &SyncItem, other: &SyncItem) -> bool {
    one.kind == other.kind && one.key == other.key
}

/// Cheia de pe server a unei schimbări a profilului `uid`.
pub fn profile_key(uid: &str, key: &str) -> String {
    format!("{uid}/{key}")
}

/// Profilul unei chei `uid/cheie`.
pub fn owner(key: &str) -> Option<&str> {
    key.split_once('/').map(|(uid, _)| uid)
}

/// Cheia fără profil, cum o știu „Lista mea”, gusturile și biblioteca.
pub fn local_key(key: &str) -> &str {
    key.split_once('/').map_or(key, |(_, rest)| rest)
}

pub fn read_sync(folder: &Path) -> SyncState {
    read_json(&folder.join(FILE)).unwrap_or_default()
}

/// O eroare înseamnă doar că, după o repornire, coada se trimite din nou.
pub fn save_sync(folder: &Path, state: &SyncState) {
    if let Err(error) = write_json(&folder.join(FILE), state) {
        eprintln!("noctura: nu pot salva sincronizarea: {error:#}");
    }
}
