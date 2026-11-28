//! Cârlig doar pentru dezvoltare: `SWELL_ADDON=<link>` verifică la pornire add-on-ul
//! de la link, ca „Adaugă” din Setări, scrie în jurnal ce s-a aflat și îl instalează
//! fără click pe „Instalează”. Așa se poate verifica instalarea cu ecranul blocat.

use std::time::Duration;

use gpui::{Context, Window};

use crate::swell::Swell;
use crate::swell_addons::AddonCheck;

const POLL: Duration = Duration::from_millis(500);
const TRIES: usize = 60;

impl Swell {
    pub fn addon_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let link = std::env::var("SWELL_ADDON").unwrap_or_default();
        if link.trim().is_empty() {
            return;
        }
        self.check_addon(link, cx);
        cx.spawn_in(window, async move |swell, cx| {
            for _ in 0..TRIES {
                cx.background_executor().timer(POLL).await;
                let done = swell.update(cx, |swell, cx| swell.log_check(cx));
                match done {
                    Ok(false) => {}
                    _ => return,
                }
            }
        })
        .detach();
    }

    /// `true` când verificarea s-a terminat (și, dacă a mers, add-on-ul e instalat).
    fn log_check(&mut self, cx: &mut Context<Self>) -> bool {
        match &self.settings.addon_check {
            AddonCheck::Idle | AddonCheck::Loading => false,
            AddonCheck::Failed(error) => {
                eprintln!("swell: SWELL_ADDON nu merge: {error}");
                true
            }
            AddonCheck::Ready(addon) => {
                let m = &addon.manifest;
                eprintln!(
                    "swell: SWELL_ADDON {} {}: {}",
                    m.name, m.version, m.description
                );
                eprintln!(
                    "swell:   știe {:?} pentru {:?}",
                    m.resource_names(),
                    m.types
                );
                self.install_checked(cx);
                true
            }
        }
    }
}
