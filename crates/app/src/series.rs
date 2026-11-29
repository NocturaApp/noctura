//! Ecranul Seriale: serialele începute, cele din „Lista mea”, cele populare din
//! add-on-uri și câteva seriale de cinema din domeniul public, ca niște carduri. Click pe un card deschide
//! fereastra serialului, cu sezoanele și episoadele lui din metadate.

use gpui::{
    AnyWindowHandle, App, Context, Div, FocusHandle, ParentElement, Styled, Window, div, px,
};

use crate::catalog::Card;
use crate::grid::{cards_in_view, grid};
use crate::grid_skeleton::loading_row;
use crate::load_more::load_more;
use crate::noctura::Noctura;
use crate::page::page_title;
use crate::paging::Paging;
use crate::series_card::show_card;
use crate::series_dialog::series_layer;
use crate::series_list::series_cards;
use crate::series_show::Show;

pub struct SeriesState {
    /// Vizita ecranului în care s-a deschis fereastra. `Noctura::go` nu știe de ea,
    /// așa că o ascundem când vizita s-a schimbat, ca la întoarcere să nu fie tot deschisă.
    pub open: Option<usize>,
    /// Serialul din fereastră; rămâne și după închidere, ca „Urmează” din player
    /// să găsească episodul următor.
    pub show: Option<Show>,
    /// Sezonul ales în fereastră.
    pub season: u32,
    /// Fereastra ia focusul, ca Escape s-o închidă.
    pub focus: FocusHandle,
    /// Serialele populare din cataloagele add-on-urilor (`noctura_series_popular.rs`).
    pub popular: Vec<Card>,
    /// Cataloagele s-au cerut deja în vizita asta a aplicației.
    pub asked: bool,
    /// Serialele din paginile aduse la derulare; vin la capătul grilei.
    pub more: Vec<Card>,
    /// Cele populare și cele din categoriile de la Cinemeta, în ordinea omului
    /// (`grid_mix.rs`); goală până la primele rânduri.
    pub mix: Vec<Card>,
    /// „Redă” din imaginea mare: cum vin episoadele, pornește cel de la care
    /// continui (`noctura_hero_play.rs`). E fereastra în care se deschide playerul.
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

pub fn series_screen(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let mut shown = series_cards(noctura);
    // La profilul „Copii”, doar serialele potrivite (`kids_noctura.rs`).
    noctura.kids_only(&mut shown);
    let mut cards = Vec::new();
    for index in cards_in_view(noctura.visit, shown.len()) {
        cards.push(show_card(index, &shown[index], cx));
    }
    let mut el = div()
        .flex()
        .flex_col()
        .gap(px(24.))
        .child(page_title(
            "Seriale",
            "Serialele începute, cele din Lista mea, serialele populare din add-on-urile tale și seriale de cinema din domeniul public.",
        ))
        .child(grid(noctura.visit, shown.len(), cards));
    // Pagina următoare e pe drum: un rând de carduri goale în locul ei.
    if noctura.series.paging.busy {
        el = el.child(loading_row());
    }
    el = el.child(load_more(Noctura::more_series, cx));
    match noctura.series.open == Some(noctura.visit) && noctura.series.show.is_some() {
        true => el.child(series_layer(noctura, window, cx)),
        false => el,
    }
}
