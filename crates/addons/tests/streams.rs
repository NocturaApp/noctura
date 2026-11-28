//! Sursele de redare: torrent, link direct sau doar o trimitere spre alt loc.

use noctura_addons::{Play, parse_streams, parse_subtitles};

fn streams() -> Vec<noctura_addons::Stream> {
    parse_streams(include_str!("fixtures/streams.json")).unwrap()
}

#[test]
fn a_stream_with_a_broken_field_is_skipped() {
    assert_eq!(streams().len(), 6);
}

#[test]
fn info_hash_only_gets_public_trackers() {
    let Some(Play::Torrent {
        magnet,
        file_idx,
        filename,
    }) = streams()[0].play()
    else {
        panic!("primul stream e un torrent");
    };
    assert!(magnet.starts_with("magnet:?xt=urn:btih:11ea02584fa6351956f35671962ab46354d99060"));
    assert!(magnet.contains("&tr=udp%3A%2F%2Ftracker.opentrackr.org"));
    assert_eq!((file_idx, filename), (Some(0), None));
}

#[test]
fn sources_give_the_trackers_and_hints_the_file() {
    let Some(Play::Torrent {
        magnet,
        file_idx,
        filename,
    }) = streams()[1].play()
    else {
        panic!("al doilea stream e un torrent");
    };
    assert!(magnet.contains("&tr=udp%3A%2F%2Ftracker.example.org%3A1337%2Fannounce"));
    assert!(!magnet.contains("opentrackr"));
    assert!(magnet.contains("&dn=Film.S01E04.mkv"));
    assert_eq!(file_idx, Some(3));
    assert_eq!(filename.as_deref(), Some("Film.S01E04.mkv"));
    assert_eq!(streams()[1].label(), "720p · Pachet sezonul 1");
}

#[test]
fn links_play_directly_or_open_elsewhere() {
    let all = streams();
    assert_eq!(
        all[2].play(),
        Some(Play::Url("https://example.org/film.mp4".into()))
    );
    assert_eq!(
        all[3].play(),
        Some(Play::External("https://example.org/watch".into()))
    );
    let youtube = "https://www.youtube.com/watch?v=npxhdRMYHy0".to_string();
    assert_eq!(all[4].play(), Some(Play::External(youtube)));
    assert_eq!(all[5].play(), None);
}

#[test]
fn subtitles_have_language_and_link() {
    let subtitles = parse_subtitles(include_str!("fixtures/subtitles.json")).unwrap();
    assert_eq!(subtitles.len(), 2);
    assert_eq!(subtitles[0].lang, "rum");
    assert_eq!(subtitles[1].id, None);
}
