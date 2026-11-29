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
    /// Din cadrul cel mai lung, cât a luat doar construirea elementelor (`render`).
    built: Duration,
}

thread_local! {
    static START: Cell<Option<Instant>> = const { Cell::new(None) };
    static BUILT: Cell<Duration> = const { Cell::new(Duration::ZERO) };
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
        BUILT.set(start.elapsed());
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
        built: Duration::ZERO,
    });
    second.frames += 1;
    second.total += took;
    if took > second.longest {
        second.longest = took;
        second.built = BUILT.get();
    }
    if took > BUDGET {
        second.slow += 1;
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
        "noctura-cadre: {} cadre, cel mai lung {:.1} ms (din care render {:.1} ms), în medie {:.1} ms, {} peste 8 ms",
        second.frames,
        second.longest.as_secs_f64() * 1000.,
        second.built.as_secs_f64() * 1000.,
        average.as_secs_f64() * 1000.,
        second.slow
    );
}
