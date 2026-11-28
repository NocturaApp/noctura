//! Teste pentru sursele care vin cu Noctura: lista are Cinemeta, OpenSubtitles, Subs.ro și definițiile adevărate
//! din `indexers/`, fără rânduri inventate, iar o definiție stricată apare oprită, cu
//! eroarea ei, nu cu un text scris de mână.

use crate::builtin_sources::{builtin_sources, sources_from};

#[test]
fn the_list_is_the_builtin_addons_and_the_real_definitions() {
    let mut names = Vec::new();
    for source in builtin_sources() {
        assert!(source.broken.is_none(), "{} e stricată", source.name);
        names.push(source.name);
    }
    // Definițiile vin în ordinea numelui de fișier (`load_folder`).
    let wanted = [
        "Cinemeta",
        "OpenSubtitles",
        "Subs.ro",
        "Internet Archive (imagini)",
        "Internet Archive",
    ];
    assert_eq!(names, wanted);
}

#[test]
fn a_broken_definition_shows_its_own_error() {
    let folder = std::env::temp_dir().join("noctura-builtin-sources-test");
    let _ = std::fs::create_dir_all(&folder);
    let file = folder.join("stricata.json");
    let _ = std::fs::write(&file, "{\"format\": 1, \"id\": \"x\"}");
    let sources = sources_from(&folder);
    let _ = std::fs::remove_file(&file);
    let _ = std::fs::remove_dir(&folder);
    // Cinemeta, OpenSubtitles, Subs.ro, apoi definiția stricată.
    assert_eq!(sources.len(), 4);
    let broken = &sources[3];
    assert!(!broken.enabled);
    let error = broken.broken.unwrap_or_default();
    assert!(error.contains("stricata.json"), "{error}");
}
