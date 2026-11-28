//! Listele de add-on-uri din care omul poate alege: cea oficială a Stremio și cea
//! a comunității (stremio-addons.net). Amândouă au aceeași formă, ori o listă, ori
//! `{"addons": [...]}`, cu linkul (`transportUrl`) și manifestul fiecăruia. Listele
//! le scriu alții, deci un element ciudat se sare, nu strică toată lista.

use anyhow::{Result, bail};
use serde::Deserialize;
use serde_json::Value;

use crate::link::base_of;
use crate::manifest::Manifest;

/// Un add-on din listă, încă neinstalat.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Listed {
    #[serde(rename = "transportUrl")]
    pub link: String,
    pub manifest: Manifest,
}

impl Listed {
    /// Pagina unde add-on-ul se configurează și îți dă linkul tău.
    pub fn configure_page(&self) -> String {
        format!("{}/configure", base_of(&self.link))
    }
}

pub fn parse_collection(body: &str) -> Result<Vec<Listed>> {
    let Ok(root) = serde_json::from_str::<Value>(body) else {
        bail!("lista de add-on-uri nu e JSON valid");
    };
    let items = match root {
        Value::Array(items) => items,
        Value::Object(mut fields) => match fields.remove("addons") {
            Some(Value::Array(items)) => items,
            _ => bail!("lista de add-on-uri nu are `addons`"),
        },
        _ => bail!("lista de add-on-uri are altă formă"),
    };
    let mut found = Vec::new();
    for item in items {
        let Ok(listed) = serde_json::from_value::<Listed>(item) else {
            continue;
        };
        let web = listed.link.starts_with("https://") || listed.link.starts_with("http://");
        if web && !listed.manifest.name.trim().is_empty() {
            found.push(listed);
        }
    }
    Ok(found)
}
