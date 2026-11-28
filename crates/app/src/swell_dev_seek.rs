//! Cârlig doar pentru dezvoltare: `SWELL_SEEK=0.97`, lângă `SWELL_PLAY` sau
//! `SWELL_SERIES_PLAY`, sare la 97% din film de cum se știe durata, ca finalul
//! unui episod (fișierul următor cerut dinainte, cardul „Urmează”) să poată fi
//! verificat în jurnal fără să așteptăm tot episodul.

use std::time::Duration;

use gpui::{Context, Window};

use crate::swell::Swell;

const POLL: Duration = Duration::from_millis(500);
const TRIES: usize = 240;

impl Swell {
    pub fn seek_from_env(&self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = std::env::var("SWELL_SEEK").unwrap_or_default();
        let Ok(fraction) = wanted.parse::<f32>() else {
            return;
        };
        cx.spawn_in(window, async move |swell, cx| {
            for _ in 0..TRIES {
                cx.background_executor().timer(POLL).await;
                let done = swell.update(cx, |swell, _| {
                    let Some(player) = &mut swell.player else {
                        return false;
                    };
                    if player.duration() <= 0. {
                        return false;
                    }
                    eprintln!("swell: SWELL_SEEK, sar la {fraction}");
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
