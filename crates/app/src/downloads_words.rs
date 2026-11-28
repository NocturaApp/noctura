//! Rândul de sub numele unei descărcări din meniu: cât s-a descărcat, cât de
//! repede și ce face acum. Separat de desen, ca textele să poată fi testate.

use noctura_torrent::{Doing, Download};

use crate::lang::{Lang, current, tr};

/// „62% · 4,2 MB/s · în player”, „Gata · trimite altora cu 0,3 MB/s”, „18% · pe pauză”.
pub fn detail(download: &Download) -> String {
    let percent = ((download.done * 100.).round() as u32).min(100).to_string();
    let text = match download.doing {
        Doing::Playing => tr("{p}% · {v} · în player"),
        Doing::Busy => tr("{p}% · {v}"),
        Doing::Seeding => tr("Gata · trimite altora cu {u}"),
        Doing::Paused => tr("{p}% · pe pauză"),
    };
    text.replace("{p}", &percent)
        .replace("{v}", &speed(download.download_mib))
        .replace("{u}", &speed(download.upload_mib))
}

/// „4,2 MB/s”, cu virgulă în română.
fn speed(mib: f64) -> String {
    let text = format!("{mib:.1} MB/s");
    match current() {
        Lang::Ro => text.replace('.', ","),
        Lang::En => text,
    }
}

/// Câte descărcări lucrează acum; cele pe pauză nu se numără.
pub fn active_count(downloads: &[Download]) -> usize {
    let mut count = 0;
    for download in downloads {
        if download.doing != Doing::Paused {
            count += 1;
        }
    }
    count
}
