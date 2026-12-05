//! Mărimea unui fișier pentru oameni, ca în Setări: „283 MB” sau „1,4 GB”
//! (în engleză „1.4 GB”). Stă în aplicație, nu în `noctura-core`, pentru că
//! virgula depinde de limba aleasă aici.

use crate::lang::local_number;

pub fn size_text(bytes: u64) -> String {
    let megabytes = bytes as f64 / 1_000_000.;
    let text = match megabytes < 1000. {
        true => format!("{megabytes:.0} MB"),
        false => format!("{:.1} GB", megabytes / 1000.),
    };
    local_number(text)
}
