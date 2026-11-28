//! Lista „etichetă: valoare” din dreapta descrierii, din metadatele archive.org:
//! cine a făcut filmul și sub ce licență e. Ce nu se știe nu apare deloc.

use gpui::SharedString;

use crate::archive_meta::License;
use crate::catalog::Details;
use crate::lang::tr;

/// Etichetele sunt textele românești, traduse la desenare cu `tr`.
pub fn details_facts(d: &Details) -> Vec<(&'static str, SharedString)> {
    let mut facts = Vec::new();
    let Some(meta) = &d.meta else {
        return facts;
    };
    if let Some(creator) = &meta.creator {
        facts.push(("Autor", SharedString::from(creator.clone())));
    }
    if let Some(license) = &meta.license {
        facts.push(("Licență", license_text(license)));
    }
    facts
}

fn license_text(license: &License) -> SharedString {
    match license {
        License::PublicDomain => tr("Domeniu public").into(),
        License::Named(name) => name.clone().into(),
    }
}
