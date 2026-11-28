//! Teste pentru alegerea automată: gruparea după torrent, ce iese din listă și
//! ordinea după calitate, seederi și viteza de data trecută.

use noctura_addons::Play;

use crate::pick::{Wanted, rank};
use crate::pick_group::{group, key};
use crate::pick_score::quality_points;
use crate::versions::Version;

/// Calitatea cerută în teste, ca la „Automată” pe un ecran obișnuit.
const PREFERRED_QUALITY: u32 = 1080;

fn torrent(addon: &str, label: &str, hash: &str, tracker: &str) -> Version {
    Version {
        addon: addon.to_string(),
        label: label.to_string(),
        play: Play::Torrent {
            magnet: format!("magnet:?xt=urn:btih:{hash}&tr={tracker}"),
            file_idx: Some(0),
            filename: None,
        },
    }
}

fn wanted() -> Wanted {
    Wanted {
        quality: PREFERRED_QUALITY,
        ..Wanted::default()
    }
}

fn labels(list: &[crate::pick_group::Candidate]) -> Vec<String> {
    let mut names = Vec::new();
    for candidate in list {
        names.push(candidate.version.label.clone());
    }
    names
}

#[test]
fn same_hash_from_two_addons_is_one_candidate() {
    let a = torrent("A", "1080p 👤 4", "ABC", "udp%3A%2F%2Fone");
    let b = torrent("B", "1080p 👤 30", "abc", "udp%3A%2F%2Ftwo");
    let list = group(&[a, b]);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].addons, vec!["A", "B"]);
    let Play::Torrent { magnet, .. } = &list[0].version.play else {
        panic!("trebuia să rămână torrent");
    };
    assert!(magnet.contains("tr=udp%3A%2F%2Fone"));
    assert!(magnet.contains("tr=udp%3A%2F%2Ftwo"));
}

#[test]
fn same_hash_other_file_stays_separate() {
    let a = torrent("A", "1080p", "abc", "t");
    let mut b = torrent("A", "1080p", "abc", "t");
    b.play = Play::Torrent {
        magnet: "magnet:?xt=urn:btih:abc".to_string(),
        file_idx: Some(3),
        filename: None,
    };
    assert_eq!(group(&[a, b]).len(), 2);
}

#[test]
fn key_is_hash_and_file() {
    let a = torrent("A", "", "ABCDEF", "t");
    assert_eq!(key(&a.play), "abcdef:0");
    assert_eq!(key(&Play::Url("https://x/y.mp4".into())), "https://x/y.mp4");
}

#[test]
fn preferred_quality_wins_over_more_seeders() {
    let hd = torrent("A", "720p 👤 50", "a1", "t");
    let full = torrent("A", "1080p 👤 10", "a2", "t");
    let list = rank(&[hd, full], &wanted());
    assert_eq!(labels(&list), vec!["1080p 👤 10", "720p 👤 50"]);
}

#[test]
fn seeders_decide_within_the_same_quality() {
    let few = torrent("A", "1080p 👤 2", "a1", "t");
    let many = torrent("A", "1080p 👤 40", "a2", "t");
    let list = rank(&[few, many], &wanted());
    assert_eq!(labels(&list)[0], "1080p 👤 40");
}

#[test]
fn inflated_seeders_are_capped() {
    // 500 și 90.000 de seederi valorează la fel; rămâne ordinea add-on-urilor.
    let honest = torrent("A", "1080p 👤 500", "a1", "t");
    let inflated = torrent("B", "1080p 👤 90000", "a2", "t");
    let list = rank(&[honest, inflated], &wanted());
    assert_eq!(list[0].score, list[1].score);
    assert_eq!(labels(&list)[0], "1080p 👤 500");
}

#[test]
fn a_light_file_with_many_seeders_beats_a_huge_one() {
    // Ca la Inception în Torrentio: remuxul de 24 GB vine primul în listă.
    let huge = torrent("A", "1080p 👤 177 💾 24.25 GB", "a1", "t");
    let middle = torrent("A", "1080p 👤 59 💾 5.7 GB", "a2", "t");
    let light = torrent("A", "1080p 👤 811 💾 1.85 GB", "a3", "t");
    let mut wanted = wanted();
    wanted.minutes = Some(148);
    let list = rank(&[huge, middle, light], &wanted);
    let order = vec![
        "1080p 👤 811 💾 1.85 GB",
        "1080p 👤 59 💾 5.7 GB",
        "1080p 👤 177 💾 24.25 GB",
    ];
    assert_eq!(labels(&list), order);
}

