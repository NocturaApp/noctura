//! Titlul și descrierea de la TMDB peste metadatele de la Cinemeta, în limba
//! aleasă. Orice nu merge (fără rețea, cheie refuzată, titlu necunoscut) lasă
//! metadatele cum erau, deci TMDB doar adaugă și nu poate strica ce mergea.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::disk_json::{meta_file, read_json, write_json};
use crate::lang::Lang;
use crate::title_meta::Meta;
use crate::tmdb::{Answer, Local, find_local};

/// Cheia a fost refuzată; nu mai întrebăm până la repornire, ca fiecare titlu
/// deschis să nu mai aștepte un răspuns care știm că nu vine.
pub static REFUSED: AtomicBool = AtomicBool::new(false);

/// În engleză rămâne Cinemeta, care e deja în engleză.
pub async fn localize(http: &reqwest::Client, meta: &mut Meta, lang: Lang) {
    if lang == Lang::En || REFUSED.load(Ordering::Relaxed) {
        return;
    }
    let Some(imdb) = meta.stremio_id.clone() else {
        return;
    };
    if !imdb.starts_with("tt") {
        return;
    }
    if let Some(local) = cached_local(http, &imdb, lang).await {
        apply(meta, &local);
    }
}

/// Răspunsul se ține pe disc, câte unul pe titlu și limbă.
pub async fn cached_local(http: &reqwest::Client, imdb: &str, lang: Lang) -> Option<Local> {
    let path = meta_file(&["tmdb", imdb, lang.code()]);
    if let Some(local) = read_json::<Local>(&path) {
        return Some(local);
    }
    match find_local(http, imdb, tmdb_language(lang)).await {
        Ok(Answer::Text(local)) => {
            if let Err(error) = write_json(&path, &local) {
                eprintln!("noctura: nu pot salva traducerea TMDB: {error:#}");
            }
            Some(local)
        }
        Ok(Answer::KeyRefused) => {
            eprintln!("noctura: TMDB refuză cheia; rămânem la Cinemeta");
            REFUSED.store(true, Ordering::Relaxed);
            None
        }
        Err(error) => {
            eprintln!("noctura: TMDB nu răspunde pentru {imdb}: {error:#}");
            None
        }
    }
}

pub fn apply(meta: &mut Meta, local: &Local) {
    let mut used = false;
    if !local.title.trim().is_empty() {
        meta.local_title = Some(local.title.trim().to_string());
        used = true;
    }
    if !local.about.trim().is_empty() {
        meta.about = local.about.trim().to_string();
        used = true;
    }
    if used {
        let credit = meta.credit.clone().unwrap_or_default();
        meta.credit = Some(
            format!("{credit} · TMDB")
                .trim_start_matches(" · ")
                .to_string(),
        );
    }
}

/// Limba cu țara în care o vorbesc cei mai mulți (spaniola din Mexic, portugheza
/// din Brazilia), ca traducerea aplicației.
fn tmdb_language(lang: Lang) -> &'static str {
    match lang {
        Lang::Ro => "ro-RO",
        Lang::En => "en-US",
        Lang::Zh => "zh-CN",
        Lang::Hi => "hi-IN",
        Lang::Es => "es-MX",
        Lang::Ar => "ar-SA",
        Lang::Fr => "fr-FR",
        Lang::Bn => "bn-BD",
        Lang::Pt => "pt-BR",
        Lang::Ru => "ru-RU",
        Lang::Id => "id-ID",
        Lang::Ur => "ur-PK",
        Lang::De => "de-DE",
        Lang::Ja => "ja-JP",
    }
}
