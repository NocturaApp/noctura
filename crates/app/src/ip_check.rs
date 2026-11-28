//! Testul de scurgere a IP-ului din fila Confidențialitate: ce adresă vede
//! internetul când Noctura se conectează pe drumul ales (VPN, proxy sau direct).
//! Dacă VPN-ul merge, aici apare adresa VPN-ului; dacă apare adresa de acasă,
//! omul vede singur că ceva nu e în regulă. Întrebăm api.ipify.org, care răspunde
//! doar cu adresa, fără cont și fără să păstreze ceva despre cerere.

use std::net::IpAddr;

use anyhow::{Context, Result};

const ASK: &str = "https://api.ipify.org";

/// Ce știm despre adresă acum.
#[derive(Clone, PartialEq)]
pub enum IpSeen {
    NotYet,
    Asking,
    Seen(String),
    Failed,
}

/// Adresa publică văzută prin `http`, care pleacă deja pe drumul ales (`web.rs`).
pub async fn public_ip(http: &reqwest::Client) -> Result<String> {
    let text = http
        .get(ASK)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    // Doar o adresă adevărată ajunge pe ecran, nu o pagină de eroare a cuiva.
    let ip: IpAddr = text.trim().parse().context("răspunsul nu e o adresă IP")?;
    Ok(ip.to_string())
}
