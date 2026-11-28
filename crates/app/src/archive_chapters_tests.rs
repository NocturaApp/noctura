//! Teste pentru capitolele de pe archive.org, cu numele fișierelor din cele două
//! seriale Flash Gordon de acolo: copiile făcute de archive.org nu dublează
//! capitolele, iar un film cu un singur fișier nu devine serial.

use serde_json::{Value, json};

use crate::archive_chapters::chapters;

fn files() -> Vec<Value> {
    vec![
        json!({"name": "Flash Gordon_ E02 - The Tunnel of Terror.mp4", "source": "original", "length": "1195.73"}),
        json!({"name": "Flash Gordon_ E02 - The Tunnel of Terror.ogv", "source": "derivative"}),
        json!({"name": "Flash Gordon_ E01 - The Planet of Peril.mp4", "source": "original", "length": "1175.71"}),
        json!({"name": "Flash Gordon_ E01 - The Planet of Peril.ogv", "source": "derivative"}),
        json!({"name": "Flash Gordon_ E01 - The Planet of Peril.thumbs/a.jpg", "source": "derivative"}),
    ]
}

#[test]
fn chapters_come_from_originals_in_order() {
    let list = chapters(&files());
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].number, 1);
    assert_eq!(list[0].title, "The Planet of Peril");
    assert_eq!(
        list[0].file.as_deref(),
        Some("Flash Gordon_ E01 - The Planet of Peril.mp4")
    );
    assert_eq!(list[0].minutes, Some(20));
    assert_eq!(list[1].title, "The Tunnel of Terror");
}

#[test]
fn without_source_every_video_counts_once() {
    let list = chapters(&[
        json!({"name": "TRIP TO MARS Ch01 New Worlds to Conquer.mp4"}),
        json!({"name": "TRIP TO MARS Ch01 New Worlds to Conquer.ia.mp4"}),
        json!({"name": "TRIP TO MARS Ch02 The Living Dead.mp4"}),
    ]);
    assert_eq!(list.len(), 2);
    assert_eq!(list[1].title, "The Living Dead");
}

#[test]
fn a_single_numbered_file_is_not_a_serial() {
    let list = chapters(&[
        json!({"name": "Movie Part 1.mp4", "source": "original"}),
        json!({"name": "trailer.mp4", "source": "original"}),
    ]);
    assert!(list.is_empty());
}
