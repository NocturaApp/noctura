//! Testele pentru episoadele din nume (`episodes.rs`) și alegerea fișierului
//! dintr-un pachet de sezon (`episode_pick.rs`), cu nume luate din torrente reale.

use crate::episode_pick::pick_episode;
use crate::episodes::{Numbered, episode_in_name, episode_title};
use crate::files::TorrentFile;

fn numbered(season: Option<u32>, episode: u32) -> Option<Numbered> {
    Some(Numbered { season, episode })
}

fn file(index: usize, name: &str, len: u64) -> TorrentFile {
    TorrentFile {
        index,
        name: name.to_string(),
        len,
    }
}

#[test]
fn reads_season_and_episode() {
    assert_eq!(
        episode_in_name("Show.Name.S01E04.1080p.mkv"),
        numbered(Some(1), 4)
    );
    assert_eq!(episode_in_name("show s1e4.mp4"), numbered(Some(1), 4));
    assert_eq!(
        episode_in_name("Show - S02 E10 - Title.mkv"),
        numbered(Some(2), 10)
    );
    assert_eq!(episode_in_name("Show 1x04 Title.avi"), numbered(Some(1), 4));
}

#[test]
fn reads_chapters_and_episodes_without_season() {
    let cases = [
        ("Flash Gordon_ E04 - Battling the Sea Beast.mp4", 4),
        (
            "FLASH GORDON-S TRIP TO MARS Ch01 New Worlds to Conquer.mp4",
            1,
        ),
        ("Dick Tracy Chapter 4.mp4", 4),
        ("Serial - Cap. 4.mkv", 4),
        ("Capitolul 12.mp4", 12),
        ("Show Ep 04.mp4", 4),
        ("Show Episode 4.mp4", 4),
        ("Movie Part 2.mp4", 2),
    ];
    for (name, episode) in cases {
        assert_eq!(episode_in_name(name), numbered(None, episode), "{name}");
    }
}

#[test]
fn ignores_numbers_that_are_not_episodes() {
    assert_eq!(episode_in_name("Movie.1920x1080.mkv"), None);
    assert_eq!(episode_in_name("Big Buck Bunny 1080p.mp4"), None);
    assert_eq!(episode_in_name("Recap 3.mp4"), None);
    assert_eq!(episode_in_name("Watch 5.mp4"), None);
    // Folderul cu „S01” nu e luat drept episod.
    assert_eq!(episode_in_name("Show S01/Show.mkv"), None);
}

#[test]
fn picks_episode_from_season_pack() {
    let files = [
        file(0, "Show S01/Show.S01E01.mkv", 900),
        file(1, "Show S01/Show.S01E04.mkv", 800),
        file(2, "Show S01/Show.S01E04.srt", 1),
        file(3, "Show S02/Show.S02E04.mkv", 700),
    ];
    assert_eq!(pick_episode(&files, 1, 4).map(|f| f.index), Some(1));
    assert_eq!(pick_episode(&files, 2, 4).map(|f| f.index), Some(3));
    assert!(pick_episode(&files, 1, 9).is_none());
}

#[test]
fn chapter_names_match_any_season_and_skip_samples() {
    let files = [
        file(0, "Serial/Chapter 03.mp4", 500),
        file(1, "Serial/Chapter 04.mp4", 600),
        file(2, "Serial/Chapter 04 sample.mp4", 10),
    ];
    assert_eq!(pick_episode(&files, 1, 4).map(|f| f.index), Some(1));
}

#[test]
fn falls_back_to_order_when_names_have_no_numbers() {
    let files = [
        file(0, "Pack/The Planet of Peril.mp4", 500),
        file(1, "Pack/cover.jpg", 5),
        file(2, "Pack/Another Story.mp4", 500),
    ];
    // În ordine alfabetică „Another Story” e primul.
    assert_eq!(pick_episode(&files, 1, 1).map(|f| f.index), Some(2));
    assert_eq!(pick_episode(&files, 1, 2).map(|f| f.index), Some(0));
    assert!(pick_episode(&files, 1, 3).is_none());
}

#[test]
fn title_is_what_follows_the_number() {
    let title = episode_title("Flash Gordon_ E04 - Battling the Sea Beast.mp4");
    assert_eq!(title.as_deref(), Some("Battling the Sea Beast"));
    let title = episode_title("FLASH GORDON-S TRIP TO MARS Ch01 New Worlds to Conquer.mp4");
    assert_eq!(title.as_deref(), Some("New Worlds to Conquer"));
    assert_eq!(episode_title("Dick Tracy Chapter 4.mp4"), None);
    assert_eq!(episode_title("Big Buck Bunny.mp4"), None);
}
