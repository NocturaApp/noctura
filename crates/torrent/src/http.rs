//! Clienții HTTP ai lui Noctura (sursa web a filmului, căutarea, metadatele,
//! miniaturile) pe același drum ca torentele, ca adresa reală să nu scape pe lângă
//! VPN sau proxy. Cu interfață VPN, o conexiune nouă eșuează cât timp interfața
//! lipsește, deci și aici „cade închis”, nu pleacă direct.

use reqwest::{ClientBuilder, Proxy};

use crate::network::{Network, Route};

pub fn route_http(builder: ClientBuilder, network: &Network) -> anyhow::Result<ClientBuilder> {
    match &network.route {
        Route::Direct => Ok(builder),
        Route::Socks5(url) => Ok(builder.proxy(Proxy::all(url.as_str())?)),
        Route::Interface(name) => bind(builder, name),
    }
}

/// reqwest caută interfața la fiecare conexiune nouă, deci o interfață care
/// revine după o cădere e găsită din nou, fără client nou.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn bind(builder: ClientBuilder, name: &str) -> anyhow::Result<ClientBuilder> {
    Ok(builder.interface(name))
}

/// Pe celelalte sisteme nu știm lega conexiunile de o interfață; mai bine fără
/// client decât unul care ar pleca direct.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn bind(_builder: ClientBuilder, name: &str) -> anyhow::Result<ClientBuilder> {
    anyhow::bail!("legarea de interfața {name} nu merge pe acest sistem")
}
