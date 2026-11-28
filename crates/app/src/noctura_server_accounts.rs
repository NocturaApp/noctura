//! Conturile serverului de acasă, din Setări: unul nou din formular (numele și
//! parola, păstrată doar ca hash) și ștergerea unuia, cu istoricul lui cu tot.

use noctura_server::{Accounts, Refused, remove_account};

use crate::home_server::HomeServer;
use crate::noctura::Noctura;

impl Noctura {
    pub fn add_server_account(&mut self) {
        let server = &mut self.home_server;
        let added = Accounts::open(&HomeServer::config().accounts())
            .and_then(|accounts| accounts.add(&server.name.text, &server.password.text));
        match added {
            Ok(_) => {
                server.notice =
                    Some("Contul e gata. Intră cu el din browser, la adresa de mai sus.");
                server.name.text.clear();
                server.password.text.clear();
            }
            Err(error) => {
                server.notice = match error.downcast_ref::<Refused>() {
                    Some(refused) => Some(refused.message()),
                    None => Some("Contul nu s-a putut salva. Vezi jurnalul aplicației."),
                };
                eprintln!("noctura: contul nu s-a făcut: {error:#}");
            }
        }
        server.read_accounts();
    }

    pub fn remove_server_account(&mut self, id: i64) {
        if let Err(error) = remove_account(&HomeServer::config(), id) {
            eprintln!("noctura: nu pot șterge contul: {error:#}");
        }
        self.home_server.notice = None;
        self.home_server.read_accounts();
    }
}
