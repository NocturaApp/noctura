//! Cârlig doar pentru dezvoltare, ca `SWELL_SEARCH`: `SWELL_DETAILS=Nosferatu1922`
//! deschide la pornire detaliile titlului de pe archive.org cu acest identificator
//! și pune în jurnal metadatele (și potrivirea cu Cinemeta), fără film și fără click-uri.

use gpui::{Context, Window};

use crate::demo_torrents::item;
use crate::swell::Swell;
use crate::swell_dev::open_and_play;

impl Swell {
    pub fn details_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = std::env::var("SWELL_DETAILS").unwrap_or_default();
        if id.trim().is_empty() {
            return;
        }
        // Pentru titlurile alese, numele de pe card e cel din tabel, ca la un click.
        let mut wanted = item(&id, &id);
        if let Some(known) = crate::demo_torrents::all()
            .iter()
            .find(|known| known.id == id)
        {
            wanted = item(&id, known.name);
        }
        cx.spawn_in(window, async move |swell, cx| {
            open_and_play(&swell, wanted, cx, false).await;
        })
        .detach();
    }
}
