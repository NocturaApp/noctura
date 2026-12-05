//! Numele și codul fiecărei limbi. Numele e scris în limba lui, ca oricine să
//! și-o găsească în listă; codul e cel din fișierul `language` al profilului și
//! cel al subtitrărilor (`subs_lang.rs`).

use crate::lang::Lang;

impl Lang {
    pub fn name(self) -> &'static str {
        match self {
            Lang::Ro => "Română",
            Lang::En => "English",
            Lang::Zh => "中文",
            Lang::Hi => "हिन्दी",
            Lang::Es => "Español",
            Lang::Ar => "العربية",
            Lang::Fr => "Français",
            Lang::Bn => "বাংলা",
            Lang::Pt => "Português",
            Lang::Ru => "Русский",
            Lang::Id => "Bahasa Indonesia",
            Lang::Ur => "اردو",
            Lang::De => "Deutsch",
            Lang::Ja => "日本語",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Ro => "ro",
            Lang::En => "en",
            Lang::Zh => "zh",
            Lang::Hi => "hi",
            Lang::Es => "es",
            Lang::Ar => "ar",
            Lang::Fr => "fr",
            Lang::Bn => "bn",
            Lang::Pt => "pt",
            Lang::Ru => "ru",
            Lang::Id => "id",
            Lang::Ur => "ur",
            Lang::De => "de",
            Lang::Ja => "ja",
        }
    }
}
