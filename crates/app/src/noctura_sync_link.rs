//! Legarea profilului de un cont de pe un Noctura Server, din Setări → Server
//! acasă: adresa, numele și parola, trimise o singură dată la `/addon/login`.
//! Păstrăm doar sesiunea. La o legare nouă punem la coadă tot ce știe profilul;
//! după o sesiune expirată (același server, același cont) coada și locul din
//! care citim rămân, ca nimic să nu plece de două ori.

use futures::channel::oneshot;
use gpui::Context;

use crate::noctura::Noctura;
use crate::sync_client::{direct_client, login, server_address};
use crate::sync_state::{SyncState, save_sync};
use crate::viewer_path::viewer_folder;

impl Noctura {
    pub fn link_sync(&mut self, cx: &mut Context<Self>) {
        let Ok(server) = server_address(&self.sync.server.text) else {
            self.sync.notice = Some("Adresa serverului nu e bună. De exemplu: 192.168.1.5");
            return;
        };
        let name = self.sync.name.text.trim().to_string();
        let password = self.sync.password.text.clone();
        let Some(web) = &self.web else {
            return;
        };
        if self.sync.busy || name.is_empty() || password.is_empty() {
            return;
        }
        self.sync.busy = true;
        self.sync.notice = Some("Mă leg de server…");
        let (sender, receiver) = oneshot::channel();
        let (asked_server, asked_name) = (server.clone(), name.clone());
        web.runtime.spawn(async move {
            let answer = match direct_client() {
                Ok(http) => login(&http, &asked_server, &asked_name, &password).await,
                Err(error) => Err(error),
            };
            let _ = sender.send(answer);
        });
        let folder = viewer_folder();
        cx.spawn(async move |noctura, cx| {
            let answer = receiver.await;
            let _ = noctura.update(cx, |noctura, cx| {
                noctura.sync.busy = false;
                if folder != viewer_folder() {
                    return;
                }
                match answer {
                    Ok(Ok(Some(session))) => noctura.linked(server, name, session, cx),
                    Ok(Ok(None)) => noctura.sync.notice = Some("Numele sau parola nu se potrivesc."),
                    _ => noctura.sync.notice = Some("Serverul nu răspunde. E pornit și în aceeași rețea (sau pe Tailscale)?"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn linked(&mut self, server: String, name: String, session: String, cx: &mut Context<Self>) {
        let same = self.sync.state.server == server && self.sync.state.name == name;
        if !same {
            self.sync.state = SyncState {
                server,
                name,
                ..SyncState::default()
            };
            self.queue_everything();
        }
        self.sync.state.session = session;
        self.sync.password.text.clear();
        self.sync.notice =
            Some("Profilul e legat. Ce faci aici apare și pe celelalte dispozitive.");
        save_sync(&viewer_folder(), &self.sync.state);
        self.sync_now(cx);
    }

    /// Datele rămân aici; doar nu se mai trimit și nu mai vin.
    pub fn unlink_sync(&mut self) {
        self.sync.state = SyncState::default();
        self.sync.notice = None;
        save_sync(&viewer_folder(), &self.sync.state);
    }
}
