//! Ordinea rândurilor de pe Acasă și titlurile care nu se repetă.

use std::collections::HashSet;

use crate::catalog::Shelf;
use crate::found_cards::card_of;
use crate::home_order::{Row, ordered};

fn row(name: &str, ids: &[&str], weight: f32) -> Row {
    let cards = ids.iter().map(|id| card_of(id, id, None)).collect();
    Row {
        shelf: Shelf {
            name: name.to_string().into(),
            cards,
        },
        weight,
    }
}

const SIX: [&str; 6] = ["a", "b", "c", "d", "e", "f"];

#[test]
fn a_title_shows_once_and_thin_rows_go() {
    let rows = vec![
        row("Sus", &SIX, 10.),
        row("Jos", &["a", "b", "c", "d", "e", "f", "g"], 0.),
    ];
    let shelves = ordered(rows, 1, &mut HashSet::new());
    // „Jos” ar rămâne cu un singur titlu nou, deci lipsește.
    assert_eq!(shelves.len(), 1);
    assert_eq!(shelves[0].name.as_ref(), "Sus");
}

#[test]
fn the_same_name_shows_once() {
    let rows = vec![
        row("Groază", &SIX, 1.),
        row("Groază", &["g", "h", "i", "j", "k", "l"], 0.),
    ];
    assert_eq!(ordered(rows, 1, &mut HashSet::new()).len(), 1);
}

#[test]
fn luck_changes_the_order_between_launches() {
    let mut orders = HashSet::new();
    for seed in 0..20 {
        let mut rows = Vec::new();
        for (index, name) in ["A", "B", "C", "D"].iter().enumerate() {
            let ids: Vec<String> = SIX.iter().map(|id| format!("{name}{id}{index}")).collect();
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            rows.push(row(name, &ids, 0.));
        }
        let names: Vec<String> = ordered(rows, seed, &mut HashSet::new())
            .iter()
            .map(|shelf| shelf.name.to_string())
            .collect();
        orders.insert(names.join(""));
    }
    assert!(orders.len() > 5);
}
