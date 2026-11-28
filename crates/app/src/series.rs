//! Ecranul Seriale: serialele începute, cele din „Lista mea”, cele populare din
//! add-on-uri și câteva seriale de cinema din domeniul public, ca niște carduri. Click pe un card deschide
//! fereastra serialului, cu sezoanele și episoadele lui din metadate.

use gpui::{
    AnyWindowHandle, App, Context, Div, FocusHandle, ParentElement, Styled, Window, div, px,
};

use crate::catalog::Card;
use crate::grid::grid;
use crate::load_more::load_more;
use crate::page::page_title;
use crate::paging::Paging;
use crate::series_card::show_card;
use crate::series_dialog::series_layer;
use crate::series_list::series_cards;
use crate::series_show::Show;
use crate::swell::Swell;

pub struct SeriesState {
    /// Vizita ecranului în care s-a deschis fereastra. `Swell::go` nu știe de ea,
    /// așa că o ascundem când vizita s-a schimbat, ca la întoarcere să nu fie tot deschisă.
    pub open: Option<usize>,
    /// Serialul din fereastră; rămâne și după închidere, ca „Urmează” din player
    /// să găsească episodul următor.
    pub show: Option<Show>,
    /// Sezonul ales în fereastră.
    pub season: u32,
    /// Fereastra ia focusul, ca Escape s-o închidă.
    pub focus: FocusHandle,
    /// Serialele populare din cataloagele add-on-urilor (`swell_series_popular.rs`).
    pub popular: Vec<Card>,
    /// Cataloagele s-au cerut deja în vizita asta a aplicației.
    pub asked: bool,
    /// Serialele din paginile aduse la derulare; vin la capătul grilei.
    pub more: Vec<Card>,
    /// Cele populare și cele din categoriile de la Cinemeta, în ordinea omului
    /// (`grid_mix.rs`); goală până la primele rânduri.
    pub mix: Vec<Card>,
    /// „Redă” din imaginea mare: cum vin episoadele, pornește cel de la care
    /// continui (`swell_hero_play.rs`). E fereastra în care se deschide playerul.
    pub start: Option<AnyWindowHandle>,
    pub paging: Paging,
}

impl SeriesState {
    pub fn new(cx: &mut App) -> Self {
        SeriesState {
            open: None,
            show: None,
            season: 1,
            focus: cx.focus_handle(),
            popular: Vec::new(),
            asked: false,
            more: Vec::new(),
            mix: Vec::new(),
            start: None,
            paging: Paging::default(),
        }
    }
}

pub fn series_screen(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Div {
    let mut shown = series_cards(swell);
    // La profilul „Copii”, doar serialele potrivite (`kids_swell.rs`).
    swell.kids_only(&mut shown);
    let mut cards = Vec::new();
    for (index, card) in shown.iter().enumerate() {
        cards.push(show_card(index, card, cx));
    }
    let el = div()
        .flex()
        .flex_col()
        .gap(px(24.))
        .child(page_title(
            "Seriale",
            "Serialele începute, cele din Lista mea, serialele populare din add-on-urile tale și seriale de cinema din domeniul public.",
        ))
        .child(grid(swell.visit, cards))
        .child(load_more(Swell::more_series, cx));
    match swell.series.open == Some(swell.visit) && swell.series.show.is_some() {
        true => el.child(series_layer(swell, window, cx)),
        false => el,
    }
}
