//! La pornire și apoi o dată pe zi, o întrebare către GitHub: a apărut o versiune
//! nouă? Dacă da și are deja pachetul sistemului acesta, meniul de sus arată
//! pastila „Versiune nouă” (`top_nav_update.rs`) și nu mai întrebăm. Fără pachet
//! (încă se construiește), întrebăm din nou peste o oră. O eroare (fără internet, GitHub ocupat) nu se arată: se
//! întreabă din nou peste o oră. Clientul se ia din nou la fiecare întrebare, pentru
//! că `Web` se schimbă când omul alege alt drum (`noctura_net.rs`).
//! Comutatorul „Primește versiunile de test” schimbă canalul și întreabă din nou pe loc.
//! `NOCTURA_UPDATE_NOW=1` (cârlig de dezvoltare) pornește actualizarea imediat ce
//! găsește versiunea nouă; cu `NOCTURA_PRETEND_VERSION` se poate încerca oricând.

use std::time::Duration;

use anyhow::Result;
use futures::channel::oneshot;
use gpui::Context;

use crate::noctura::Noctura;
use crate::update_check::{NewRelease, latest_release_on};
use crate::update_install::clean_leftovers;
use crate::update_route::update_clients;
use crate::update_state::{NewVersion, UpdateStep};
use crate::update_target::{find_target, platform_file};
use crate::update_version::{current_version, is_newer};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);
const HOUR: Duration = Duration::from_secs(60 * 60);

impl Noctura {
    pub fn check_for_update(&mut self, cx: &mut Context<Self>) {
        if let Some(target) = find_target() {
            clean_leftovers(&target);
        }
        self.update_round += 1;
        let round = self.update_round;
        cx.spawn(async move |noctura, cx| {
            loop {
                // O verificare mai nouă (alt canal) a luat locul acesteia.
                let Ok(asked) = noctura.update(cx, |noctura, _| {
                    (noctura.update_round == round).then(|| noctura.ask_github())
                }) else {
                    return;
                };
                let Some(asked) = asked else {
                    return;
                };
                let mut release = None;
                if let Some(receiver) = asked {
                    if let Ok(Ok(found)) = receiver.await {
                        release = Some(found);
                    }
                }
                let wait = match release {
                    Some(release) if is_newer(&release.version, &current_version()) => {
                        if release.is_ready_for(platform_file()) {
                            let _ = noctura.update(cx, |noctura, cx| {
                                if noctura.update_round == round {
                                    noctura.found_update(release, cx);
                                }
                            });
                            return;
                        }
                        // Pachetul pentru sistemul acesta încă se face; revenim curând.
                        HOUR
                    }
                    Some(_) => DAY,
                    None => HOUR,
                };
                cx.background_executor().timer(wait).await;
            }
        })
        .detach();
    }

    fn ask_github(&self) -> Option<oneshot::Receiver<Result<NewRelease>>> {
        let web = self.web.as_ref()?;
        let (answer, receiver) = oneshot::channel();
        let clients = update_clients(web, &self.network);
        let dev = self.prefs.dev_updates;
        web.runtime.spawn(async move {
            let latest = latest_release_on(&clients, dev).await;
            if let Err(error) = &latest {
                eprintln!("noctura: nu știu dacă există o versiune nouă: {error:#}");
            }
            let _ = answer.send(latest);
        });
        Some(receiver)
    }

    fn found_update(&mut self, release: NewRelease, cx: &mut Context<Self>) {
        self.new_version = Some(NewVersion::new(release));
        cx.notify();
        if std::env::var_os("NOCTURA_UPDATE_NOW").is_some() {
            self.start_update(cx);
        }
    }

    /// Comutatorul din Setări: alt canal, deci întrebăm din nou acum, nu peste o zi.
    /// O versiune găsită pe canalul vechi se uită, dacă nu se descarcă deja.
    pub fn flip_dev_updates(&mut self, cx: &mut Context<Self>) {
        self.prefs.dev_updates = !self.prefs.dev_updates;
        let downloading = match &self.new_version {
            Some(new) => new.step == UpdateStep::Downloading,
            None => false,
        };
        if !downloading {
            self.new_version = None;
            self.check_for_update(cx);
        }
    }
}
