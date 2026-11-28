//! Butonul „Actualizează”: descarcă versiunea nouă, înlocuiește aplicația și o
//! pornește din nou. Totul merge pe runtime-ul web (`update_install.rs`), deci
//! fereastra nu așteaptă. Dacă ceva nu merge, pastila spune asta și trimite la
//! pagina release-ului; aplicația de acum rămâne neatinsă.

use futures::channel::oneshot;
use gpui::Context;

use crate::noctura::Noctura;
use crate::update_install::fetch_and_install;
use crate::update_restart::start_after_exit;
use crate::update_state::UpdateStep;

impl Noctura {
    pub fn start_update(&mut self, cx: &mut Context<Self>) {
        let (Some(new), Some(web)) = (&mut self.new_version, &self.web) else {
            return;
        };
        let Some((target, asset)) = new.install.clone() else {
            return;
        };
        if new.step == UpdateStep::Downloading {
            return;
        }
        new.step = UpdateStep::Downloading;
        cx.notify();
        eprintln!("noctura: descarc {} pentru {target:?}", asset.name);
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(fetch_and_install(http, asset, target).await);
        });
        cx.spawn(async move |noctura, cx| {
            let started = match receiver.await {
                Ok(Ok(exe)) => start_after_exit(&exe),
                Ok(Err(error)) => Err(error),
                Err(_) => return,
            };
            match started {
                Ok(()) => {
                    eprintln!("noctura: versiunea nouă e instalată; pornesc din nou");
                    let _ = cx.update(|cx| cx.quit());
                }
                Err(error) => {
                    eprintln!("noctura: actualizarea n-a mers: {error:#}");
                    let _ = noctura.update(cx, |noctura, cx| {
                        if let Some(new) = &mut noctura.new_version {
                            new.step = UpdateStep::Failed;
                        }
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }
}
