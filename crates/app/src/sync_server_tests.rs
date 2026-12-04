//! Aplicația și serverul de acasă vorbesc la fel: pornim serverul adevărat
//! (`noctura-server`) într-un folder temporar, iar două „dispozitive” ale
//! aceluiași cont își dau unul altuia o schimbare prin `round`.

use noctura_server::{Accounts, Config, start};
use serde_json::json;

use crate::sync_client::{direct_client, login};
use crate::sync_round::round;
use crate::sync_state::SyncItem;

#[test]
fn two_devices_share_a_change_through_the_real_server() {
    let data = std::env::temp_dir().join(format!("noctura-sync-test-{}", std::process::id()));
    let config = Config {
        port: 0,
        data: data.clone(),
    };
    Accounts::open(&config.accounts())
        .unwrap()
        .add("Ana", "parola-lunga")
        .unwrap();
    let (running, _asks) = start(config).unwrap();
    let server = format!("http://127.0.0.1:{}", running.port);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(share(&server));
    drop(running);
    let _ = std::fs::remove_dir_all(data);
}

async fn share(server: &str) {
    let http = direct_client().unwrap();
    assert!(
        login(&http, server, "Ana", "greșită")
            .await
            .unwrap()
            .is_none()
    );
    let laptop = login(&http, server, "Ana", "parola-lunga")
        .await
        .unwrap()
        .unwrap();
    let phone = login(&http, server, "Ana", "parola-lunga")
        .await
        .unwrap()
        .unwrap();
    let change = SyncItem {
        kind: "list".into(),
        key: "tt1".into(),
        body: json!({ "on": false }),
        changed_at: 1000,
    };
    let sent = round(server.into(), laptop, vec![change.clone()], 0).await;
    assert_eq!(sent.sent, vec![change.clone()]);
    let got = round(server.into(), phone, Vec::new(), 0).await;
    assert_eq!(got.got, vec![change]);
    assert!(got.since > 0 && !got.failed && !got.expired);
    let stranger = round(server.into(), "nu-e-o-sesiune".into(), Vec::new(), 0).await;
    assert!(stranger.expired);
}
