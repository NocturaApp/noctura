//! Filmele pornite ca parte din `Swell`: fiecare intră în `taste.json` (pe
//! runtime-ul din `web.rs`, nu pe firul ferestrei), iar „Recomandate pentru tine”
//! de pe Acasă se reface la întoarcere, cu restul rândurilor.

use crate::swell::Swell;
use crate::taste::save_taste;

impl Swell {
    pub fn remember_taste(&mut self, id: &str) {
        self.taste.add(id);
        let Some(web) = &self.web else {
            return;
        };
        let taste = self.taste.clone();
        web.runtime.spawn(async move { save_taste(&taste) });
    }
}
