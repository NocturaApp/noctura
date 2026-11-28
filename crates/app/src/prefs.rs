//! Alegerile utilizatorului despre rețea, stocare, seed și surse, din PLAN.md
//! (secțiunile 5–7). Le scrie configurarea de la prima pornire și le schimbă
//! ecranul Setări; de aceea stau într-un singur loc, nu în fiecare ecran.

use gpui::App;

use crate::text_input::TextField;

#[derive(Clone, Copy, PartialEq)]
pub enum NetMode {
    /// Totul trece prin interfața VPN aleasă (implicit `wg0`).
    Vpn,
    /// Doar TCP, printr-un proxy SOCKS5; UDP e oprit complet.
    Proxy,
    /// Fără protecție: ceilalți îți văd adresa IP.
    Direct,
}

#[derive(Clone, Copy, PartialEq)]
pub enum CacheMode {
    AfterWatch,
    Limit,
    KeepAll,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Encryption {
    Preferred,
    Required,
    Off,
}

/// O sursă de titluri sau un add-on Stremio din „Surse și add-on-uri”.
pub struct Source {
    pub name: &'static str,
    pub kind: &'static str,
    pub about: &'static str,
    /// Culoarea pătratului cu inițiala sursei.
    pub color: u32,
    pub enabled: bool,
    /// Definiția sursei are o greșeală și nu se poate folosi.
    pub broken: bool,
}

pub struct Prefs {
    pub net: NetMode,
    pub interface: TextField,
    pub proxy: TextField,
    pub kill_switch: bool,
    pub dht: bool,
    pub pex: bool,
    pub lsd: bool,
    pub upnp: bool,
    pub encryption: Encryption,
    pub cache: CacheMode,
    /// Limita de spațiu în GB, pentru `CacheMode::Limit`.
    pub cache_limit: u32,
    pub cache_folder: TextField,
    /// Seed după terminare: până la raport 1.0 sau 60 de minute.
    pub seed: bool,
    pub sources: Vec<Source>,
}

impl Prefs {
    /// Valorile implicite din PLAN.md: VPN cu kill switch, limită de 20 GB, seed activ.
    pub fn new(cx: &mut App) -> Self {
        Prefs {
            net: NetMode::Vpn,
            interface: TextField::new(cx, "wg0"),
            proxy: TextField::new(cx, "socks5://127.0.0.1:1080"),
            kill_switch: true,
            dht: false,
            pex: false,
            lsd: false,
            upnp: false,
            encryption: Encryption::Preferred,
            cache: CacheMode::Limit,
            cache_limit: 20,
            cache_folder: TextField::new(cx, "~/Movies/Swell"),
            seed: true,
            sources: crate::demo_sources::sources(),
        }
    }
}
