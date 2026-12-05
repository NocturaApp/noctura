//! O variantă de redare a unui titlu, cum o dă un add-on de stream-uri: numele
//! add-on-ului, rândul lui de descriere (calitatea, mărimea, seederii) și ce
//! pornește. Din variante alege `pick.rs`.

use noctura_addons::Play;

#[derive(Clone)]
pub struct Version {
    pub addon: String,
    pub label: String,
    pub play: Play,
}

impl Version {
    /// Torrentele și linkurile directe se redau în aplicație; restul doar se arată.
    pub fn playable(&self) -> bool {
        match self.play {
            Play::Torrent { .. } | Play::Url(_) => true,
            Play::External(_) => false,
        }
    }
}
