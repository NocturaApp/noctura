//! Teste pentru sincronizare fără rețea: coada păstrează doar ultima schimbare a
//! unei chei, o schimbare netrimisă nu e călcată de una mai veche venită de pe
//! server, iar „Lista mea”, gusturile și adresa serverului ies cum trebuie.

use crate::catalog::{Art, Item, Origin};
use crate::my_list_form::from_item;
use crate::sync_body::{list_item, note_item, start_item};
use crate::sync_client::server_address;
use crate::sync_state::SyncState;
use crate::sync_take::{take_list, take_taste};
use crate::taste::{Note, Taste};

fn oz() -> Item {
    Item {
        id: "tt0032138".into(),
        name: "The Wizard of Oz".into(),
        art: Art::Poster("https://images.example/oz.jpg".into()),
        file: None,
        origin: Origin::Addon {
            kind: "movie".into(),
        },
        stream: None,
        episode: None,
    }
}

fn linked() -> SyncState {
    SyncState {
        server: "http://acasa:8787".into(),
        ..SyncState::default()
    }
}

#[test]
fn the_queue_keeps_the_last_change_of_a_key() {
    let mut state = linked();
    state.queue(list_item("tt1", None, 10));
    state.queue(list_item("tt1", None, 20));
    state.queue(list_item("tt2", None, 30));
    assert_eq!(state.pending.len(), 2);
    assert!(state.has_newer(&list_item("tt1", None, 15)));
    assert!(!state.has_newer(&list_item("tt1", None, 25)));
    let sent = state.pending.clone();
    state.queue(list_item("tt2", None, 40));
    state.sent(&sent);
    // Ce s-a schimbat din nou cât era pe drum rămâne de trimis.
    assert_eq!(state.pending.len(), 1);
    assert_eq!(state.pending[0].changed_at, 40);
}

#[test]
fn nothing_is_queued_before_linking() {
    let mut state = SyncState::default();
    state.queue(list_item("tt1", None, 10));
    assert!(state.pending.is_empty());
}

#[test]
fn my_list_follows_the_other_device() {
    let saved = serde_json::to_value(from_item(&oz())).ok();
    let mut list = Vec::new();
    assert!(take_list(
        &mut list,
        &list_item("tt0032138", saved.clone(), 5)
    ));
    assert_eq!(list, vec![oz()]);
    assert!(!take_list(&mut list, &list_item("tt0032138", saved, 6)));
    assert!(take_list(&mut list, &list_item("tt0032138", None, 7)));
    assert!(list.is_empty());
}

#[test]
fn a_note_replaces_ours_but_keeps_what_this_screen_showed() {
    let mut taste = Taste::default();
    taste.played("tt1", "Unu", 100);
    taste.films[0].shown = 4;
    let mut theirs = Note {
        id: "tt1".into(),
        title: "Unu".into(),
        last: 200,
        ..Note::default()
    };
    theirs.listed = true;
    assert!(take_taste(&mut taste, &note_item(&theirs, None, 200_000)));
    assert_eq!(taste.films.len(), 1);
    assert!(taste.films[0].listed);
    assert_eq!(taste.films[0].shown, 4);

    let genres = vec!["Drama".to_string()];
    assert!(take_taste(&mut taste, &start_item(&genres, &[1990], 1)));
    assert_eq!(taste.genres, genres);
    assert_eq!(taste.eras, vec![1990]);
}

#[test]
fn a_typed_address_gets_scheme_and_port() {
    assert_eq!(
        server_address("192.168.1.5").unwrap(),
        "http://192.168.1.5:8787"
    );
    assert_eq!(
        server_address(" http://acasa:9000/ ").unwrap(),
        "http://acasa:9000"
    );
    assert_eq!(
        server_address("https://noctura.example").unwrap(),
        "https://noctura.example"
    );
    assert!(server_address("").is_err());
}
