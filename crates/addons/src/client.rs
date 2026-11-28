//! Cererile către un add-on, cu clientul HTTP primit de la aplicație. `install`
//! citește și verifică manifestul; restul cer câte o resursă. Un add-on vede id-ul
//! titlului cerut, deci aplicația întreabă doar add-on-urile instalate de om.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::link::{base_of, manifest_url};
use crate::manifest::{Catalog, Manifest};
use crate::meta::{Meta, Preview};
use crate::parse::{parse_catalog, parse_manifest, parse_meta, parse_streams, parse_subtitles};
use crate::path::resource_url;
use crate::stream::Stream;
use crate::subtitles::Subtitle;

/// Un add-on instalat: adresa manifestului și ce scrie în el.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Addon {
    pub link: String,
    pub manifest: Manifest,
}

/// Aduce manifestul de la link (și `stremio://`) și verifică că e un add-on.
pub async fn install(http: &reqwest::Client, link: &str) -> Result<Addon> {
    let link = manifest_url(link)?;
    let body = get(http, &link).await?;
    let manifest = parse_manifest(&body)?;
    Ok(Addon { link, manifest })
}

impl Addon {
    pub fn base(&self) -> String {
        base_of(&self.link)
    }

    pub async fn catalog(
        &self,
        http: &reqwest::Client,
        catalog: &Catalog,
        extra: &[(String, String)],
    ) -> Result<Vec<Preview>> {
        let url = resource_url(&self.base(), "catalog", &catalog.kind, &catalog.id, extra);
        parse_catalog(&get(http, &url).await?)
    }

    pub async fn search(
        &self,
        http: &reqwest::Client,
        catalog: &Catalog,
        query: &str,
    ) -> Result<Vec<Preview>> {
        let extra = [("search".to_string(), query.to_string())];
        self.catalog(http, catalog, &extra).await
    }

    pub async fn meta(&self, http: &reqwest::Client, kind: &str, id: &str) -> Result<Meta> {
        let url = resource_url(&self.base(), "meta", kind, id, &[]);
        parse_meta(&get(http, &url).await?)
    }

    pub async fn streams(
        &self,
        http: &reqwest::Client,
        kind: &str,
        id: &str,
    ) -> Result<Vec<Stream>> {
        let url = resource_url(&self.base(), "stream", kind, id, &[]);
        parse_streams(&get(http, &url).await?)
    }

    pub async fn subtitles(
        &self,
        http: &reqwest::Client,
        kind: &str,
        id: &str,
    ) -> Result<Vec<Subtitle>> {
        let url = resource_url(&self.base(), "subtitles", kind, id, &[]);
        parse_subtitles(&get(http, &url).await?)
    }
}

async fn get(http: &reqwest::Client, url: &str) -> Result<String> {
    let response = http
        .get(url)
        .send()
        .await
        .with_context(|| format!("add-on-ul nu răspunde ({url})"))?;
    let response = response
        .error_for_status()
        .with_context(|| format!("add-on-ul a răspuns cu o eroare ({url})"))?;
    Ok(response.text().await?)
}
