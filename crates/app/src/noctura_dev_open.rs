//! Cârlig doar pentru dezvoltare: deschide detaliile unui titlu, așteaptă
//! metadatele și variantele, le pune în jurnal și, la cerere, pornește filmul.
//! Îl folosesc `NOCTURA_SEARCH` + `NOCTURA_OPEN_FIRST` și `NOCTURA_DETAILS`.

use gpui::{AsyncWindowContext, WeakEntity};

use crate::catalog::Item;
use crate::noctura::Noctura;
use crate::noctura_dev::{POLL, TRIES};

/// Deschide detaliile, așteaptă metadatele, le pune în jurnal și, cu `play`, pornește filmul.
pub async fn open_and_play(
    noctura: &WeakEntity<Noctura>,
    item: Item,
    cx: &mut AsyncWindowContext,
    play: bool,
) {
    let opened = noctura.update_in(cx, |noctura, window, cx| {
        noctura.open_details(item, window, cx)
    });
    if opened.is_err() {
        return;
    }
    for _ in 0..TRIES {
        cx.background_executor().timer(POLL).await;
        let loaded = noctura.update(cx, |noctura, _| noctura.log_details());
        match loaded {
            Ok(true) => break,
            Ok(false) => {}
            Err(_) => return,
        }
    }
    // Variantele de la add-on-uri vin după metadate; „Redă” poate depinde de ele.
    for _ in 0..TRIES {
        cx.background_executor().timer(POLL).await;
        match noctura.update(cx, |noctura, _| noctura.log_versions()) {
            Ok(true) => break,
            Ok(false) => {}
            Err(_) => return,
        }
    }
    let _ = noctura.update(cx, |noctura, cx| noctura.toggle_list_from_env(cx));
    if !play {
        return;
    }
    // `NOCTURA_CHOOSE=1` face click pe a doua variantă, ca alegerea manuală (ținută
    // minte pentru titlu) să poată fi verificată; altfel se apasă „Redă”.
    let choose = std::env::var("NOCTURA_CHOOSE").unwrap_or_default();
    let _ = noctura.update_in(cx, |noctura, window, cx| {
        match choose.parse::<usize>() {
            Ok(index) => noctura.play_version(index, window, cx),
            Err(_) => noctura.play_details(window, cx),
        }
        noctura.leave_after_env(window, cx);
    });
}
