//! Ce ține aplicația despre legătura dispozitivului cu Noctura Server: starea de
//! pe disc (`sync_state.rs`), formularul de legare din Setări → Server acasă
//! (adresa și codul), dacă o rundă e pe drum și, la o legare nouă, profilurile
//! serverului cât omul alege ce face cu cele de aici (`noctura_sync_link.rs`).

use std::time::Instant;

use gpui::App;

use crate::sync_state::{SyncItem, SyncState, read_sync};
use crate::text_input::TextField;
use crate::viewer_path::noctura_root;

/// Un dispozitiv legat abia acum de un server care are deja profiluri.
pub struct Joining {
    pub server: String,
    pub token: String,
    pub profiles: Vec<SyncItem>,
}

pub struct Syncing {
    pub state: SyncState,
    pub server: TextField,
    pub code: TextField,
    /// O legare sau o rundă e pe drum; alta nu pornește până nu se termină.
    pub busy: bool,
    /// Când s-a terminat ultima rundă, ca să știm când e timpul alteia.
    pub last_round: Option<Instant>,
    /// Mesajul de sub formular: legat, cod greșit, server oprit.
    pub notice: Option<&'static str>,
    pub joining: Option<Joining>,
}

impl Syncing {
    pub fn new(cx: &mut App) -> Syncing {
        let state = read_sync(&noctura_root());
        Syncing {
            server: TextField::new(cx, &state.server),
            code: TextField::new(cx, ""),
            state,
            busy: false,
            last_round: None,
            notice: None,
            joining: None,
        }
    }
}
