//! Date de demonstrație pentru fereastra de detalii. Pentru Sintel avem tot ce
//! arată designul; pentru restul luăm imaginea și anul din cardurile demo și o
//! descriere scurtă. Le înlocuim cu metadatele reale când există.

use crate::catalog::Details;
use crate::demo;

pub fn details(name: &'static str) -> Details {
    if name == "Sintel" {
        return sintel();
    }
    let (art, meta) = find_card(name);
    Details {
        name,
        art,
        meta,
        about: about(name),
        facts: vec![("Subtitrări", "Română, Engleză")],
        progress: None,
        resume_at: None,
        left: None,
    }
}

fn sintel() -> Details {
    Details {
        name: "Sintel",
        art: "sintel",
        meta: "2010 · 15 min",
        about: "O tânără pornește într-o căutare lungă și periculoasă după puiul de dragon pe care l-a crescut. Scurtmetraj realizat de Blender Foundation, integral cu unelte open-source.",
        facts: vec![
            ("Regie", "Colin Levy"),
            ("Genuri", "Animație, Fantasy"),
            ("Licență", "CC BY 3.0"),
            ("Subtitrări", "Română, Engleză"),
        ],
        progress: Some(0.42),
        resume_at: Some("6:12"),
        left: Some("8 min rămase"),
    }
}

/// Imaginea și anul din rândurile de pe Acasă. Căutăm întâi în rândurile pe
/// categorii, unde detaliile sunt „an · durată”, nu „Rămas … min”.
fn find_card(name: &str) -> (&'static str, &'static str) {
    let mut shelves = demo::shelves();
    shelves.push(demo::continue_watching());
    for shelf in shelves {
        for card in shelf.cards {
            if card.name == name {
                return (card.art, card.info);
            }
        }
    }
    ("sintel", "")
}

pub fn about(name: &str) -> &'static str {
    match name {
        "Spring" => "O păstoriță și câinele ei înfruntă spiritele vechi ale pădurii.",
        "Cosmos Laundromat" => {
            "O oaie fără chef de viață primește o ofertă ciudată de la un vânzător misterios."
        }
        "Big Buck Bunny" => {
            "Un iepure uriaș și blând se răzbună pe trei rozătoare care îl tot necăjesc."
        }
        "Elephants Dream" => "Doi bărbați rătăcesc printr-o mașinărie imensă și ciudată.",
        "Tears of Steel" => "Un grup de oameni de știință încearcă să salveze lumea de roboți.",
        "Charge" => "Scurtmetraj de acțiune al Blender Studio.",
        _ => "Film clasic, liber de drepturi de autor.",
    }
}
