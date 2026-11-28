//! Serialele populare din cataloagele add-on-urilor, pentru ecranul Seriale:
//! prima pagină din fiecare catalog de seriale care se poate răsfoi fără căutare.
//! Ca la filme (`movies_addons.rs`), Cinemeta intră doar când e pornit un add-on
//! de stream-uri (`browse_list`): el dă titlurile, Torrentio dă sursele.

use gpui::SharedString;
use swell_addons::{Addon, Preview};

use crate::catalog::{Art, Card, Item, Origin};

/// Destule cât să umple câteva rânduri ale grilei.
const MOST: usize = 60;

pub async fn browse_series(http: reqwest::Client, addons: Vec<Addon>) -> Vec<Card> {
    let mut cards: Vec<Card> = Vec::new();
    for addon in &addons {
        for catalog in addon.manifest.browse_catalogs("series") {
            match addon.catalog(&http, &catalog, &[]).await {
                Ok(previews) => add_previews(&mut cards, &previews),
                Err(error) => eprintln!("swell: {}: {error:#}", addon.manifest.name),
            }
        }
    }
    cards
}

fn add_previews(cards: &mut Vec<Card>, previews: &[Preview]) {
    for preview in previews {
        let seen = cards.iter().any(|card| card.item.id == preview.id);
        if seen || preview.id.is_empty() || preview.kind != "series" || cards.len() >= MOST {
            continue;
        }
        cards.push(series_card(preview));
    }
}

/// Cardul arată anul de început; fereastra serialului aduce restul din metadate.
fn series_card(preview: &Preview) -> Card {
    let poster = preview.poster.clone().unwrap_or_default();
    let item = Item {
        id: preview.id.clone().into(),
        name: preview.name.clone().into(),
        art: Art::Poster(poster.into()),
        file: None,
        origin: Origin::Addon {
            kind: "series".into(),
        },
        stream: None,
        episode: None,
    };
    let info = match preview.year() {
        Some(year) => SharedString::from(year.to_string()),
        None => SharedString::default(),
    };
    Card {
        item,
        info,
        watched: None,
        out_of_cache: false,
    }
}
