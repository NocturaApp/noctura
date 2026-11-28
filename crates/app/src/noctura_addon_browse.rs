//! Browserul de add-on-uri ca parte din `Noctura`: aduce listele (o dată, la prima
//! intrare în Setări) și instalează un add-on cu un clic pe cardul lui. Cardul arată
//! deja ce face add-on-ul, deci nu mai trecem prin verificarea cu „Instalează” /
//! „Renunță” de la linkurile lipite de mână (`noctura_addons.rs`).

use futures::channel::oneshot;
use gpui::Context;
use noctura_addons::install;

use crate::addon_browse::PAGE;
use crate::addon_install::failed_text;
use crate::addon_lists::fetch_lists;
use crate::noctura::Noctura;

impl Noctura {
    pub fn load_addon_lists(&mut self, cx: &mut Context<Self>) {
        let browse = &mut self.settings.browse;
        let Some(web) = &self.web else {
            return;
        };
        // Și după o încercare fără niciun rezultat (fără internet), se reîncearcă.
        if browse.loading || (browse.asked && !browse.lists.failed) {
            return;
        }
        browse.asked = true;
        browse.loading = true;
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(fetch_lists(http).await);
        });
        cx.spawn(async move |noctura, cx| {
            let lists = receiver.await.unwrap_or_default();
            let _ = noctura.update(cx, |noctura, cx| {
                let browse = &mut noctura.settings.browse;
                browse.loading = false;
                browse.lists = lists;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn browse_community(&mut self, on: bool, cx: &mut Context<Self>) {
        self.settings.browse.community = on;
        self.settings.browse.shown = PAGE;
        cx.notify();
    }

    pub fn install_listed(&mut self, link: String, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        self.settings.browse.installing = Some(link.clone());
        self.settings.browse.failed = None;
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        let asked = link.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(install(&http, &asked).await);
        });
        cx.spawn(async move |noctura, cx| {
            let Ok(result) = receiver.await else {
                return;
            };
            let _ = noctura.update(cx, |noctura, cx| {
                noctura.settings.browse.installing = None;
                match result {
                    Ok(addon) => noctura.add_addon(addon),
                    Err(error) => {
                        noctura.settings.browse.failed = Some((link, failed_text(&error)))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}
