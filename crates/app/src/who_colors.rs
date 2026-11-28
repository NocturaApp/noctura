//! Culorile avatarelor de profil. Fiecare profil nou ia următoarea culoare, ca
//! profilurile să se deosebească dintr-o privire, și pe ecranul „Cine se uită?”.

pub const COLORS: [u32; 6] = [0x3B5BA9, 0xE5484D, 0x2F9E6E, 0xC27C0E, 0x8E4EC6, 0x0E8A9E];

/// Culoarea de pe locul `index`; un număr prea mare din fișier o ia de la capăt.
pub fn avatar_color(index: usize) -> u32 {
    COLORS[index % COLORS.len()]
}
