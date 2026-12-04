//! Formularul de profil ca parte din `Noctura`: deschis gol sau cu datele unui
//! profil (cu avatarul ales), salvat în `viewers.json` și ștergerea unui profil,
//! cu tot folderul lui. Schimbarea pleacă și la celelalte dispozitive legate.

use gpui::{Context, Window};

use crate::avatars::AVATARS;
use crate::noctura::Noctura;
use crate::noctura_sync_queue::now_ms;
use crate::sync_profiles::{gone_item, profile_item};
use crate::viewer_path::noctura_root;
use crate::viewers_disk::{remove_folder, save};
use crate::viewers_state::Leave;

impl Noctura {
    /// `None` deschide formularul unui profil nou.
    pub fn open_viewer_form(
        &mut self,
        id: Option<u32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Copiii nu fac și nu schimbă profiluri (`noctura_viewers.rs`).
        if self.kids() {
            return;
        }
        if let Some(id) = id.filter(|id| self.needs_pin_to_edit(*id)) {
            self.ask_pin(Leave::Edit(id), window, cx);
            return;
        }
        let viewer = id.and_then(|id| self.viewers.all.get(id)).cloned();
        let (name, kids, pin, picture) = match &viewer {
            Some(viewer) => (
                viewer.name.clone(),
                viewer.kids,
                viewer.pin.clone(),
                viewer.picture.clone(),
            ),
            // Un profil nou primește din prima un avatar, ca la Netflix; se poate schimba.
            None => {
                let next = AVATARS[self.viewers.all.list.len() % AVATARS.len()];
                (String::new(), false, String::new(), next.to_string())
            }
        };
        let form = &mut self.viewers.form;
        form.editing = id;
        form.name.text = name;
        form.kids = kids;
        form.pin.text = pin;
        form.picture = picture;
        form.open = true;
        window.focus(&self.viewers.form.name.focus);
        cx.notify();
    }

    /// Un nume gol nu face profil: formularul rămâne deschis.
    pub fn save_viewer_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.store_viewer_form(cx) {
            window.blur();
        }
    }

    /// Scrie profilul din formular și îl închide; `false` dacă numele e gol.
    /// La configurare se cheamă și din „Continuă” (`setup_nav.rs`), ca un profil
    /// completat, dar nesalvat cu butonul lui, să nu se piardă.
    pub fn store_viewer_form(&mut self, cx: &mut Context<Self>) -> bool {
        let form = &self.viewers.form;
        let name = form.name.text.trim().to_string();
        if name.is_empty() {
            return false;
        }
        let (kids, editing) = (form.kids, form.editing);
        let pin = form.pin.text.clone();
        let id = match editing {
            Some(id) => {
                self.viewers.all.edit(id, &name, kids, &pin);
                id
            }
            None => self.viewers.all.add(&name, kids, &pin),
        };
        let picture = self.viewers.form.picture.clone();
        self.viewers.all.set_picture(id, &picture);
        save(&noctura_root(), &self.viewers.all);
        if let Some(viewer) = self.viewers.all.get(id) {
            let item = profile_item(viewer, now_ms());
            self.queue_shared(item);
        }
        self.viewers.form.open = false;
        // Profilul de acum s-a schimbat (poate a devenit „Copii”): îl refacem.
        if editing == Some(self.viewers.all.current) {
            self.reload_viewer(cx);
        }
        cx.notify();
        true
    }

    pub fn remove_viewer(&mut self, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        let was_current = id == self.viewers.all.current;
        let Some(gone) = self.viewers.all.remove(id) else {
            return;
        };
        save(&noctura_root(), &self.viewers.all);
        self.queue_shared(gone_item(&gone.uid, now_ms()));
        self.sync.state.take_inbox(&gone.uid);
        self.viewers.form.open = false;
        // Întâi în alt profil, ca biblioteca celui șters să fie închisă.
        if was_current {
            self.reload_viewer(cx);
        }
        remove_folder(&noctura_root(), &gone);
        window.blur();
        cx.notify();
    }
}
