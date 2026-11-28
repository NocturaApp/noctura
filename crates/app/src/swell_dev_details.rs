//! Cârlig doar pentru dezvoltare, ca `SWELL_SEARCH`: `SWELL_DETAILS=Nosferatu1922`
//! deschide la pornire detaliile titlului de pe archive.org cu acest identificator
//! și pune în jurnal metadatele (și potrivirea cu Cinemeta), fără film și fără click-uri;
//! cu `SWELL_DETAILS_PLAY=1` pornește apoi și filmul, ca „Redă” din detalii. Un id
//! IMDb (`SWELL_DETAILS=tt0063350`) deschide filmul ca pe unul din add-on-uri.

use gpui::{Context, Window};

use crate::archive_picks::item;
use crate::catalog::{Art, Origin};
use crate::swell::Swell;
use crate::swell_dev_open::open_and_play;

impl Swell {
    pub fn details_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = std::env::var("SWELL_DETAILS").unwrap_or_default();
        if id.trim().is_empty() {
            return;
        }
        // Pentru titlurile alese, numele de pe card e cel din tabel, ca la un click.
        let mut wanted = item(&id, &id);
        if let Some(known) = crate::archive_picks::all()
            .iter()
            .find(|known| known.id == id)
        {
            wanted = item(&id, known.name);
        }
        // Un id IMDb („tt…”) e un film dintr-un add-on, ca un card din căutare.
        if id.starts_with("tt") {
            wanted.origin = Origin::Addon {
                kind: "movie".into(),
            };
            wanted.art = Art::Poster("".into());
        }
        // `SWELL_DETAILS_PLAY=1` apasă și „Redă”, ca subtitrările să se vadă în jurnal.
        let play = std::env::var("SWELL_DETAILS_PLAY").unwrap_or_default() == "1";
        cx.spawn_in(window, async move |swell, cx| {
            open_and_play(&swell, wanted, cx, play).await;
        })
        .detach();
    }
}
