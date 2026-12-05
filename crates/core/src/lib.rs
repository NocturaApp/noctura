//! Regulile Noctura care nu țin de ecran, comune desktopului și telefonului.
//! Fiecare modul e o funcție pură sau aproape: aceleași date dau același
//! rezultat, fără rețea și fără fișiere, deci se testează ușor aici.

// Limbile și ce știm despre sunetul fiecăreia.
pub mod lang;
pub mod lang_audio;
pub mod lang_names;

// Alegerea automată a celei mai bune variante pentru „Redă”.
pub mod goal;
pub mod pick;
pub mod pick_audio;
pub mod pick_filter;
pub mod pick_group;
pub mod pick_hdr;
pub mod pick_picture;
pub mod pick_score;
pub mod pick_text;
pub mod pick_weight;
pub mod version;

#[cfg(test)]
mod pick_goal_tests;
#[cfg(test)]
mod pick_hdr_tests;
#[cfg(test)]
mod pick_tests;
#[cfg(test)]
mod pick_text_tests;

// Titlurile de pe Internet Archive: adresele, metadatele, fișierul video și
// capitolele serialelor de cinema. `title_meta` e forma comună a detaliilor.
pub mod archive;
pub mod archive_chapters;
pub mod archive_frames;
pub mod archive_meta;
pub mod archive_minutes;
pub mod archive_text;
pub mod archive_title;
pub mod archive_video;
pub mod title_meta;

#[cfg(test)]
mod archive_chapters_tests;
#[cfg(test)]
mod archive_title_tests;
