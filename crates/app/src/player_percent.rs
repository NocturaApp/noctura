//! Procentul din mijlocul playerului cât filmul se încarcă. Fără el, la pornire
//! se vedea doar imaginea titlului cu o rotiță, iar unii credeau că filmul nu
//! merge. Până la primul cadru numărăm două etape: torrentul aduce bufferul de
//! pornire (`Engine::start_share`, sau cursa cât încă nu e ales), apoi mpv
//! deschide fișierul și își umple cache-ul. După primul cadru, la o oprire
//! pentru încărcare, cifra e doar a cache-ului lui mpv.

use crate::noctura::Noctura;

/// Până aici duce torrentul procentul; restul îl umple mpv.
const TORRENT_PART: f32 = 90.;

impl Noctura {
    /// Procentul de arătat, dacă filmul se încarcă. `None` la un link direct
    /// înainte de primul cadru: acolo n-avem ce măsura, rămâne doar rotița.
    pub fn loading_percent(&mut self) -> Option<u32> {
        let engine = self.torrents.as_ref();
        let state = self.player.as_mut()?;
        if !state.loading() {
            return None;
        }
        let video = state.video.as_ref()?;
        if state.first_frame {
            return Some(video.cache_percent() as u32);
        }
        let share = match (&state.torrent, engine) {
            (Some(opened), Some(engine)) => engine.start_share(opened),
            (None, Some(engine)) => engine.race_share(),
            (_, None) => return None,
        };
        let percent = start_percent(share, video.duration() > 0., video.cache_percent());
        // Cifra nu dă înapoi (cursa poate schimba candidatul) și nu spune 100
        // cât timp ecranul încă așteaptă imaginea.
        state.start_shown = state.start_shown.max(percent);
        Some(state.start_shown as u32)
    }
}

/// `share` e partea adusă de torrent (0–1); `opened` spune dacă mpv a citit deja
/// începutul fișierului, iar `cache` cât și-a umplut cache-ul (0–100).
pub fn start_percent(share: f32, opened: bool, cache: f32) -> f32 {
    let mut percent = share.clamp(0., 1.) * TORRENT_PART;
    if opened {
        let rest = 99. - TORRENT_PART;
        percent = TORRENT_PART + rest * cache.clamp(0., 100.) / 100.;
    }
    percent.min(99.)
}
