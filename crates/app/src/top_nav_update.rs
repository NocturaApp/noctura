//! Pastila din meniul de sus, cât timp pe GitHub e o versiune mai nouă decât
//! aceasta (`noctura_update.rs`). Unde aplicația se poate înlocui singură
//! (`update_target.rs`), click o actualizează (`noctura_update_install.rs`) și
//! deschide cardul cu progresul (`update_card.rs`); în rest, sau după o
//! actualizare care n-a mers, deschide pagina release-ului, de unde omul ia
//! pachetul pentru sistemul lui.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::theme::ACCENT;
use crate::update_state::{NewVersion, UpdateStep};

pub fn update_pill(new: &NewVersion, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let version = &new.release.version;
    let page = new.release.page.clone();
    let open_page = cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(&page));
    let update = cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.start_update(cx));
    let el = pill();
    match (new.step, new.install.is_some()) {
        (UpdateStep::Ready, true) => el
            .child(tr("Versiune nouă {} · Actualizează").replace("{}", version))
            .cursor_pointer()
            .on_press(update),
        // Click deschide din nou cardul cu progresul, ascuns cu „Continuă în fundal”.
        (UpdateStep::Downloading, _) => {
            let text = tr("Se descarcă versiunea {}…").replace("{}", version);
            el.child(format!("{text} {}%", new.percent()))
                .cursor_pointer()
                .on_press(update)
        }
        (UpdateStep::Failed, _) => el
            .child(tr("Actualizarea n-a mers · Deschide pagina"))
            .cursor_pointer()
            .on_press(open_page),
        (UpdateStep::Ready, false) => el
            .child(format!("{} · {version}", tr("Versiune nouă")))
            .cursor_pointer()
            .on_press(open_page),
    }
}

fn pill() -> Stateful<Div> {
    div()
        .id("new-version")
        .h(px(32.))
        .px(px(14.))
        .flex()
        .items_center()
        .rounded_full()
        .border_1()
        .border_color(rgb(ACCENT))
        .text_color(rgb(ACCENT))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
}
