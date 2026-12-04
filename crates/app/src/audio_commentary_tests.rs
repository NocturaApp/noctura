//! Teste pentru ocolirea pistelor cu comentariu, după fișierul raportat
//! (Sonic 2: dublaje rusești, „EN-US” fără limbă, comentariul etichetat „eng”).

use crate::audio_commentary::better_track;
use crate::player_mpv_audio::AudioTrack;

fn track(id: i64, lang: &str, title: &str, selected: bool) -> AudioTrack {
    AudioTrack {
        id,
        lang: lang.into(),
        title: title.into(),
        selected,
    }
}

#[test]
fn leaves_commentary_for_the_untagged_english_track() {
    let tracks = [
        track(1, "rus", "Dub, Iyuno-SDI Group", false),
        track(2, "ukr", "Дубляж", false),
        track(3, "", "EN-US", false),
        track(4, "eng", "Commentary by Jeff Fowler/Ben Schwartz", true),
    ];
    assert_eq!(better_track(&tracks, "eng,en,ron,rum,ro"), Some(3));
}

#[test]
fn keeps_a_normal_choice() {
    let tracks = [
        track(1, "eng", "Surround 5.1", true),
        track(2, "eng", "Commentary", false),
    ];
    assert_eq!(better_track(&tracks, "eng,en"), None);
}

#[test]
fn prefers_the_wanted_language_over_file_order() {
    let tracks = [
        track(1, "rus", "", false),
        track(2, "eng", "", false),
        track(3, "eng", "Director's commentary", true),
    ];
    assert_eq!(better_track(&tracks, "eng,en"), Some(2));
}

#[test]
fn stays_when_only_commentary_exists() {
    let tracks = [track(1, "eng", "Commentary", true)];
    assert_eq!(better_track(&tracks, "eng,en"), None);
}

#[test]
fn reads_the_language_from_a_regional_tag() {
    // Așa era în fișierul raportat: „en-US” ca limbă, fără titlu.
    let tracks = [
        track(1, "rus", "Dub, Iyuno-SDI Group", false),
        track(7, "en-US", "", false),
        track(8, "eng", "Commentary by Jeff Fowler/Ben Schwartz", true),
    ];
    assert_eq!(better_track(&tracks, "eng,en,ron,rum,ro"), Some(7));
}
