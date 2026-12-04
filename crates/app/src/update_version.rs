//! Versiunile: care e versiunea aceasta și dacă alta e mai nouă. Separat de
//! `update_check.rs`, ca regula de comparare să se poată testa fără rețea.

/// Versiunea aceasta. `NOCTURA_PRETEND_VERSION=0.1.0` e un cârlig de dezvoltare: așa
/// se poate încerca actualizarea fără să publicăm o versiune nouă.
pub fn current_version() -> String {
    match std::env::var("NOCTURA_PRETEND_VERSION") {
        Ok(version) => version,
        Err(_) => with_build(env!("CARGO_PKG_VERSION"), option_env!("NOCTURA_BUILD")),
    }
}

/// O versiune de test poartă numărul build-ului ca a patra cifră: „0.1.24.57”.
/// `NOCTURA_BUILD` îl pune build.yml la fiecare push pe main; la un tag (versiune
/// stabilă) și pe calculatorul nostru lipsește. Așa „0.1.24.57” e mai nouă decât
/// „0.1.24” și mai veche decât „0.1.25”, fără nicio regulă nouă în `is_newer`.
pub fn with_build(version: &str, build: Option<&str>) -> String {
    match build {
        Some(build) if !build.is_empty() => format!("{version}.{build}"),
        _ => version.to_string(),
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

/// Eticheta e o versiune pe care o înțelegem („0.1.24” sau „0.1.24.57”)?
pub fn is_version(version: &str) -> bool {
    numbers(version).is_some()
}

fn numbers(version: &str) -> Option<Vec<u32>> {
    let mut parts = Vec::new();
    for part in version.split('.') {
        parts.push(part.parse().ok()?);
    }
    Some(parts)
}
