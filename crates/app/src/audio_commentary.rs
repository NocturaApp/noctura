//! Ocolim pistele cu comentariu. mpv alege sunetul după limbă (`alang`), iar unele
//! fișiere au doar comentariul regizorului etichetat „eng”, cu pista principală fără
//! limbă (doar titlul „EN-US”). Atunci mpv pornea filmul cu comentariul peste el.
//! Când filmul s-a deschis, dacă pista aleasă e un comentariu sau o descriere
//! audio, trecem pe cea mai potrivită pistă obișnuită.

use crate::player_mpv_audio::AudioTrack;

/// Cuvinte din titlul pistei care arată că nu e sunetul filmului.
const EXTRA_WORDS: [&str; 9] = [
    "commentary",
    "comentariu",
    "kommentar",
    "commentaire",
    "comentario",
    "commento",
    "комментар",
    "audio description",
    "descriptive",
];

pub fn is_extra(track: &AudioTrack) -> bool {
    let title = track.title.to_lowercase();
    for word in EXTRA_WORDS {
        if title.contains(word) {
            return true;
        }
    }
    false
}

/// Pista spre care trecem, sau `None` dacă alegerea lui mpv e bună (ori nu avem alta).
/// `codes` sunt limbile dorite, în ordine, ca la `alang`: „eng,en,ron,rum,ro”.
pub fn better_track(tracks: &[AudioTrack], codes: &str) -> Option<i64> {
    let chosen = tracks.iter().find(|track| track.selected)?;
    if !is_extra(chosen) {
        return None;
    }
    let wanted: Vec<&str> = codes.split(',').collect();
    let mut best: Option<(usize, i64)> = None;
    for track in tracks {
        if is_extra(track) {
            continue;
        }
        let rank = rank(track, &wanted);
        // La egalitate rămâne prima din fișier, de obicei pista principală.
        if best.is_none_or(|(best_rank, _)| rank < best_rank) {
            best = Some((rank, track.id));
        }
    }
    best.map(|(_, id)| id)
}

/// Locul limbii pistei în lista dorită. Eticheta poate avea și regiunea („en-US”
/// → „en”); o pistă fără etichetă e căutată în titlu („EN-US”). Limbile nedorite
/// vin după toate cele dorite.
fn rank(track: &AudioTrack, wanted: &[&str]) -> usize {
    let mut text = track.lang.to_lowercase();
    if text.is_empty() {
        text = track.title.to_lowercase();
    }
    let words: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).collect();
    for (place, code) in wanted.iter().enumerate() {
        if words.contains(code) {
            return place;
        }
    }
    wanted.len()
}
