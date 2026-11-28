//! Vitezele văzute în cursă, ca parte din `Noctura` (PLAN.md, 4c, `source_stats`):
//! după fiecare cursă, viteza fiecărui candidat se scrie în bibliotecă pentru
//! toate sursele care l-au dat; la următorul „Redă”, scorul inițial le citește
//! ca mic bonus. Fără bibliotecă alegerea merge la fel, doar fără bonus.

use std::collections::HashMap;

use noctura_library::Speed;
use noctura_torrent::Measured;

use crate::noctura::Noctura;
use crate::pick::Wanted;
use crate::pick_group::Candidate;

impl Noctura {
    pub fn save_speeds(&self, racers: &[Candidate], measured: &[Measured]) {
        let Some(library) = &self.library else {
            return;
        };
        for seen in measured {
            let Some(racer) = racers.get(seen.index) else {
                continue;
            };
            for addon in &racer.addons {
                let speed = Speed {
                    source: addon.clone(),
                    infohash: seen.info_hash.clone(),
                    peers: i64::from(seen.peers),
                    bytes_per_s: seen.bytes_per_s,
                };
                if let Err(error) = library.save_speed(&speed) {
                    eprintln!("noctura: nu pot salva viteza sursei {addon}: {error:#}");
                }
            }
        }
    }

    /// Torrentul ia cea mai bună viteză văzută la el; sursa, media torentelor ei.
    pub fn known_speeds(&self, wanted: &mut Wanted) {
        let Some(library) = &self.library else {
            return;
        };
        let speeds = match library.recent_speeds() {
            Ok(speeds) => speeds,
            Err(error) => {
                eprintln!("noctura: nu pot citi vitezele surselor: {error:#}");
                return;
            }
        };
        let mut sums: HashMap<String, (f64, u32)> = HashMap::new();
        for speed in speeds {
            let best = wanted.speed_by_hash.entry(speed.infohash).or_insert(0.);
            *best = best.max(speed.bytes_per_s);
            let sum = sums.entry(speed.source).or_insert((0., 0));
            sum.0 += speed.bytes_per_s;
            sum.1 += 1;
        }
        for (source, (total, count)) in sums {
            wanted
                .speed_by_source
                .insert(source, total / f64::from(count));
        }
    }
}
