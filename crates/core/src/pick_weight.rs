//! Două părți din scorul unui candidat (`pick_score.rs`): câți seederi are și cât
//! de greu e fișierul de adus. Un fișier uriaș de aceeași calitate (un remux de
//! 25 GB în loc de 2 GB) cere de zece ori mai mulți octeți pe secundă de film, așa
//! că pornește greu și se oprește des chiar cu mulți peers.

/// Peste atâția seederi nu mai contează câți sunt: numerele mari sunt des umflate.
const SEEDERS_CAP: u32 = 500;
/// Cât contăm pentru o sursă care nu spune seederii (de exemplu Public Domain Movies).
const SEEDERS_UNKNOWN: u32 = 5;
const SEEDERS_MAX_POINTS: f64 = 30.;

/// Sub atât pe minut de film (cam 2,7 Mbps) un fișier e ușor de adus din rețea.
const LIGHT_PER_MINUTE: f64 = 20. * 1024. * 1024.;
/// Peste atât (cam 20 Mbps) e greu: aproape nicio conexiune nu-l ține din urmă.
const HEAVY_PER_MINUTE: f64 = 150. * 1024. * 1024.;
pub const WEIGHT_MAX_POINTS: f64 = 25.;
/// Durata presupusă când nu știm cât ține filmul.
const TYPICAL_MINUTES: u32 = 110;

/// Până la 30 de puncte. Cresc tot mai încet (logaritmic), ca 800 de seederi să
/// bată 170, dar fără ca diferența dintre 400 și 500 să mai conteze mult.
pub fn seeder_points(seeders: Option<u32>) -> u32 {
    let seeders = seeders.unwrap_or(SEEDERS_UNKNOWN).min(SEEDERS_CAP);
    let share = (1. + seeders as f64).ln() / (1. + SEEDERS_CAP as f64).ln();
    (share * SEEDERS_MAX_POINTS).round() as u32
}

/// Până la 25 de puncte pentru un fișier ușor, nimic pentru unul foarte greu.
/// Fără mărime, jumătate: nu-l pedepsim, dar nici nu-l credem ușor.
pub fn weight_points(size: Option<u64>, minutes: Option<u32>) -> u32 {
    let Some(size) = size else {
        return (WEIGHT_MAX_POINTS / 2.) as u32;
    };
    let minutes = minutes.filter(|m| *m > 0).unwrap_or(TYPICAL_MINUTES);
    let per_minute = size as f64 / minutes as f64;
    let heavy = (per_minute - LIGHT_PER_MINUTE) / (HEAVY_PER_MINUTE - LIGHT_PER_MINUTE);
    let light = 1. - heavy.clamp(0., 1.);
    (light * WEIGHT_MAX_POINTS).round() as u32
}
