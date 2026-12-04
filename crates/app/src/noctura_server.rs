//! Serverul de acasă ca parte din `Noctura`: pornit și oprit din Setări, cu cererile
//! lui pentru motorul de torrent primite aici, pe firul ferestrei. Motorul rămâne
//! al aplicației, deci după o schimbare de VPN sau proxy serverul îl folosește pe
//! cel nou fără să știe (vezi `noctura_net_restart.rs`).

use futures::StreamExt;
use futures::channel::mpsc::UnboundedReceiver;
use gpui::Context;
use noctura_server::{Ask, addresses, start};

use crate::home_server::HomeServer;
use crate::noctura::Noctura;

impl Noctura {
    /// Comutatorul din Setări; alegerea rămâne pentru pornirile următoare.
    pub fn flip_server(&mut self, cx: &mut Context<Self>) {
        self.prefs.server = !self.prefs.server;
        match self.prefs.server {
            true => self.start_server(cx),
            false => self.stop_server(),
        }
    }

    pub fn start_server(&mut self, cx: &mut Context<Self>) {
        if self.home_server.running.is_some() {
            return;
        }
        match start(HomeServer::config()) {
            Ok((running, asks)) => {
                let found = addresses(running.port);
                eprintln!("noctura: serverul de acasă ascultă la {found:?}");
                self.home_server.addresses = found;
                self.home_server.running = Some(running);
                self.home_server.error = None;
                self.listen_to_server(asks, cx);
                self.link_host(cx);
            }
            Err(error) => {
                eprintln!("noctura: serverul de acasă n-a pornit: {error:#}");
                self.home_server.error = Some(format!("{error:#}"));
            }
        }
    }

    /// Oprit, serverul își închide runtime-ul cu tot cu filmele trimise acum.
    pub fn stop_server(&mut self) {
        self.home_server.running = None;
        self.home_server.error = None;
    }

    /// Cererile serverului (deschide, eliberează) merg la motorul de acum.
    /// Bucla se oprește când serverul se oprește și canalul se închide.
    fn listen_to_server(&self, mut asks: UnboundedReceiver<Ask>, cx: &mut Context<Self>) {
        cx.spawn(async move |noctura, cx| {
            while let Some(ask) = asks.next().await {
                let answered = noctura.update(cx, |noctura, _| noctura.answer_server(ask));
                if answered.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    fn answer_server(&self, ask: Ask) {
        if let Some(running) = &self.home_server.running {
            running.answer(self.torrents.as_ref(), ask);
        }
    }
}
