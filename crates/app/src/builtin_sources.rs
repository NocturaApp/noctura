//! Sursele care vin cu Noctura, în „Surse și add-on-uri” și la configurare: Cinemeta
//! (metadatele, vezi `cinemeta.rs`), OpenSubtitles (`opensubtitles.rs`), Subs.ro (`subsro.rs`) și fiecare definiție din `indexers/`, așa cum le
//! citește căutarea. O definiție stricată apare cu eroarea ei adevărată, ca omul să
//! știe ce să repare. Add-on-urile de stream-uri le adaugă omul (PLAN.md, 4b).

use std::path::Path;

use noctura_indexers::{Kind, load_folder};

use crate::cinemeta::NAME;
use crate::prefs::{Prefs, Source};
use crate::settings_source_add::COLORS;
use crate::web::indexers_folder;
use crate::{opensubtitles, subsro};

pub fn builtin_sources() -> Vec<Source> {
    sources_from(&indexers_folder())
}

/// Ca `builtin_sources`, dar din orice folder, ca testele să-și aducă definițiile lor.
pub fn sources_from(folder: &Path) -> Vec<Source> {
    let mut sources = Vec::new();
    let about = "Cataloage și informații despre filme și seriale";
    push(&mut sources, NAME, "ADD-ON STREMIO", about);
    let subtitles = "Subtitrări pentru filme și seriale, în limba ta";
    push(
        &mut sources,
        opensubtitles::NAME,
        "ADD-ON STREMIO",
        subtitles,
    );
    let romanian = "Subtitrări în română, de la subs.ro, cu cheia ta gratuită";
    push(&mut sources, subsro::NAME, "ADD-ON STREMIO", romanian);
    let (definitions, errors) = match load_folder(folder) {
        Ok(loaded) => loaded,
        Err(error) => {
            eprintln!("noctura: nu pot citi sursele din `indexers/`: {error:#}");
            return sources;
        }
    };
    for definition in definitions {
        let about = about_of(&definition.kind);
        // Lista trăiește cât aplicația, ca sursele adăugate (`settings_source_add.rs`).
        push(&mut sources, definition.name.leak(), "SURSĂ JSON", about);
    }
    for error in errors {
        let about = "Definiția are o greșeală și nu se poate folosi.";
        push(&mut sources, "Definiție stricată", "SURSĂ JSON", about);
        if let Some(row) = sources.last_mut() {
            row.enabled = false;
            row.broken = Some(format!("{error:#}").leak());
        }
    }
    sources
}

/// Ce aduce o definiție, după felul ei.
fn about_of(kind: &[Kind]) -> &'static str {
    match (kind.contains(&Kind::Video), kind.contains(&Kind::Photo)) {
        (true, true) => "Filme, seriale și poze",
        (true, false) => "Filme și seriale",
        _ => "Poze",
    }
}

fn push(sources: &mut Vec<Source>, name: &'static str, kind: &'static str, about: &'static str) {
    sources.push(Source {
        name,
        kind,
        about,
        color: COLORS[sources.len() % COLORS.len()],
        enabled: true,
        broken: None,
        link: "",
    });
}

impl Prefs {
    /// Numele surselor oprite, ca să le sară căutarea (`web_search.rs`).
    pub fn sources_off(&self) -> Vec<String> {
        let mut off = Vec::new();
        for source in &self.sources {
            if !source.enabled {
                off.push(source.name.to_string());
            }
        }
        off
    }
}
