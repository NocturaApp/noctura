//! Sursa web dintr-un magnet: parametrul `ws` (BEP 19), pe care îl pune de pildă
//! Noctura Server în linkurile filmelor lui. Un magnet n-are `url-list`, deci fără
//! asta filmul n-ar avea sursă web când nimeni nu-l are. Aici adresa e chiar
//! fișierul, nu un folder ca în `.torrent`, deci o luăm doar la un singur fișier.

use url::form_urlencoded::parse;

pub fn magnet_url(source: &str, single_file: bool) -> Option<String> {
    if !single_file {
        return None;
    }
    let query = source.strip_prefix("magnet:?")?;
    for (key, value) in parse(query.as_bytes()) {
        // Doar HTTPS, ca la `.torrent`: pe HTTP filmul s-ar putea schimba pe drum.
        if key == "ws" && value.starts_with("https://") {
            return Some(value.into_owned());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::magnet_url;

    #[test]
    fn reads_the_https_web_seed() {
        let magnet = "magnet:?xt=urn:btih:ab&dn=Sintel&ws=https%3A%2F%2Fa.example%2Fseed%2F1%2FSintel%2520(2010).mp4";
        let url = magnet_url(magnet, true);
        assert_eq!(
            url.as_deref(),
            Some("https://a.example/seed/1/Sintel%20(2010).mp4")
        );
        assert_eq!(magnet_url(magnet, false), None);
        assert_eq!(
            magnet_url("magnet:?xt=urn:btih:ab&ws=http%3A%2F%2Fa", true),
            None
        );
    }
}
