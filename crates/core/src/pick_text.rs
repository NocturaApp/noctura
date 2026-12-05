//! Ce se poate afla dintr-o variantă doar citind textul ei („1080p · 👤 25 · 💾
//! 1.51 GB”): calitatea, seederii și mărimea. Add-on-urile nu le dau în câmpuri
//! separate, ci le scriu în nume și descriere, fiecare în felul lui, așa că
//! citim formele cele mai des întâlnite și lăsăm `None` când nu se înțelege.

/// Cuvintele din text, cu litere mici, despărțite de orice nu e literă sau cifră.
pub fn words(text: &str) -> Vec<String> {
    let mut list = Vec::new();
    let lower = text.to_lowercase();
    for word in lower.split(|c: char| !c.is_alphanumeric()) {
        if !word.is_empty() {
            list.push(word.to_string());
        }
    }
    list
}

/// O copie luată de pe un serviciu de streaming („WEB-DL”, „WEBRip”, „WEB”):
/// de obicei mult mai mică decât una de pe Blu-ray, la o imagine foarte bună.
pub fn is_web(text: &str) -> bool {
    for word in words(text) {
        if matches!(word.as_str(), "web" | "webdl" | "webrip") {
            return true;
        }
    }
    false
}

/// Înălțimea imaginii („1080p” → 1080, „4K” → 2160); prima găsită contează.
pub fn quality(text: &str) -> Option<u32> {
    for word in words(text) {
        match word.as_str() {
            "4k" | "uhd" => return Some(2160),
            "fhd" => return Some(1080),
            _ => {}
        }
        // „1080p”, „720p”, dar și „1080i”.
        let digits = word.strip_suffix('p').or(word.strip_suffix('i'));
        if let Some(digits) = digits
            && let Ok(height) = digits.parse::<u32>()
            && (240..=4320).contains(&height)
        {
            return Some(height);
        }
    }
    None
}

/// Seederii raportați: „👤 25”, „👤25” sau „Seeders: 25”.
pub fn seeders(text: &str) -> Option<u32> {
    let lower = text.to_lowercase();
    for marker in ["👤", "seeders", "seeds"] {
        let Some(start) = lower.find(marker) else {
            continue;
        };
        let after = &lower[start + marker.len()..];
        let rest = after.trim_start_matches([' ', ':']);
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(count) = digits.parse::<u32>() {
            return Some(count);
        }
    }
    None
}

/// Mărimea în octeți: „1.51 GB”, „859.37 MB”, „2,1GiB”.
pub fn size(text: &str) -> Option<u64> {
    let parts: Vec<&str> = text.split_whitespace().collect();
    for (index, part) in parts.iter().enumerate() {
        let next = parts.get(index + 1).copied().unwrap_or("");
        // Numărul și unitatea despărțite („1.51 GB”) sau lipite („1.51GB”).
        if let Some(bytes) = number_and_unit(part, next) {
            return Some(bytes);
        }
        let split = part.find(|c: char| c.is_alphabetic());
        if let Some(split) = split
            && let Some(bytes) = number_and_unit(&part[..split], &part[split..])
        {
            return Some(bytes);
        }
    }
    None
}

fn number_and_unit(number: &str, unit: &str) -> Option<u64> {
    let value: f64 = number.replace(',', ".").parse().ok()?;
    let multiplier: f64 = match unit.to_lowercase().as_str() {
        "tb" | "tib" => 1024. * 1024. * 1024. * 1024.,
        "gb" | "gib" => 1024. * 1024. * 1024.,
        "mb" | "mib" => 1024. * 1024.,
        _ => return None,
    };
    Some((value * multiplier) as u64)
}
