//! Textul de sub fiecare descărcare și bulina cu numărul de pe buton.

use noctura_torrent::{Doing, Download};

use crate::downloads_words::{active_count, detail};

fn download(doing: Doing) -> Download {
    Download {
        info_hash: "abc".into(),
        name: "film.mp4".into(),
        done: 0.624,
        download_mib: 4.25,
        upload_mib: 0.3,
        doing,
    }
}

#[test]
fn each_state_says_what_the_torrent_does() {
    assert_eq!(
        detail(&download(Doing::Playing)),
        "62% · 4,2 MB/s · în player"
    );
    assert_eq!(detail(&download(Doing::Busy)), "62% · 4,2 MB/s");
    assert_eq!(
        detail(&download(Doing::Seeding)),
        "Gata · trimite altora cu 0,3 MB/s"
    );
    assert_eq!(detail(&download(Doing::Paused)), "62% · pe pauză");
}

#[test]
fn paused_torrents_are_not_counted_as_active() {
    let list = [
        download(Doing::Playing),
        download(Doing::Paused),
        download(Doing::Seeding),
    ];
    assert_eq!(active_count(&list), 2);
}
