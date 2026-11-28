//! Pași de dinaintea compilării, diferiți pe fiecare sistem:
//! - macOS: spune linker-ului unde e libmpv. O instalează Homebrew: în
//!   /opt/homebrew/lib pe Apple Silicon, în /usr/local/lib pe Intel. Pe Linux e în
//!   căile obișnuite ale sistemului, deci nu trebuie nimic în plus.
//! - Windows: pune iconița în `noctura.exe`. GPUI ia iconița ferestrei din resursa
//!   cu numărul 1 a executabilului, exact cea pe care o pune `set_icon`.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-search=native=/opt/homebrew/lib");
        println!("cargo:rustc-link-search=native=/usr/local/lib");
    }
    #[cfg(windows)]
    windows_icon();
}

/// `noctura.ico` se face din `scripts/icon/noctura.svg` (vezi README-ul de acolo).
#[cfg(windows)]
fn windows_icon() {
    println!("cargo:rerun-if-changed=../../scripts/icon/noctura.ico");
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("../../scripts/icon/noctura.ico");
    resource
        .compile()
        .expect("iconița nu s-a putut pune în noctura.exe");
}
