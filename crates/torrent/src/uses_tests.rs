//! Testele pentru torentele în folosință (`uses.rs`): un „Redă” nou anulează
//! seed-ul vechi, iar două porniri rapide cer două închideri.

use crate::uses::Uses;

#[test]
fn a_new_play_cancels_the_old_seed() {
    let mut uses = Uses::default();
    uses.play("a");
    assert!(!uses.stop_playing("a"));
    let ticket = uses.seed("a");
    assert!(uses.still_seeding("a", ticket));
    assert!(uses.is_seeding("a"));
    uses.play("a");
    assert!(!uses.still_seeding("a", ticket));
    assert!(uses.any_playing());
    assert!(uses.is_playing("a") && !uses.is_seeding("a"));
}

#[test]
fn two_quick_plays_need_two_closes() {
    let mut uses = Uses::default();
    uses.play("a");
    uses.play("a");
    assert!(uses.stop_playing("a"));
    assert!(!uses.stop_playing("a"));
    assert!(!uses.any_playing());
    assert!(uses.hashes().is_empty());
}
