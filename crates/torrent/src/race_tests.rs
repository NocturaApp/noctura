//! Teste pentru alegerea câștigătorului cursei (`race_end.rs`): cine e gata,
//! cine a adus mai mult și ce face scorul la egalitate.

use crate::race_end::{Lap, winner};

fn lap(index: usize, gained: u64, ready: bool) -> Lap {
    Lap {
        index,
        gained,
        ready,
    }
}

#[test]
fn nobody_ready_means_wait() {
    assert_eq!(winner(&[lap(0, 10, false), lap(1, 20, false)], false), None);
    assert_eq!(winner(&[], true), None);
}

#[test]
fn the_first_ready_wins_even_if_worse_by_score() {
    assert_eq!(
        winner(&[lap(0, 10, false), lap(2, 9, true)], false),
        Some(1)
    );
}

#[test]
fn two_ready_at_once_the_better_score_wins() {
    // Au sosit în altă ordine decât scorul: contează scorul.
    assert_eq!(winner(&[lap(2, 9, true), lap(1, 5, true)], false), Some(1));
}

#[test]
fn at_timeout_most_bytes_wins() {
    assert_eq!(
        winner(&[lap(0, 10, false), lap(1, 30, false)], true),
        Some(1)
    );
}

#[test]
fn at_timeout_with_nothing_downloaded_the_best_score_wins() {
    assert_eq!(winner(&[lap(2, 0, false), lap(0, 0, false)], true), Some(1));
}
