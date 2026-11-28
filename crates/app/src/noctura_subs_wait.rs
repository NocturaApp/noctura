//! Așteptarea filmului înainte de subtitrări: mpv le primește doar după ce a
//! deschis fișierul, iar un torrent poate întârzia. Separat de `noctura_subs.rs`,
//! ca cererea să rămână scurtă.

use std::time::Duration;

use gpui::{AsyncApp, WeakEntity};

use crate::noctura::Noctura;

/// Cât așteptăm filmul: un torrent fără peers poate porni greu (~3 minute).
const POLL: Duration = Duration::from_millis(500);
const TRIES: usize = 360;

/// mpv primește subtitrări doar după ce a deschis filmul, iar torrentul poate
/// întârzia. Verificăm la jumătate de secundă, nu la desen: cu ecranul stins
/// fereastra nu se desenează, dar filmul și sunetul merg mai departe.
pub async fn attach_when_ready(noctura: &WeakEntity<Noctura>, visit: usize, cx: &mut AsyncApp) {
    for _ in 0..TRIES {
        cx.background_executor().timer(POLL).await;
        let waiting = noctura.update(cx, |noctura, cx| {
            let Some(player) = &mut noctura.player else {
                return false;
            };
            if noctura.visit != visit {
                return false;
            }
            player.attach_subtitles();
            cx.notify();
            // Mai așteptăm cât filmul n-a fost citit sau mai sunt fișiere de pus.
            !player.subs.inner_read || !player.subs.waiting.is_empty()
        });
        match waiting {
            Ok(true) => {}
            _ => return,
        }
    }
}
