//! Ce se întâmplă cu profilurile de aici la o legare nouă. Dacă serverul n-are
//! încă profiluri, ale noastre devin ale lui. Altfel omul alege: „Unește după
//! nume” (un profil cu același nume devine unul singur, restul se adună) sau
//! „Doar profilurile serverului” (cele de aici se ascund: lista veche rămâne în
//! `viewers-before-sync.json` și folderele lor nu se șterg).

use gpui::{Context, Window};

use crate::noctura::Noctura;
use crate::noctura_sync_queue::now_ms;
use crate::sync_link::Joining;
use crate::sync_profiles::{living, profile_item};
use crate::sync_profiles_take::{merge_by_name, server_profiles_only};
use crate::sync_state::{SyncItem, SyncState, save_sync};
use crate::viewer_path::noctura_root;
use crate::viewers_disk::save;

const BACKUP: &str = "viewers-before-sync.json";

impl Noctura {
    pub fn paired(
        &mut self,
        server: String,
        token: String,
        profiles: Vec<SyncItem>,
        merge: bool,
        cx: &mut Context<Self>,
    ) {
        self.sync.code.text.clear();
        if self.sync.state.server == server {
            // Același server, cu o cheie nouă: coada și locul din care citim rămân.
            self.sync.state.token = token;
            self.sync.notice = Some("Dispozitivul e legat din nou.");
            save_sync(&noctura_root(), &self.sync.state);
            self.sync_now(cx);
            return;
        }
        let profiles = living(profiles);
        if profiles.is_empty() {
            self.join(server, token, profiles, cx);
            return;
        }
        // Calculatorul cu serverul nu întreabă (`link_host`).
        if merge {
            merge_by_name(&mut self.viewers.all, &profiles);
            self.join(server, token, profiles, cx);
            return;
        }
        self.sync.notice = None;
        self.sync.joining = Some(Joining {
            server,
            token,
            profiles,
        });
    }

    /// Butoanele de sub întrebare, în Setări → Server acasă.
    pub fn choose_join(&mut self, merge: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(joining) = self.sync.joining.take() else {
            return;
        };
        let server_only = match merge {
            true => None,
            false => server_profiles_only(&joining.profiles),
        };
        let replaced = server_only.is_some();
        match server_only {
            Some(viewers) => {
                let root = noctura_root();
                if let Err(error) = std::fs::copy(root.join("viewers.json"), root.join(BACKUP)) {
                    eprintln!("noctura: nu pot păstra profilurile de dinainte: {error}");
                }
                self.viewers.all = viewers;
            }
            None => merge_by_name(&mut self.viewers.all, &joining.profiles),
        }
        self.join(joining.server, joining.token, joining.profiles, cx);
        if replaced {
            self.viewers.entered = false;
            self.show_viewers(false, window, cx);
        }
    }

    /// Profilurile de aici pe care serverul nu le știe pleacă la el; istoricul
    /// fiecăruia pleacă la prima intrare în el (`sync_profile_entered`).
    fn join(
        &mut self,
        server: String,
        token: String,
        profiles: Vec<SyncItem>,
        cx: &mut Context<Self>,
    ) {
        self.sync.state = SyncState {
            server,
            token,
            ..SyncState::default()
        };
        let known: Vec<&str> = profiles.iter().map(|item| item.key.as_str()).collect();
        for viewer in &self.viewers.all.list {
            if !known.contains(&viewer.uid.as_str()) {
                self.sync.state.queue(profile_item(viewer, now_ms()));
            }
        }
        save(&noctura_root(), &self.viewers.all);
        self.sync.notice = Some(
            "Dispozitivul e legat. Profilurile și ce faceți în ele apar pe toate dispozitivele legate.",
        );
        self.reload_viewer(cx);
        self.sync_now(cx);
    }
}
