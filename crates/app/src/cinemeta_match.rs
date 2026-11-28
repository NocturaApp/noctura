//! Când e un titlu de pe archive.org același cu unul din Cinemeta? Doar când numele
//! se potrivește exact (fără majuscule, semne și anul din paranteză) și anul e
//! același. Fără un motor de potriviri: mai bine metadatele de la archive.org decât
//! ale altui film cu nume asemănător.

use swell_addons::Preview;

/// Titlul fără ce e în paranteză: „Nosferatu (1922)” → „Nosferatu”.
pub fn plain_title(title: &str) -> &str {
    let mut name = title;
    for mark in ['(', '['] {
        if let Some((before, _)) = name.split_once(mark)
            && !before.trim().is_empty()
        {
            name = before;
        }
    }
    name.trim()
}

/// „Night of the Living Dead (1968)” → „nightofthelivingdead”.
pub fn title_key(title: &str) -> String {
    let mut key = String::new();
    for letter in plain_title(title).chars() {
        if letter.is_alphanumeric() {
            key.extend(letter.to_lowercase());
        }
    }
    key
}

/// Anul scris în titlu, ca la „Nosferatu (1922)”: patru cifre între 1880 și 2100.
pub fn year_in(title: &str) -> Option<u32> {
    let digits: Vec<char> = title.chars().collect();
    for start in 0..digits.len() {
        let piece: String = digits.iter().skip(start).take(4).collect();
        let before = start == 0 || !digits[start - 1].is_ascii_digit();
        let after = digits
            .get(start + 4)
            .is_none_or(|next| !next.is_ascii_digit());
        if let Ok(year) = piece.parse::<u32>()
            && piece.len() == 4
            && before
            && after
            && (1880..=2100).contains(&year)
        {
            return Some(year);
        }
    }
    None
}

/// Primul titlu cu același nume (oricare din `names`) și același an.
pub fn pick(found: &[Preview], names: &[String], year: u32) -> Option<Preview> {
    let mut keys = Vec::new();
    for name in names {
        let key = title_key(name);
        if !key.is_empty() {
            keys.push(key);
        }
    }
    for preview in found {
        if preview.year() == Some(year) && keys.contains(&title_key(&preview.name)) {
            return Some(preview.clone());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preview(id: &str, name: &str, year: u32) -> Preview {
        let info = swell_addons::Loose::Text(year.to_string());
        Preview {
            id: id.to_string(),
            kind: "movie".to_string(),
            name: name.to_string(),
            poster: None,
            release_info: Some(info),
            ..Preview::default()
        }
    }

    #[test]
    fn same_name_and_year_matches_only_that_film() {
        let found = [
            preview("tt5040012", "Nosferatu", 2024),
            preview("tt0013442", "Nosferatu", 1922),
        ];
        let names = ["Nosferatu (1922)".to_string()];
        assert_eq!(pick(&found, &names, 1922).unwrap().id, "tt0013442");
        assert!(pick(&found, &names, 1979).is_none());
        let other = ["Nosferatu the Vampyre".to_string()];
        assert!(pick(&found, &other, 1922).is_none());
    }

    #[test]
    fn years_come_from_titles_too() {
        assert_eq!(year_in("Nosferatu (1922)"), Some(1922));
        assert_eq!(year_in("Charade ( 1963) Cary Grant"), Some(1963));
        assert_eq!(year_in("Metropolis 1927 English Version"), Some(1927));
        assert_eq!(year_in("Big Buck Bunny 1080p"), None);
        assert_eq!(
            title_key("The General (complete & clearer) (1926)"),
            "thegeneral"
        );
    }
}