#[test]
fn a_normal_file_keeps_its_quality_step() {
    // Doar un 1080p uriaș și aproape fără seederi pierde în fața unui 720p ușor.
    let hd = torrent("A", "720p 👤 900 💾 700 MB", "a1", "t");
    let full = torrent("A", "1080p 👤 3 💾 4 GB", "a2", "t");
    let huge = torrent("A", "1080p 👤 3 💾 30 GB", "a3", "t");
    let list = rank(&[hd, full, huge], &wanted());
    assert_eq!(labels(&list)[0], "1080p 👤 3 💾 4 GB");
}

#[test]
fn cams_bad_files_and_outside_links_are_dropped() {
    let cam = torrent("A", "1080p HDCAM 👤 99", "a1", "t");
    let exe = torrent("A", "1080p Movie.exe", "a2", "t");
    let outside = Version {
        addon: "A".into(),
        label: "Trailer".into(),
        play: Play::External("https://www.youtube.com/watch?v=x".into()),
    };
    let good = torrent("A", "480p", "a3", "t");
    let list = rank(&[cam, exe, outside, good], &wanted());
    assert_eq!(labels(&list), vec!["480p"]);
}

#[test]
fn a_fake_size_for_the_runtime_is_dropped() {
    let fake = torrent("A", "1080p 💾 12 MB", "a1", "t");
    let real = torrent("A", "720p 💾 1.2 GB", "a2", "t");
    let mut wanted = wanted();
    wanted.minutes = Some(96);
    let list = rank(&[fake, real], &wanted);
    assert_eq!(labels(&list), vec!["720p 💾 1.2 GB"]);
}

#[test]
fn speed_seen_before_breaks_a_tie() {
    let slow = torrent("A", "1080p", "a1", "t");
    let fast = torrent("B", "1080p", "a2", "t");
    let mut wanted = wanted();
    wanted
        .speed_by_source
        .insert("B".into(), 4. * 1024. * 1024.);
    let list = rank(&[slow, fast], &wanted);
    assert_eq!(list[0].addons, vec!["B"]);
}

#[test]
fn speed_bonus_never_beats_a_quality_step() {
    let hd = torrent("A", "720p", "a1", "t");
    let full = torrent("B", "1080p", "a2", "t");
    let mut wanted = wanted();
    wanted
        .speed_by_hash
        .insert("a1".into(), 100. * 1024. * 1024.);
    let list = rank(&[hd, full], &wanted);
    assert_eq!(labels(&list)[0], "1080p");
}

#[test]
fn quality_points_by_distance() {
    assert_eq!(quality_points(Some(1080), 1080), 100);
    assert_eq!(quality_points(Some(720), 1080), 60);
    assert_eq!(quality_points(Some(2160), 1080), 55);
    assert_eq!(quality_points(Some(480), 1080), 30);
    assert_eq!(quality_points(Some(240), 1080), 10);
    assert_eq!(quality_points(None, 1080), 40);
}

#[test]
fn nothing_in_nothing_out() {
    assert!(rank(&[], &wanted()).is_empty());
}

#[test]
fn a_web_copy_goes_before_a_bluray_like_it() {
    let bluray = torrent("A", "1080p BluRay x264 👤 300 💾 2.5 GB", "a1", "t");
    let web = torrent("A", "1080p WEB-DL x264 👤 250 💾 2.6 GB", "a2", "t");
    let list = rank(&[bluray, web], &wanted());
    assert_eq!(list[0].version.label, "1080p WEB-DL x264 👤 250 💾 2.6 GB");
}

#[test]
fn a_russian_dub_goes_after_the_original() {
    let dub = torrent(
        "A",
        "Начало / Inception 1080p Dub 👤 900 💾 2.2 GB 🇷🇺",
        "a1",
        "t",
    );
    let both = torrent(
        "A",
        "Начало / Inception 1080p 👤 50 💾 9 GB 🇬🇧 / 🇷🇺",
        "a2",
        "t",
    );
    let plain = torrent("A", "Inception 720p 👤 20 💾 1 GB", "a3", "t");
    let list = rank(&[dub, both, plain], &wanted());
    assert_eq!(
        list[2].version.label,
        "Начало / Inception 1080p Dub 👤 900 💾 2.2 GB 🇷🇺"
    );
}

#[test]
fn a_dub_in_the_chosen_language_is_fine() {
    let dub = torrent("A", "Film 1080p 👤 900 💾 2 GB 🇪🇸", "a1", "t");
    let plain = torrent("A", "Film 1080p 👤 10 💾 2 GB", "a2", "t");
    let mut wanted = wanted();
    wanted.lang = crate::lang::Lang::Es;
    let list = rank(&[dub, plain], &wanted);
    assert_eq!(list[0].version.label, "Film 1080p 👤 900 💾 2 GB 🇪🇸");
}
