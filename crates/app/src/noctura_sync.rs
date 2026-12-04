//! Sincronizarea ca parte din `Noctura` (PLAN.md, secțiunea 14). La fiecare
//! `TICK` ne uităm: dacă avem schimbări la coadă (ieșirea din player, „Lista
//! mea”, gusturile) sau a trecut `EVERY` de la ultima rundă, pornim una. Runda
//! merge pe runtime-ul din `web.rs`; rezultatul vine înapoi pe firul ferestrei,
//! unde se scoate din coadă ce a plecat și se pune la locul lui ce a venit.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use futures::channel::oneshot;
use gpui::Context;

use crate::noctura::Noctura;
use crate::sync_round::{Round, round};
use crate::sync_state::save_sync;
use crate::viewer_path::viewer_folder;

const TICK: Duration = Duration::from_secs(30);
const EVERY: Duration = Duration::from_secs(5 * 60);

impl Noctura {
    /// La pornire: o rundă acum, apoi câte una când e cazul, cât e deschisă aplicația.
    pub fn keep_syncing(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |noctura, cx| {
            loop {
                if noctura
                    .update(cx, |noctura, cx| noctura.sync_tick(cx))
                    .is_err()
                {
                    return;
                }
                cx.background_executor().timer(TICK).await;
            }
        })
        .detach();
    }

    fn sync_tick(&mut self, cx: &mut Context<Self>) {
        let sync = &self.sync;
        if sync.busy || sync.state.session.is_empty() {
            return;
        }
        let due = match sync.last_round {
            Some(last) => last.elapsed() >= EVERY,
            None => true,
        };
        if due || !sync.state.pending.is_empty() {
            self.sync_now(cx);
        }
    }

    pub fn sync_now(&mut self, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        let state = &self.sync.state;
        let asked = round(
            state.server.clone(),
            state.session.clone(),
            state.pending.clone(),
            state.since,
        );
        let (sender, receiver) = oneshot::channel();
        web.runtime.spawn(async move {
            let _ = sender.send(asked.await);
        });
        self.sync.busy = true;
        // Rezultatul e al profilului de acum; dacă între timp s-a ales altul, îl lăsăm.
        let folder = viewer_folder();
        cx.spawn(async move |noctura, cx| {
            let done = receiver.await.unwrap_or_default();
            let _ = noctura.update(cx, |noctura, cx| {
                noctura.finish_round(folder, done);
                cx.notify();
            });
        })
        .detach();
    }

    fn finish_round(&mut self, folder: PathBuf, done: Round) {
        self.sync.busy = false;
        self.sync.last_round = Some(Instant::now());
        if folder != viewer_folder() {
            return;
        }
        self.sync.state.sent(&done.sent);
        if done.expired {
            self.sync.state.session.clear();
            self.sync.notice = Some("Sesiunea a expirat. Scrie parola din nou și apasă „Leagă”.");
        }
        self.take_synced(&done.got);
        self.sync.state.since = done.since;
        save_sync(&folder, &self.sync.state);
    }
}
