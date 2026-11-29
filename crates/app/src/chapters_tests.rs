//! Teste pentru `chapters.rs`: citirea capitolelor de la mpv și când apare „Sari peste”.

use crate::chapters::{Chapter, Skippable, parse, skippable_at};

fn chapter(title: &str, time: f64) -> Chapter {
    Chapter {
        title: title.to_string(),
        time,
    }
}

#[test]
fn reads_the_json_from_mpv() {
    let json = r#"[{"title":"Recap","time":0.000000},{"title":"Opening","time":2.5},{"time":8}]"#;
    let chapters = parse(json);
    assert_eq!(chapters.len(), 3);
    assert_eq!(chapters[1], chapter("Opening", 2.5));
    assert_eq!(chapters[2].title, "");
    assert!(parse("nu e json").is_empty());
}

#[test]
fn offers_the_skip_only_inside_an_intro_or_recap() {
    let chapters = [
        chapter("Previously on", 0.),
        chapter("Opening Credits", 60.),
        chapter("Episode", 150.),
    ];
    assert_eq!(skippable_at(&chapters, 10.), Some((Skippable::Recap, 60.)));
    assert_eq!(skippable_at(&chapters, 60.), Some((Skippable::Intro, 150.)));
    assert_eq!(skippable_at(&chapters, 151.), None);
}

#[test]
fn ignores_look_alike_words_and_the_last_chapter() {
    let chapters = [chapter("Development", 0.), chapter("Intro", 30.)];
    assert_eq!(skippable_at(&chapters, 5.), None);
    // Ultimul capitol: nu știm unde se termină.
    assert_eq!(skippable_at(&chapters, 40.), None);
    assert_eq!(skippable_at(&[], 5.), None);
}
