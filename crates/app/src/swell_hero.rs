//! Imaginea mare de pe Acasă ca parte din `Swell`. Titlul ales rămâne cât timp e
//! încă printre candidați (`hero_pick.rs`), ca imaginea să nu sară la fiecare rând
//! sosit. Altfel îi cerem metadatele următorului candidat; abia când vin știm dacă
//! are o poză destul de mare. Până atunci Acasă arată doar meniul și rândurile.

use gpui::{Context, SharedString};

use crate::catalog::Featured;
use crate::hero_pick::{HeroCandidate, hero_candidates, hero_picture};
use crate::history::watched;
use crate::swell::Swell;
use crate::title_meta::Meta;

/// Candidatul încercat acum și cei care n-au avut poză.
#[derive(Default)]
pub struct HeroState {
    pub asking: Option<HeroCandidate>,
    pub tried: Vec<SharedString>,
}

impl Swell {
    pub fn pick_featured(&mut self, cx: &mut Context<Self>) {
        let candidates = hero_candidates(&self.shelves, self.home_seed);
        if let Some(featured) = &mut self.featured {
            // Eticheta e numele rândului: după schimbarea limbii se traduce din nou.
            for candidate in &candidates {
                if candidate.item.id == featured.item.id {
                    featured.kicker = candidate.kicker.clone();
                    return;
                }
            }
        }
        for candidate in candidates {
            if self.hero.tried.contains(&candidate.item.id) {
                continue;
            }
            let asking = self.hero.asking.as_ref();
            if asking.is_some_and(|asking| asking.item.id == candidate.item.id) {
                return;
            }
            let item = candidate.item.clone();
            self.hero.asking = Some(candidate);
            self.fetch_meta(&item, cx);
            return;
        }
    }

    /// Din `meta_ready`: metadatele candidatului au sosit (sau n-au venit deloc).
    pub fn hero_meta_ready(&mut self, id: &str, meta: &Option<Meta>, cx: &mut Context<Self>) {
        if let Some(featured) = &mut self.featured
            && featured.item.id.as_ref() == id
            && meta.is_some()
        {
            featured.meta = meta.clone();
        }
        let Some(candidate) = self
            .hero
            .asking
            .take_if(|asking| asking.item.id.as_ref() == id)
        else {
            return;
        };
        let Some(picture) = hero_picture(&candidate.item, meta.as_ref()) else {
            eprintln!("swell: imaginea mare: {id} n-are poză mare, trec mai departe");
            self.hero.tried.push(candidate.item.id);
            self.pick_featured(cx);
            return;
        };
        eprintln!(
            "swell: imaginea mare: {} ({:?})",
            candidate.item.name, picture
        );
        let watched = self
            .library
            .as_ref()
            .and_then(|library| watched(library, id));
        self.featured = Some(Featured {
            item: candidate.item,
            kicker: candidate.kicker,
            picture,
            meta: meta.clone(),
            watched,
        });
    }
}
