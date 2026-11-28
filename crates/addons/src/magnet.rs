//! Linkul magnet al unei surse torrent. Trackerele vin din `sources`
//! (`tracker:udp://…`); un add-on care dă doar `infoHash` se bazează pe DHT, pe care
//! Noctura îl ține oprit implicit (PLAN.md, secțiunea 5), așa că atunci adăugăm câteva
//! trackere publice cunoscute, altfel motorul n-ar găsi pe nimeni.

const PUBLIC_TRACKERS: [&str; 4] = [
    "udp://tracker.opentrackr.org:1337/announce",
    "udp://open.demonii.com:1337/announce",
    "udp://tracker.openbittorrent.com:6969/announce",
    "udp://exodus.desync.com:6969/announce",
];

pub fn magnet(info_hash: &str, sources: &[String], name: Option<&str>) -> String {
    let mut link = format!("magnet:?xt=urn:btih:{}", info_hash.trim().to_lowercase());
    if let Some(name) = name {
        link.push_str(&format!("&dn={}", urlencoding::encode(name)));
    }
    let mut trackers = Vec::new();
    for source in sources {
        // `dht:` spune doar „caută în DHT”; restul e un tracker, cu sau fără prefix.
        if source.starts_with("dht:") {
            continue;
        }
        let tracker = source.strip_prefix("tracker:").unwrap_or(source);
        if tracker.contains("://") {
            trackers.push(tracker.to_string());
        }
    }
    if trackers.is_empty() {
        for tracker in PUBLIC_TRACKERS {
            trackers.push(tracker.to_string());
        }
    }
    for tracker in trackers {
        link.push_str(&format!("&tr={}", urlencoding::encode(&tracker)));
    }
    link
}
