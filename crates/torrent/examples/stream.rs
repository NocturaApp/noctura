//! Motorul de torrent fără interfață, pentru verificări:
//! `cargo run -p noctura-torrent --example stream -- <link .torrent sau magnet> [bucată din nume]`.
//! Scrie adresa locală a filmului, apoi la câteva secunde peers, viteza și cât s-a
//! descărcat, ca filmul să poată fi citit din alt terminal cu `curl -r`, ffprobe sau mpv.
//! `NOCTURA_INTERFACE=wg0` sau `NOCTURA_SOCKS5=socks5://…` aleg drumul, cu kill switch.

use std::time::Duration;

use noctura_torrent::{Engine, Network, Pick, Route, cache_folder};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let Some(source) = args.get(1) else {
        eprintln!("folosire: stream <link .torrent sau magnet> [bucată din numele fișierului]");
        std::process::exit(2);
    };
    let pick = Pick::Largest(args.get(2).cloned());
    // Mesajele librqbit apar doar cu RUST_LOG, de exemplu RUST_LOG=librqbit=debug.
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let engine = Engine::start(cache_folder(), &network())?;
    // Aici putem aștepta pe loc: nu e nicio fereastră care să înghețe.
    let opened = futures::executor::block_on(engine.open(source, pick))??;
    println!("{}", opened.url);
    println!(
        "fișier {}: {} ({:.1} MB)",
        opened.file_index,
        opened.file_name,
        opened.len as f64 / 1e6
    );
    loop {
        std::thread::sleep(Duration::from_secs(5));
        let Some(stats) = engine.stats(&opened.info_hash, opened.file_index) else {
            continue;
        };
        println!(
            "peers {} (seederi {}, cunoscuți {}) · {:.2} MiB/s · descărcat {:.1}%",
            stats.peers,
            stats.seeders,
            stats.known,
            stats.download_mib,
            stats.done * 100.
        );
    }
}

/// Drumul ales din mediu; fără nimic, direct.
fn network() -> Network {
    let route = match (
        std::env::var("NOCTURA_INTERFACE"),
        std::env::var("NOCTURA_SOCKS5"),
    ) {
        (Ok(name), _) => Route::Interface(name),
        (_, Ok(url)) => Route::Socks5(url),
        _ => Route::Direct,
    };
    Network {
        route,
        kill_switch: true,
        vpn_dht: true,
        lsd: false,
    }
}
