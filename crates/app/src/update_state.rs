//! Ce știe aplicația despre versiunea nouă: release-ul, dacă se poate instala
//! singură aici și cât a ajuns actualizarea. După asta se desenează pastila din
//! meniul de sus (`top_nav_update.rs`).

use crate::update_check::{Asset, NewRelease};
use crate::update_target::{Target, find_target};

pub struct NewVersion {
    pub release: NewRelease,
    /// Ce se înlocuiește și cu ce fișier; `None`: pastila doar deschide pagina.
    pub install: Option<(Target, Asset)>,
    pub step: UpdateStep,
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
        }
    }
}
