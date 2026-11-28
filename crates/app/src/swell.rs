//! Rădăcina aplicației: ce ecran e deschis, ce meniu derulant și ce fereastră de
//! detalii. Ține și starea fiecărui ecran, ca orice buton, de oriunde, să poată
//! schimba ecranul sau starea lui direct, fără să caute alte obiecte.

use gpui::{Context, FocusHandle, Window};
use swell_addons::Addon;
use swell_library::Library;
use swell_torrent::{Engine, Network, Protection, Usage};

use crate::catalog::{Featured, Item, Shelf};
use crate::details::DetailsState;
use crate::history::open_library;
use crate::cache_dir::{self, CacheDir};
use crate::keep;
use crate::movies_list::MoviesState;
use crate::my_list_disk;
use crate::net_state::start_torrents;
use crate::nav_menu::NavMenu;
use crate::photos::PhotosState;
use crate::pick_group::Candidate;
use crate::player::PlayerState;
use crate::prefs::Prefs;
use crate::search::SearchState;
use crate::series::SeriesState;
use crate::settings::{SettingsState, SettingsTab};
use crate::setup::{SetupState, setup_done};
use crate::swell_hero::HeroState;
use crate::swell_home::HomeRow;
use crate::web::Web;

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Setup,
    Home,
    Movies,
    Series,
    Photos,
    MyList,
    Search,
    Settings,
    Player,
}

pub struct Swell {
    pub screen: Screen,
    /// Crește la fiecare schimbare de ecran, ca animația de intrare să pornească din nou.
    pub visit: usize,
    pub menu: Option<NavMenu>,
    pub details: Option<DetailsState>,
    /// Fereastra de detalii ia focusul, ca Escape s-o închidă.
    pub details_focus: FocusHandle,
    /// Titlul din imaginea mare; `None` până găsim unul cu poză mare (`swell_hero.rs`).
    pub featured: Option<Featured>,
    pub hero: HeroState,
    pub shelves: Vec<Shelf>,
    /// Rândurile din `rows.json`, cu ultimele titluri găsite; din ele se fac `shelves`.
    pub home: Vec<HomeRow>,
    /// Titlurile din „Lista mea”, în ordinea în care au fost adăugate.
    pub my_list: Vec<Item>,
    /// Identificatorii titlurilor marcate „Păstrează pe disc”; vezi `keep.rs`.
    pub kept: Vec<String>,
    /// Genurile și filmele ecranului Filme; vezi `swell_movies.rs`.
    pub movies: MoviesState,
    pub prefs: Prefs,
    pub setup: SetupState,
    pub search: SearchState,
    pub settings: SettingsState,
    pub photos: PhotosState,
    pub series: SeriesState,
    /// Playerul deschis; `None` pe celelalte ecrane, ca filmul să nu ruleze în fundal.
    pub player: Option<PlayerState>,
    /// Motorul de torrent; `None` dacă n-a pornit. Atunci, în modul direct, „Redă”
    /// folosește linkuri directe; cu VPN sau proxy, playerul spune că protecția lipsește.
    pub torrents: Option<Engine>,
    /// Folderul în care a pornit motorul; vezi `cache_dir.rs` și `swell_net.rs`.
    pub cache_dir: CacheDir,
    /// Drumul pe care au pornit motorul și clientul web; vezi `swell_net.rs`.
    pub network: Network,
    /// Starea protecției la ultima verificare, ca să redesenăm doar când se schimbă.
    pub protection_seen: Protection,
    /// Istoricul de vizionare; `None` dacă baza de date nu s-a deschis.
    pub library: Option<Library>,
    /// Cât ocupă cache-ul și cât e liber pe disc; `None` până răspunde motorul.
    pub cache_usage: Option<Usage>,
    /// Căutarea, metadatele și miniaturile; `None` dacă runtime-ul n-a pornit.
    pub web: Option<Web>,
    /// Add-on-urile Stremio instalate de om; vezi `swell_addons.rs`.
    pub addons: Vec<Addon>,
    /// Candidații lăsați de „Redă” pentru cursa filmului care pornește acum
    /// (`swell_race.rs`); îi ia `load_addon_movie`, deci rămân aici doar o clipă.
    pub racers: Vec<Candidate>,
    /// Ce titlu e în spatele fiecărui torrent pornit, după info hash (`swell_downloads.rs`).
    pub torrent_titles: Vec<(String, Item)>,
    /// Numărul ultimei deschideri a meniului de descărcări.
    pub downloads_watch: usize,
}

