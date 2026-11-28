//! Ce pune TMDB peste metadate și ce lasă cum era când nu are nimic.

use crate::title_meta::{Meta, shown_title};
use crate::tmdb::Local;
use crate::tmdb_local::apply;

fn cinemeta_meta() -> Meta {
    Meta {
        title: "Deep Red".to_string(),
        about: "Obsessed by a fleeting visual memory…".to_string(),
        credit: Some("Cinemeta".to_string()),
        ..Meta::default()
    }
}

#[test]
fn an_empty_answer_changes_nothing() {
    let mut meta = cinemeta_meta();
    apply(&mut meta, &Local::default());
    assert_eq!(meta, cinemeta_meta());
    assert_eq!(shown_title(Some(&meta), "Deep Red"), "Deep Red");
}

#[test]
fn a_translation_replaces_title_and_about() {
    let mut meta = cinemeta_meta();
    let local = Local {
        title: "Roșu intens".to_string(),
        about: "Un pianist de jazz…".to_string(),
    };
    apply(&mut meta, &local);
    assert_eq!(shown_title(Some(&meta), "Deep Red"), "Roșu intens");
    assert_eq!(meta.about, "Un pianist de jazz…");
    assert_eq!(meta.credit.as_deref(), Some("Cinemeta · TMDB"));
}
