//! Curățenia cache-ului cap-coadă, cu un motor adevărat pornit pe un folder
//! temporar: fișiere mici în loc de filme, fără rețea (motorul nu iese în rețea
//! la pornire, iar curățenia doar citește și șterge foldere).

use std::fs::File;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use noctura_torrent::{CacheMode, Engine, Network, Policy};

/// Un „film” de `kb` KB, deschis ultima dată acum `age` minute.
fn film(cache: &Path, name: &str, kb: usize, age: u64) {
    let folder = cache.join(name);
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("film.mp4"), vec![7u8; kb * 1024]).unwrap();
    let opened = SystemTime::now() - Duration::from_secs(age * 60);
    File::open(&folder).unwrap().set_modified(opened).unwrap();
}

/// Curățenia merge pe firele motorului; așteptăm să dispară ce trebuie.
fn wait_until_gone(path: &Path) -> bool {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        if !path.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

#[test]
fn over_the_limit_the_oldest_film_goes_and_kept_ones_stay() {
    let cache = tempfile::tempdir().unwrap();
    film(cache.path(), "vechi", 600, 300);
    film(cache.path(), "pastrat", 600, 200);
    film(cache.path(), "nou", 600, 1);
    let engine = Engine::start(cache.path().to_path_buf(), &Network::direct()).unwrap();
    engine.set_policy(Policy {
        cache: CacheMode::Limit(1024 * 1024),
        keep: vec!["pastrat".to_string()],
        seed_for: None,
    });
    engine.clean();
    assert!(wait_until_gone(&cache.path().join("vechi")));
    // Fără „vechi” rămân 1,2 MB, tot peste limită: pleacă „nou”, dar nu „pastrat”.
    assert!(wait_until_gone(&cache.path().join("nou")));
    assert!(cache.path().join("pastrat").exists());
}

#[test]
fn keep_all_deletes_nothing() {
    let cache = tempfile::tempdir().unwrap();
    film(cache.path(), "vechi", 600, 300);
    let engine = Engine::start(cache.path().to_path_buf(), &Network::direct()).unwrap();
    engine.set_policy(Policy {
        cache: CacheMode::KeepAll,
        keep: Vec::new(),
        seed_for: None,
    });
    engine.clean();
    std::thread::sleep(Duration::from_millis(500));
    assert!(cache.path().join("vechi").exists());
}
