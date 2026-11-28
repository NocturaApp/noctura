//! La pornire, o singură întrebare către GitHub: a apărut o versiune nouă? Dacă da,
//! meniul de sus arată „Versiune nouă” (`top_nav_actions.rs`). O eroare (fără
//! internet, GitHub ocupat) nu se arată: data viitoare se întreabă din nou.

use futures::channel::oneshot;
use gpui::Context;

use crate::noctura::Noctura;
use crate::update_check::{is_newer, latest_version};

impl Noctura {
    pub fn check_for_update(&mut self, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(latest_version(&http).await);
        });
        cx.spawn(async move |noctura, cx| {
            let latest = match receiver.await {
                Ok(Ok(latest)) => latest,
                Ok(Err(error)) => {
                    eprintln!("noctura: nu știu dacă există o versiune nouă: {error:#}");
                    return;
                }
                Err(_) => return,
            };
            if !is_newer(&latest, env!("CARGO_PKG_VERSION")) {
                return;
            }
            let _ = noctura.update(cx, |noctura, cx| {
                noctura.new_version = Some(latest);
                cx.notify();
            });
        })
        .detach();
    }
}
