//! Ecranul aprins pe Linux: portalul `org.freedesktop.portal.Inhibit` cu `Idle`, pe
//! care îl ascultă GNOME, KDE și aplicațiile din Flatpak. Cererea ține până o
//! închidem (`Close`) sau până se închide conexiunea D-Bus care a făcut-o.
//!
//! Chemăm portalul direct, pe o conexiune doar a noastră, nu prin `ashpd`:
//! `ashpd` așteaptă un răspuns pe care portalul îl trimite doar când cererea
//! eșuează, iar conexiunea lui, comună cu GPUI, nu se închide niciodată. Așa
//! ecranul n-ar mai fi avut voie să se stingă până la ieșirea din aplicație.

use std::collections::HashMap;
use std::thread;

use ashpd::zbus::Connection;
use ashpd::zvariant::{OwnedObjectPath, Value};
use futures::channel::oneshot;
use futures::executor::block_on;

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const DESKTOP: &str = "/org/freedesktop/portal/desktop";
/// `Idle` din specificația portalului: ecranul nu se stinge și nu se blochează.
const IDLE: u32 = 8;

/// Cât există, ecranul nu se stinge singur; la `drop`, firul închide cererea.
pub struct Hold {
    _done: oneshot::Sender<()>,
}

pub fn hold() -> Option<Hold> {
    let (done, release) = oneshot::channel();
    let started = thread::Builder::new()
        .name("noctura-awake".into())
        .spawn(move || block_on(keep(release)));
    match started {
        Ok(_) => Some(Hold { _done: done }),
        Err(error) => {
            eprintln!("noctura: nu pot ține ecranul aprins: {error}");
            None
        }
    }
}

async fn keep(release: oneshot::Receiver<()>) {
    // Fără sesiune D-Bus sau fără portal (un desktop minimal), ecranul se poartă
    // ca înainte.
    let connection = match Connection::session().await {
        Ok(connection) => connection,
        Err(error) => {
            eprintln!("noctura: fără D-Bus, ecranul se poate stinge: {error}");
            return;
        }
    };
    let request = match inhibit(&connection).await {
        Ok(request) => request,
        Err(error) => {
            eprintln!("noctura: portalul n-a ținut ecranul aprins: {error}");
            return;
        }
    };
    // Se termină când `Hold` dispare: pauză, final sau ieșirea din player.
    let _ = release.await;
    let closed = connection
        .call_method(
            Some(PORTAL),
            &request,
            Some("org.freedesktop.portal.Request"),
            "Close",
            &(),
        )
        .await;
    if let Err(error) = closed {
        eprintln!("noctura: nu pot ridica cererea de ecran aprins: {error}");
    }
    // Conexiunea se închide aici; portalul ar ridica oricum ce a rămas de la ea.
}

/// Cere portalului ecranul aprins; întoarce calea cererii, cu care o închidem.
async fn inhibit(connection: &Connection) -> ashpd::zbus::Result<OwnedObjectPath> {
    let mut options = HashMap::new();
    options.insert("reason", Value::from("Noctura is playing a film"));
    let reply = connection
        .call_method(
            Some(PORTAL),
            DESKTOP,
            Some("org.freedesktop.portal.Inhibit"),
            "Inhibit",
            &("", IDLE, options),
        )
        .await?;
    reply.body().deserialize()
}
