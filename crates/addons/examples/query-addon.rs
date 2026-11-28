//! Comandă de depanare: întreabă un add-on adevărat și scrie ce răspunde, ca să
//! vedem ce citește Noctura. Merge direct pe internet, nu prin drumul ales în aplicație.
//! `cargo run -p noctura-addons --example query-addon -- <link> [search <text> | meta <tip> <id> | stream <tip> <id>]`

use std::process::exit;

use anyhow::Result;
use noctura_addons::{Addon, install};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!(
            "folosire: query-addon <link> [search <text> | meta <tip> <id> | stream <tip> <id>]"
        );
        exit(2);
    }
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(error) => fail(error.into()),
    };
    if let Err(error) = runtime.block_on(run(&args)) {
        fail(error);
    }
}

async fn run(args: &[String]) -> Result<()> {
    let http = reqwest::Client::builder()
        .user_agent("Noctura/0.1")
        .build()?;
    let addon = install(&http, &args[0]).await?;
    let m = &addon.manifest;
    println!("{} {} — {}", m.name, m.version, m.description);
    println!("resurse: {:?}, tipuri: {:?}", m.resource_names(), m.types);
    let word = args.get(1).map(String::as_str).unwrap_or("");
    let first = args.get(2).cloned().unwrap_or_default();
    let second = args.get(3).cloned().unwrap_or_default();
    match word {
        "search" => search(&http, &addon, &first).await,
        "meta" => meta(&http, &addon, &first, &second).await,
        "stream" => streams(&http, &addon, &first, &second).await,
        _ => Ok(()),
    }
}

async fn search(http: &reqwest::Client, addon: &Addon, query: &str) -> Result<()> {
    for catalog in addon.manifest.search_catalogs() {
        let found = addon.search(http, &catalog, query).await?;
        println!("{}/{}: {} titluri", catalog.kind, catalog.id, found.len());
        for title in found.iter().take(10) {
            println!("  {} {} ({:?})", title.id, title.name, title.year());
        }
    }
    Ok(())
}

async fn meta(http: &reqwest::Client, addon: &Addon, kind: &str, id: &str) -> Result<()> {
    let meta = addon.meta(http, kind, id).await?;
    println!(
        "{} ({:?}), {:?} min",
        meta.name,
        meta.year(),
        meta.minutes()
    );
    println!("genuri: {:?}", meta.genre_list());
    println!("distribuție: {:?}", meta.cast_list());
    println!("regie: {:?}", meta.directors());
    println!("episoade: {}", meta.videos.len());
    for video in meta.videos.iter().take(5) {
        println!("  {} {}", video.id, video.label());
    }
    Ok(())
}

async fn streams(http: &reqwest::Client, addon: &Addon, kind: &str, id: &str) -> Result<()> {
    let found = addon.streams(http, kind, id).await?;
    println!("{} surse", found.len());
    for stream in &found {
        println!("  {} → {:?}", stream.label(), stream.play());
    }
    Ok(())
}

fn fail(error: anyhow::Error) -> ! {
    eprintln!("eroare: {error:#}");
    exit(1);
}
