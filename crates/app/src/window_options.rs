//! Cum arată fereastra principală la deschidere: mărimea, mărimea minimă și bara
//! de titlu. Separat de `main.rs`, ca pornirea să se citească de sus în jos.

use gpui::{
    App, Bounds, Pixels, Size, TitlebarOptions, WindowBounds, WindowOptions, point, px, size,
};

/// Pe macOS bara de titlu e transparentă, ca imaginea mare de pe Acasă să ajungă
/// până sus, ca pe Netflix; butoanele macOS stau în dreptul meniului. Pe Windows și
/// Linux o bară transparentă ar ascunde și butoanele de închis, micșorat și mărit,
/// pe care GPUI nu le desenează, deci acolo rămâne bara obișnuită a sistemului.
pub fn window_options(cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, start_size(), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        // Cât un telefon mic ținut pe orizontală; pe telefon aplicația merge doar așa.
        window_min_size: Some(size(px(640.), px(360.))),
        titlebar: Some(TitlebarOptions {
            title: Some("Noctura".into()),
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(20.), px(30.))),
        }),
        ..Default::default()
    }
}

/// Mărimea ferestrei la pornire. `NOCTURA_WINDOW=844x390` o pornește cât un
/// telefon pe orizontală, ca aspectul lui să poată fi verificat repede.
fn start_size() -> Size<Pixels> {
    let wanted = std::env::var("NOCTURA_WINDOW").unwrap_or_default();
    match wanted.split_once('x') {
        Some((w, h)) => match (w.parse::<f32>(), h.parse::<f32>()) {
            (Ok(w), Ok(h)) => size(px(w), px(h)),
            _ => size(px(1440.), px(900.)),
        },
        None => size(px(1440.), px(900.)),
    }
}
