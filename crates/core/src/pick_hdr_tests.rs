//! Recunoașterea surselor Dolby Vision fără HDR, pe textele add-on-urilor.

use crate::pick_hdr::{dolby_vision_only, is_hdr};

fn labels(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| text.to_string()).collect()
}

#[test]
fn dolby_vision_alone_is_flagged() {
    assert!(dolby_vision_only(&labels(&[
        "Torrentio\n4k DV",
        "Film.2160p.WEB-DL.DV.mkv"
    ])));
    assert!(dolby_vision_only(&labels(&["Film 2160p DoVi"])));
    assert!(dolby_vision_only(&labels(&["Film 2160p Dolby Vision"])));
}

#[test]
fn dolby_vision_with_hdr_is_fine() {
    assert!(!dolby_vision_only(&labels(&["Torrentio\n4k DV | HDR"])));
    assert!(!dolby_vision_only(&labels(&["Film.2160p.DV.HDR10+.mkv"])));
    assert!(is_hdr(&labels(&["Film.2160p.HDR10.mkv"])));
}

#[test]
fn other_words_are_not_dolby_vision() {
    assert!(!dolby_vision_only(&labels(&["Film.1080p.DVDRip.mkv"])));
    assert!(!dolby_vision_only(&labels(&["Film 1080p BluRay"])));
}
