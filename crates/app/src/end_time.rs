//! „Se termină la 23:41”: ora din ceas la care se termină filmul dacă îl pornești
//! sau îl lași să meargă de acum, ca să știi dacă îl mai prinzi înainte de culcare.
//! O arată playerul, sub titlu, și fereastra de detalii, sub butoane. Ceasul e de
//! 24 de ore în toate limbile, în afară de engleză, unde se scrie „11:41 PM”.

use jiff::{SignedDuration, ZonedDateTime};

use crate::lang::{Lang, current, tr};

/// O săptămână: peste atât, o durată venită de la mpv e greșită.
const LONGEST_S: f64 = 7. * 24. * 3600.;

/// Peste `seconds` secunde de acum, în fusul orar al calculatorului.
pub fn ends_at(seconds: f64) -> String {
    let left = SignedDuration::from_secs(seconds.clamp(0., LONGEST_S).round() as i64);
    let end = ZonedDateTime::now().saturating_add(left);
    let twelve = current() == Lang::En;
    let (hour, minute) = (end.hour() as u32, end.minute() as u32);
    tr("Se termină la {}").replace("{}", &time_of_day(hour, minute, twelve))
}

/// „23:41”, sau „11:41 PM” cu ceasul de 12 ore.
pub fn time_of_day(hour: u32, minute: u32, twelve: bool) -> String {
    if !twelve {
        return format!("{hour}:{minute:02}");
    }
    let half = match hour < 12 {
        true => "AM",
        false => "PM",
    };
    let shown = match hour % 12 {
        0 => 12,
        other => other,
    };
    format!("{shown}:{minute:02} {half}")
}

/// Cât mai ține filmul în timp adevărat: la 2×, o oră de film trece în jumătate de oră.
pub fn real_seconds(left: f64, speed: f64) -> f64 {
    match speed > 0. {
        true => left.max(0.) / speed,
        false => left.max(0.),
    }
}
