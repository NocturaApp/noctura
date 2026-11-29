//! Cum arată fereastra principală la deschidere: mărimea, mărimea minimă și bara
//! de titlu. Separat de `main.rs`, ca pornirea să se citească de sus în jos.
//! Mărimea și „mărită” vin de data trecută (`window_saved.rs`).

use gpui::{
    App, Bounds, Pixels, Size, TitlebarOptions, WindowBounds, WindowOptions, point, px, size,
};

/// Pe macOS bara de titlu e transparentă, ca imaginea mare de pe Acasă să ajungă
/// până sus, ca pe Netflix; butoanele macOS stau în dreptul meniului. Pe Windows și
/// Linux o bară transparentă ar ascunde și butoanele de închis, micșorat și mărit,
/// pe care GPUI nu le desenează, deci acolo rămâne bara obișnuită a sistemului.
pub fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(start_bounds(cx)),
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

/// Fereastra la pornire: ca la închiderea de data trecută, centrată pe ecran.
/// `NOCTURA_WINDOW=844x390` o pornește cât un telefon pe orizontală, ca aspectul
/// lui să poată fi verificat repede; atunci nu contează ce era salvat.
fn start_bounds(cx: &App) -> WindowBounds {
    if let Some(size) = size_from_env() {
        return WindowBounds::Windowed(Bounds::centered(None, size, cx));
    }
    let saved = crate::window_file::load();
    let bounds = Bounds::centered(None, fit_on_screen(saved.size(), cx), cx);
    match saved.maximized {
        true => WindowBounds::Maximized(bounds),
        false => WindowBounds::Windowed(bounds),
    }
}

/// O fereastră salvată pe un monitor mai mare decât cel de acum nu trebuie să iasă din ecran.
fn fit_on_screen(wanted: Size<Pixels>, cx: &App) -> Size<Pixels> {
    let Some(display) = cx.primary_display() else {
        return wanted;
    };
    let screen = display.bounds().size;
    size(
        wanted.width.min(screen.width),
        wanted.height.min(screen.height),
    )
}

fn size_from_env() -> Option<Size<Pixels>> {
    let wanted = std::env::var("NOCTURA_WINDOW").ok()?;
    let (w, h) = wanted.split_once('x')?;
    match (w.parse::<f32>(), h.parse::<f32>()) {
        (Ok(w), Ok(h)) => Some(size(px(w), px(h))),
        _ => None,
    }
}
