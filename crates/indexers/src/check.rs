//! Regulile care leagă câmpurile între ele (PLAN.md, secțiunea 4): fiecare rezultat
//! are nevoie de un link, adresa trebuie să aibă `{query}`, selectorii CSS trebuie să
//! fie valizi. Le verificăm la încărcare, nu la prima căutare, ca autorul definiției
//! să afle imediat ce a greșit.

use anyhow::{Result, bail};

use crate::definition::{Definition, Response};
use crate::html;

pub fn definition(definition: &Definition, file: &str) -> Result<()> {
    id(&definition.id, file)?;
    search_url(&definition.url, file)?;
    link(definition, file)?;
    if definition.response == Response::Html {
        selectors(definition, file)?;
    }
    Ok(())
}

/// ID-ul ajunge în baza de date și în nume de fișiere, deci îl ținem simplu.
fn id(id: &str, file: &str) -> Result<()> {
    for letter in id.chars() {
        if !(letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-') {
            bail!("`id` „{id}” din `{file}` poate avea doar litere mici, cifre și „-”");
        }
    }
    Ok(())
}

/// Doar HTTPS: pe HTTP oricine de pe drum ar vedea ce caută utilizatorul.
fn search_url(url: &str, file: &str) -> Result<()> {
    if !url.starts_with("https://") {
        bail!("`search.url` din `{file}` trebuie să înceapă cu „https://”");
    }
    if !url.contains("{query}") {
        bail!("`search.url` din `{file}` nu conține `{{query}}`, locul textului căutat");
    }
    Ok(())
}

/// Fără magnet, infohash sau .torrent, un rezultat nu se poate reda.
fn link(definition: &Definition, file: &str) -> Result<()> {
    let fields = &definition.fields;
    let has_field =
        fields.magnet.is_some() || fields.infohash.is_some() || fields.torrent.is_some();
    let Some(template) = &definition.torrent else {
        if !has_field {
            bail!(
                "`search.fields` din `{file}` trebuie să aibă `magnet`, `infohash` sau `torrent` \
                 (ori `search.torrent` cu un șablon)"
            );
        }
        return Ok(());
    };
    if !template.starts_with("https://") {
        bail!("`search.torrent` din `{file}` trebuie să înceapă cu „https://”");
    }
    if template.contains("{id}") && fields.id.is_none() {
        bail!("`search.torrent` din `{file}` folosește `{{id}}`, dar `search.fields.id` lipsește");
    }
    Ok(())
}

fn selectors(definition: &Definition, file: &str) -> Result<()> {
    html::selector(&definition.results, "search.results", file)?;
    for (name, spec) in definition.fields.all() {
        html::field_spec(spec, &format!("search.fields.{name}"), file)?;
    }
    Ok(())
}
