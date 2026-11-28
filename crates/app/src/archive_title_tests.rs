//! Teste pentru `archive_title.rs`: anul din paranteze iese din titlu.

use crate::archive_title::tidy;

#[test]
fn cuts_the_year_and_what_follows() {
    let (name, year) = tidy("Nekromantik(1987) ENGLISH HARD SUB", None);
    assert_eq!(name, "Nekromantik");
    assert_eq!(year, Some(1987));
}

#[test]
fn keeps_the_known_year_and_plain_titles() {
    assert_eq!(
        tidy("Bluebeard [1944]", Some(1945)),
        ("Bluebeard".to_string(), Some(1945))
    );
    assert_eq!(
        tidy("The Naked Witch", None),
        ("The Naked Witch".to_string(), None)
    );
    // Un număr care nu e an rămâne în titlu.
    assert_eq!(tidy("Room (237)", None), ("Room (237)".to_string(), None));
}

#[test]
fn keeps_a_title_that_starts_with_the_year() {
    assert_eq!(
        tidy("(1987) Nekromantik", None),
        ("(1987) Nekromantik".to_string(), Some(1987))
    );
}
