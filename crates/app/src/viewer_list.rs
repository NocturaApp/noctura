//! Ce se poate face cu lista de profiluri: găsit, adăugat, schimbat și șters.
//! Doar date, fără disc și fără interfață, ca regulile să se poată testa ușor.

use crate::viewer::{PROFILES, Viewer, Viewers};
use crate::viewer_uid::new_uid;
use crate::who_colors::COLORS;

impl Viewers {
    /// Profilul de acum. Lista nu e niciodată goală (`viewers_disk::load`);
    /// un id necunoscut, dintr-un fișier schimbat de mână, dă primul profil.
    pub fn now(&self) -> &Viewer {
        match self.get(self.current) {
            Some(viewer) => viewer,
            None => &self.list[0],
        }
    }

    pub fn get(&self, id: u32) -> Option<&Viewer> {
        self.list.iter().find(|viewer| viewer.id == id)
    }

    /// Un profil nou, cu folderul lui gol. Întoarce id-ul.
    pub fn add(&mut self, name: &str, kids: bool, pin: &str) -> u32 {
        let mut id = 1;
        for viewer in &self.list {
            id = id.max(viewer.id + 1);
        }
        self.list.push(Viewer {
            id,
            uid: new_uid(),
            name: name.trim().to_string(),
            color: id as usize % COLORS.len(),
            kids,
            pin: pin.trim().to_string(),
            folder: format!("{PROFILES}/{id}"),
            ..Viewer::default()
        });
        id
    }

    /// Numele, bifa „Copii” și PIN-ul unui profil existent.
    pub fn edit(&mut self, id: u32, name: &str, kids: bool, pin: &str) {
        for viewer in &mut self.list {
            if viewer.id == id {
                viewer.name = name.trim().to_string();
                viewer.kids = kids;
                viewer.pin = pin.trim().to_string();
            }
        }
    }

    /// Scoate profilul și îl întoarce, ca apelantul să-i șteargă folderul.
    /// Profilul principal și ultimul profil rămân (după o legare cu „Doar
    /// profilurile serverului” poate lipsi principalul); dacă pleacă cel de
    /// acum, vine primul din listă.
    pub fn remove(&mut self, id: u32) -> Option<Viewer> {
        let index = self.list.iter().position(|viewer| viewer.id == id)?;
        if self.list[index].is_main() || self.list.len() == 1 {
            return None;
        }
        let gone = self.list.remove(index);
        if self.current == id {
            self.current = self.list[0].id;
        }
        Some(gone)
    }

    /// Avatarul ales pentru un profil.
    pub fn set_picture(&mut self, id: u32, picture: &str) {
        for viewer in &mut self.list {
            if viewer.id == id {
                viewer.picture = picture.to_string();
            }
        }
    }
}
