//! Legătura profilului cu un Noctura Server, pentru sincronizare (PLAN.md,
//! secțiunea 14), în `sync.json` din folderul profilului: adresa serverului,
//! contul, sesiunea (parola nu se păstrează), până unde am citit (`since`) și
//! coada de schimbări încă netrimise. Coada stă pe disc, ca o schimbare făcută
//! fără rețea să plece la următoarea legătură, chiar și după o repornire.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::disk_json::{read_json, write_json};

const FILE: &str = "sync.json";

/// O schimbare, în forma lui `/api/sync` (noctura-server, `sync_store.rs`):
/// felul („progress”, „list”, „taste”), cheia și JSON-ul aplicației.
/// `changed_at` e ora dispozitivului, în milisecunde de la 1970.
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
    /// De exemplu `http://192.168.1.5:7979`; gol cât profilul nu e legat.
    pub server: String,
    pub name: String,
    /// Sesiunea din `/addon/login`; goală dacă a expirat sau nu e legat.
    pub session: String,
    pub since: i64,
    pub pending: Vec<SyncItem>,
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
        self.pending
            .retain(|old| old.kind != item.kind || old.key != item.key);
        self.pending.push(item);
    }

    /// Avem aici o schimbare netrimisă a aceleiași chei, cel puțin la fel de nouă:
    /// cea venită de pe server nu trebuie să treacă peste ea.
    pub fn has_newer(&self, item: &SyncItem) -> bool {
        self.pending.iter().any(|old| {
            old.kind == item.kind && old.key == item.key && old.changed_at >= item.changed_at
        })
    }

    /// Scoate din coadă ce a ajuns pe server, dacă între timp nu s-a schimbat iar.
    pub fn sent(&mut self, items: &[SyncItem]) {
        self.pending.retain(|old| !items.contains(old));
    }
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
