//! Răspunsul cu filmul: tot fișierul (200) sau bucata cerută prin `Range` (206).
//! Citirea merge prin `stream` din librqbit, care descarcă întâi bucățile de lângă
//! poziția citită; un salt în film e o cerere nouă de la acea poziție.

use std::io::SeekFrom;
use std::sync::Arc;

use axum::body::Body;
use axum::http::StatusCode;
use axum::http::header::{ACCEPT_RANGES, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use librqbit::ManagedTorrent;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio_util::io::ReaderStream;

use crate::fake::FakeTorrent;
use crate::fake_video::{HEAD, is_not_film};
use crate::range::{Range, parse};

/// Cât citim deodată din fișier; destul cât să nu fie prea multe apeluri mici.
const CHUNK: usize = 64 * 1024;

pub async fn file(
    torrent: Arc<ManagedTorrent>,
    file_index: usize,
    range: Option<&str>,
) -> anyhow::Result<Response> {
    let kind = content_type(&torrent, file_index);
    let mut film = torrent.stream(file_index).await?;
    let len = film.len();
    let (status, start, end) = match parse(range, len) {
        Range::Whole => (StatusCode::OK, 0, len),
        Range::Part { start, end } => (StatusCode::PARTIAL_CONTENT, start, end),
        Range::Outside => {
            let headers = [(CONTENT_RANGE, format!("bytes */{len}"))];
            return Ok((StatusCode::RANGE_NOT_SATISFIABLE, headers).into_response());
        }
    };
    // Playerul citește mereu întâi începutul, deci un fals nu trece de aici.
    if start == 0 && len >= HEAD as u64 {
        let mut head = [0; HEAD];
        film.read_exact(&mut head).await?;
        if is_not_film(&head) {
            let program = format!("fișierul {file_index} nu e video");
            return Err(FakeTorrent { program }.into());
        }
    }
    film.seek(SeekFrom::Start(start)).await?;
    let body = Body::from_stream(ReaderStream::with_capacity(film.take(end - start), CHUNK));
    let mut response = (status, body).into_response();
    let headers = response.headers_mut();
    headers.insert(ACCEPT_RANGES, "bytes".parse()?);
    headers.insert(CONTENT_TYPE, kind.parse()?);
    headers.insert(CONTENT_LENGTH, (end - start).into());
    if status == StatusCode::PARTIAL_CONTENT {
        headers.insert(
            CONTENT_RANGE,
            format!("bytes {start}-{}/{len}", end - 1).parse()?,
        );
    }
    Ok(response)
}

/// Tipul fișierului după extensie. mpv îl ghicește și singur, dar ffprobe și
/// browserele se uită la el.
fn content_type(torrent: &ManagedTorrent, file_index: usize) -> &'static str {
    let name = torrent.with_metadata(|metadata| match metadata.file_infos.get(file_index) {
        Some(file) => file.relative_filename.to_string_lossy().to_lowercase(),
        None => String::new(),
    });
    let name = name.unwrap_or_default();
    match name.rsplit('.').next() {
        Some("mp4") | Some("m4v") => "video/mp4",
        Some("mkv") => "video/x-matroska",
        Some("webm") => "video/webm",
        Some("ogv") => "video/ogg",
        Some("avi") => "video/x-msvideo",
        Some("mov") => "video/quicktime",
        Some("mpg") | Some("mpeg") => "video/mpeg",
        _ => "application/octet-stream",
    }
}
