//! Butonul „Actualizează”: descarcă versiunea nouă, înlocuiește aplicația și o
//! pornește din nou. Totul merge pe runtime-ul web (`update_install.rs`), deci
//! fereastra nu așteaptă. Cât durează, cardul din `update_card.rs` arată progresul.
//! Dacă ceva nu merge, cardul spune asta și trimite la pagina release-ului;
//! aplicația de acum rămâne neatinsă.

use std::time::Duration;

use futures::channel::oneshot;
use gpui::Context;

use crate::noctura::Noctura;
use crate::update_install::fetch_and_install;
use crate::update_restart::start_after_exit;
use crate::update_route::update_clients;
use crate::update_state::UpdateStep;

/// Cât de des se redesenează bara de progres.
const PROGRESS_TICK: Duration = Duration::from_millis(200);

impl Noctura {
    pub fn start_update(&mut self, cx: &mut Context<Self>) {
        let (Some(new), Some(web)) = (&mut self.new_version, &self.web) else {
            return;
        };
        let Some((target, asset)) = new.install.clone() else {
            return;
        };
        new.card = true;
        cx.notify();
        if new.step == UpdateStep::Downloading {
            return;
        }
        new.step = UpdateStep::Downloading;
        eprintln!("noctura: descarc {} pentru {target:?}", asset.name);
        let (answer, receiver) = oneshot::channel();
        let clients = update_clients(web, &self.network);
        let got = new.got.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(fetch_and_install(clients, asset, target, got).await);
        });
        self.watch_update_progress(cx);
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
                    let _ = noctura.update(cx, |noctura, cx| noctura.update_failed(cx));
                }
            }
        })
        .detach();
    }

    /// Octeții vin pe alt fir; fereastra îi citește la desen, deci o redesenăm
    /// des cât ține descărcarea.
    fn watch_update_progress(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |noctura, cx| {
            loop {
                cx.background_executor().timer(PROGRESS_TICK).await;
                let going = noctura.update(cx, |noctura, cx| {
                    cx.notify();
                    let step = noctura.new_version.as_ref().map(|new| new.step);
                    step == Some(UpdateStep::Downloading)
                });
                // Fereastra închisă (`Err`) oprește și ea bucla.
                if !going.unwrap_or(false) {
                    return;
                }
            }
        })
        .detach();
    }

    fn update_failed(&mut self, cx: &mut Context<Self>) {
        if let Some(new) = &mut self.new_version {
            new.step = UpdateStep::Failed;
            new.card = true;
        }
        cx.notify();
    }

    /// „Continuă în fundal” sau „Închide”: cardul dispare, pastila rămâne.
    pub fn hide_update_card(&mut self, cx: &mut Context<Self>) {
        if let Some(new) = &mut self.new_version {
            new.card = false;
        }
        cx.notify();
    }
}
