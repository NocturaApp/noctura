//! Paleta Noctura, „marea la apus” din PLAN.md. Toate culorile stau aici, ca să le
//! putem schimba dintr-un singur loc. Valorile sunt hex: 0xRRGGBB sau 0xRRGGBBAA.

/// Fundalul: albastru-cerneală, nu negru pur, ca imaginile să iasă în evidență.
pub const BG: u32 = 0x0B0F1A;
/// Fundalul, dar transparent; capătul gradientelor de peste imagini.
pub const BG_CLEAR: u32 = 0x0B0F1A00;
/// Suprafața cardurilor cât timp imaginea încă se încarcă.
pub const SURFACE: u32 = 0x151B2B;
/// Stratul care pulsează peste `SURFACE` cât poza e pe drum (`skeleton.rs`).
pub const SKELETON: u32 = 0x232B3F;

pub const TEXT: u32 = 0xFFFFFF;
/// Text pe imagini: puțin mai cald decât albul pur, dar tot ușor de citit.
pub const TEXT_ON_ART: u32 = 0xE2E7F2;
pub const TEXT_MUTED: u32 = 0xB8C0D4;

/// Accentul coral: progres, fila activă, logo.
pub const ACCENT: u32 = 0xFF7A59;
/// Turcoaz: „IP protejat”, „pregătit”.
pub const SAFE: u32 = 0x4FD1C5;
/// Atenție: erori de sursă, „prea lent”, conexiune fără VPN.
pub const WARN: u32 = 0xF5C46B;
