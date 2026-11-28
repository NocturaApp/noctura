//! Sursele de căutare ale lui Noctura (PLAN.md, secțiunea 4). O sursă e un fișier
//! JSON din `indexers/`: date, nu cod, deci o definiție luată de undeva nu poate
//! rula nimic. Aici se încarcă și se validează definițiile, apoi `Searcher` caută
//! în ele și întoarce rezultatele brute; alegerea celei mai bune surse (secțiunea
//! 4c) vine mai târziu, peste aceste rezultate.

mod check;
mod definition;
mod fields;
mod folder;
mod html;
mod json;
mod read;
mod result;
mod search;
mod size;
mod template;

pub use definition::{Definition, FORMAT, Kind, Response};
pub use fields::Fields;
pub use folder::load_folder;
pub use result::SearchResult;
pub use search::{Searcher, parse_results};
