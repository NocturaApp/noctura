//! Adresa unei cereri: `{bază}/{resursă}/{tip}/{id}[/{extra}].json`, cu `extra` ca
//! `search=…&skip=…`. Valorile se codează ca în adresele web, dar „:” rămâne așa,
//! fiindcă id-ul unui episod (`tt…:1:2`) e scris cu el și unele add-on-uri sunt doar
//! fișiere statice, care nu decodează nimic.

pub fn resource_url(
    base: &str,
    resource: &str,
    kind: &str,
    id: &str,
    extra: &[(String, String)],
) -> String {
    let mut url = format!("{base}/{resource}/{}/{}", piece(kind), piece(id));
    if !extra.is_empty() {
        let mut pairs = Vec::new();
        for (name, value) in extra {
            pairs.push(format!("{}={}", piece(name), urlencoding::encode(value)));
        }
        url.push('/');
        url.push_str(&pairs.join("&"));
    }
    url.push_str(".json");
    url
}

fn piece(text: &str) -> String {
    urlencoding::encode(text).replace("%3A", ":")
}
