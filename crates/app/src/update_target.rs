//! Cum e instalată aplicația aceasta și deci ce fișier din release o poate înlocui.
//! Doar trei feluri se pot înlocui singure: `Noctura.app` pe Mac (Apple Silicon),
//! folderul din arhiva de Windows și AppImage-ul de Linux. Pachetul .deb îl ține
//! apt, iar arhiva .tar.gz și build-urile de dezvoltare nu au o formă sigură, deci
//! pentru ele butonul doar deschide pagina release-ului.

use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum Target {
    /// Calea către `Noctura.app` (oricum s-ar numi pe disc).
    MacApp(PathBuf),
    /// Folderul cu `noctura.exe`, `libmpv-2.dll`, `assets` și `indexers`.
    WindowsFolder(PathBuf),
    /// Fișierul AppImage, din `$APPIMAGE` (îl pune acolo AppImage-ul la pornire).
    AppImage(PathBuf),
}

impl Target {
    /// Fișierul din release pentru felul acesta de instalare (vezi `build.yml`).
    pub fn asset_name(&self) -> &'static str {
        match self {
            Target::MacApp(_) => "noctura-macos-arm64.zip",
            Target::WindowsFolder(_) => "noctura-windows-x64.zip",
            Target::AppImage(_) => "Noctura-x86_64.AppImage",
        }
    }
}

/// Fișierul după care știm că release-ul are deja pachetele sistemului acesta,
/// oricum ar fi instalată aplicația. Pe Linux arhiva, .deb-ul și AppImage-ul se
/// publică împreună, deci ajunge arhiva.
pub fn platform_file() -> Option<&'static str> {
    if cfg!(target_os = "macos") {
        return Some("noctura-macos-arm64.zip");
    }
    if cfg!(windows) {
        return Some("noctura-windows-x64.zip");
    }
    if cfg!(target_os = "linux") {
        return Some("noctura-linux-x64.tar.gz");
    }
    None
}

/// Felul instalării de acum sau `None` dacă nu se poate înlocui singură.
pub fn find_target() -> Option<Target> {
    let exe = std::env::current_exe().ok()?;
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        // Contents/MacOS/noctura → trei foldere mai sus e aplicația.
        let app = exe.parent()?.parent()?.parent()?;
        let is_app = app.extension().is_some_and(|ext| ext == "app");
        return is_app.then(|| Target::MacApp(app.to_path_buf()));
    }
    if cfg!(all(windows, target_arch = "x86_64")) {
        // Build-ul de dezvoltare nu are `assets` lângă exe; arhiva de pe GitHub are.
        let folder = exe.parent()?;
        let packaged = folder.join("assets").is_dir();
        return packaged.then(|| Target::WindowsFolder(folder.to_path_buf()));
    }
    if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        let appimage = std::env::var_os("APPIMAGE")?;
        return Some(Target::AppImage(PathBuf::from(appimage)));
    }
    None
}
