//! Teste pentru `chapters.rs`: citirea capitolelor de la mpv, când apare „Sari peste”
//! și când a început genericul de final.

use crate::chapters::{Chapter, Skippable, in_credits, parse, skippable_at};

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

#[test]
fn knows_when_the_end_credits_start() {
    let chapters = [
        chapter("Opening Credits", 0.),
        chapter("Episode", 90.),
        chapter("End Credits", 1300.),
        chapter("Preview", 1380.),
    ];
    assert!(!in_credits(&chapters, 10.));
    assert!(!in_credits(&chapters, 600.));
    assert!(in_credits(&chapters, 1300.));
    assert!(in_credits(&chapters, 1390.));
    // Genericul de la început nu e final, oricum s-ar numi.
    assert!(!in_credits(
        &[chapter("Credits", 0.), chapter("Part A", 60.)],
        5.
    ));
    assert!(!in_credits(&[], 5.));
}
