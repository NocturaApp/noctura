//! Poza lată a cardului, luată din fundalul filmului, nu din poster. Cardurile sunt
//! 16:9, iar un poster (300×450) tăiat la 16:9 lasă doar o fâșie de 300×169 din
//! mijloc, mărită pe tot cardul: se vede prea de aproape și neclar. Posterele de la
//! Cinemeta vin de la metahub, care are și fundalul aceluiași titlu, lat și fără
//! text (780×439). Când titlul n-are fundal, rămâne posterul tăiat (`thumbs_wide.rs`).

use crate::thumbs::mark_ready;
use crate::thumbs_fetch::download;
use crate::thumbs_wide::{wide_file, wide_key};

const METAHUB: &str = "https://images.metahub.space";

/// Fundalul titlului al cărui poster e pe metahub:
/// `…/poster/small/tt123/img` devine `…/background/small/tt123/img`.
/// „small” are 780 px, cât un card pe un ecran Retina.
pub fn backdrop_of(poster: &str) -> Option<String> {
    let rest = poster.strip_prefix(METAHUB)?.strip_prefix("/poster/")?;
    let (_size, rest) = rest.split_once('/')?;
    let (id, tail) = rest.split_once('/')?;
    match id.is_empty() || tail != "img" {
        true => None,
        false => Some(format!("{METAHUB}/background/small/{id}/img")),
    }
}

/// Pune fundalul ca poză a cardului pentru posterul `key`; `false` când posterul
/// nu e de pe metahub sau titlul n-are fundal, iar atunci cardul taie posterul.
pub async fn fetch_backdrop(http: &reqwest::Client, key: &str, poster: &str) -> bool {
    let Some(url) = backdrop_of(poster) else {
        return false;
    };
    let wide = wide_file(key);
    if !wide.exists()
        && let Err(error) = download(http, &url, &wide).await
    {
        eprintln!("noctura: titlul n-are fundal pentru card ({url}): {error:#}");
        return false;
    }
    mark_ready(&wide_key(key));
    true
}

#[cfg(test)]
mod tests {
    use super::backdrop_of;

    #[test]
    fn a_metahub_poster_has_a_backdrop_of_the_same_title() {
        assert_eq!(
            backdrop_of("https://images.metahub.space/poster/small/tt0435761/img").as_deref(),
            Some("https://images.metahub.space/background/small/tt0435761/img")
        );
        assert_eq!(
            backdrop_of("https://images.metahub.space/poster/medium/tt0435761/img").as_deref(),
            Some("https://images.metahub.space/background/small/tt0435761/img")
        );
    }

    #[test]
    fn other_posters_keep_their_own_picture() {
        assert_eq!(backdrop_of("https://image.tmdb.org/t/p/w300/abc.jpg"), None);
        assert_eq!(
            backdrop_of("https://images.metahub.space/logo/medium/tt1/img"),
            None
        );
        assert_eq!(backdrop_of(""), None);
    }
}
