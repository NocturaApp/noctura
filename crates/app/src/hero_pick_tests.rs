//! Alegerea titlului din imaginea mare: ordinea candidaților și ce poză ajunge.

use crate::catalog::{Art, Card, Item, Origin, Shelf, Watched};
use crate::hero_pick::{hero_candidates, hero_picture};
use crate::title_meta::Meta;

fn item(id: &str, art: Art) -> Item {
    Item {
        id: id.to_string().into(),
        name: id.to_string().into(),
        art,
        file: None,
        origin: Origin::Archive,
        stream: None,
        episode: None,
    }
}

fn shelf(name: &str, ids: &[&str], started: bool) -> Shelf {
    let mut cards = Vec::new();
    for id in ids {
        let watched = Watched {
            progress: 0.5,
            position_s: 60.,
            duration_s: 120.,
        };
        cards.push(Card {
            item: item(id, Art::Thumb(id.to_string().into())),
            info: Default::default(),
            watched: started.then_some(watched),
            out_of_cache: false,
            rating: None,
        });
    }
    Shelf {
        name: name.to_string().into(),
        cards,
    }
}

#[test]
fn started_titles_stay_out_and_the_seed_turns_the_list() {
    let shelves = [
        shelf("Continuă vizionarea", &["s1", "s2"], true),
        shelf("Comedii", &["a", "b", "c", "d"], false),
        shelf("Filme mute", &["a", "e"], false),
    ];
    let mut ids = Vec::new();
    for candidate in hero_candidates(&shelves, 0) {
        ids.push(candidate.item.id.to_string());
    }
    assert_eq!(ids, ["a", "b", "c", "e"]);
    assert_eq!(hero_candidates(&shelves, 0)[0].kicker.as_ref(), "COMEDII");
    let turned = hero_candidates(&shelves, 5);
    assert_eq!(turned[0].item.id.as_ref(), "b");
}

#[test]
fn only_a_big_picture_makes_the_hero() {
    let thumb = item("x", Art::Thumb("x".into()));
    assert_eq!(hero_picture(&thumb, None), None);
    let meta = Meta {
        background: Some("https://exemplu/fundal.jpg".into()),
        ..Meta::default()
    };
    let wanted = Art::Poster("https://exemplu/fundal.jpg".into());
    assert_eq!(hero_picture(&thumb, Some(&meta)), Some(wanted));
    let ours = item("Sintel", Art::Asset("sintel".into()));
    assert_eq!(hero_picture(&ours, None), Some(Art::Asset("sintel".into())));
}
