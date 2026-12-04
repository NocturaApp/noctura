//! Aplicația și serverul de acasă vorbesc la fel: pornim serverul adevărat
//! (`noctura-server`) într-un folder temporar, legăm două „dispozitive” cu câte
//! un cod, iar ele își dau unul altuia un profil și o schimbare prin `round`.

use noctura_server::{Accounts, Config, start};
use serde_json::json;

use crate::sync_client::{direct_client, pair};
use crate::sync_profiles::profile_item;
use crate::sync_round::{round, server_profiles};
use crate::sync_state::SyncItem;
use crate::viewer::Viewer;

#[test]
fn two_devices_share_a_change_through_the_real_server() {
    let data = std::env::temp_dir().join(format!("noctura-sync-test-{}", std::process::id()));
    let config = Config {
        port: 0,
        data: data.clone(),
    };
    let accounts = Accounts::open(&config.accounts()).unwrap();
    let now = crate::noctura_sync_queue::now_ms() / 1000;
    let codes = [
        accounts.new_pair_code(now).unwrap(),
        accounts.new_pair_code(now).unwrap(),
    ];
    let (running, _asks) = start(config).unwrap();
    let server = format!("http://127.0.0.1:{}", running.port);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(share(&server, &codes));
    drop(running);
    let _ = std::fs::remove_dir_all(data);
}

async fn share(server: &str, codes: &[String; 2]) {
    let http = direct_client().unwrap();
    assert!(
        pair(&http, server, "ZZZZ-ZZZZ", "Laptop")
            .await
            .unwrap()
            .is_none()
    );
    let laptop = pair(&http, server, &codes[0], "Laptop")
        .await
        .unwrap()
        .unwrap();
    // Codul merge o singură dată.
    assert!(
        pair(&http, server, &codes[0], "Alt")
            .await
            .unwrap()
            .is_none()
    );
    let phone = pair(&http, server, &codes[1].to_lowercase(), "Telefon")
        .await
        .unwrap()
        .unwrap();
    let ana = Viewer {
        uid: "a1".into(),
        name: "Ana".into(),
        ..Viewer::default()
    };
    let change = SyncItem {
        kind: "list".into(),
        key: "a1/tt1".into(),
        body: json!({ "on": false }),
        changed_at: 1000,
    };
    let queued = vec![profile_item(&ana, 900), change.clone()];
    let sent = round(server.into(), laptop, queued.clone(), 0).await;
    assert_eq!(sent.sent, queued);
    let profiles = server_profiles(&http, server, &phone).await.unwrap();
    assert_eq!(profiles, vec![queued[0].clone()]);
    let got = round(server.into(), phone, Vec::new(), 0).await;
    assert_eq!(got.got, queued);
    assert!(got.since > 0 && !got.failed && !got.expired);
    let stranger = round(server.into(), "nu-e-o-cheie".into(), Vec::new(), 0).await;
    assert!(stranger.expired);
}
