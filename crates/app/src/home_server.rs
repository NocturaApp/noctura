//! Ce ține aplicația despre serverul de acasă (`noctura-server`): serverul pornit,
//! eroarea de la pornire (de exemplu portul ocupat), conturile și formularul de
//! cont nou din Setări → Server acasă, dispozitivele legate și codul pentru unul nou.

use std::time::Instant;

use gpui::App;
use noctura_server::{Account, Accounts, Config, Device, PORT, Running};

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
    /// Dispozitivele Noctura legate cu un cod (`noctura_server_devices.rs`).
    pub devices: Vec<Device>,
    /// Ultimul cod cerut și când, ca să dispară când expiră.
    pub code: Option<(String, Instant)>,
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
            devices: Vec::new(),
            code: None,
        };
        server.read_accounts();
        server.read_devices();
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

    pub fn read_devices(&mut self) {
        let read = Accounts::open(&HomeServer::config().accounts()).and_then(|a| a.devices());
        match read {
            Ok(list) => self.devices = list,
            Err(error) => eprintln!("noctura: nu pot citi dispozitivele serverului: {error:#}"),
        }
    }
}
