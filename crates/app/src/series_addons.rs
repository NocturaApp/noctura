//! Serialele populare din cataloagele add-on-urilor, pentru ecranul Seriale:
//! câte o pagină din cataloagele de seriale, prima la intrare, restul la derulare.
//! Ca la filme (`movies_addons.rs`), Cinemeta intră doar când e pornit un add-on
//! de stream-uri (`browse_list`): el dă titlurile, Torrentio dă sursele.

use gpui::SharedString;
use noctura_addons::{Addon, Preview};

use crate::catalog::{Art, Card, Item, Origin};
use crate::catalog_pages::browse_page;

/// `None` când niciun catalog n-a răspuns; altfel serialele paginii și cât sare
/// pagina următoare (`catalog_pages.rs`).
pub async fn browse_series(
    http: reqwest::Client,
    addons: Vec<Addon>,
    skip: usize,
) -> Option<(Vec<Card>, usize)> {
    let page = browse_page(&http, &addons, "series", skip).await;
    if !page.answered {
        return None;
    }
    let mut cards: Vec<Card> = Vec::new();
    for preview in &page.previews {
        let seen = cards.iter().any(|card| card.item.id == preview.id);
        if !seen && !preview.id.is_empty() && preview.kind == "series" {
            cards.push(series_card(preview));
        }
    }
    Some((cards, page.step))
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
        rating: None,
    }
}
