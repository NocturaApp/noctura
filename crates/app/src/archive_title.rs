//! Titlurile de pe Internet Archive sunt scrise de cine a urcat filmul, deci vin
//! adesea cu anul și alte note lipite de nume: „Nekromantik(1987) ENGLISH HARD SUB”.
//! Păstrăm numele de dinaintea anului din paranteze, iar anul îl luăm de acolo
//! când rezultatul nu-l are separat. Restul titlurilor rămân cum sunt.

/// Titlul curat și anul, din titlul urcat și anul știut (dacă e).
pub fn tidy(title: &str, year: Option<u32>) -> (String, Option<u32>) {
    let Some((start, found)) = year_in_brackets(title) else {
        return (title.trim().to_string(), year);
    };
    let name = title[..start].trim();
    // „(1987) Nekromantik”: fără nimic înainte, titlul rămâne întreg.
    if name.is_empty() {
        return (title.trim().to_string(), year.or(Some(found)));
    }
    (name.to_string(), year.or(Some(found)))
}

/// Unde începe primul „(1987)” sau „[1987]” din titlu și ce an e.
fn year_in_brackets(title: &str) -> Option<(usize, u32)> {
    let bytes = title.as_bytes();
    for start in 0..bytes.len() {
        let open = bytes[start];
        if open != b'(' && open != b'[' {
            continue;
        }
        let Some(inside) = title.get(start + 1..start + 5) else {
            continue;
        };
        let close = bytes.get(start + 5).copied();
        let closes = matches!((open, close), (b'(', Some(b')')) | (b'[', Some(b']')));
        if let (true, Ok(year)) = (closes, inside.parse::<u32>()) {
            if (1880..=2100).contains(&year) {
                return Some((start, year));
            }
        }
    }
    None
}
