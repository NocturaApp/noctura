//! Ce știe playerul despre subtitrări: ce a sosit, ce piste are mpv, care se vede
//! și ce scrie mesajul din mijlocul ecranului. Fără mpv, ca regulile să se poată
//! testa; comenzile către mpv sunt în `player_subs.rs`.

use std::time::Instant;

use crate::lang::{Lang, current, tr};
use crate::subs_fetch::{SubFile, SubOffer};
use crate::subs_lang::lang_label;

/// Ce subtitrări are filmul și care se vede.
#[derive(Default)]
pub struct Subs {
    /// Descărcate, dar încă neadăugate în mpv (filmul nu era deschis).
    pub waiting: Vec<SubFile>,
    /// Limbile găsite, dar nedescărcate încă; vezi `swell_subs_more.rs`.
    pub more: Vec<SubOffer>,
    /// Limba aleasă din `more` care se descarcă acum.
    pub loading: Option<String>,
    /// Numele limbii și pista din mpv.
    pub tracks: Vec<(String, i64)>,
    /// Indexul din `tracks` care se vede; `None` = oprite.
    pub shown: Option<usize>,
    /// Când s-a schimbat alegerea, pentru mesajul din mijlocul ecranului.
    pub hud_at: Option<Instant>,
    /// Dacă subtitrările sunt urcate deasupra comenzilor; vezi `lift_subtitles`.
    pub lifted: bool,
}

impl Subs {
    pub fn sid(&self) -> Option<i64> {
        let index = self.shown?;
        Some(self.tracks.get(index)?.1)
    }

    /// Doar o subtitrare în limba aplicației pornește singură; alta ar acoperi
    /// filmul fără să fi cerut-o cineva.
    pub fn first_shown(&self) -> Option<usize> {
        let (label, _) = self.tracks.first()?;
        match *label == lang_label(app_code()) {
            true => Some(0),
            false => None,
        }
    }

    /// Ce scrie în mesajul din mijlocul ecranului.
    pub fn hud_text(&self) -> String {
        if self.tracks.is_empty() {
            return tr("Nu există subtitrări").to_string();
        }
        match self.shown.and_then(|index| self.tracks.get(index)) {
            Some((label, _)) => label.clone(),
            None => tr("Subtitrări oprite").to_string(),
        }
    }
}

fn app_code() -> &'static str {
    match current() {
        Lang::Ro => "ro",
        Lang::En => "en",
    }
}

/// După „oprite” vine prima pistă, după ultima iar „oprite”.
pub fn next_shown(shown: Option<usize>, count: usize) -> Option<usize> {
    let next = match shown {
        None => 0,
        Some(index) => index + 1,
    };
    match next < count {
        true => Some(next),
        false => None,
    }
}
