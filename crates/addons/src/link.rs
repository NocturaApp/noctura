//! Linkul unui add-on, cum îl lipește omul: `https://…/manifest.json`, adresa de
//! bază fără `manifest.json` sau `stremio://…/manifest.json` (linkul pe care îl dau
//! paginile add-on-urilor pentru aplicația Stremio). Toate devin aceeași adresă.

use anyhow::{Result, bail};

const MANIFEST: &str = "/manifest.json";

/// Adresa `https://…/manifest.json` a add-on-ului.
pub fn manifest_url(link: &str) -> Result<String> {
    let link = link.trim();
    // `stremio://` e doar o adresă https cu alt început, ca s-o deschidă aplicația.
    let web = match link.strip_prefix("stremio://") {
        Some(rest) => format!("https://{rest}"),
        None => link.to_string(),
    };
    if !web.starts_with("https://") && !web.starts_with("http://") {
        bail!("linkul trebuie să înceapă cu https://, http:// sau stremio://");
    }
    if web.ends_with(MANIFEST) {
        return Ok(web);
    }
    Ok(format!("{}{MANIFEST}", web.trim_end_matches('/')))
}

/// Adresa de bază, de la care pornesc `catalog/`, `meta/`, `stream/`.
pub fn base_of(manifest_url: &str) -> String {
    match manifest_url.strip_suffix(MANIFEST) {
        Some(base) => base.to_string(),
        None => manifest_url.trim_end_matches('/').to_string(),
    }
}
