//! Norocul din „Recomandate pentru tine”, ca rândul să fie altul la fiecare
//! reîmprospătare. Înainte era un noroc fix, de 0.3: după câteva 👍 scorurile
//! filmelor potrivite cresc, distanța dintre ele trece mult de 0.3 și rândul
//! rămânea același zile întregi. Acum norocul e cât distanța dintre primul și
//! al `POOL`-lea: oricare dintre cei mai buni `POOL` poate urca în față, dar
//! cei mai potriviți au tot cele mai mari șanse.

use crate::film::Film;
use crate::jitter::jitter;

/// Dintre câți se rotesc cele 20 de pe Acasă.
pub const POOL: usize = 60;
/// Norocul cel mai mic, ca și cu puține filme, apropiate ca scor, să se miște ceva.
const LEAST: f32 = 0.3;

pub fn add_luck(picks: &mut [(f32, Film)], seed: u64) {
    if picks.is_empty() {
        return;
    }
    let mut scores: Vec<f32> = picks.iter().map(|pick| pick.0).collect();
    scores.sort_by(|a, b| b.total_cmp(a));
    let (Some(best), Some(edge)) = (scores.first(), scores.get(POOL.min(scores.len()) - 1)) else {
        return;
    };
    let luck = (best - edge).max(LEAST);
    for (score, film) in picks.iter_mut() {
        *score += luck * jitter(seed, &film.id);
    }
}
