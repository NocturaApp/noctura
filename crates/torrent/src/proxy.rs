//! Citește filmul din sursa web a torrentului (vezi `webseed.rs`) și îl trimite
//! playerului ca și cum ar veni din torrent: aceeași bucată cerută prin `Range`,
//! aceleași antete. Datele nu trec prin librqbit, deci nu se verifică pe bucăți și
//! nu rămân în cache; e doar rezerva pentru torrentele fără peers.
//! TODO(PLAN.md, secțiunea 5): cererea trebuie să treacă prin `net/` (VPN sau proxy).

use axum::body::Body;
use axum::http::HeaderMap;
use axum::http::header::{ACCEPT_RANGES, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, RANGE};
use axum::response::{IntoResponse, Response};

pub async fn forward(
    client: &reqwest::Client,
    url: &str,
    range: Option<&str>,
) -> anyhow::Result<Response> {
    let mut request = client.get(url);
    if let Some(range) = range {
        request = request.header(RANGE, range);
    }
    let upstream = request.send().await?.error_for_status()?;
    let mut headers = HeaderMap::new();
    for name in [CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, ACCEPT_RANGES] {
        if let Some(value) = upstream.headers().get(&name) {
            headers.insert(name, value.clone());
        }
    }
    let status = upstream.status();
    let body = Body::from_stream(upstream.bytes_stream());
    Ok((status, headers, body).into_response())
}
