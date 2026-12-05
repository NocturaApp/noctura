//! Rândurile „Pentru că ai văzut X” ca rânduri de carduri. Care filme intră e
//! în `noctura_core::because`, aceeași pe telefon; aici doar titlul tradus și cardurile.

use crate::catalog::Shelf;
use crate::film::film_card;
use crate::film_pool::Pool;
use crate::lang::tr;
use crate::taste::Taste;

pub fn because_shelves(pool: &Pool, taste: &Taste, seed: u64, now: u64) -> Vec<Shelf> {
    let mut shelves = Vec::new();
    for (anchor, films) in noctura_core::because::because_rows(pool, taste, seed, now) {
        let name = tr("Pentru că ai văzut {}").replace("{}", &anchor.title);
        shelves.push(Shelf::new(name, films.iter().map(film_card).collect()));
    }
    shelves
}
