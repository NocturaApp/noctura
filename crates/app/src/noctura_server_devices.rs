//! Dispozitivele legate de serverul care rulează aici: un cod nou pentru unul
//! care vrea să intre și scoaterea unuia din listă (o tabletă pierdută, un
//! televizor vândut). Scos, dispozitivul nu mai sincronizează din acel moment.

use std::time::Instant;

use noctura_server::Accounts;

use crate::home_server::HomeServer;
use crate::noctura::Noctura;
use crate::noctura_sync_queue::now_ms;

impl Noctura {
    pub fn new_device_code(&mut self) {
        let made = Accounts::open(&HomeServer::config().accounts())
            .and_then(|accounts| accounts.new_pair_code(now_ms() / 1000));
        match made {
            Ok(code) => self.home_server.code = Some((code, Instant::now())),
            Err(error) => eprintln!("noctura: nu pot face un cod de legare: {error:#}"),
        }
    }

    pub fn remove_device(&mut self, id: i64) {
        let removed = Accounts::open(&HomeServer::config().accounts())
            .and_then(|accounts| accounts.remove_device(id));
        if let Err(error) = removed {
            eprintln!("noctura: nu pot scoate dispozitivul: {error:#}");
        }
        self.home_server.read_devices();
    }
}
