//! Teste pentru „Redă” fără nicio variantă: playerul nu se mai deschide doar ca să
//! spună „alege întâi o variantă”, ci doar după ce căutarea chiar s-a terminat goală.

use crate::catalog::{Art, Item, Origin};
use crate::details::DetailsState;
use crate::details_streams::nothing_to_play;

fn addon_movie() -> DetailsState {
    let item = Item {
        id: "tt0063350".into(),
        name: "Night of the Living Dead".into(),
        art: Art::Poster("https://images.example/notld.jpg".into()),
        file: None,
        origin: Origin::Addon {
            kind: "movie".into(),
        },
        stream: None,
        episode: None,
    };
    DetailsState::new(item)
}

#[test]
fn while_details_or_versions_still_come_play_waits() {
    let mut state = addon_movie();
    assert!(!nothing_to_play(&state));
    state.details.loaded = true;
    state.versions.loading = true;
    assert!(!nothing_to_play(&state));
}

#[test]
fn a_finished_empty_search_has_nothing_to_play() {
    let mut state = addon_movie();
    state.details.loaded = true;
    assert!(nothing_to_play(&state));
}

#[test]
fn an_archive_title_always_has_its_own_source() {
    let mut state = addon_movie();
    state.details.item.origin = Origin::Archive;
    state.details.loaded = true;
    assert!(!nothing_to_play(&state));
}
