//! Profilurile venite de pe server și alegerea de la legare: adăugat, schimbat,
//! șters (dar niciodată principalul sau ultimul), unite după nume sau înlocuite.

use crate::sync_profiles::{Taken, gone_item, living, profile_item};
use crate::sync_profiles_take::{merge_by_name, server_profiles_only, take_profile};
use crate::sync_state::{SyncItem, SyncState};
use crate::viewer::{Viewer, Viewers};

fn viewer(id: u32, uid: &str, name: &str, folder: &str) -> Viewer {
    Viewer {
        id,
        uid: uid.into(),
        name: name.into(),
        folder: folder.into(),
        ..Viewer::default()
    }
}

fn here() -> Viewers {
    Viewers {
        list: vec![
            viewer(0, "m", "Eu", ""),
            viewer(1, "a", "Ana", "profiles/1"),
        ],
        current: 0,
    }
}

#[test]
fn a_new_profile_gets_its_own_folder() {
    let mut viewers = here();
    let item = profile_item(&viewer(9, "b", "Bogdan", ""), 5);
    assert_eq!(take_profile(&mut viewers, &item), Taken::Changed);
    let added = &viewers.list[2];
    assert_eq!(
        (added.id, added.name.as_str(), added.folder.as_str()),
        (2, "Bogdan", "profiles/b")
    );
    assert_eq!(take_profile(&mut viewers, &item), Taken::Nothing);
}

#[test]
fn a_change_keeps_id_and_folder() {
    let mut viewers = here();
    let mut ana = viewer(7, "a", "Ana", "");
    ana.pin = "1234".into();
    ana.kids = true;
    assert_eq!(
        take_profile(&mut viewers, &profile_item(&ana, 5)),
        Taken::Changed
    );
    let taken = &viewers.list[1];
    assert_eq!(
        (taken.id, taken.folder.as_str(), taken.pin.as_str()),
        (1, "profiles/1", "1234")
    );
    assert!(taken.kids);
}

#[test]
fn gone_removes_but_never_the_main_or_the_last() {
    let mut viewers = here();
    viewers.current = 1;
    assert_eq!(
        take_profile(&mut viewers, &gone_item("m", 5)),
        Taken::Nothing
    );
    let Taken::Removed(gone) = take_profile(&mut viewers, &gone_item("a", 5)) else {
        panic!("Ana trebuia scoasă");
    };
    assert_eq!(gone.uid, "a");
    assert_eq!(viewers.current, 0);
    let mut alone = Viewers {
        list: vec![viewer(1, "x", "X", "profiles/x")],
        current: 1,
    };
    assert_eq!(take_profile(&mut alone, &gone_item("x", 5)), Taken::Nothing);
}

#[test]
fn merging_by_name_takes_the_server_uid() {
    let mut viewers = here();
    let server = vec![profile_item(&viewer(0, "s1", " ana ", ""), 5)];
    merge_by_name(&mut viewers, &server);
    assert_eq!(viewers.list[1].uid, "s1");
    assert_eq!(viewers.list[0].uid, "m");
}

#[test]
fn server_only_replaces_the_list_and_skips_gone() {
    let items = vec![
        profile_item(&viewer(0, "s1", "Ana", ""), 5),
        gone_item("s2", 5),
    ];
    assert_eq!(living(items.clone()).len(), 1);
    let viewers = server_profiles_only(&living(items)).unwrap();
    assert_eq!(viewers.list.len(), 1);
    assert_eq!(viewers.now().folder, "profiles/s1");
    assert!(server_profiles_only(&[gone_item("s2", 5)]).is_none());
}

#[test]
fn the_inbox_waits_for_its_profile() {
    let mut state = SyncState::default();
    let item = |key: &str, at| SyncItem {
        kind: "list".into(),
        key: key.into(),
        body: serde_json::Value::Null,
        changed_at: at,
    };
    state.keep_for_later(item("a/tt1", 5));
    state.keep_for_later(item("a/tt1", 3));
    state.keep_for_later(item("b/tt1", 4));
    assert_eq!(state.take_inbox("a"), vec![item("a/tt1", 5)]);
    assert_eq!(state.inbox, vec![item("b/tt1", 4)]);
}
