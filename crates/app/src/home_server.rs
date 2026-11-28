//! Ce ține aplicația despre serverul de acasă (`noctura-server`): serverul pornit,
//! eroarea de la pornire (de exemplu portul ocupat), conturile și formularul de
//! cont nou din Setări → Server acasă.

use gpui::App;
use noctura_server::{Account, Accounts, Config, PORT, Running};

use crate::text_input::TextField;

pub struct HomeServer {
    /// `None` cât serverul e oprit.
    pub running: Option<Running>,
    /// Adresele de deschis pe celelalte dispozitive, aflate la pornire.
    pub addresses: Vec<String>,
    /// De ce n-a pornit, ca fila din Setări să spună.
    pub error: Option<String>,
    pub accounts: Vec<Account>,
    pub name: TextField,
    pub password: TextField,
    /// Mesajul de sub formular: contul adăugat sau de ce nu s-a putut.
    pub notice: Option<&'static str>,
}

impl HomeServer {
    pub fn new(cx: &mut App) -> HomeServer {
        let mut server = HomeServer {
            running: None,
            addresses: Vec::new(),
            error: None,
            accounts: Vec::new(),
            name: TextField::new(cx, ""),
            password: TextField::secret(cx),
            notice: None,
        };
        server.read_accounts();
        server
    }

    pub fn config() -> Config {
        Config::new(PORT)
    }

    /// Lista de conturi, citită din nou după fiecare schimbare.
    pub fn read_accounts(&mut self) {
        let read = Accounts::open(&HomeServer::config().accounts()).and_then(|a| a.list());
        match read {
            Ok(list) => self.accounts = list,
            Err(error) => eprintln!("noctura: nu pot citi conturile serverului: {error:#}"),
        }
    }
}
