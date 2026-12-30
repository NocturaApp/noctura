//! Serverul HTTP local din care citește playerul: doar `GET /stream/{infohash}/{fișier}`,
//! pe 127.0.0.1 și un port ales de sistem. API-ul HTTP al lui librqbit nu e pornit:
//! orice pagină deschisă în browser poate trimite cereri spre localhost și ar putea
//! adăuga sau șterge torrente. Aici nu se poate decât citi un film deja ales.

use std::net::Ipv4Addr;
use std::str::FromStr;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, State};
use axum::http::header::{HOST, RANGE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use librqbit::api::TorrentIdOrHash;
use librqbit::dht::Id20;
use librqbit::{ManagedTorrent, Session};
use tokio::net::TcpListener;

use crate::fake::FakeTorrent;
use crate::fake_video::{Fakes, mark};
use crate::guard::Guard;
use crate::http::route_http;
use crate::network::Network;
use crate::source::from_peers;
use crate::webseed::WebSeeds;
use crate::{proxy, reply};

#[derive(Clone)]
struct Server {
    session: Arc<Session>,
    webseeds: WebSeeds,
    fakes: Fakes,
    /// Clientul HTTP pentru sursele web; unul singur, ca să refolosească conexiunile.
    web: reqwest::Client,
    port: u16,
    /// Cu kill switch-ul pornit și VPN-ul căzut, nici sursa web nu se mai citește.
    guard: Guard,
}

/// Pornește serverul pe runtime-ul curent și dă portul ales.
pub async fn start(
    session: Arc<Session>,
    webseeds: WebSeeds,
    fakes: Fakes,
    network: &Network,
    guard: Guard,
) -> anyhow::Result<u16> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let port = listener.local_addr()?.port();
    // Sursa web pleacă pe același drum ca torentele: VPN, proxy sau direct.
    let web = route_http(reqwest::Client::builder(), network)?.build()?;
    let server = Server {
        session,
        webseeds,
        fakes,
        web,
        port,
        guard,
    };
    let app = Router::new()
        .route("/stream/{info_hash}/{file_index}", get(stream))
        .with_state(server);
    tokio::spawn(async move {
        if let Err(error) = axum::serve(listener, app).await {
            eprintln!("noctura-torrent: serverul local s-a oprit: {error}");
        }
    });
    Ok(port)
}

async fn stream(
    State(server): State<Server>,
    Path((info_hash, file_index)): Path<(String, usize)>,
    headers: HeaderMap,
) -> Response {
    if !from_our_player(&headers, server.port) {
        return StatusCode::FORBIDDEN.into_response();
    }
    if server.guard.blocked() {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    let Some(torrent) = find(&server.session, &info_hash, file_index) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let range = headers.get(RANGE).and_then(|value| value.to_str().ok());
    let webseed = server.webseed(&info_hash, file_index);
    let answer = match webseed {
        Some(url) if !from_peers(&torrent, file_index) => {
            eprintln!(
                "noctura-torrent: playerul cere {info_hash}/{file_index} {range:?} de pe web"
            );
            proxy::forward(&server.web, &url, range).await
        }
        _ => {
            eprintln!("noctura-torrent: playerul cere {info_hash}/{file_index} {range:?}");
            reply::file(torrent, file_index, range).await
        }
    };
    match answer {
        Ok(response) => response,
        Err(error) if FakeTorrent::is(&error) => {
            eprintln!("noctura-torrent: {info_hash}: {error}");
            mark(&server.fakes, &info_hash);
            StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response()
        }
        Err(error) => {
            eprintln!("noctura-torrent: nu pot citi {info_hash}/{file_index}: {error:#}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

impl Server {
    fn webseed(&self, info_hash: &str, file_index: usize) -> Option<String> {
        let known = self.webseeds.lock().ok()?;
        known.get(&format!("{info_hash}/{file_index}")).cloned()
    }
}

/// Apărare contra „DNS rebinding”: o pagină web își poate face numele să arate spre
/// 127.0.0.1, dar browserul trimite tot numele ei în `Host`. Playerul trimite adresa exactă.
fn from_our_player(headers: &HeaderMap, port: u16) -> bool {
    let expected = format!("127.0.0.1:{port}");
    match headers.get(HOST) {
        Some(host) => host.as_bytes() == expected.as_bytes(),
        None => false,
    }
}

/// Torrentul, doar dacă fișierul cerut e unul ales pentru redare; altfel o cerere
/// ar putea porni descărcarea oricărui alt fișier din torrent.
fn find(session: &Session, info_hash: &str, file_index: usize) -> Option<Arc<ManagedTorrent>> {
    let hash = Id20::from_str(info_hash).ok()?;
    let torrent = session.get(TorrentIdOrHash::Hash(hash))?;
    let chosen = torrent.only_files()?;
    match chosen.contains(&file_index) {
        true => Some(torrent),
        false => None,
    }
}
