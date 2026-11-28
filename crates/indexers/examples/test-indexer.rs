//! Comanda de depanare din PLAN.md, secțiunea 4: încarcă o definiție, caută și
//! scrie rezultatele brute, nefiltrate, ca autorul unei surse să vadă ce citește Noctura.
//! `cargo run -p noctura-indexers --example test-indexer -- indexers/archive-org.json "big buck bunny" [pagina]`

use std::path::Path;
use std::process::exit;

use noctura_indexers::{Definition, SearchResult, Searcher};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("folosire: test-indexer <definiție.json> \"text căutat\" [pagina]");
        exit(2);
    }
    let page = match args.get(3) {
        Some(text) => text.parse().unwrap_or(1),
        None => 1,
    };
    let definition = match Definition::load(Path::new(&args[1])) {
        Ok(definition) => definition,
        Err(error) => fail(error),
    };
    // Aplicația are deja un runtime tokio (în motorul de torrent); exemplul își face unul.
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(error) => fail(error.into()),
    };
    let found = runtime.block_on(async {
        let searcher = Searcher::new()?;
        searcher.search(&definition, &args[2], page).await
    });
    match found {
        Ok(results) => print_results(&definition, page, &results),
        Err(error) => fail(error),
    }
}

fn print_results(definition: &Definition, page: u32, results: &[SearchResult]) {
    println!(
        "{} ({}), pagina {page}: {} rezultate",
        definition.name,
        definition.id,
        results.len()
    );
    for (index, result) in results.iter().enumerate() {
        println!("{:>3}. {}", index + 1, result.title);
        let size = match result.size {
            Some(bytes) => format!("{:.1} MB", bytes as f64 / 1e6),
            None => "necunoscută".to_string(),
        };
        let seeders = match result.seeders {
            Some(count) => count.to_string(),
            None => "—".to_string(),
        };
        println!("     mărime: {size}, seederi: {seeders}");
        print_link("magnet", &result.magnet);
        print_link("infohash", &result.infohash);
        print_link("torrent", &result.torrent);
    }
}

fn print_link(label: &str, link: &Option<String>) {
    if let Some(link) = link {
        println!("     {label}: {link}");
    }
}

/// `{:#}` arată și cauza: „căutarea în … n-a mers: timeout”.
fn fail(error: anyhow::Error) -> ! {
    eprintln!("eroare: {error:#}");
    exit(1);
}
