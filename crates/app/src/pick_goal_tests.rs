//! Teste pentru cele două feluri de a alege (`goal.rs`): aceleași variante 4K,
//! ordonate întâi pentru streaming, apoi pentru cea mai bună imagine.

use noctura_addons::Play;

use crate::goal::Goal;
use crate::pick::{Wanted, rank};
use crate::versions::Version;

fn torrent(label: &str, hash: &str) -> Version {
    Version {
        addon: "A".to_string(),
        label: label.to_string(),
        play: Play::Torrent {
            magnet: format!("magnet:?xt=urn:btih:{hash}"),
            file_idx: Some(0),
            filename: None,
        },
    }
}

fn first(goal: Goal) -> String {
    let versions = [
        torrent("4k WEB-DL 👤 80 💾 8.2 GB", "aaa"),
        torrent("4k BluRay REMUX HDR 👤 40 💾 58 GB", "bbb"),
    ];
    let wanted = Wanted {
        quality: 2160,
        minutes: Some(120),
        goal,
        ..Wanted::default()
    };
    rank(&versions, &wanted)[0].version.label.clone()
}

#[test]
fn streaming_takes_the_light_web_copy() {
    assert!(first(Goal::Streaming).contains("WEB-DL"));
}

#[test]
fn picture_takes_the_remux() {
    assert!(first(Goal::Picture).contains("REMUX"));
}
