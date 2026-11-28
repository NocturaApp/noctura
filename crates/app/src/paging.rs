//! Unde a ajuns răsfoirea cataloagelor pe un ecran (`catalog_pages.rs`): de la ce
//! titlu se cere pagina următoare și dacă se mai poate cere una.

/// Peste atâtea titluri nu mai cerem: un catalog fără sfârșit nu trebuie să țină
/// aplicația ocupată cât timp un filtru de gen lasă grila aproape goală.
const MOST: usize = 2000;

#[derive(Default)]
pub struct Paging {
    /// 0 până sosește prima pagină; atunci nu se cere încă nimic în plus.
    pub skip: usize,
    /// O pagină e pe drum.
    pub busy: bool,
    pub done: bool,
}

impl Paging {
    /// După prima pagină, care a avut `step` titluri.
    pub fn first(step: usize) -> Paging {
        Paging {
            skip: step,
            busy: false,
            done: step == 0,
        }
    }

    /// Se poate cere pagina următoare acum.
    pub fn ready(&self) -> bool {
        self.skip > 0 && !self.busy && !self.done
    }

    /// După o pagină în plus; `fresh` e câte titluri noi a adus.
    pub fn advance(&mut self, step: usize, fresh: usize) {
        self.busy = false;
        self.skip += step;
        self.done = step == 0 || fresh == 0 || self.skip >= MOST;
    }
}
