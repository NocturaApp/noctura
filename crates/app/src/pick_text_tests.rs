//! Teste pentru citirea textului variantelor și pentru filtre: formele reale
//! de la add-on-uri (Public Domain Movies, stilul Torrentio) și capcanele lor.

use crate::pick_filter::{absurd_size, is_bad_file, is_cam};
use crate::pick_text::{is_web, quality, seeders, size};

const GB: u64 = 1024 * 1024 * 1024;
const MB: u64 = 1024 * 1024;

#[test]
fn quality_from_common_names() {
    assert_eq!(quality("1080p · 💾 1.51 GB"), Some(1080));
    assert_eq!(quality("Movie.1968.720p.BluRay.x264"), Some(720));
    assert_eq!(quality("Torrentio 4K HDR"), Some(2160));
    assert_eq!(quality("1080i broadcast"), Some(1080));
    assert_eq!(quality("Film vechi, copie bună"), None);
}

#[test]
fn quality_ignores_numbers_that_are_not_heights() {
    // „x264” și anul nu sunt calități; „5p” e prea mic ca să fie o înălțime.
    assert_eq!(quality("Movie 1968 x264 5p"), None);
}

#[test]
fn seeders_in_every_form() {
    assert_eq!(seeders("👤 25 💾 2.1 GB"), Some(25));
    assert_eq!(seeders("👤3"), Some(3));
    assert_eq!(seeders("Seeders: 140"), Some(140));
    assert_eq!(seeders("💾 1.51 GB"), None);
}

#[test]
fn size_with_or_without_space() {
    assert_eq!(size("💾 1.51 GB"), Some((1.51 * GB as f64) as u64));
    assert_eq!(size("859.37 MB"), Some((859.37 * MB as f64) as u64));
    assert_eq!(size("mărime 2,5GiB"), Some((2.5 * GB as f64) as u64));
    assert_eq!(size("1080p fără mărime"), None);
}

#[test]
fn cam_and_telesync_are_found() {
    assert!(is_cam("Movie.2024.HDCAM.x264"));
    assert!(is_cam("Movie 2024 TS 720p"));
    assert!(is_cam("Movie.2024.TELESYNC"));
    assert!(!is_cam("Movie.1968.1080p.BluRay.DTS"));
}

#[test]
fn a_ts_file_is_not_a_telesync() {
    assert!(!is_cam("Night.of.the.Living.Dead.1968.ts"));
}

#[test]
fn programs_and_archives_are_bad_files() {
    assert!(is_bad_file("Movie.2024.1080p.exe"));
    assert!(is_bad_file("Movie part1.RAR"));
    assert!(is_bad_file("https://example.org/movie.zip"));
    assert!(!is_bad_file("Movie.1968.mkv"));
}

#[test]
fn absurd_sizes_for_the_runtime() {
    // 10 MB pentru 90 de minute e un fals; 200 GB e imposibil.
    assert!(absurd_size(Some(10 * MB), Some(90)));
    assert!(absurd_size(Some(200 * GB), Some(90)));
    assert!(!absurd_size(Some(GB + GB / 2), Some(96)));
    // Fără durată sau fără mărime nu judecăm.
    assert!(!absurd_size(Some(10 * MB), None));
    assert!(!absurd_size(None, Some(90)));
}

#[test]
fn web_copies_in_every_form() {
    assert!(is_web("Dune.Part.Two.2024.1080p.WEBRip.x264"));
    assert!(is_web("Film 2023 1080p WEB-DL DDP5.1"));
    assert!(is_web("Film.2023.1080p.WEBDL"));
    assert!(is_web("Film 2023 1080p WEB H264"));
    assert!(!is_web("Film 2023 1080p BluRay"));
    assert!(!is_web("The Spider Webs 1080p"));
}
