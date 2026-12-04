//! Modul Pro al subtitrărilor (`subs_pro.rs`) trimis la mpv, opțiune cu opțiune.
//! Separat de `player_mpv_subs.rs`, unde stau alegerile simple.

use crate::player_mpv::Video;
use crate::subs_pro::{SubPro, mpv_color};

impl Video {
    pub fn style_subtitles_pro(&self, pro: &SubPro) {
        let font = match pro.font.is_empty() {
            true => "sans-serif",
            false => pro.font.as_str(),
        };
        self.set("sub-font", font);
        self.set("sub-scale", &format!("{:.2}", pro.size / 100.));
        self.set("sub-bold", yes(pro.bold));
        self.set("sub-italic", yes(pro.italic));
        self.set("sub-color", &mpv_color(pro.text, pro.text_opacity));
        self.set("sub-border-size", &format!("{:.1}", pro.outline_size));
        self.set("sub-border-color", &mpv_color(pro.outline, 100.));
        self.set("sub-shadow-offset", &format!("{:.1}", pro.shadow_size));
        // În mpv umbra și caseta au aceeași culoare (`sub-back-color`): o primește
        // cea care se vede, după felul ales.
        match pro.boxed {
            true => {
                self.set("sub-border-style", "background-box");
                self.set("sub-back-color", &mpv_color(pro.back, pro.back_opacity));
            }
            false => {
                self.set("sub-border-style", "outline-and-shadow");
                self.set("sub-back-color", &mpv_color(pro.shadow, 100.));
            }
        }
        // `sub-pos` 100 e marginea de jos a imaginii; mai puțin urcă textul.
        self.set("sub-pos", &format!("{:.0}", 100. - pro.lift));
        // Fișierele .ass își aduc stilul lor; așa alegerea se vede și pe ele.
        self.set("sub-ass-override", "force");
    }
}

fn yes(on: bool) -> &'static str {
    match on {
        true => "yes",
        false => "no",
    }
}
