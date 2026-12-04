//! Ce ține aplicația despre sincronizarea profilului de acum: legătura de pe disc
//! (`sync_state.rs`), formularul de legare din Setări → Server acasă și dacă o
//! rundă e pe drum. Se citește din nou la schimbarea profilului (`who_switch.rs`).

use std::time::Instant;

use gpui::App;

use crate::sync_state::{SyncState, read_sync};
use crate::text_input::TextField;
use crate::viewer_path::viewer_folder;

pub struct Syncing {
    pub state: SyncState,
    pub server: TextField,
    pub name: TextField,
    pub password: TextField,
    /// O logare sau o rundă e pe drum; alta nu pornește până nu se termină.
    pub busy: bool,
    /// Când s-a terminat ultima rundă, ca să știm când e timpul alteia.
    pub last_round: Option<Instant>,
    /// Mesajul de sub formular: legat, parolă greșită, server oprit.
    pub notice: Option<&'static str>,
}

impl Syncing {
    pub fn new(cx: &mut App) -> Syncing {
        let state = read_sync(&viewer_folder());
        Syncing {
            server: TextField::new(cx, &state.server),
            name: TextField::new(cx, &state.name),
            password: TextField::secret(cx),
            state,
            busy: false,
            last_round: None,
            notice: None,
        }
    }

    /// Profilul s-a schimbat: legătura lui, cu formularul gol de parolă.
    pub fn reload(&mut self) {
        self.state = read_sync(&viewer_folder());
        self.server.text = self.state.server.clone();
        self.name.text = self.state.name.clone();
        self.password.text.clear();
        self.last_round = None;
        self.notice = None;
    }
}
