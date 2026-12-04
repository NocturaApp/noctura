//! Bucățile reglabile ale modului Pro (`subs_pro.rs`), ca liste: numerele (cu
//! pas, minim și maxim) și culorile. Așa Setările desenează câte un rând pentru
//! fiecare, fără cod scris de mână pentru fiecare reglaj.

use crate::subs_pro::SubPro;

#[derive(Clone, Copy, PartialEq)]
pub enum Num {
    Size,
    TextOpacity,
    OutlineSize,
    ShadowSize,
    BackOpacity,
    Lift,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Paint {
    Text,
    Outline,
    Shadow,
    Back,
}

impl Num {
    /// Minimul, maximul și pasul butoanelor − și +.
    pub fn range(self) -> (f32, f32, f32) {
        match self {
            Num::Size => (50., 300., 10.),
            Num::TextOpacity | Num::BackOpacity => (0., 100., 10.),
            Num::OutlineSize | Num::ShadowSize => (0., 10., 0.5),
            Num::Lift => (0., 50., 2.),
        }
    }

    pub fn get(self, pro: &SubPro) -> f32 {
        match self {
            Num::Size => pro.size,
            Num::TextOpacity => pro.text_opacity,
            Num::OutlineSize => pro.outline_size,
            Num::ShadowSize => pro.shadow_size,
            Num::BackOpacity => pro.back_opacity,
            Num::Lift => pro.lift,
        }
    }

    pub fn set(self, pro: &mut SubPro, value: f32) {
        let (min, max, _) = self.range();
        let value = value.clamp(min, max);
        match self {
            Num::Size => pro.size = value,
            Num::TextOpacity => pro.text_opacity = value,
            Num::OutlineSize => pro.outline_size = value,
            Num::ShadowSize => pro.shadow_size = value,
            Num::BackOpacity => pro.back_opacity = value,
            Num::Lift => pro.lift = value,
        }
    }

    /// Valoarea pe ecran: procente, sau pixeli cu o zecimală la contur și umbră.
    pub fn shown(self, pro: &SubPro) -> String {
        let value = self.get(pro);
        match self {
            Num::OutlineSize | Num::ShadowSize => format!("{value:.1}"),
            _ => format!("{value:.0}%"),
        }
    }
}

impl Paint {
    pub fn get(self, pro: &SubPro) -> u32 {
        match self {
            Paint::Text => pro.text,
            Paint::Outline => pro.outline,
            Paint::Shadow => pro.shadow,
            Paint::Back => pro.back,
        }
    }

    pub fn set(self, pro: &mut SubPro, rgb: u32) {
        match self {
            Paint::Text => pro.text = rgb,
            Paint::Outline => pro.outline = rgb,
            Paint::Shadow => pro.shadow = rgb,
            Paint::Back => pro.back = rgb,
        }
    }
}
