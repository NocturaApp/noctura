//! Cât spațiu ocupă filmele și cât e liber pe disc, citite de motorul de torrent
//! pe un fir de fundal (`Noctura::refresh_usage`). În modul „până la o limită” apar
//! și bara față de limită și pastilele cu care o schimbi; lângă ele, cât e liber,
//! pentru că limita nu poate depăși 90% din spațiu (PLAN.md, secțiunea 6).

use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, px, rgb};
use noctura_torrent::GB;

use crate::anim::fade_up;
use crate::lang::{Lang, current, tr};
use crate::noctura::Noctura;
use crate::prefs::CacheMode;
use crate::settings_clear_cache::clear_cache_button;
use crate::settings_parts::NOTE;
use crate::settings_usage_limit::{free_line, limit_controls};
use crate::theme::{SURFACE, TEXT_MUTED};

pub fn usage(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let limited = noctura.prefs.cache == CacheMode::Limit;
    let limit = noctura.prefs.cache_limit;
    // Până răspunde motorul (o fracțiune de secundă), cifrele sunt zero.
    let (used, free) = match &noctura.cache_usage {
        Some(usage) => (usage.used, usage.free),
        None => (0, None),
    };
    let amount = match limited {
        true => tr("{folosit} din limita de {limita} GB")
            .replace("{folosit}", &gb(used))
            .replace("{limita}", &limit.to_string()),
        false => gb(used),
    };
    let top = div()
        .flex()
        .justify_between()
        .gap(px(12.))
        .text_size(px(14.))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(tr("Spațiu folosit de filmele din folder")),
        )
        .child(div().text_color(rgb(TEXT_MUTED)).child(amount));
    let note = tr(
        "Ce marchezi cu „Păstrează pe disc” nu se șterge. Istoricul rămâne chiar și după ce fișierele sunt șterse.",
    );
    let mut frame = div()
        .px(px(20.))
        .py(px(18.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .rounded(px(12.))
        .bg(rgb(SURFACE))
        .child(top);
    let shown_limit = match limited {
        true => Some(limit),
        false => None,
    };
    if let Some(free) = free {
        frame = frame.child(free_line(free, used, shown_limit, &noctura.cache_dir.path));
    }
    // Bara și pastilele apar doar unde au sens; la celelalte moduri nu există limită.
    if limited {
        frame = frame.child(fade_up(
            "settings-limit",
            6.,
            limit_controls(used, limit, cx),
        ));
    }
    // Nota în stânga, butonul în dreapta, pe același rând. Fără `flex_1` și
    // `min_w(0)` nota nu se rupe pe rânduri și împinge butonul afară din chenar.
    let bottom = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(13.))
                .text_color(rgb(NOTE))
                .child(note),
        )
        .child(clear_cache_button(cx));
    frame.child(bottom)
}

/// Octeții ca GB cu o zecimală, cu virgulă în română („2,4 GB”).
pub fn gb(bytes: u64) -> String {
    let text = format!("{:.1} GB", bytes as f64 / GB as f64);
    match current() {
        Lang::Ro => text.replace('.', ","),
        Lang::En => text,
    }
}
