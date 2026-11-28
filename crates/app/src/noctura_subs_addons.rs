//! Ce add-on-uri de subtitrări întrebăm: cele instalate de om, apoi cele care vin
//! cu Noctura, OpenSubtitles și Subs.ro. Ordinea contează: din fiecare limbă
//! păstrăm doar prima subtitrare găsită (`subs_pick.rs`), deci Subs.ro, la urmă,
//! aduce româna doar unde lipsea, nu încă una lângă cea de la OpenSubtitles.

use noctura_addons::Addon;

use crate::noctura::Noctura;
use crate::{opensubtitles, subsro};

impl Noctura {
    /// Un add-on instalat deja de mână cu același link nu se întreabă de două ori.
    pub fn subtitle_addons(&self) -> Vec<Addon> {
        let mut all = self.active_addons();
        let installed = all.iter().any(|addon| addon.link == opensubtitles::LINK);
        if self.source_on(opensubtitles::NAME) && !installed {
            all.push(opensubtitles::addon());
        }
        // Fără cheie, subs.ro n-ar răspunde nimic; nu-l mai întrebăm deloc.
        let key = self.prefs.subsro_key.text.trim();
        let installed = all.iter().any(|addon| addon.link.starts_with(subsro::HOST));
        if self.source_on(subsro::NAME) && !key.is_empty() && !installed {
            all.push(subsro::addon(key));
        }
        all
    }

    fn source_on(&self, name: &str) -> bool {
        let sources = &self.prefs.sources;
        sources
            .iter()
            .any(|source| source.name == name && source.enabled)
    }
}
