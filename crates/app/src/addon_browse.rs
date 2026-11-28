//! Ce ține minte browserul de add-on-uri de pe fila „Surse și add-on-uri”:
//! listele aduse (`addon_lists.rs`), care listă e deschisă, câte carduri se văd,
//! căutarea și add-on-ul care se instalează acum.

use gpui::App;
use noctura_addons::Listed;

use crate::addon_lists::AddonLists;
use crate::text_input::TextField;

/// Câte carduri apar la început și la fiecare „Arată încă”.
pub const PAGE: usize = 12;

pub struct AddonBrowse {
    pub lists: AddonLists,
    /// Listele s-au cerut deja în sesiunea asta (se cer o singură dată).
    pub asked: bool,
    pub loading: bool,
    /// Lista comunității e deschisă; altfel cea oficială.
    pub community: bool,
    pub shown: usize,
    pub query: TextField,
    /// Linkul add-on-ului care se instalează acum.
    pub installing: Option<String>,
    /// Linkul și eroarea ultimei instalări care n-a mers.
    pub failed: Option<(String, String)>,
}

impl AddonBrowse {
    pub fn new(cx: &mut App) -> Self {
        AddonBrowse {
            lists: AddonLists::default(),
            asked: false,
            loading: false,
            community: false,
            shown: PAGE,
            query: TextField::new(cx, ""),
            installing: None,
            failed: None,
        }
    }

    /// Lista deschisă, doar cu add-on-urile care se potrivesc căutării (nume sau descriere).
    pub fn visible(&self) -> Vec<&Listed> {
        let list = match self.community {
            true => &self.lists.community,
            false => &self.lists.official,
        };
        let query = self.query.text.trim().to_lowercase();
        let mut found = Vec::new();
        for listed in list {
            let name = listed.manifest.name.to_lowercase();
            let about = listed.manifest.description.to_lowercase();
            if query.is_empty() || name.contains(&query) || about.contains(&query) {
                found.push(listed);
            }
        }
        found
    }
}
