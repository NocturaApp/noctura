//! Add-on-urile Stremio ca parte din `Noctura` (PLAN.md, secțiunea 4b): verificarea
//! unui link nou (citim manifestul și îl arătăm cu avertismentul), instalarea după
//! „Instalează” și lista celor pornite, pe care o întreabă căutarea și detaliile.
//! Cererile merg pe runtime-ul și clientul din `web.rs`, deci pe drumul ales.

use futures::channel::oneshot;
use gpui::Context;
use noctura_addons::{Addon, install};

use crate::addon_install::failed_text;
use crate::addons_disk::{load_addon, save_addon};
use crate::noctura::Noctura;
use crate::settings_source_add::push_addon;

/// Unde a ajuns verificarea linkului lipit în „Adaugă o sursă”.
pub enum AddonCheck {
    Idle,
    Loading,
    /// Textul erorii, deja în română (vine din `noctura-addons`).
    Failed(String),
    /// Manifestul a venit; așteaptă „Instalează” sau „Renunță”. În cutie, fiindcă
    /// manifestul e mult mai mare decât celelalte stări.
    Ready(Box<Addon>),
}

impl Noctura {
    pub fn check_addon(&mut self, link: String, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            self.settings.addon_check = AddonCheck::Failed("fără conexiune la internet".into());
            return;
        };
        self.settings.addon_check = AddonCheck::Loading;
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(install(&http, &link).await);
        });
        cx.spawn(async move |noctura, cx| {
            let Ok(checked) = receiver.await else {
                return;
            };
            let _ = noctura.update(cx, |noctura, cx| {
                noctura.settings.addon_check = match checked {
                    Ok(addon) => AddonCheck::Ready(Box::new(addon)),
                    Err(error) => AddonCheck::Failed(failed_text(&error)),
                };
                cx.notify();
            });
        })
        .detach();
    }

    /// „Instalează”: add-on-ul intră în listă, pe disc și în `prefs.json`.
    pub fn install_checked(&mut self, cx: &mut Context<Self>) {
        let check = std::mem::replace(&mut self.settings.addon_check, AddonCheck::Idle);
        let AddonCheck::Ready(addon) = check else {
            return;
        };
        self.add_addon(*addon);
        cx.notify();
    }

    /// Add-on-ul intră în listă, pe disc și în `prefs.json`; și din browserul de
    /// add-on-uri (`noctura_addon_browse.rs`).
    pub fn add_addon(&mut self, addon: Addon) {
        eprintln!(
            "noctura: instalez add-on-ul {} ({})",
            addon.manifest.name, addon.link
        );
        save_addon(&addon);
        push_addon(&mut self.prefs.sources, &addon);
        self.addons.retain(|known| known.link != addon.link);
        self.addons.push(addon);
        self.forget_movies();
    }

    pub fn cancel_check(&mut self, cx: &mut Context<Self>) {
        self.settings.addon_check = AddonCheck::Idle;
        cx.notify();
    }

    /// Add-on-urile instalate al căror rând din „Sursele tale” e pornit.
    pub fn active_addons(&self) -> Vec<Addon> {
        let mut active = Vec::new();
        for addon in &self.addons {
            for source in &self.prefs.sources {
                if source.link == addon.link && source.enabled {
                    active.push(addon.clone());
                }
            }
        }
        active
    }

    /// Add-on-urile răsfoite pe ecranul Filme. Un add-on de stream-uri ca Torrentio
    /// n-are niciun catalog: dă doar surse pentru un titlu știut după id-ul IMDb.
    /// Titlurile le ia, ca în Stremio, din catalogul Cinemeta (filmele populare);
    /// fără add-on de stream-uri, Cinemeta nu intră, pentru că filmele lui n-ar porni.
    pub fn browse_list(&self) -> Vec<Addon> {
        let mut list = self.active_addons();
        let streams = list.iter().any(|addon| addon.manifest.has("stream"));
        if streams && let Some(cinemeta) = self.cinemeta_addon() {
            list.push(cinemeta);
        }
        list
    }

    /// Cinemeta, dacă rândul lui din „Sursele tale” e pornit.
    pub fn cinemeta_addon(&self) -> Option<Addon> {
        match self.cinemeta_on() {
            true => Some(crate::cinemeta::addon()),
            false => None,
        }
    }

    /// La pornire: add-on-urile din listă, cu manifestul de pe disc.
    pub fn load_addons(&mut self) {
        for source in &self.prefs.sources {
            if let Some(addon) = load_addon(source.link) {
                self.addons.push(addon);
            }
        }
        eprintln!("noctura: {} add-on-uri instalate", self.addons.len());
    }
}
