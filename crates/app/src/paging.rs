//! Unde a ajuns răsfoirea cataloagelor pe un ecran (`catalog_pages.rs`): de la ce
//! titlu se cere pagina următoare și dacă se mai poate cere una.

use std::time::{Duration, Instant};

/// Peste atâtea titluri nu mai cerem: un catalog fără sfârșit nu trebuie să țină
/// aplicația ocupată cât timp un filtru de gen lasă grila aproape goală.
const MOST: usize = 2000;

/// După o pagină picată (rețeaua lipsea, serverul era ocupat) mai încercăm după
/// atât. Nu imediat: semnul de la capăt ar cere din nou la fiecare desenare.
const RETRY: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Paging {
    /// 0 până sosește prima pagină; atunci nu se cere încă nimic în plus.
    pub skip: usize,
    /// O pagină e pe drum.
    pub busy: bool,
    pub done: bool,
    /// Ultima pagină picată; până trece `RETRY` nu mai cerem.
    pub failed_at: Option<Instant>,
}

impl Paging {
    /// După prima pagină, care a avut `step` titluri.
    pub fn first(step: usize) -> Paging {
        Paging {
            skip: step,
            busy: false,
            done: step == 0,
            failed_at: None,
        }
    }

    /// Se poate cere pagina următoare acum.
    pub fn ready(&self) -> bool {
        let waiting = match self.failed_at {
            Some(when) => when.elapsed() < RETRY,
            None => false,
        };
        self.skip > 0 && !self.busy && !self.done && !waiting
    }

    /// Pagina n-a venit. Lista nu s-a terminat: o cerem din nou peste puțin.
    pub fn failed(&mut self) {
        self.busy = false;
        self.failed_at = Some(Instant::now());
    }

    /// După o pagină în plus; `fresh` e câte titluri noi a adus.
    pub fn advance(&mut self, step: usize, fresh: usize) {
        self.busy = false;
        self.failed_at = None;
        self.skip += step;
        self.done = step == 0 || fresh == 0 || self.skip >= MOST;
    }
}
