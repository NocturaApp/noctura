//! Limba sistemului, pentru prima pornire: cine are macOS sau Windows în
//! spaniolă vede Noctura direct în spaniolă, fără să caute prin Setări.

use crate::lang::{ALL, Lang};

/// „ro-RO”, „pt_BR” sau „zh-Hans-CN” dau limba după prima bucată; o limbă pe
/// care n-o avem, sau un sistem care nu spune, dă engleza.
pub fn system_lang() -> Lang {
    let Some(locale) = sys_locale::get_locale() else {
        return Lang::En;
    };
    lang_of(&locale)
}

pub fn lang_of(locale: &str) -> Lang {
    let first = locale.split(['-', '_']).next().unwrap_or("");
    let first = first.to_lowercase();
    for lang in ALL {
        if lang.code() == first {
            return lang;
        }
    }
    Lang::En
}
