//! Teste pentru modul Pro al subtitrărilor: culorile trimise la mpv, codurile
//! scrise de om și limitele butoanelor − și +.

use crate::subs_pro::{SubPro, mpv_color, parse_hex};
use crate::subs_pro_parts::{Num, Paint};

#[test]
fn mpv_color_puts_alpha_first() {
    assert_eq!(mpv_color(0xFFE14D, 100.), "#FFFFE14D");
    assert_eq!(mpv_color(0x000000, 0.), "#00000000");
    assert_eq!(mpv_color(0x123456, 50.), "#80123456");
}

#[test]
fn parse_hex_takes_only_full_codes() {
    assert_eq!(parse_hex("#ff8800"), Some(0xFF8800));
    assert_eq!(parse_hex(" 00FF00 "), Some(0x00FF00));
    assert_eq!(parse_hex("#FFF"), None);
    assert_eq!(parse_hex("+12345"), None);
    assert_eq!(parse_hex("#GG0000"), None);
}

#[test]
fn steppers_stay_inside_their_range() {
    let mut pro = SubPro::default();
    Num::Size.set(&mut pro, 1000.);
    assert_eq!(pro.size, 300.);
    Num::Lift.set(&mut pro, -4.);
    assert_eq!(pro.lift, 0.);
    Num::OutlineSize.set(&mut pro, 2.5);
    assert_eq!(Num::OutlineSize.shown(&pro), "2.5");
    assert_eq!(Num::Size.shown(&pro), "300%");
}

#[test]
fn paints_write_their_own_color() {
    let mut pro = SubPro::default();
    Paint::Shadow.set(&mut pro, 0x112233);
    assert_eq!(pro.shadow, 0x112233);
    assert_eq!(pro.outline, 0x000000);
}

#[test]
fn old_prefs_without_pro_still_load() {
    let pro: SubPro = serde_json::from_str("{\"on\":true}").unwrap();
    assert!(pro.on);
    assert_eq!(pro.text, 0xFFFFFF);
    assert_eq!(pro.size, 100.);
}
