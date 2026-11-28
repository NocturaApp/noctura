//! Cursa dintre candidați, fără interfață, pentru verificări:
//! `cargo run -p noctura-torrent --example race -- <folder> <link 1> <link 2> …`.
//! Pornește toate linkurile deodată (ca „Redă” cu mai mulți candidați) și scrie
//! cine a câștigat și ce viteză s-a văzut la fiecare. Mereu în modul direct, deci
//! doar cu conținut din domeniul public; `folder` e un cache de test, de șters după.

use std::path::PathBuf;
use std::time::Duration;

use noctura_torrent::{Engine, Network, Pick};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("folosire: race <folder> <link 1> <link 2> …");
        std::process::exit(2);
    }
    let engine = Engine::start(PathBuf::from(&args[1]), &Network::direct())?;
    let mut sources = Vec::new();
    for link in &args[2..] {
        sources.push((link.clone(), Pick::Largest(None)));
    }
    let won = futures::executor::block_on(engine.race(sources))??;
    println!("câștigă {}: {}", won.index, won.opened.file_name);
    for seen in &won.measured {
        println!(
            "  {} {} · {:.2} MiB/s · {} peers",
            seen.index,
            seen.info_hash,
            seen.bytes_per_s / 1024. / 1024.,
            seen.peers
        );
    }
    engine.release(&won.opened.info_hash);
    // Cei care au pierdut se pun pe pauză pe firele motorului; le lăsăm o clipă.
    std::thread::sleep(Duration::from_secs(2));
    Ok(())
}