impl Swell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Tastatura și gamepad-ul mută focusul între butoane (vezi `swell_nav.rs`).
        Swell::listen_to_keys(cx);
        Swell::listen_to_gamepad(window, cx);
        Swell::save_on_quit(cx);
        Swell::keep_prefs_saved(cx);
        Swell::watch_network(cx);
        // Configurarea apare doar la prima pornire; după aceea se poate reface din profil.
        let screen = match setup_done() {
            true => Screen::Home,
            false => Screen::Setup,
        };
        // Alegerile de data trecută, de care depind motorul și clientul web.
        let prefs = Prefs::new(cx);
        let network = prefs.network();
        let cache_dir = cache_dir::resolve(&prefs.cache_folder.text);
        let mut swell = Swell {
            screen,
            visit: 0,
            menu: None,
            details: None,
            details_focus: cx.focus_handle(),
            featured: None,
            hero: HeroState::default(),
            // Le umple `refresh_shelves`, din istoric și din rândurile de pe Acasă.
            shelves: Vec::new(),
            home: Vec::new(),
            my_list: my_list_disk::load(),
            kept: keep::load(),
            movies: MoviesState::default(),
            prefs,
            setup: SetupState::new(cx),
            search: SearchState::new(cx),
            settings: SettingsState::new(cx),
            photos: PhotosState::new(cx),
            series: SeriesState::new(cx),
            player: None,
            torrents: start_torrents(&cache_dir.path, &network),
            cache_dir,
            library: open_library(),
            cache_usage: None,
            web: Web::start(&network),
            network,
            protection_seen: Protection::Direct,
            addons: Vec::new(),
            racers: Vec::new(),
            torrent_titles: Vec::new(),
            downloads_watch: 0,
        };
        swell.load_addons();
        swell.refresh_missing_addons(cx);
        swell.refresh_shelves();
        swell.fetch_shelf_thumbs(cx);
        swell.pick_featured(cx);
        // Rândurile apar întâi din cache, apoi se caută din nou, fără să țină fereastra.
        swell.load_home(cx);
        // Curățenia de la pornire merge pe firele motorului; fereastra nu o așteaptă.
        swell.clean_cache();
        swell
    }

    /// Deschide alt ecran. Închide meniul și fereastra de detalii, ca noul ecran
    /// să apară curat; pe Căutare cursorul intră direct în câmpul de text.
    pub fn go(&mut self, screen: Screen, window: &mut Window, cx: &mut Context<Self>) {
        self.screen = screen;
        self.visit += 1;
        self.menu = None;
        self.details = None;
        self.photos.open = None;
        // Ieșirea din player închide filmul; `play` îl deschide după ce intră aici.
        if screen != Screen::Player {
            self.close_player(window);
        }
        if screen == Screen::Search {
            window.focus(&self.search.query.focus);
        }
        // Albumele de poze se cer abia când intri prima dată pe ecranul lor.
        if screen == Screen::Photos {
            self.load_photos(cx);
        }
        // La întoarcere (din player, de exemplu) rândurile s-ar fi putut schimba.
        if screen == Screen::Home {
            self.pick_featured(cx);
        }
        // La fel filmele: genurile se caută abia la prima intrare pe ecranul Filme.
        if screen == Screen::Movies {
            self.load_movies(cx);
        }
        // Fila „Stocare” arată cât ocupă cache-ul acum, nu la pornirea aplicației.
        if screen == Screen::Settings {
            self.refresh_usage(cx);
        }
        cx.notify();
    }

    pub fn open_settings(&mut self, tab: SettingsTab, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.tab = tab;
        self.go(Screen::Settings, window, cx);
    }

    pub fn open_menu(&mut self, menu: NavMenu, cx: &mut Context<Self>) {
        self.menu = Some(menu);
        if menu == NavMenu::Downloads {
            self.watch_downloads_menu(cx);
        }
        cx.notify();
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        cx.notify();
    }
}
