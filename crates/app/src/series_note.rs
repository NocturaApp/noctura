//! Ce scrie sub titlul unui episod: „Văzut”, „Rămas 8 min”, „Se caută variante…”
//! sau că încă nu l-ai văzut, cu culoarea și progresul barei din imagine.

use crate::catalog::Watched;
use crate::lang::tr;
use crate::series_chapters::TEXT_FAINT;
use crate::series_show::Show;
use crate::theme::{ACCENT, SAFE};

pub struct Note {
    pub text: String,
    pub color: u32,
    /// Cât s-a văzut, între 0 și 1, pentru bara din imagine.
    pub progress: f32,
}

pub fn note(show: &Show, index: usize) -> Note {
    if show.asking == Some(index) {
        return colored(tr("Se caută variante…"), SAFE, 0.);
    }
    if show.missing == Some(index) {
        return colored(
            tr("Niciun add-on nu are o variantă pentru acest episod."),
            ACCENT,
            0.,
        );
    }
    let Some(progress) = show.episodes().get(index).and_then(|e| show.progress_of(e)) else {
        // La un pachet de capitole se descarcă doar ce vezi; spunem asta.
        let text = match show.chapters() {
            true => tr("Se descarcă doar când ajungi la el"),
            false => tr("Încă nu l-ai văzut"),
        };
        return colored(text, TEXT_FAINT, 0.);
    };
    if progress.finished {
        return colored(tr("Văzut"), TEXT_FAINT, 1.);
    }
    let watched = Watched::from_progress(progress);
    Note {
        text: watched.left_on_card(),
        color: ACCENT,
        progress: watched.progress,
    }
}

fn colored(text: &str, color: u32, progress: f32) -> Note {
    Note {
        text: text.to_string(),
        color,
        progress,
    }
}
