//! Cererile către Noctura Server pentru sincronizare: logarea (`/addon/login`), apoi
//! `POST /api/sync` cu schimbările noastre și `GET /api/sync?since=N` pentru ale
//! celorlalte dispozitive. Serverul răspunde doar în casă și pe Tailscale, deci
//! cererile pleacă direct, nu prin VPN-ul sau proxy-ul din Confidențialitate: prin
//! ele n-ar ajunge la o adresă din casă. Nu pleacă nimic spre internet.

use std::time::Duration;

use anyhow::{Context, Result, bail};
use reqwest::{Client, StatusCode, Url};
use serde::Deserialize;
use serde_json::json;

use crate::sync_state::SyncItem;
use crate::web::{CONNECT_TIMEOUT, USER_AGENT};

/// Serverul e în casă: dacă tace atâta, nu e pornit.
const TIMEOUT: Duration = Duration::from_secs(15);

/// Ce poate ieși dintr-o cerere: sesiunea a expirat (trebuie altă logare) sau altceva
/// (serverul oprit, fără rețea), după care încercăm din nou mai târziu.
pub enum SyncError {
    Expired,
    Failed(anyhow::Error),
}

#[derive(Deserialize)]
pub struct Page {
    pub items: Vec<SyncItem>,
    pub next: i64,
    pub more: bool,
}

pub fn direct_client() -> Result<Client> {
    let client = Client::builder()
        .user_agent(USER_AGENT)
        .timeout(TIMEOUT)
        .connect_timeout(CONNECT_TIMEOUT)
        .no_proxy()
        .build()?;
    Ok(client)
}

/// „192.168.1.5” devine `http://192.168.1.5:8787`, portul serverului de acasă.
pub fn server_address(typed: &str) -> Result<String> {
    let typed = typed.trim().trim_end_matches('/');
    let with_scheme = match typed.contains("://") {
        true => typed.to_string(),
        false => format!("http://{typed}"),
    };
    let mut url = Url::parse(&with_scheme).context("adresa nu e bună")?;
    if url.host_str().is_none_or(str::is_empty) {
        bail!("adresa nu are server");
    }
    if url.port().is_none() && url.scheme() == "http" {
        let _ = url.set_port(Some(noctura_server::PORT));
    }
    Ok(url.as_str().trim_end_matches('/').to_string())
}

/// Sesiunea contului; `Ok(None)` dacă numele sau parola nu se potrivesc.
pub async fn login(
    http: &Client,
    server: &str,
    name: &str,
    password: &str,
) -> Result<Option<String>> {
    #[derive(Deserialize)]
    struct Answer {
        session: String,
    }
    let body = json!({ "name": name, "password": password });
    let response = http
        .post(format!("{server}/addon/login"))
        .json(&body)
        .send()
        .await?;
    if response.status() == StatusCode::UNAUTHORIZED {
        return Ok(None);
    }
    let answer: Answer = response.error_for_status()?.json().await?;
    Ok(Some(answer.session))
}

pub async fn push(
    http: &Client,
    server: &str,
    session: &str,
    items: &[SyncItem],
) -> Result<(), SyncError> {
    let body = json!({ "items": items });
    let sent = http
        .post(format!("{server}/api/sync"))
        .bearer_auth(session)
        .json(&body);
    match sent.send().await {
        Ok(response) => checked(response).map(|_| ()),
        Err(error) => Err(SyncError::Failed(error.into())),
    }
}

pub async fn pull(
    http: &Client,
    server: &str,
    session: &str,
    since: i64,
) -> Result<Page, SyncError> {
    let asked = http
        .get(format!("{server}/api/sync?since={since}"))
        .bearer_auth(session);
    let response = match asked.send().await {
        Ok(response) => checked(response)?,
        Err(error) => return Err(SyncError::Failed(error.into())),
    };
    match response.json().await {
        Ok(page) => Ok(page),
        Err(error) => Err(SyncError::Failed(error.into())),
    }
}

fn checked(response: reqwest::Response) -> Result<reqwest::Response, SyncError> {
    match response.status() {
        StatusCode::UNAUTHORIZED => Err(SyncError::Expired),
        status if status.is_success() => Ok(response),
        status => Err(SyncError::Failed(anyhow::anyhow!(
            "serverul a răspuns {status}"
        ))),
    }
}
