//! Teste pentru `icon.rs`: iconițele n-au voie să aibă text în ele.
//!
//! Un `<text>` într-un SVG îl face pe GPUI să încarce toate fonturile sistemului
//! la primul desen al iconiței: pe Mac, 200-350 ms cu fereastra blocată. Așa se
//! oprea imaginea la prima deschidere a playerului, din cauza lui „10” de pe
//! butoanele de sărit. Cifrele trebuie desenate ca contur (`<path>`).

use std::fs;

#[test]
fn icons_have_no_text() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons");
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let svg = fs::read_to_string(&path).unwrap();
        assert!(!svg.contains("<text"), "{} are <text>", path.display());
    }
}
