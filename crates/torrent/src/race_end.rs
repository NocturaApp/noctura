//! Sfârșitul cursei (`race.rs`): cine câștigă și ce se face cu ceilalți. Un
//! candidat care pierde e eliberat imediat, iar unul care abia pornește după
//! final e eliberat cum sosește, ca niciun torrent să nu se descarce degeaba.

use futures::StreamExt;
use futures::channel::mpsc::UnboundedReceiver;

use crate::add::Opened;
use crate::race::Won;
use crate::race_runner::Runner;
use crate::seed::release;
use crate::shared::Shared;

/// Ce sosește de la candidații încă în pornire: locul lor și rezultatul.
pub type Arrivals = UnboundedReceiver<(usize, anyhow::Result<Opened>)>;

/// Cum stă un candidat la o verificare: locul lui în listă (0 = cel mai bun după
/// scor), cât a adus, cât are fișierul lui și dacă e gata de pornit.
pub struct Lap {
    pub index: usize,
    pub gained: u64,
    pub len: u64,
    pub ready: bool,
}

impl Lap {
    /// Partea din fișier adusă. E același film, deci partea arată câte secunde de
    /// film a adus fiecare: un fișier de 20 GB cu 8 MB/s e mai lent decât unul de
    /// 2 GB cu 2 MB/s.
    fn share(&self) -> f64 {
        self.gained as f64 / self.len.max(1) as f64
    }
}

/// Locul câștigătorului în `laps`, dacă se știe deja. Întâi contează cine e gata
/// (dintre ei, cel mai bun după scor); după timp, cine a adus cea mai mare parte
/// din fișierul lui.
pub fn winner(laps: &[Lap], timed_out: bool) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (position, lap) in laps.iter().enumerate() {
        let better = match best {
            Some(old) => lap.index < laps[old].index,
            None => true,
        };
        if lap.ready && better {
            best = Some(position);
        }
    }
    if best.is_some() || !timed_out {
        return best;
    }
    for (position, lap) in laps.iter().enumerate() {
        let better = match best {
            Some(old) => {
                let theirs = &laps[old];
                lap.share() > theirs.share()
                    || (lap.share() == theirs.share() && lap.index < theirs.index)
            }
            None => true,
        };
        if better {
            best = Some(position);
        }
    }
    best
}

/// Dacă măcar un candidat a adus ceva din film.
pub fn anyone_gained(laps: &[Lap]) -> bool {
    for lap in laps {
        if lap.gained > 0 {
            return true;
        }
    }
    false
}

/// Oprește pe toți în afară de câștigător și dă rezultatul cursei.
pub fn finish(shared: &Shared, runners: Vec<Runner>, position: usize, arrivals: Arrivals) -> Won {
    let mut measured = Vec::new();
    for runner in &runners {
        measured.push(runner.measure(shared));
    }
    let mut won = None;
    for (at, runner) in runners.into_iter().enumerate() {
        if at == position {
            won = Some(runner);
            continue;
        }
        eprintln!(
            "noctura-torrent: candidatul {} a pierdut cursa",
            runner.index
        );
        tokio::spawn(release(shared.clone(), runner.opened.info_hash));
    }
    tokio::spawn(release_late(shared.clone(), arrivals));
    // `position` vine din `winner`, deci câștigătorul există mereu.
    let won = won.expect("câștigătorul e în listă");
    eprintln!("noctura-torrent: candidatul {} a câștigat cursa", won.index);
    Won {
        index: won.index,
        opened: won.opened,
        measured,
    }
}

/// Cei care pornesc după final nu mai trebuie.
async fn release_late(shared: Shared, mut arrivals: Arrivals) {
    while let Some((index, opened)) = arrivals.next().await {
        if let Ok(opened) = opened {
            eprintln!("noctura-torrent: candidatul {index} a pornit după cursă, îl opresc");
            release(shared.clone(), opened.info_hash).await;
        }
    }
}
