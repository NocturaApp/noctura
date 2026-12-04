//! Legarea dispozitivului de un Noctura Server, ca la Netflix pe televizor: pe
//! server (sau în Setările calculatorului care îl ține) se cere un cod, iar aici
//! se scriu adresa și codul. Serverul dă o cheie a dispozitivului, pe care o
//! păstrăm; odată cu ea citim profilurile pe care le are deja serverul, ca omul
//! să aleagă ce face cu cele de aici (`noctura_sync_join.rs`).

use futures::channel::oneshot;
use gpui::Context;
use noctura_server::{Accounts, PORT};

use crate::home_server::HomeServer;
use crate::noctura::Noctura;
use crate::sync_client::{direct_client, pair, server_address};
use crate::sync_round::server_profiles;
use crate::sync_state::{SyncItem, SyncState, save_sync};
use crate::viewer_path::noctura_root;

/// Cheia dispozitivului și profilurile serverului; `None` dacă codul nu e bun.
type Paired = anyhow::Result<Option<(String, Vec<SyncItem>)>>;

impl Noctura {
    pub fn link_sync(&mut self, cx: &mut Context<Self>) {
        let Ok(server) = server_address(&self.sync.server.text) else {
            self.sync.notice = Some("Adresa serverului nu e bună. De exemplu: 192.168.1.5");
            return;
        };
        let code = self.sync.code.text.trim().to_string();
        if !code.is_empty() {
            self.start_pairing(server, code, cx);
        }
    }

    /// Pe calculatorul care ține serverul: codul se face și se folosește aici.
    pub fn link_here(&mut self, cx: &mut Context<Self>) {
        let made = Accounts::open(&HomeServer::config().accounts())
            .and_then(|accounts| accounts.new_pair_code(now_s()));
        match made {
            Ok(code) => self.start_pairing(format!("http://127.0.0.1:{PORT}"), code, cx),
            Err(error) => eprintln!("noctura: nu pot face un cod de legare: {error:#}"),
        }
    }

    fn start_pairing(&mut self, server: String, code: String, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        if self.sync.busy {
            return;
        }
        self.sync.busy = true;
        self.sync.notice = Some("Mă leg de server…");
        let (sender, receiver) = oneshot::channel();
        let asked = server.clone();
        web.runtime.spawn(async move {
            let _ = sender.send(pair_and_read(asked, code).await);
        });
        cx.spawn(async move |noctura, cx| {
            let answer = receiver.await;
            let _ = noctura.update(cx, |noctura, cx| {
                noctura.sync.busy = false;
                match answer {
                    Ok(Ok(Some((token, profiles)))) => noctura.paired(server, token, profiles, cx),
                    Ok(Ok(None)) => noctura.sync.notice = Some("Codul nu e bun sau a expirat. Cere unul nou de pe server."),
                    _ => noctura.sync.notice = Some("Serverul nu răspunde. E pornit și în aceeași rețea (sau pe Tailscale)?"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Datele rămân aici; doar nu se mai trimit și nu mai vin.
    pub fn unlink_sync(&mut self) {
        self.sync.state = SyncState::default();
        self.sync.joining = None;
        self.sync.notice = None;
        save_sync(&noctura_root(), &self.sync.state);
    }
}

async fn pair_and_read(server: String, code: String) -> Paired {
    let http = direct_client()?;
    let Some(token) = pair(&http, &server, &code, &device_name()).await? else {
        return Ok(None);
    };
    let profiles = server_profiles(&http, &server, &token).await?;
    Ok(Some((token, profiles)))
}

/// Numele calculatorului, ca în lista de dispozitive a serverului să se știe care e.
fn device_name() -> String {
    let name = gethostname::gethostname().to_string_lossy().to_string();
    match name.trim().is_empty() {
        true => "Noctura".to_string(),
        false => name.trim().trim_end_matches(".local").to_string(),
    }
}

fn now_s() -> i64 {
    crate::noctura_sync_queue::now_ms() / 1000
}
