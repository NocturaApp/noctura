//! Ce torente folosește aplicația acum: cel din player și cele care încă trimit
//! altora după ce s-au terminat. Curățenia cache-ului nu le atinge, iar limita de
//! upload (PLAN.md, secțiunea 7) se aplică doar cât rulează un film.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

enum Use {
    /// Câte playere l-au deschis și nu l-au închis încă; de obicei unul. Pot fi
    /// două scurt timp, când „Redă” vine din nou înainte ca primul răspuns să sosească.
    Playing(u32),
    /// Seed după terminare; numărul („bonul”) deosebește un seed de cel de data
    /// trecută, ca un seed vechi să nu oprească torrentul pornit din nou între timp.
    Seeding(u64),
}

#[derive(Default)]
pub struct Uses {
    by_hash: HashMap<String, Use>,
    next_ticket: u64,
}

/// Starea e împărțită între firul ferestrei și task-urile motorului.
pub type SharedUses = Arc<Mutex<Uses>>;

impl Uses {
    pub fn play(&mut self, hash: &str) {
        let count = match self.by_hash.get(hash) {
            Some(Use::Playing(count)) => count + 1,
            _ => 1,
        };
        self.by_hash.insert(hash.to_string(), Use::Playing(count));
    }

    /// Un player s-a închis. Dă `true` dacă torrentul e încă deschis în altul.
    pub fn stop_playing(&mut self, hash: &str) -> bool {
        match self.by_hash.get(hash) {
            Some(Use::Playing(count)) if *count > 1 => {
                let left = count - 1;
                self.by_hash.insert(hash.to_string(), Use::Playing(left));
                true
            }
            Some(Use::Playing(_)) => {
                self.by_hash.remove(hash);
                false
            }
            _ => false,
        }
    }

    /// Începe seed-ul și dă bonul lui.
    pub fn seed(&mut self, hash: &str) -> u64 {
        self.next_ticket += 1;
        self.by_hash
            .insert(hash.to_string(), Use::Seeding(self.next_ticket));
        self.next_ticket
    }

    /// Seed-ul cu acest bon e încă al nostru (torrentul n-a fost pornit din nou)?
    pub fn still_seeding(&self, hash: &str, ticket: u64) -> bool {
        match self.by_hash.get(hash) {
            Some(Use::Seeding(t)) => *t == ticket,
            _ => false,
        }
    }

    pub fn is_playing(&self, hash: &str) -> bool {
        if let Some(Use::Playing(_)) = self.by_hash.get(hash) {
            return true;
        }
        false
    }

    pub fn is_seeding(&self, hash: &str) -> bool {
        if let Some(Use::Seeding(_)) = self.by_hash.get(hash) {
            return true;
        }
        false
    }

    pub fn forget(&mut self, hash: &str) {
        self.by_hash.remove(hash);
    }

    pub fn any_playing(&self) -> bool {
        for state in self.by_hash.values() {
            if let Use::Playing(_) = state {
                return true;
            }
        }
        false
    }

    /// Toate torentele în folosință, pentru curățenia cache-ului.
    pub fn hashes(&self) -> Vec<String> {
        self.by_hash.keys().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_play_cancels_the_old_seed() {
        let mut uses = Uses::default();
        uses.play("a");
        assert!(!uses.stop_playing("a"));
        let ticket = uses.seed("a");
        assert!(uses.still_seeding("a", ticket));
        assert!(uses.is_seeding("a"));
        uses.play("a");
        assert!(!uses.still_seeding("a", ticket));
        assert!(uses.any_playing());
        assert!(uses.is_playing("a") && !uses.is_seeding("a"));
    }

    #[test]
    fn two_quick_plays_need_two_closes() {
        let mut uses = Uses::default();
        uses.play("a");
        uses.play("a");
        assert!(uses.stop_playing("a"));
        assert!(!uses.stop_playing("a"));
        assert!(!uses.any_playing());
        assert!(uses.hashes().is_empty());
    }
}
