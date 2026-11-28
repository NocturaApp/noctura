//! Bara cu cele cinci file din Setări. La schimbarea filei ține minte din ce
//! parte vine fila nouă, ca ea să alunece dinspre locul ei din bară.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::settings::SettingsTab;
use crate::settings_parts::LINE;
use crate::swell::Swell;
use crate::theme::{ACCENT, TEXT, TEXT_MUTED};

const TABS: [(SettingsTab, &str); 5] = [
    (SettingsTab::Privacy, "Confidențialitate"),
    (SettingsTab::Storage, "Stocare și seed"),
    (SettingsTab::Sources, "Surse și add-on-uri"),
    (SettingsTab::Subtitles, "Redare"),
    (SettingsTab::Server, "Server acasă"),
];

pub fn tab_bar(current: SettingsTab, cx: &mut Context<Swell>) -> Div {
    let mut bar = div()
        .flex()
        .gap(px(28.))
        .border_b_1()
        .border_color(rgb(LINE));
    for (index, (tab, label)) in TABS.iter().enumerate() {
        bar = bar.child(tab_link(index, *tab, label, *tab == current, cx));
    }
    bar
}

fn tab_link(
    index: usize,
    tab: SettingsTab,
    label: &'static str,
    active: bool,
    cx: &mut Context<Swell>,
) -> Stateful<Div> {
    let pick = cx.listener(move |swell, _: &ClickEvent, _, cx| {
        open_tab(swell, tab);
        cx.notify();
    });
    let link = div()
        .id(("settings-tab-link", index))
        .py(px(12.))
        .text_size(px(15.))
        .cursor_pointer()
        .on_press(pick)
        .child(tr(label));
    match active {
        // Linia coral stă peste linia gri a barei, ca în design.
        true => link
            .font_weight(FontWeight::BOLD)
            .border_b_3()
            .border_color(rgb(ACCENT))
            .mb(px(-1.)),
        false => link
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(TEXT_MUTED))
            .hover(|s| s.text_color(rgb(TEXT))),
    }
}

fn open_tab(swell: &mut Swell, tab: SettingsTab) {
    let state = &mut swell.settings;
    if state.tab == tab {
        return;
    }
    state.slide_from = match position(tab) > position(state.tab) {
        true => 32.,
        false => -32.,
    };
    state.tab = tab;
    state.tab_turns += 1;
}

fn position(tab: SettingsTab) -> usize {
    match tab {
        SettingsTab::Privacy => 0,
        SettingsTab::Storage => 1,
        SettingsTab::Sources => 2,
        SettingsTab::Subtitles => 3,
        SettingsTab::Server => 4,
    }
}
