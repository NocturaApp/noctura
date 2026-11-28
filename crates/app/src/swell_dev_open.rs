//! Cârlig doar pentru dezvoltare: deschide detaliile unui titlu, așteaptă
//! metadatele și variantele, le pune în jurnal și, la cerere, pornește filmul.
//! Îl folosesc `SWELL_SEARCH` + `SWELL_OPEN_FIRST` și `SWELL_DETAILS`.

use gpui::{AsyncWindowContext, WeakEntity};

use crate::catalog::Item;
use crate::swell::Swell;
use crate::swell_dev::{POLL, TRIES};

/// Deschide detaliile, așteaptă metadatele, le pune în jurnal și, cu `play`, pornește filmul.
pub async fn open_and_play(
    swell: &WeakEntity<Swell>,
    item: Item,
    cx: &mut AsyncWindowContext,
    play: bool,
) {
    let opened = swell.update_in(cx, |swell, window, cx| swell.open_details(item, window, cx));
    if opened.is_err() {
        return;
    }
    for _ in 0..TRIES {
        cx.background_executor().timer(POLL).await;
        let loaded = swell.update(cx, |swell, _| swell.log_details());
        match loaded {
            Ok(true) => break,
            Ok(false) => {}
            Err(_) => return,
        }
    }
    // Variantele de la add-on-uri vin după metadate; „Redă” poate depinde de ele.
    for _ in 0..TRIES {
        cx.background_executor().timer(POLL).await;
        match swell.update(cx, |swell, _| swell.log_versions()) {
            Ok(true) => break,
            Ok(false) => {}
            Err(_) => return,
        }
    }
    let _ = swell.update(cx, |swell, cx| swell.toggle_list_from_env(cx));
    if !play {
        return;
    }
    // `SWELL_CHOOSE=1` face click pe a doua variantă, ca alegerea manuală (ținută
    // minte pentru titlu) să poată fi verificată; altfel se apasă „Redă”.
    let choose = std::env::var("SWELL_CHOOSE").unwrap_or_default();
    let _ = swell.update_in(cx, |swell, window, cx| {
        match choose.parse::<usize>() {
            Ok(index) => swell.play_version(index, window, cx),
            Err(_) => swell.play_details(window, cx),
        }
        swell.leave_after_env(window, cx);
    });
}
