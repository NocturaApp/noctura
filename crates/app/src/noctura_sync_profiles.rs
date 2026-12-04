//! Profilurile sincronizate, în aplicație: cele venite de pe server se pun în
//! `viewers.json`, iar la prima intrare într-un profil după legare îi trimitem
//! tot istoricul și îi punem ce a așteptat pentru el. Dacă alt dispozitiv a șters
//! profilul în care ești, ajungi la „Cine se uită?”, ca la Netflix.

use gpui::Context;

use crate::noctura::{Noctura, Screen};
use crate::sync_profiles::Taken;
use crate::sync_profiles_take::take_profile;
use crate::sync_state::{SyncItem, save_sync};
use crate::viewer_path::noctura_root;
use crate::viewers_disk::{remove_folder, save};

impl Noctura {
    pub fn take_profiles(&mut self, items: &[SyncItem], cx: &mut Context<Self>) {
        let before = self.viewers.all.now().clone();
        let (mut changed, mut removed) = (false, Vec::new());
        for item in items {
            match take_profile(&mut self.viewers.all, item) {
                Taken::Nothing => {}
                Taken::Changed => changed = true,
                Taken::Removed(gone) => removed.push(gone),
            }
        }
        if !changed && removed.is_empty() {
            return;
        }
        save(&noctura_root(), &self.viewers.all);
        let now = self.viewers.all.now();
        if now.uid != before.uid {
            self.left_removed_profile(cx);
        } else if now.kids != before.kids {
            // Profilul de acum a devenit (sau nu mai e) „Copii”: rândurile se refac.
            self.reload_viewer(cx);
        }
        for gone in removed {
            self.sync.state.take_inbox(&gone.uid);
            remove_folder(&noctura_root(), &gone);
        }
        cx.notify();
    }

    /// Fără fereastră aici (vine dintr-o rundă), deci schimbăm ecranul direct; în
    /// player rămâne filmul pornit, iar la ieșire omul e deja în alt profil.
    fn left_removed_profile(&mut self, cx: &mut Context<Self>) {
        self.reload_viewer(cx);
        self.viewers.entered = false;
        if self.screen != Screen::Player {
            self.screen = Screen::Viewers;
            self.menu = None;
            self.details = None;
        }
    }

    /// La intrarea în profil (și la pornire): prima dată după legare îi trimitem
    /// tot ce știe, apoi îi punem ce a venit pentru el cât era închis.
    pub fn sync_profile_entered(&mut self) {
        if !self.sync.state.linked() {
            return;
        }
        let uid = self.viewers.all.now().uid.clone();
        if !self.sync.state.uploaded.contains(&uid) {
            self.queue_everything();
            self.sync.state.uploaded.push(uid.clone());
        }
        let mut waiting = self.sync.state.take_inbox(&uid);
        waiting.retain(|item| !self.sync.state.has_newer(item));
        self.take_own(&waiting);
        save_sync(&noctura_root(), &self.sync.state);
    }
}
