//! Antetul HTTP `Range`: ce bucată din film vrea playerul. mpv cere `bytes=N-` la
//! fiecare salt; ffmpeg mai cere și `bytes=N-M` sau `bytes=-N` (sfârșitul fișierului,
//! unde MP4 și MKV își țin uneori indexul).

#[derive(Debug, PartialEq)]
pub enum Range {
    /// Fără `Range` (sau unul pe care nu-l înțelegem): tot fișierul, cu 200.
    Whole,
    /// Octeții de la `start` până la `end`, fără `end`, cu 206.
    Part { start: u64, end: u64 },
    /// Cerere în afara fișierului: 416.
    Outside,
}

pub fn parse(header: Option<&str>, len: u64) -> Range {
    let Some(header) = header else {
        return Range::Whole;
    };
    let Some(spec) = header.trim().strip_prefix("bytes=") else {
        return Range::Whole;
    };
    // Mai multe bucăți deodată nu cere niciun player; standardul ne lasă să trimitem tot.
    if spec.contains(',') {
        return Range::Whole;
    }
    let Some((first, last)) = spec.split_once('-') else {
        return Range::Whole;
    };
    match (first.trim().parse::<u64>(), last.trim().parse::<u64>()) {
        (Ok(start), Ok(last)) => part(start, last.saturating_add(1).min(len), len),
        (Ok(start), Err(_)) if last.trim().is_empty() => part(start, len, len),
        (Err(_), Ok(suffix)) if first.trim().is_empty() => {
            part(len.saturating_sub(suffix), len, len)
        }
        _ => Range::Whole,
    }
}

fn part(start: u64, end: u64, len: u64) -> Range {
    match start < end && start < len {
        true => Range::Part { start, end },
        false => Range::Outside,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_forms_players_send() {
        assert_eq!(parse(None, 100), Range::Whole);
        assert_eq!(
            parse(Some("bytes=10-"), 100),
            Range::Part {
                start: 10,
                end: 100
            }
        );
        assert_eq!(
            parse(Some("bytes=10-19"), 100),
            Range::Part { start: 10, end: 20 }
        );
        assert_eq!(
            parse(Some("bytes=90-500"), 100),
            Range::Part {
                start: 90,
                end: 100
            }
        );
        assert_eq!(
            parse(Some("bytes=-30"), 100),
            Range::Part {
                start: 70,
                end: 100
            }
        );
        assert_eq!(parse(Some("bytes=100-"), 100), Range::Outside);
        assert_eq!(parse(Some("bytes=0-1,5-6"), 100), Range::Whole);
    }
}
