//! Ce magnet are fișier `.torrent` păstrat și unde stă acesta.

use crate::metainfo::{keep, magnet_hash, magnet_trackers, path, save};
use crate::metainfo_prune::{KEEP, prune};
use crate::pieces::{PIECES, forget};

const HASH: &str = "08ada5a7a6183aae1e09d831df6748d566095a10";

#[test]
fn a_magnet_gives_its_infohash_in_lowercase_hex() {
    let magnet = format!("magnet:?xt=urn:btih:{}&dn=Film", HASH.to_uppercase());
    assert_eq!(magnet_hash(&magnet).as_deref(), Some(HASH));
}

#[test]
fn a_base32_magnet_gives_the_same_hex_infohash() {
    let magnet = "magnet:?xt=urn:btih:BCW2LJ5GDA5K4HQJ3AY56Z2I2VTASWQQ";
    assert_eq!(magnet_hash(magnet).as_deref(), Some(HASH));
}

#[test]
fn a_torrent_link_has_no_kept_metainfo() {
    let link = "https://archive.org/download/film/film_archive.torrent";
    assert_eq!(magnet_hash(link), None);
    assert!(magnet_trackers(link).is_empty());
}

#[test]
fn the_magnet_trackers_are_kept_for_the_add() {
    let magnet = format!(
        "magnet:?xt=urn:btih:{HASH}&tr=udp%3A%2F%2Ftracker.example%3A1337%2Fannounce&tr=udp%3A%2F%2Fother.example%3A6969"
    );
    let trackers = magnet_trackers(&magnet);
    assert_eq!(
        trackers,
        [
            "udp://tracker.example:1337/announce",
            "udp://other.example:6969"
        ]
    );
}

#[test]
fn the_kept_file_sits_next_to_the_pieces_and_goes_with_them() {
    let cache = std::env::temp_dir().join(format!("noctura-metainfo-{}", std::process::id()));
    let kept = path(&cache, HASH);
    assert_eq!(kept, cache.join(PIECES).join(format!("{HASH}.torrent")));
    keep(&cache, HASH, b"d4:infod4:name4:Filmee");
    assert_eq!(std::fs::read(&kept).unwrap(), b"d4:infod4:name4:Filmee");
    // Al doilea „Redă” nu-l rescrie: e același torrent.
    keep(&cache, HASH, b"altceva");
    assert_eq!(std::fs::read(&kept).unwrap(), b"d4:infod4:name4:Filmee");
    // O listă nouă de la peers îl înlocuiește (unul stricat se repară așa).
    save(&cache, HASH, b"d4:infod4:name5:Film2ee");
    assert_eq!(std::fs::read(&kept).unwrap(), b"d4:infod4:name5:Film2ee");
    forget(&cache, HASH);
    assert!(!kept.exists());
    let _ = std::fs::remove_dir_all(&cache);
}

#[test]
fn only_the_newest_kept_files_stay() {
    let cache = std::env::temp_dir().join(format!("noctura-prune-{}", std::process::id()));
    let oldest = format!("{:040x}", 0);
    save(&cache, &oldest, b"d4:infod4:name1:aee");
    let long_ago = std::time::SystemTime::UNIX_EPOCH;
    let file = std::fs::File::options().write(true).open(path(&cache, &oldest)).unwrap();
    file.set_modified(long_ago).unwrap();
    for n in 1..=KEEP {
        save(&cache, &format!("{n:040x}"), b"d4:infod4:name1:aee");
    }
    prune(&cache);
    assert!(!path(&cache, &oldest).exists());
    assert!(path(&cache, &format!("{KEEP:040x}")).exists());
    let _ = std::fs::remove_dir_all(&cache);
}
