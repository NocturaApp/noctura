//! Teste pentru alegerea subtitrărilor, pe un răspuns scris aici în forma celui de la
//! OpenSubtitles v3: multe în aceeași limbă, coduri pe trei litere, unele fără link;
//! plus ordinea în care tasta S trece prin piste.

use swell_addons::parse_subtitles;

use crate::lang::Lang;
use crate::subs_lang::{lang_key, lang_label};
use crate::subs_pick::pick;
use crate::subs_state::next_shown;

const ANSWER: &str = r#"{"subtitles":[
    {"id":"1","url":"https://example.org/es1.srt","lang":"spa"},
    {"id":"2","url":"https://example.org/es2.srt","lang":"spa"},
    {"id":"3","url":"https://example.org/en.srt","lang":"eng"},
    {"id":"4","url":"","lang":"rum"},
    {"id":"5","url":"https://example.org/ro.srt","lang":"rum"},
    {"id":"6","url":"https://example.org/ro2.srt","lang":"ron"}
]}"#;

#[test]
fn one_per_language_with_the_app_language_first() {
    let all = parse_subtitles(ANSWER).unwrap();
    let chosen = pick(all, Lang::Ro);
    let mut urls = Vec::new();
    for subtitle in &chosen {
        urls.push(subtitle.url.as_str());
    }
    assert_eq!(
        urls,
        [
            "https://example.org/ro.srt",
            "https://example.org/en.srt",
            "https://example.org/es1.srt"
        ]
    );
}

#[test]
fn english_app_puts_english_first() {
    let chosen = pick(parse_subtitles(ANSWER).unwrap(), Lang::En);
    assert_eq!(lang_key(&chosen[0].lang), "en");
}

#[test]
fn three_letter_codes_get_a_name() {
    assert_eq!(lang_key("RUM"), "ro");
    assert_eq!(lang_label("rum"), "Română");
    assert_eq!(lang_label("cze"), "Cehă");
    assert_eq!(lang_label("xyz"), "XYZ");
}

#[test]
fn the_s_key_goes_round_and_back_to_off() {
    assert_eq!(next_shown(None, 2), Some(0));
    assert_eq!(next_shown(Some(0), 2), Some(1));
    assert_eq!(next_shown(Some(1), 2), None);
    assert_eq!(next_shown(None, 0), None);
}
