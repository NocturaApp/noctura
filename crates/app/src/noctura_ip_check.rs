//! Pornește testul de IP (`ip_check.rs`) la intrarea în Setări și la „Verifică
//! din nou”, iar răspunsul ajunge în `settings.ip_seen`, pe care îl arată fila
//! Confidențialitate.

use futures::channel::oneshot;
use gpui::Context;

use crate::ip_check::{IpSeen, public_ip};
use crate::noctura::Noctura;

impl Noctura {
    pub fn check_ip(&mut self, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            self.settings.ip_seen = IpSeen::Failed;
            return;
        };
        // Un răspuns de la o verificare mai veche nu-l acoperă pe cel nou.
        self.settings.checks += 1;
        let turn = self.settings.checks;
        self.settings.ip_seen = IpSeen::Asking;
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(public_ip(&http).await);
        });
        cx.spawn(async move |noctura, cx| {
            let seen = match receiver.await {
                Ok(Ok(ip)) => IpSeen::Seen(ip),
                Ok(Err(error)) => {
                    eprintln!("noctura: nu aflu adresa IP publică: {error:#}");
                    IpSeen::Failed
                }
                Err(_) => IpSeen::Failed,
            };
            let _ = noctura.update(cx, |noctura, cx| {
                if noctura.settings.checks == turn {
                    noctura.settings.ip_seen = seen;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
