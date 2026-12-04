//! Cursa scurtă dintre primii candidați (PLAN.md, secțiunea 4c, pasul 4): toți
//! pornesc deodată, iar câștigă primul care descarcă bufferul de pornire (o parte
//! din fișier, `race_runner.rs`). Așa „Redă” nu rămâne agățat de un torrent cu
//! seederi raportați, dar morți. După cel mult `RACE_TIME`, câștigă cel care a
//! adus cea mai mare parte din fișierul lui (la egalitate, cel mai bun după scor,
//! adică primul din listă), dacă măcar unul a adus ceva (vezi `GIVE_UP`). Cei care pierd se eliberează
//! imediat, ca orice film închis: pauză, cu ce s-a descărcat păstrat în cache.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use futures::channel::{mpsc, oneshot};

use crate::add::{Opened, Pick, open};
use crate::engine::Engine;
use crate::race_end::{Lap, anyone_gained, finish, winner};
use crate::race_runner::Runner;
use crate::seed::release;
use crate::shared::Shared;
use crate::starting::best_share;

/// Cât durează cursa cel mult, după ce a pornit primul candidat.
pub const RACE_TIME: Duration = Duration::from_secs(5);
/// Dacă după `RACE_TIME` niciun candidat n-a adus nimic, cursa continuă: altfel
/// ar câștiga la noroc unul fără peeri, iar ceilalți ar fi opriți tocmai când
/// poate unul pornea. După atâta timp însă alegem după scor, ca playerul să nu
/// aștepte la nesfârșit o cursă.
const GIVE_UP: Duration = Duration::from_secs(30);
const POLL: Duration = Duration::from_millis(250);

/// Câștigătorul (`index` e locul lui în lista dată) și ce s-a văzut la fiecare.
pub struct Won {
    pub index: usize,
    pub opened: Opened,
    pub measured: Vec<Measured>,
}

/// Viteza văzută la un candidat în timpul cursei, pentru `source_stats`.
pub struct Measured {
    pub index: usize,
    pub info_hash: String,
    pub bytes_per_s: f64,
    pub peers: u32,
}

impl Engine {
    /// Pornește cursa între `sources` (link și fișier, cel mai bun primul). Ca la
    /// `open`, câștigătorul primit cere un `release` la ieșirea din player.
    pub fn race(&self, sources: Vec<(String, Pick)>) -> oneshot::Receiver<anyhow::Result<Won>> {
        let (answer, receiver) = oneshot::channel();
        let shared = self.shared.clone();
        self.runtime.spawn(async move {
            let won = run(shared.clone(), sources).await;
            // Nimeni nu mai ascultă (s-a ieșit din player): nici câștigătorul nu rămâne pornit.
            if let Err(Ok(won)) = answer.send(won) {
                release(shared, won.opened.info_hash).await;
            }
        });
        receiver
    }
}

async fn run(shared: Shared, sources: Vec<(String, Pick)>) -> anyhow::Result<Won> {
    let total = sources.len();
    let (sender, mut arrivals) = mpsc::unbounded();
    for (index, (source, pick)) in sources.into_iter().enumerate() {
        let (shared, sender) = (shared.clone(), sender.clone());
        tokio::spawn(async move {
            let opened = open(&shared, &source, &pick).await;
            let _ = sender.unbounded_send((index, opened));
        });
    }
    let mut runners = Vec::new();
    let mut failed = 0;
    let mut last_error = anyhow::anyhow!("niciun candidat în cursă");
    let started = Instant::now();
    let mut polls = 0;
    // O cursă nouă pornește de la zero, nu de unde a rămas filmul de dinainte.
    shared.starting.store(0, Ordering::Relaxed);
    loop {
        while let Ok((index, opened)) = arrivals.try_recv() {
            match opened {
                Ok(opened) => {
                    let after = started.elapsed().as_secs_f64();
                    eprintln!("noctura-torrent: candidatul {index} a pornit după {after:.1} s");
                    runners.push(Runner::new(&shared, index, opened));
                }
                Err(error) => {
                    eprintln!("noctura-torrent: candidatul {index} n-a pornit: {error:#}");
                    failed += 1;
                    last_error = error;
                }
            }
        }
        let mut laps = Vec::new();
        for runner in &runners {
            laps.push(runner.lap(&shared));
        }
        shared.starting.store(best_share(&laps), Ordering::Relaxed);
        polls += 1;
        if polls % 4 == 0 {
            report(&laps, started);
        }
        let waited = started.elapsed();
        let timed_out = waited >= RACE_TIME && (anyone_gained(&laps) || waited >= GIVE_UP);
        if let Some(position) = winner(&laps, timed_out) {
            return Ok(finish(&shared, runners, position, arrivals));
        }
        if failed == total {
            return Err(last_error);
        }
        tokio::time::sleep(POLL).await;
    }
}

/// Un rând pe secundă în jurnal: cât a adus fiecare candidat până acum.
fn report(laps: &[Lap], started: Instant) {
    let mut line = format!(
        "noctura-torrent: cursa la {:.0} s:",
        started.elapsed().as_secs_f64()
    );
    for lap in laps {
        line += &format!(" [{}] {:.1} MB", lap.index, lap.gained as f64 / 1e6);
    }
    eprintln!("{line}");
}
