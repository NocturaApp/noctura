//! Un număr între 0 și 1 pentru fiecare titlu sau rând, același în timpul unei
//! porniri și altul la pornirea următoare (`seed`). Amestecat peste scoruri, face
//! ca Acasă să se schimbe la fiecare pornire fără să-și piardă ordinea mare: ce se
//! potrivește mult rămâne sus, dar nu mereu în același loc.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub fn jitter(seed: u64, text: &str) -> f32 {
    // `DefaultHasher::new()` dă aceleași rezultate la aceleași date, deci
    // depinde doar de `seed` și de text.
    let mut hasher = DefaultHasher::new();
    seed.hash(&mut hasher);
    text.hash(&mut hasher);
    (hasher.finish() % 10_000) as f32 / 10_000.
}
