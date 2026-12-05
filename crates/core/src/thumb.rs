//! Aprecierea unui titlu din fereastra de detalii: 👍, 👎 sau nimic. E cel mai
//! limpede semnal pe care îl poate da omul, așa că în `note_weight.rs` cântărește
//! mult: un 👍 trage în sus regizorul, genul și actorii, un 👎 îi trage în jos,
//! iar titlul respins nu mai apare în recomandări (`rank::done`).

use crate::taste::Taste;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Thumb {
    #[default]
    None,
    Up,
    Down,
}

impl Taste {
    pub fn thumb_of(&self, id: &str) -> Thumb {
        match self.note_of(id) {
            Some(note) if note.liked => Thumb::Up,
            Some(note) if note.disliked => Thumb::Down,
            _ => Thumb::None,
        }
    }

    pub fn rate(&mut self, id: &str, title: &str, thumb: Thumb, now: u64) {
        let note = self.touch(id, title, now);
        note.liked = thumb == Thumb::Up;
        note.disliked = thumb == Thumb::Down;
    }
}

/// Ce rămâne după o apăsare: același buton încă o dată îl stinge, celălalt îl înlocuiește.
pub fn after_press(now: Thumb, pressed: Thumb) -> Thumb {
    match now == pressed {
        true => Thumb::None,
        false => pressed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_press_takes_the_rating_back() {
        assert_eq!(after_press(Thumb::None, Thumb::Up), Thumb::Up);
        assert_eq!(after_press(Thumb::Up, Thumb::Up), Thumb::None);
        assert_eq!(after_press(Thumb::Up, Thumb::Down), Thumb::Down);
    }

    #[test]
    fn the_rating_is_kept_in_the_note() {
        let mut taste = Taste::default();
        taste.rate("tt1", "Heat", Thumb::Down, 10);
        assert_eq!(taste.thumb_of("tt1"), Thumb::Down);
        taste.rate("tt1", "Heat", Thumb::Up, 20);
        assert_eq!(taste.thumb_of("tt1"), Thumb::Up);
        assert_eq!(taste.thumb_of("tt2"), Thumb::None);
    }
}
