//! Motorul de torrent al lui Swell (PLAN.md, secțiunile 1, 2 și 5): o sesiune
//! librqbit care descarcă doar filmul ales dintr-un torrent și un server HTTP local
//! din care playerul îl citește în timp ce se descarcă, cu salt oriunde în film.
//! Când torrentul n-are peers, filmul vine din sursa lui web (BEP 19), prin același
//! server. Aplicația vede doar `Engine`; tokio și librqbit rămân în acest crate.

mod add;
mod engine;
mod files;
mod network;
mod proxy;
mod range;
mod reply;
mod server;
mod source;
mod stats;
mod webseed;

pub use add::Opened;
pub use engine::{Engine, cache_folder};
pub use stats::Stats;
