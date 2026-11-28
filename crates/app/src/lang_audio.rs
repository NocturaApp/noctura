//! Ce știm despre fiecare limbă când e vorba de sunetul filmului: steagurile pe
//! care le pun sursele (Torrentio scrie „🇬🇧 / 🇷🇺”) și codurile pistelor audio din
//! fișier („eng”, „rus”), după care alege mpv.

use crate::lang::Lang;

/// Steagurile care înseamnă limba aceasta în textul unei surse.
pub fn flags(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::Ro => &["🇷🇴", "🇲🇩"],
        Lang::En => &["🇬🇧", "🇺🇸"],
        Lang::Zh => &["🇨🇳", "🇹🇼"],
        Lang::Hi => &["🇮🇳"],
        Lang::Es => &["🇪🇸", "🇲🇽"],
        Lang::Ar => &["🇸🇦"],
        Lang::Fr => &["🇫🇷"],
        Lang::Bn => &["🇧🇩"],
        Lang::Pt => &["🇵🇹", "🇧🇷"],
        Lang::Ru => &["🇷🇺"],
        Lang::Id => &["🇮🇩"],
        Lang::Ur => &["🇵🇰"],
        Lang::De => &["🇩🇪"],
        Lang::Ja => &["🇯🇵"],
    }
}

/// Pistele audio pe care le vrem, în ordine: întâi engleza, limba originală a
/// celor mai multe filme din surse, apoi limba aleasă în aplicație. Fișierele
/// rusești au des dublajul ca pistă implicită, cu originalul englezesc alături.
pub fn audio_codes(lang: Lang) -> &'static str {
    match lang {
        Lang::Ro => "eng,en,ron,rum,ro",
        Lang::En => "eng,en",
        Lang::Zh => "eng,en,chi,zho,zh",
        Lang::Hi => "eng,en,hin,hi",
        Lang::Es => "eng,en,spa,es",
        Lang::Ar => "eng,en,ara,ar",
        Lang::Fr => "eng,en,fre,fra,fr",
        Lang::Bn => "eng,en,ben,bn",
        Lang::Pt => "eng,en,por,pt",
        Lang::Ru => "eng,en,rus,ru",
        Lang::Id => "eng,en,ind,id",
        Lang::Ur => "eng,en,urd,ur",
        Lang::De => "eng,en,ger,deu,de",
        Lang::Ja => "eng,en,jpn,ja",
    }
}
