//! Completarea șabloanelor din definiții: `{query}` și `{page}` în adresa căutării,
//! `{id}` în adresa .torrent. Valorile se codează pentru URL, ca un text cu „&” sau
//! „#” să nu schimbe adresa altfel decât a vrut autorul definiției.

/// Paginile încep de la 1, ca la majoritatea API-urilor (inclusiv Internet Archive).
pub fn search_url(pattern: &str, query: &str, page: u32) -> String {
    // `{query}` întâi: textul codat nu mai are acolade, deci nu poate păcăli `{page}`.
    let with_query = pattern.replace("{query}", &urlencoding::encode(query.trim()));
    with_query.replace("{page}", &page.to_string())
}

pub fn torrent_url(pattern: &str, id: &str) -> String {
    pattern.replace("{id}", &urlencoding::encode(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_the_query_and_fills_the_page() {
        let url = search_url(
            "https://x.org/s?q={query}&p={page}",
            " big buck & bunny ",
            2,
        );
        assert_eq!(url, "https://x.org/s?q=big%20buck%20%26%20bunny&p=2");
    }

    #[test]
    fn query_cannot_inject_a_page() {
        let url = search_url("https://x.org/s?q={query}&p={page}", "{page}", 1);
        assert_eq!(url, "https://x.org/s?q=%7Bpage%7D&p=1");
    }

    #[test]
    fn diacritics_are_encoded() {
        let url = search_url("https://x.org/s?q={query}", "țară", 1);
        assert_eq!(url, "https://x.org/s?q=%C8%9Bar%C4%83");
    }

    #[test]
    fn fills_the_torrent_id_twice() {
        let url = torrent_url(
            "https://archive.org/download/{id}/{id}_archive.torrent",
            "abc-1",
        );
        assert_eq!(
            url,
            "https://archive.org/download/abc-1/abc-1_archive.torrent"
        );
    }
}
