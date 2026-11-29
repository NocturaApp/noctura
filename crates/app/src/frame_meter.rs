//! Contor de cadre pentru teste, pornit cu `NOCTURA_FRAMES=1`. O dată pe secundă
//! (cât se desenează) scrie câte cadre au fost, cât a durat cel mai lung cadru al
//! nostru (construit, așezat și desenat) și câte au trecut de 8 ms, bugetul unui
//! ecran de 120 Hz. Așa vedem cu cifre, nu din ochi, unde se pierde fluiditatea.

use std::cell::Cell;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use gpui::{Canvas, canvas};

/// Peste atât, un cadru nu mai încape într-un ecran de 120 Hz.
const BUDGET: Duration = Duration::from_millis(8);

static ON: LazyLock<bool> = LazyLock::new(|| std::env::var("NOCTURA_FRAMES").is_ok());

#[derive(Clone, Copy)]
struct Second {
    began: Instant,
    frames: u32,
    slow: u32,
    longest: Duration,
    total: Duration,
    /// Fazele cadrului celui mai lung: construire, așezare, pregătire, desen.
    phases: Phases,
}

/// Când s-a terminat fiecare fază, față de începutul cadrului.
#[derive(Clone, Copy, Default)]
struct Phases {
    built: Duration,
    laid_out: Duration,
    prepainted: Duration,
}

thread_local! {
    static START: Cell<Option<Instant>> = const { Cell::new(None) };
    static PHASES: Cell<Phases> = Cell::new(Phases::default());
    static SECOND: Cell<Option<Second>> = const { Cell::new(None) };
}

/// La începutul lui `render`.
pub fn frame_started() {
    if *ON {
        START.set(Some(Instant::now()));
    }
}

/// La sfârșitul lui `render`: restul cadrului e așezarea și desenul lui GPUI.
pub fn frame_built() {
    if let Some(start) = START.get() {
        PHASES.set(Phases {
            built: start.elapsed(),
            ..Phases::default()
        });
    }
}

/// Primul copil al ferestrei: GPUI îl pregătește imediat după ce a așezat tot și
/// îl desenează imediat după ce a pregătit tot, deci el desparte fazele.
pub fn frame_start_marker() -> Canvas<()> {
    canvas(|_, _, _| laid_out(), |_, _, _, _| prepainted())
}

fn laid_out() {
    if let Some(start) = START.get() {
        let mut phases = PHASES.get();
        phases.laid_out = start.elapsed();
        PHASES.set(phases);
    }
}

fn prepainted() {
    if let Some(start) = START.get() {
        let mut phases = PHASES.get();
        phases.prepainted = start.elapsed();
        PHASES.set(phases);
    }
}

/// Ultimul copil al ferestrei: se desenează după tot restul, deci aici cadrul e gata.
pub fn frame_end_marker() -> Canvas<()> {
    canvas(|_, _, _| {}, |_, _, _, _| frame_done())
}

fn frame_done() {
    let Some(start) = START.take() else {
        return;
    };
    let took = start.elapsed();
    let mut second = SECOND.get().unwrap_or(Second {
        began: start,
        frames: 0,
        slow: 0,
        longest: Duration::ZERO,
        total: Duration::ZERO,
        phases: Phases::default(),
    });
    second.frames += 1;
    second.total += took;
    if took > second.longest {
        second.longest = took;
        second.phases = PHASES.get();
    }
    if took > BUDGET {
        second.slow += 1;
        eprintln!("noctura-cadre: lent {}", phases_text(took, PHASES.get()));
    }
    match second.began.elapsed() >= Duration::from_secs(1) {
        true => {
            report(&second);
            SECOND.set(None);
        }
        false => SECOND.set(Some(second)),
    }
}

fn report(second: &Second) {
    let average = second.total / second.frames.max(1);
    eprintln!(
        "noctura-cadre: {} cadre, în medie {:.1} ms, {} peste 8 ms; cel mai lung {}",
        second.frames,
        ms(average),
        second.slow,
        phases_text(second.longest, second.phases),
    );
}

fn phases_text(took: Duration, p: Phases) -> String {
    format!(
        "{:.1} ms = render {:.1} + așezare {:.1} + pregătire {:.1} + desen {:.1}",
        ms(took),
        ms(p.built),
        ms(p.laid_out.saturating_sub(p.built)),
        ms(p.prepainted.saturating_sub(p.laid_out)),
        ms(took.saturating_sub(p.prepainted)),
    )
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.
}
