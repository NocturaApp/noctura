//! Versiunile: care e versiunea aceasta și dacă alta e mai nouă. Separat de
//! `update_check.rs`, ca regula de comparare să se poată testa fără rețea.

/// Versiunea aceasta. `NOCTURA_PRETEND_VERSION=0.1.0` e un cârlig de dezvoltare: așa
/// se poate încerca actualizarea fără să publicăm o versiune nouă.
pub fn current_version() -> String {
    match std::env::var("NOCTURA_PRETEND_VERSION") {
        Ok(version) => version,
        Err(_) => env!("CARGO_PKG_VERSION").to_string(),
    }
}

/// `latest` e mai nouă decât `current`? Se compară pe numere („0.10.0” > „0.9.0”);
/// o etichetă pe care n-o înțelegem nu e niciodată „mai nouă”.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (numbers(latest), numbers(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

fn numbers(version: &str) -> Option<Vec<u32>> {
    let mut parts = Vec::new();
    for part in version.split('.') {
        parts.push(part.parse().ok()?);
    }
    Some(parts)
}
