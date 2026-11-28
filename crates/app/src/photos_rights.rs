//! Drepturile unui album de poze, scrise scurt sub numele lui. archive.org le dă
//! fie ca adresă de licență (`licenseurl`), fie ca text HTML în `rights`, cum fac
//! colecțiile de muzeu („No known copyright restrictions”).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::archive_meta::text;
use crate::archive_text::{license, strip_html};
use crate::lang::tr;
use crate::title_meta::License;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Rights {
    PublicDomain,
    NoKnownRestrictions,
    /// Un nume scurt de licență, ca „CC0”; nume propriu, nu se traduce.
    Named(String),
}

pub fn rights_of(fields: &Map<String, Value>) -> Option<Rights> {
    if let Some(url) = text(fields, "licenseurl") {
        return match license(&url) {
            License::PublicDomain => Some(Rights::PublicDomain),
            License::Named(name) => Some(Rights::Named(name)),
        };
    }
    let rights = strip_html(&text(fields, "rights")?).to_lowercase();
    if rights.contains("no known copyright") {
        return Some(Rights::NoKnownRestrictions);
    }
    if rights.contains("public domain") {
        return Some(Rights::PublicDomain);
    }
    None
}

pub fn rights_text(rights: &Rights) -> String {
    match rights {
        Rights::PublicDomain => tr("Domeniu public").to_string(),
        Rights::NoKnownRestrictions => tr("Fără restricții de copyright cunoscute").to_string(),
        Rights::Named(name) => name.clone(),
    }
}
