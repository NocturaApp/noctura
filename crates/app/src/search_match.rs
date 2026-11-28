//! Ce înseamnă că un film „se potrivește” cu textul căutat: numele, genul sau
//! studioul îl conțin, fără să conteze literele mari sau diacriticele, ca
//! „groaza” să găsească tot „Groază”.

use crate::demo_library::Movie;
use crate::lang::tr;

pub fn matches(movie: &Movie, query: &str) -> bool {
    let wanted = plain(query.trim());
    if wanted.is_empty() {
        return false;
    }
    // Genul se caută și tradus, ca „comedy” să găsească tot „Comedie”.
    let fields = [movie.card.name, movie.genre, tr(movie.genre), movie.studio];
    for field in fields {
        if plain(field).contains(&wanted) {
            return true;
        }
    }
    false
}

/// Litere mici și fără diacritice, ca două texte să se compare după sens.
fn plain(text: &str) -> String {
    let mut out = String::new();
    for letter in text.to_lowercase().chars() {
        let simple = match letter {
            'ă' | 'â' => 'a',
            'î' => 'i',
            'ș' | 'ş' => 's',
            'ț' | 'ţ' => 't',
            other => other,
        };
        out.push(simple);
    }
    out
}
