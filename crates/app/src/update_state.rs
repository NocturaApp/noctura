//! Ce știe aplicația despre versiunea nouă: release-ul, dacă se poate instala
//! singură aici și cât a ajuns actualizarea. După asta se desenează pastila din
//! meniul de sus (`top_nav_update.rs`).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::update_check::{Asset, NewRelease};
use crate::update_target::{Target, find_target};

pub struct NewVersion {
    pub release: NewRelease,
    /// Ce se înlocuiește și cu ce fișier; `None`: pastila doar deschide pagina.
    pub install: Option<(Target, Asset)>,
    pub step: UpdateStep,
    /// Octeții descărcați; o descărcare lentă arată altfel decât una blocată.
    pub got: Arc<AtomicU64>,
    /// Cardul cu progresul e deschis (`update_card.rs`); „Continuă în fundal” îl
    /// ascunde, iar pastila de sus îl deschide din nou.
    pub card: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum UpdateStep {
    Ready,
    Downloading,
    /// N-a mers; pastila trimite la pagina release-ului, ca omul s-o ia de mână.
    Failed,
}

impl NewVersion {
    pub fn new(release: NewRelease) -> NewVersion {
        let install = match find_target() {
            Some(target) => release
                .asset(target.asset_name())
                .map(|asset| (target, asset)),
            None => None,
        };
        NewVersion {
            release,
            install,
            step: UpdateStep::Ready,
            got: Arc::new(AtomicU64::new(0)),
            card: false,
        }
    }

    /// Octeții primiți și mărimea fișierului.
    pub fn bytes(&self) -> (u64, u64) {
        let total = match &self.install {
            Some((_, asset)) => asset.size,
            None => 0,
        };
        (self.got.load(Ordering::Relaxed).min(total), total)
    }

    /// Cât s-a descărcat, între 0 și 100.
    pub fn percent(&self) -> u64 {
        let (got, total) = self.bytes();
        got * 100 / total.max(1)
    }
}
