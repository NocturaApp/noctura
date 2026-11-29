//! Filmele actorilor preferați (`favorite_actors.rs`), de la Cinemeta: căutarea
//! după nume în catalogul `imdbRating`, singurul care dă la căutare și actorii,
//! genurile și nota (catalogul `top` dă doar titlul și afișul). O cerere pe actor,
//! toate în paralel. Căutarea prinde și titluri care doar conțin numele („Jason
//! Statham Stole My Bike”), așa că rămân doar filmele în care actorul chiar joacă.

use futures::future::join_all;
use noctura_addons::resource_url;

use crate::film::Film;
use crate::rich_catalog::parse_rich;

/// Un actor care nu răspunde lipsește doar el.
pub async fn fetch_actor_films(http: reqwest::Client, names: Vec<String>) -> Vec<Film> {
    let base = crate::cinemeta::addon().base();
    let mut waiting = Vec::new();
    for name in &names {
        waiting.push(fetch_one(&http, &base, name));
    }
    let mut films = Vec::new();
    for (name, found) in names.iter().zip(join_all(waiting).await) {
        match found {
            Ok(found) => films.extend(played_by(name, found)),
            Err(error) => eprintln!("noctura: filmele lui {name} lipsesc: {error:#}"),
        }
    }
    films
}

async fn fetch_one(http: &reqwest::Client, base: &str, name: &str) -> anyhow::Result<Vec<Film>> {
    let extra = vec![("search".to_string(), name.to_string())];
    let url = resource_url(base, "catalog", "movie", "imdbRating", &extra);
    let body = http
        .get(&url)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    parse_rich(&body, "movie")
}

/// Doar filmele în care joacă `name` (cu litere mici, ca în profil).
pub fn played_by(name: &str, films: Vec<Film>) -> Vec<Film> {
    let mut kept = Vec::new();
    for film in films {
        if film.cast.iter().any(|actor| actor.to_lowercase() == name) {
            kept.push(film);
        }
    }
    kept
}
