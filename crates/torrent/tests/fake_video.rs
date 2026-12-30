//! Un program numit „film.mkv”, cap-coadă: torrentul e făcut aici și e deja pe disc,
//! iar cererea trece prin serverul adevărat, ca a playerului. Fără rețea.

use std::path::Path;

use futures::executor::block_on;
use librqbit::spawn_utils::BlockingSpawner;
use librqbit::{CreateTorrentOptions, create_torrent};
use noctura_torrent::{Engine, Network, Pick};

/// Pune fișierul și `.torrent`-ul lui în cache, ca după o descărcare întreagă.
fn put_in_cache(cache: &Path, content: &[u8]) -> String {
    let film = cache.join("film.mkv");
    std::fs::write(&film, content).unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let options = CreateTorrentOptions::default();
    let torrent = runtime
        .block_on(async { create_torrent(&film, options, &BlockingSpawner::new(2)).await })
        .unwrap();
    let hash = torrent.info_hash().as_string();
    let known = cache.join(".pieces");
    std::fs::create_dir_all(&known).unwrap();
    let bytes = torrent.as_bytes().unwrap();
    std::fs::write(known.join(format!("{hash}.torrent")), bytes).unwrap();
    hash
}

/// Codul primit de player și torentele dovedite false după cerere.
fn ask(content: &[u8]) -> (u16, String, Vec<String>) {
    let cache = tempfile::tempdir().unwrap();
    let hash = put_in_cache(cache.path(), content);
    let engine = Engine::start(cache.path().to_path_buf(), &Network::direct()).unwrap();
    let magnet = format!("magnet:?xt=urn:btih:{hash}");
    let opened = block_on(engine.open(&magnet, Pick::Largest(None)))
        .unwrap()
        .unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let answer = runtime.block_on(reqwest::get(&opened.url)).unwrap();
    (answer.status().as_u16(), hash, engine.fakes())
}

#[test]
fn a_program_named_like_a_film_never_reaches_the_player() {
    let mut program = vec![0u8; 100_000];
    program[..2].copy_from_slice(b"MZ");
    let (status, hash, fakes) = ask(&program);
    assert_eq!(status, 415);
    assert_eq!(fakes, vec![hash]);
}

#[test]
fn a_real_film_is_served() {
    let mut film = vec![0u8; 100_000];
    film[..4].copy_from_slice(b"\x1a\x45\xdf\xa3");
    let (status, _, fakes) = ask(&film);
    assert_eq!(status, 200);
    assert!(fakes.is_empty());
}
