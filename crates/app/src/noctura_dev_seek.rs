//! Cârlig doar pentru dezvoltare: `NOCTURA_SEEK=0.97`, lângă `NOCTURA_PLAY` sau
//! `NOCTURA_SERIES_PLAY`, sare la 97% din film de cum se știe durata, ca finalul
//! unui episod (fișierul următor cerut dinainte, cardul „Urmează”) să poată fi
//! verificat în jurnal fără să așteptăm tot episodul.

use std::time::Duration;

use gpui::{Context, Window};

use crate::noctura::Noctura;

const POLL: Duration = Duration::from_millis(500);
const TRIES: usize = 240;

impl Noctura {
    pub fn seek_from_env(&self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = std::env::var("NOCTURA_SEEK").unwrap_or_default();
        let Ok(fraction) = wanted.parse::<f32>() else {
            return;
        };
        cx.spawn_in(window, async move |noctura, cx| {
            for _ in 0..TRIES {
                cx.background_executor().timer(POLL).await;
                let done = noctura.update(cx, |noctura, _| {
                    let Some(player) = &mut noctura.player else {
                        return false;
                    };
                    if player.duration() <= 0. {
                        return false;
                    }
                    eprintln!("noctura: NOCTURA_SEEK, sar la {fraction}");
                    player.seek_fraction(fraction);
                    true
                });
                match done {
                    Ok(false) => {}
                    _ => return,
                }
            }
        })
        .detach();
    }
}
