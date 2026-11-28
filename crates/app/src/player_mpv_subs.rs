//! Subtitrările în mpv: un fișier descărcat se adaugă cu `sub-add` și primește un
//! număr de pistă (`sid`), pe care îl punem apoi ca să-l arătăm sau „no” ca să nu
//! se vadă nimic. Separat de `player_mpv.rs`, ca acela să rămână scurt.

use std::path::Path;

use crate::player_mpv::Video;

impl Video {
    /// Adaugă subtitrarea și întoarce numărul pistei ei, sau `None` dacă mpv n-a
    /// putut-o citi. „select” o face pista de acum, ca s-o putem citi din `sid`;
    /// cine adaugă mai multe alege la final pe care o arată (`show_subtitle`).
    pub fn add_subtitle(&self, path: &Path, label: &str) -> Option<i64> {
        let before = self.get_i64("sid");
        let path = path.to_string_lossy();
        self.command(&["sub-add", &path, "select", label]);
        let sid = self.get_i64("sid");
        match sid > 0 && sid != before {
            true => Some(sid),
            false => None,
        }
    }

    /// Pista de arătat; `None` ascunde subtitrările.
    pub fn show_subtitle(&self, sid: Option<i64>) {
        match sid {
            Some(sid) => self.set("sid", &sid.to_string()),
            None => self.set("sid", "no"),
        }
    }
}
