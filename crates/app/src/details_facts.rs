//! Lista „etichetă: valoare” din dreapta descrierii: regia și distribuția (de la
//! Cinemeta), autorul și licența (de la archive.org). Ce nu se știe nu apare deloc.

use gpui::SharedString;

use crate::catalog::Details;
use crate::lang::tr;
use crate::title_meta::License;

/// Etichetele sunt textele românești, traduse la desenare cu `tr`.
pub fn details_facts(d: &Details) -> Vec<(&'static str, SharedString)> {
    let mut facts = Vec::new();
    let Some(meta) = &d.meta else {
        return facts;
    };
    // Regia de la Cinemeta spune mai mult decât „Autor” (cine a urcat filmul pe archive.org).
    match (&meta.creator, meta.directors.is_empty()) {
        (_, false) => facts.push(("Regie", joined(&meta.directors, 3))),
        (Some(creator), true) => facts.push(("Autor", SharedString::from(creator.clone()))),
        (None, true) => {}
    }
    if !meta.cast.is_empty() {
        facts.push(("Distribuție", joined(&meta.cast, 4)));
    }
    if !meta.episodes.is_empty() {
        facts.push(("Episoade", meta.episodes.len().to_string().into()));
    }
    if let Some(license) = &meta.license {
        facts.push(("Licență", license_text(license)));
    }
    if let Some(credit) = &meta.credit {
        facts.push(("Informații de la", SharedString::from(credit.clone())));
    }
    facts
}

/// Primele `most` nume, despărțite prin virgulă.
fn joined(names: &[String], most: usize) -> SharedString {
    let mut shown = Vec::new();
    for name in names.iter().take(most) {
        shown.push(name.as_str());
    }
    shown.join(", ").into()
}

fn license_text(license: &License) -> SharedString {
    match license {
        License::PublicDomain => tr("Domeniu public").into(),
        License::Named(name) => name.clone().into(),
    }
}
