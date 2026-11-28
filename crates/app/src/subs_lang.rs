//! Numele limbilor subtitrărilor. Add-on-urile dau coduri, de obicei pe trei
//! litere și uneori în două feluri pentru aceeași limbă („rum” și „ron”); în
//! meniul playerului omul trebuie să vadă „Indoneziană”, nu „IND”.

use crate::lang::tr;

/// Codul pe două litere, cele două coduri pe trei litere și numele în română.
/// Un cod pe care nu-l știm rămâne cum a venit, cu majuscule.
const LANGS: [(&str, &str, &str, &str); 50] = [
    ("ro", "rum", "ron", "Română"),
    ("en", "eng", "eng", "Engleză"),
    ("fr", "fre", "fra", "Franceză"),
    ("de", "ger", "deu", "Germană"),
    ("es", "spa", "spa", "Spaniolă"),
    ("it", "ita", "ita", "Italiană"),
    ("hu", "hun", "hun", "Maghiară"),
    ("pt", "por", "por", "Portugheză"),
    ("pob", "pob", "pob", "Portugheză (Brazilia)"),
    ("ar", "ara", "ara", "Arabă"),
    ("bg", "bul", "bul", "Bulgară"),
    ("zh", "chi", "zho", "Chineză"),
    ("hr", "hrv", "hrv", "Croată"),
    ("cs", "cze", "ces", "Cehă"),
    ("da", "dan", "dan", "Daneză"),
    ("nl", "dut", "nld", "Olandeză"),
    ("fi", "fin", "fin", "Finlandeză"),
    ("el", "gre", "ell", "Greacă"),
    ("he", "heb", "heb", "Ebraică"),
    ("hi", "hin", "hin", "Hindi"),
    ("id", "ind", "ind", "Indoneziană"),
    ("ja", "jpn", "jpn", "Japoneză"),
    ("ko", "kor", "kor", "Coreeană"),
    ("ms", "may", "msa", "Malaeză"),
    ("no", "nor", "nob", "Norvegiană"),
    ("fa", "per", "fas", "Persană"),
    ("pl", "pol", "pol", "Poloneză"),
    ("ru", "rus", "rus", "Rusă"),
    ("sr", "scc", "srp", "Sârbă"),
    ("sk", "slo", "slk", "Slovacă"),
    ("sl", "slv", "slv", "Slovenă"),
    ("sv", "swe", "swe", "Suedeză"),
    ("tr", "tur", "tur", "Turcă"),
    ("uk", "ukr", "ukr", "Ucraineană"),
    ("eu", "baq", "eus", "Bască"),
    ("bn", "ben", "ben", "Bengaleză"),
    ("bs", "bos", "bos", "Bosniacă"),
    ("ca", "cat", "cat", "Catalană"),
    ("et", "est", "est", "Estonă"),
    ("ml", "mal", "mal", "Malayalam"),
    ("th", "tha", "tha", "Thailandeză"),
    ("vi", "vie", "vie", "Vietnameză"),
    ("is", "ice", "isl", "Islandeză"),
    ("lv", "lav", "lav", "Letonă"),
    ("lt", "lit", "lit", "Lituaniană"),
    ("mk", "mac", "mkd", "Macedoneană"),
    ("sq", "alb", "sqi", "Albaneză"),
    ("gl", "glg", "glg", "Galiciană"),
    ("zgh", "zgh", "zgh", "Tamazight"),
    ("ur", "urd", "urd", "Urdu"),
];

/// Același cod pentru aceeași limbă: „rum”, „ron” și „ro” sunt toate româna.
pub fn lang_key(code: &str) -> String {
    let code = code.trim().to_lowercase();
    for (two, old, new, _) in LANGS {
        if code == two || code == old || code == new {
            return two.to_string();
        }
    }
    code
}

/// Numele limbii, în limba aplicației.
pub fn lang_label(code: &str) -> String {
    let key = lang_key(code);
    for (two, _, _, name) in LANGS {
        if key == two {
            return tr(name).to_string();
        }
    }
    key.to_uppercase()
}
