//! Outro-ul de la finalul unui serial, ca pe Netflix: după ultimul episod (sau
//! de când începe genericul lui) playerul întreabă dacă ți-a plăcut serialul.
//! 👍 / 👎 intră în gusturi ca la butoanele din detalii (`thumb.rs`). Îl
//! desenează `player_finale.rs`; ce fac butoanele e în `noctura_finale.rs`.

use crate::player::PlayerState;
use crate::thumb::Thumb;

/// Ține de playerul deschis, deci se uită odată cu el (și la episodul următor).
#[derive(Default)]
pub struct Finale {
    /// Episodul pornit e ultimul din serial (`Show::is_last`).
    pub last: bool,
    /// „Vezi genericul”: outro-ul nu mai acoperă filmul.
    pub dismissed: bool,
    /// Nota serialului, aceeași ca în fereastra de detalii.
    pub thumb: Thumb,
    /// Cresc la fiecare apăsare, ca animația butoanelor să pornească din nou.
    pub up_turn: usize,
    pub down_turn: usize,
}

impl PlayerState {
    pub fn finale_shown(&self) -> bool {
        let finale = &self.finale;
        finale.last && !finale.dismissed && (self.at_end() || self.in_credits())
    }
}
