//! Testele pentru seriale: fiecare episod e un fișier cu progresul lui, iar
//! „Continuă vizionarea” arată episodul atins ultimul, cu numărul lui.

use crate::tests::{file, title};
use crate::{Library, MediaFile};

fn episode(index: i64, season: Option<i64>, number: i64) -> MediaFile {
    MediaFile {
        season,
        episode: Some(number),
        ..file("pack", index)
    }
}

#[test]
fn each_episode_keeps_its_own_progress() {
    let library = Library::open_in_memory().unwrap();
    let serial = title("Flash Gordon");
    let third = library.watch(&serial, &episode(2, None, 3)).unwrap();
    let fourth = library.watch(&serial, &episode(3, None, 4)).unwrap();
    library.save_position(third, 1100., 1190.).unwrap();
    library.save_position(fourth, 100., 573.).unwrap();
    let seen = library.episodes_seen("demo", "Flash Gordon").unwrap();
    assert_eq!(seen.len(), 2);
    assert_eq!((seen[0].episode, seen[0].progress.finished), (4, false));
    assert_eq!((seen[1].episode, seen[1].progress.finished), (3, true));
}

#[test]
fn continue_shows_the_last_episode_with_its_file() {
    let library = Library::open_in_memory().unwrap();
    let show = title("Show");
    let first = library.watch(&show, &episode(0, Some(1), 1)).unwrap();
    let second = library.watch(&show, &episode(1, Some(1), 2)).unwrap();
    library.save_position(first, 100., 1200.).unwrap();
    library.save_position(second, 50., 1200.).unwrap();
    let list = library.continue_watching(10).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].file.file_index, 1);
    assert_eq!(
        (list[0].file.season, list[0].file.episode),
        (Some(1), Some(2))
    );
}

#[test]
fn playing_as_a_movie_keeps_the_known_episode() {
    let library = Library::open_in_memory().unwrap();
    let show = title("Show");
    let id = library.watch(&show, &episode(0, Some(1), 4)).unwrap();
    assert_eq!(library.watch(&show, &file("pack", 0)).unwrap(), id);
    library.save_position(id, 10., 100.).unwrap();
    let list = library.continue_watching(10).unwrap();
    assert_eq!(list[0].file.episode, Some(4));
}
