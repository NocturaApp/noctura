//! Limba sistemului și titlurile compuse ale rândurilor.

use crate::lang::Lang;
use crate::lang_find::find_text;
use crate::lang_system::lang_of;

#[test]
fn locales_give_the_language() {
    assert_eq!(lang_of("ro-RO"), Lang::Ro);
    assert_eq!(lang_of("pt_BR"), Lang::Pt);
    assert_eq!(lang_of("zh-Hans-CN"), Lang::Zh);
    assert_eq!(lang_of("JA"), Lang::Ja);
    assert_eq!(lang_of("it-IT"), Lang::En);
    assert_eq!(lang_of(""), Lang::En);
}

#[test]
fn row_titles_are_built_from_pieces() {
    let drama = find_text(Lang::En, "Seriale: Dramă");
    assert_eq!(drama.as_deref(), Some("Drama series"));
    let new = find_text(Lang::En, "Noutăți 2026");
    assert_eq!(new.as_deref(), Some("New in 2026"));
    let best = find_text(Lang::En, "Cele mai apreciate: Groază");
    assert_eq!(best.as_deref(), Some("Top rated: Horror"));
    assert_eq!(find_text(Lang::En, "Film noir"), None);
}
