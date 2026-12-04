//! Ecranul Setări, după Settings.dc.html și Sources.dc.html: titlul și cele cinci
//! file (Confidențialitate, Stocare și seed, Surse și add-on-uri, Redare, Server acasă). Conținutul
//! fiecărei file stă în `settings_*.rs`; alegerile propriu-zise stau în `noctura.prefs`,
//! pentru că le scrie și configurarea de la prima pornire.

use gpui::{App, Context, Div, FontWeight, ParentElement, Styled, Window, div, px};

use crate::addon_browse::AddonBrowse;
use crate::anim::slide_in;
use crate::ip_check::IpSeen;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::noctura_addons::AddonCheck;
use crate::settings_privacy::privacy_tab;
use crate::settings_server::server_tab;
use crate::settings_sources::sources_tab;
use crate::settings_storage::storage_tab;
use crate::settings_subtitles::subtitles_tab;
use crate::settings_tabs::tab_bar;
use crate::subs_pro_parts::Paint;
use crate::text_input::TextField;

#[derive(Clone, Copy, PartialEq)]
pub enum SettingsTab {
    Privacy,
    Storage,
    Sources,
    Subtitles,
    Server,
}

/// Panoul deschis în modul Pro al subtitrărilor: lista de fonturi sau paleta unei culori.
#[derive(Clone, Copy, PartialEq)]
pub enum ProPanel {
    Font,
    Paint(Paint),
}

/// Ce ține minte ecranul în afară de alegeri: fila deschisă și contoarele care
/// pornesc din nou animațiile (un `id` nou înseamnă o animație nouă).
pub struct SettingsState {
    pub tab: SettingsTab,
    pub tab_turns: usize,
    /// Fila nouă vine din dreapta dacă e la dreapta celei vechi, altfel din stânga.
    pub slide_from: f32,
    pub advanced_open: bool,
    pub advanced_turns: usize,
    /// Crește la fiecare schimbare a modului de conectare, ca detaliile lui să apară animat.
    pub mode_turns: usize,
    /// De câte ori s-a verificat adresa IP; vezi `noctura_ip_check.rs`.
    pub checks: usize,
    /// Adresa publică văzută pe drumul ales, din ultima verificare.
    pub ip_seen: IpSeen,
    /// Câmpul „Link add-on sau sursă” de pe fila Surse.
    pub link: TextField,
    /// Explicația sursei stricate, deschisă cu „Vezi eroarea”.
    pub error_open: bool,
    /// Verificarea add-on-ului lipit în câmp (vezi `noctura_addons.rs`).
    pub addon_check: AddonCheck,
    /// Browserul de add-on-uri de pe aceeași filă (`addon_browse.rs`).
    pub browse: AddonBrowse,
    /// Modul Pro al subtitrărilor: panoul deschis, codul culorii, căutarea de font
    /// și fonturile instalate (citite la prima deschidere a listei).
    pub sub_panel: Option<ProPanel>,
    pub sub_hex: TextField,
    pub font_filter: TextField,
    pub fonts: Vec<String>,
}

impl SettingsState {
    pub fn new(cx: &mut App) -> Self {
        SettingsState {
            tab: SettingsTab::Privacy,
            tab_turns: 0,
            slide_from: 0.,
            advanced_open: false,
            advanced_turns: 0,
            mode_turns: 0,
            checks: 0,
            ip_seen: IpSeen::NotYet,
            link: TextField::new(cx, ""),
            error_open: false,
            addon_check: AddonCheck::Idle,
            browse: AddonBrowse::new(cx),
            sub_panel: None,
            sub_hex: TextField::new(cx, ""),
            font_filter: TextField::new(cx, ""),
            fonts: Vec::new(),
        }
    }
}

pub fn settings_screen(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let state = &noctura.settings;
    let body = match state.tab {
        SettingsTab::Privacy => privacy_tab(noctura, window, cx),
        SettingsTab::Storage => storage_tab(noctura, window, cx),
        SettingsTab::Sources => sources_tab(noctura, window, cx),
        SettingsTab::Subtitles => subtitles_tab(noctura, window, cx),
        SettingsTab::Server => server_tab(noctura, window, cx),
    };
    let title = div()
        .text_size(px(crate::layout::pick(40., 30.)))
        .font_weight(FontWeight::BOLD)
        .child(tr("Setări"));
    // Coloana îngustă din design (840 px cu tot cu margini), centrată în fereastră.
    let column = div()
        .w_full()
        .max_w(px(792.))
        .flex()
        .flex_col()
        .gap(px(28.))
        .child(title)
        .child(tab_bar(state.tab, cx))
        .child(slide_in(
            ("settings-tab", state.tab_turns),
            state.slide_from,
            body,
        ));
    div().flex().justify_center().child(column)
}
