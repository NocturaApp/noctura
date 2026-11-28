//! Un câmp pe care add-on-urile îl scriu în mai multe feluri: același `releaseInfo`
//! vine ca „1968” sau ca 1968, `genres` ca listă sau ca un singur text. Îl primim
//! oricum și îl citim după aceea, în loc să aruncăm tot titlul pentru un câmp.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Loose {
    Text(String),
    Number(f64),
    List(Vec<String>),
}

impl Loose {
    /// Primul text: „1968”, „96 min” sau primul gen din listă.
    pub fn first(&self) -> Option<String> {
        let text = match self {
            Loose::Text(text) => text.trim().to_string(),
            Loose::Number(number) => number.to_string(),
            Loose::List(items) => items.first()?.trim().to_string(),
        };
        match text.is_empty() {
            true => None,
            false => Some(text),
        }
    }

    /// Toate textele; un singur text cu virgule („Drama, Horror”) se desparte.
    pub fn all(&self) -> Vec<String> {
        let mut found = Vec::new();
        let pieces = match self {
            Loose::Text(text) => text.split(',').map(str::to_string).collect(),
            Loose::Number(number) => vec![number.to_string()],
            Loose::List(items) => items.clone(),
        };
        for piece in pieces {
            let piece = piece.trim();
            if !piece.is_empty() {
                found.push(piece.to_string());
            }
        }
        found
    }

    /// Un număr întreg mic: sezonul, episodul.
    pub fn number(&self) -> Option<u32> {
        match self {
            Loose::Number(number) if *number >= 0. => Some(*number as u32),
            _ => self.first()?.parse().ok(),
        }
    }

    /// Primele patru cifre: anul din „1968”, „2011–2019” sau „1922-12-19”.
    pub fn year(&self) -> Option<u32> {
        let text = self.first()?;
        let start: String = text.chars().take(4).collect();
        start.parse().ok()
    }

    /// Minutele din „96 min” sau „1h 36min”; altfel `None`.
    pub fn minutes(&self) -> Option<u32> {
        let text = self.first()?;
        let mut digits = String::new();
        for letter in text.chars() {
            match letter.is_ascii_digit() {
                true => digits.push(letter),
                false => break,
            }
        }
        match text.contains('h') {
            // „1h 36min” e rar; nu ghicim, mai bine nimic decât o durată greșită.
            true => None,
            false => digits.parse().ok(),
        }
    }
}
