//! Ce vede omul când instalarea unui add-on n-a mers: o frază, nu eroarea HTTP.
//! Reîncercările la „429, prea multe cereri” le face deja `noctura_addons`, deci
//! dacă tot primim 429, serverul e chiar ocupat.

use anyhow::Error;
use reqwest::StatusCode;

use crate::lang::tr;

/// Textul de arătat sub add-on când instalarea n-a mers.
pub fn failed_text(error: &Error) -> String {
    match status_of(error) {
        Some(StatusCode::TOO_MANY_REQUESTS) => {
            tr("Add-on-ul primește prea multe cereri acum. Încearcă din nou peste un minut.")
                .to_string()
        }
        Some(_) => tr("Add-on-ul a răspuns cu o eroare. Încearcă din nou mai târziu.").to_string(),
        None => format!("{error:#}"),
    }
}

/// Codul HTTP din eroare, dacă serverul a răspuns cu unul.
fn status_of(error: &Error) -> Option<StatusCode> {
    for cause in error.chain() {
        if let Some(http) = cause.downcast_ref::<reqwest::Error>() {
            return http.status();
        }
    }
    None
}
