//! O rundă de sincronizare, pe runtime-ul din `web.rs`: întâi trimitem coada
//! (în bucăți, ca o primă legare cu tot istoricul să încapă în limitele
//! serverului), apoi citim paginile cu ce s-a schimbat de la `since` încoace.
//! Fereastra primește la final ce a plecat și ce a venit (`noctura_sync.rs`).
//! `server_profiles` citește, la legare, ce profiluri are deja serverul.

use crate::sync_client::{SyncError, direct_client, pull, push};
use crate::sync_state::SyncItem;

/// Serverul primește cel mult 1000 de schimbări într-o cerere.
const CHUNK: usize = 500;
/// Cel mult atâtea pagini într-o rundă; restul vine la runda următoare.
const MOST_PAGES: usize = 40;

#[derive(Default)]
pub struct Round {
    /// Ce a ajuns pe server, de scos din coadă.
    pub sent: Vec<SyncItem>,
    pub got: Vec<SyncItem>,
    pub since: i64,
    /// Serverul a scos dispozitivul: trebuie alt cod.
    pub expired: bool,
    pub failed: bool,
}

pub async fn round(server: String, token: String, pending: Vec<SyncItem>, since: i64) -> Round {
    let mut done = Round {
        since,
        ..Round::default()
    };
    let Ok(http) = direct_client() else {
        done.failed = true;
        return done;
    };
    for chunk in pending.chunks(CHUNK) {
        if let Err(error) = push(&http, &server, &token, chunk).await {
            note(&mut done, error);
            return done;
        }
        done.sent.extend_from_slice(chunk);
    }
    for _ in 0..MOST_PAGES {
        match pull(&http, &server, &token, done.since).await {
            Ok(page) => {
                done.got.extend(page.items);
                done.since = page.next;
                if !page.more {
                    break;
                }
            }
            Err(error) => {
                note(&mut done, error);
                break;
            }
        }
    }
    done
}

/// Toate profilurile de pe server; tot istoricul se citește de la 0, dar păstrăm
/// doar profilurile. Restul vine oricum la prima rundă după legare.
pub async fn server_profiles(
    http: &reqwest::Client,
    server: &str,
    token: &str,
) -> anyhow::Result<Vec<SyncItem>> {
    let (mut profiles, mut since) = (Vec::new(), 0);
    for _ in 0..MOST_PAGES {
        let page = match pull(http, server, token, since).await {
            Ok(page) => page,
            Err(SyncError::Expired) => anyhow::bail!("serverul n-a primit cheia nouă"),
            Err(SyncError::Failed(error)) => return Err(error),
        };
        for item in page.items {
            if item.kind == "profile" {
                profiles.push(item);
            }
        }
        since = page.next;
        if !page.more {
            break;
        }
    }
    Ok(profiles)
}

fn note(done: &mut Round, error: SyncError) {
    match error {
        SyncError::Expired => done.expired = true,
        SyncError::Failed(error) => {
            eprintln!("noctura: sincronizarea n-a mers acum: {error:#}");
            done.failed = true;
        }
    }
}
