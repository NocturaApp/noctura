//! Căutarea propriu-zisă: completează adresa din definiție, cere pagina și citește
//! rezultatele. Un singur client HTTP pentru toate sursele, ca să refolosim
//! conexiunile și să avem peste tot aceeași limită de timp.

use std::time::Duration;

use anyhow::{Context, Result};

use crate::definition::{Definition, Response};
use crate::result::{self, RawRow, SearchResult};
use crate::{html, json, template};

/// Un nume generic, fără nimic despre utilizator sau sistemul lui.
const USER_AGENT: &str = "Noctura/0.1";

/// O sursă care nu răspunde în atâtea secunde e lăsată deoparte, nu blochează căutarea.
const TIMEOUT: Duration = Duration::from_secs(15);

/// Clientul de căutare; se poate clona ieftin (reqwest ține conexiunile într-un `Arc`).
#[derive(Clone)]
pub struct Searcher {
    http: reqwest::Client,
}

impl Searcher {
    /// Cereri directe; aplicația folosește `with_builder`, cu VPN-ul sau proxy-ul ales.
    pub fn new() -> Result<Searcher> {
        Searcher::with_builder(reqwest::Client::builder())
    }

    /// `builder` vine deja legat de interfața VPN sau de proxy (vezi `route_http` din
    /// noctura-torrent), ca, odată cu torentele, căutarea să nu plece direct.
    pub fn with_builder(builder: reqwest::ClientBuilder) -> Result<Searcher> {
        let http = builder
            .user_agent(USER_AGENT)
            .timeout(TIMEOUT)
            .build()
            .context("nu pot porni clientul HTTP pentru căutare")?;
        Ok(Searcher { http })
    }

    /// O pagină de rezultate din sursa `definition`; paginile încep de la 1.
    pub async fn search(
        &self,
        definition: &Definition,
        query: &str,
        page: u32,
    ) -> Result<Vec<SearchResult>> {
        let url = template::search_url(&definition.url, query, page);
        let body = self
            .fetch(&url)
            .await
            .with_context(|| format!("căutarea în „{}” n-a mers", definition.name))?;
        parse_results(definition, &body, &url)
            .with_context(|| format!("nu pot citi rezultatele de la „{}”", definition.name))
    }

    async fn fetch(&self, url: &str) -> Result<String> {
        let response = self.http.get(url).send().await?.error_for_status()?;
        Ok(response.text().await?)
    }
}

/// Citește un răspuns deja primit, fără rețea: pentru teste și, mai târziu, pentru
/// fuzzing (PLAN.md, secțiunea 5). `search_url` e adresa de la care a venit.
pub fn parse_results(
    definition: &Definition,
    body: &str,
    search_url: &str,
) -> Result<Vec<SearchResult>> {
    let rows: Vec<RawRow> = match definition.response {
        Response::Json => json::rows(body, &definition.results, &definition.fields)?,
        Response::Html => html::rows(
            body,
            &definition.results,
            &definition.fields,
            &definition.id,
        )?,
    };
    let mut results = Vec::new();
    for row in rows {
        if let Some(found) = result::finish(row, definition, search_url) {
            results.push(found);
        }
    }
    Ok(results)
}
