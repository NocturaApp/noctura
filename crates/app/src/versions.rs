//! Variantele de redare ale titlului deschis, de la add-on-urile de stream-uri:
//! ce scrie add-on-ul despre fiecare (calitatea, mărimea) și ce se face la click.
//! Un titlu de pe archive.org are oricum varianta lui; acestea vin pe lângă.

use noctura_addons::Play;

use crate::catalog::Item;
use crate::episode_ref::EpisodeRef;

/// O variantă: numele add-on-ului, rândul lui de descriere și ce pornește.
#[derive(Clone)]
pub struct Version {
    pub addon: String,
    pub label: String,
    pub play: Play,
}

impl Version {
    /// Torrentele și linkurile directe se redau aici; restul doar se arată.
    pub fn playable(&self) -> bool {
        match self.play {
            Play::Torrent { .. } | Play::Url(_) => true,
            Play::External(_) => false,
        }
    }
}

#[derive(Default)]
pub struct Versions {
    /// Id-ul cerut add-on-urilor (al episodului, la seriale); un răspuns pentru alt
    /// id, venit după ce s-a ales alt episod, se aruncă.
    pub asked_for: String,
    /// Câte add-on-uri pornite știu să dea stream-uri pentru titlu.
    pub asked: usize,
    pub loading: bool,
    pub list: Vec<Version>,
    /// Cheia variantei alese de om pentru titlu (`noctura_chosen.rs`), ca rândul ei
    /// să se vadă altfel în listă.
    pub chosen: Option<String>,
    /// Calitatea preferată când s-au cerut variantele (`noctura_quality.rs`).
    pub preferred: u32,
    /// Treapta aleasă din pastilele de deasupra listei (`details_quality.rs`);
    /// `None` până alege omul, iar atunci se arată treapta preferată.
    pub filter: Option<u32>,
    /// Câte rânduri s-au adăugat cu „Arată încă” peste primele (`details_more.rs`).
    pub extra: usize,
    /// Cheia variantei pe care o alege Noctura, arătată în locul listei (`details_pick.rs`).
    pub best: Option<String>,
    /// Lista întreagă se vede doar după „Altă sursă”; altfel ar fi zeci de rânduri
    /// de citit pentru o alegere pe care o face oricum aplicația.
    pub open: bool,
}

/// Titlul cu varianta aleasă, gata de dat la `Noctura::play`; la un episod, playerul
/// și istoricul știu și care e („Flash Gordon · S1 E4”).
pub fn with_version(item: &Item, version: &Version, episode: Option<EpisodeRef>) -> Item {
    let mut chosen = item.clone();
    chosen.stream = Some(version.play.clone());
    chosen.episode = episode;
    chosen
}
