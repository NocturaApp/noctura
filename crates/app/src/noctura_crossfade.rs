//! Trecerea spre player: cât playerul apare estompat (`player_screen.rs`), ecranul
//! de dinainte rămâne desenat dedesubt, ca filmul să apară peste Acasă, nu peste
//! un ecran negru. Fără asta, Acasă dispărea dintr-odată.

use std::time::Duration;

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div};

use crate::noctura::{Noctura, Screen};

/// Puțin peste cele 400 ms ale estompării playerului, ca să nu se vadă capătul.
const CROSSFADE: Duration = Duration::from_millis(450);

impl Noctura {
    /// Ecranul de sub player, doar în primele clipe după ce a pornit.
    pub fn screen_under_player(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.screen != Screen::Player {
            return None;
        }
        let player = self.player.as_ref()?;
        if !player.crossfade || player.opened_at.elapsed() > CROSSFADE {
            return None;
        }
        let under = player.back_to;
        // Cu `visit` de dinainte, animațiile de intrare ale ecranului vechi au
        // aceleași chei ca înainte, deci sunt deja terminate și nu pornesc din nou.
        self.visit -= 1;
        let el = self.screen_element(under, window, cx);
        self.visit += 1;
        Some(el)
    }

    /// Ecranul vechi dedesubt, playerul (care se estompează la intrare) deasupra.
    pub fn crossfade(
        &mut self,
        under: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let player = self.screen_element(Screen::Player, window, cx);
        div()
            .relative()
            .size_full()
            .child(div().absolute().size_full().child(under))
            .child(div().absolute().size_full().child(player))
            .into_any_element()
    }
}
