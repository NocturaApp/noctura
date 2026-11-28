//! Linia de sub descărcări: cât ocupă cache-ul și cât e liber pe disc, din motor
//! (`Swell::refresh_usage`, cerut la deschiderea meniului). Până răspunde, lipsește.

use crate::lang::tr;
use crate::settings_usage::gb;
use crate::swell::Swell;

/// „În cache: 3,8 GB · liber pe disc: 6,2 GB”
pub fn cache_line(swell: &Swell) -> Option<String> {
    let usage = swell.cache_usage.as_ref()?;
    let mut line = tr("În cache: {}").replace("{}", &gb(usage.used));
    if let Some(free) = usage.free {
        line.push_str(" · ");
        line.push_str(&tr("liber pe disc: {}").replace("{}", &gb(free)));
    }
    Some(line)
}
