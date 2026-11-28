//! Testele pentru `history_shelf.rs`: un film sau un episod dintr-un add-on
//! pornește din nou din „Continuă vizionarea”, cu magnetul și fișierul lui.

use noctura_addons::Play;
use noctura_library::{MediaFile, Progress, Resume};

use crate::catalog::Origin;
use crate::history::STREMIO;
use crate::history_shelf::resume_item;

fn addon_resume(season: Option<i64>, episode: Option<i64>) -> Resume {
    Resume {
        name: "Film".to_string(),
        poster: "https://example.org/poster.jpg".to_string(),
        source: STREMIO.to_string(),
        source_id: "tt0000001".to_string(),
        file: MediaFile {
            infohash: "aa".to_string(),
            file_index: 3,
            file_name: "Film.mkv".to_string(),
            magnet: "magnet:?xt=urn:btih:aa".to_string(),
            season,
            episode,
        },
        progress: Progress {
            position_s: 600.,
            duration_s: 6000.,
            finished: false,
        },
    }
}

fn kind_of(origin: &Origin) -> String {
    match origin {
        Origin::Addon { kind } => kind.to_string(),
        Origin::Archive => "archive".to_string(),
    }
}

#[test]
fn an_addon_movie_comes_back_with_its_torrent() {
    let item = resume_item(&addon_resume(None, None)).unwrap();
    assert_eq!(kind_of(&item.origin), "movie");
    assert!(item.episode.is_none());
    let Some(Play::Torrent {
        magnet, file_idx, ..
    }) = item.stream
    else {
        panic!("filmul trebuie să pornească prin torrent");
    };
    assert_eq!(magnet, "magnet:?xt=urn:btih:aa");
    assert_eq!(file_idx, Some(3));
}

#[test]
fn an_addon_episode_stays_an_episode() {
    let item = resume_item(&addon_resume(Some(1), Some(4))).unwrap();
    assert_eq!(kind_of(&item.origin), "series");
    let episode = item.episode.unwrap();
    assert_eq!(episode.stremio_id, "tt0000001:1:4");
}
