//! O limbă aleasă din meniul de subtitrări care nu era încă descărcată: o
//! descărcăm acum, o dăm lui mpv și o arătăm. Așa meniul poate lista toate
//! limbile găsite fără să le descarce pe toate la pornirea filmului.

use futures::channel::oneshot;
use gpui::Context;

use crate::noctura::Noctura;
use crate::subs_fetch::fetch_one;

impl Noctura {
    /// `index` e locul în `player.subs.more`.
    pub fn fetch_more_subtitle(&mut self, index: usize, cx: &mut Context<Self>) {
        let (Some(player), Some(web)) = (&mut self.player, &self.web) else {
            return;
        };
        // O descărcare odată; meniul arată „Se descarcă…” până termină.
        if player.subs.loading.is_some() || index >= player.subs.more.len() {
            return;
        }
        let offer = player.subs.more.remove(index);
        player.subs.loading = Some(offer.label.clone());
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(fetch_one(http, offer).await);
        });
        let visit = self.visit;
        cx.spawn(async move |noctura, cx| {
            let file = receiver.await.ok().flatten();
            let _ = noctura.update(cx, |noctura, cx| {
                if let Some(player) = &mut noctura.player
                    && noctura.visit == visit
                {
                    player.subs.loading = None;
                    if let Some(file) = file {
                        player.attach_chosen(file);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}
