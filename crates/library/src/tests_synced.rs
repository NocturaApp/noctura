//! Testele pentru `synced.rs`: o poziție de pe alt dispozitiv intră doar dacă e
//! mai nouă decât a noastră și își păstrează ora, iar un film necunoscut încă
//! ajunge în bibliotecă odată cu ea.

use crate::Library;
use crate::tests::{file, title};

#[test]
fn a_saved_position_comes_out_with_its_time() {
    let library = Library::open_in_memory().unwrap();
    let id = library.watch(&title("Sintel"), &file("aa", 0)).unwrap();
    library.save_position(id, 30., 600.).unwrap();
    let synced = library.synced_file(id).unwrap().unwrap();
    assert_eq!(synced.known.title.name, "Sintel");
    assert_eq!(synced.position_s, 30.);
    assert_eq!(synced.duration_s, 600.);
    assert!(synced.changed_ms > 1_700_000_000_000);
    assert_eq!(library.all_synced().unwrap().len(), 1);
}

#[test]
fn only_a_newer_position_is_taken() {
    let laptop = Library::open_in_memory().unwrap();
    let id = laptop.watch(&title("Sintel"), &file("aa", 0)).unwrap();
    laptop.save_position(id, 30., 600.).unwrap();
    let mut synced = laptop.synced_file(id).unwrap().unwrap();

    // Telefonul nu știa filmul: îl învață odată cu poziția, cu ora laptopului.
    let phone = Library::open_in_memory().unwrap();
    assert!(phone.apply_synced(&synced).unwrap());
    let there = phone.find_file("aa", 0).unwrap().unwrap();
    assert_eq!(there.title.name, "Sintel");
    let back = phone.all_synced().unwrap().remove(0);
    assert_eq!(back.changed_ms, synced.changed_ms);
    assert_eq!(phone.progress_of("aa", 0).unwrap().unwrap().position_s, 30.);

    // O poziție mai veche nu trece peste cea de acum; una mai nouă, da.
    synced.position_s = 10.;
    synced.changed_ms -= 1000;
    assert!(!phone.apply_synced(&synced).unwrap());
    synced.position_s = 50.;
    synced.changed_ms += 5000;
    assert!(phone.apply_synced(&synced).unwrap());
    assert_eq!(phone.progress_of("aa", 0).unwrap().unwrap().position_s, 50.);
}
