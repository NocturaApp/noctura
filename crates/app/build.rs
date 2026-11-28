//! Spune linker-ului unde e libmpv. Pe macOS o instalează Homebrew: în
//! /opt/homebrew/lib pe Apple Silicon, în /usr/local/lib pe Intel. Pe Linux e în
//! căile obișnuite ale sistemului, deci nu trebuie nimic în plus.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-search=native=/opt/homebrew/lib");
        println!("cargo:rustc-link-search=native=/usr/local/lib");
    }
}
