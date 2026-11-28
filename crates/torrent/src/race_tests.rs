//! Teste pentru alegerea câștigătorului cursei (`race_end.rs`): cine e gata,
//! cine a adus mai mult și ce face scorul la egalitate.

use crate::race_end::{Lap, anyone_gained, winner};
use crate::race_runner::{BUFFER, start_need};
use crate::warm::TAIL;

fn lap(index: usize, gained: u64, ready: bool) -> Lap {
    Lap {
        index,
        gained,
        len: 1000,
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

#[test]
fn a_race_where_nobody_brought_anything_keeps_going() {
    // `race.rs` nu socotește timpul trecut cât `anyone_gained` e fals.
    assert!(!anyone_gained(&[lap(0, 0, false), lap(1, 0, false)]));
    assert!(anyone_gained(&[lap(0, 0, false), lap(1, 1, false)]));
}

#[test]
fn at_timeout_the_biggest_share_of_the_film_wins() {
    // 30 MB dintr-un fișier de 20 GB sunt mai puțin film decât 10 MB din 2 GB.
    let mut huge = lap(0, 30_000_000, false);
    huge.len = 20_000_000_000;
    let mut light = lap(1, 10_000_000, false);
    light.len = 2_000_000_000;
    assert_eq!(winner(&[huge, light], true), Some(1));
}

#[test]
fn a_big_file_needs_a_bigger_start() {
    assert_eq!(start_need(1_000_000), BUFFER + TAIL);
    assert_eq!(start_need(25_000_000_000), 25_000_000 + TAIL);
}
